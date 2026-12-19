//! Estado interno del plugin herdr.
//!
//! Única responsabilidad: describir los espacios, sus pestañas y el visor de un
//! subagente, junto con las operaciones que mantienen ese estado coherente.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

use port_plugin_api::AgentState;
use port_plugin_api::Rgb;
use port_plugin_api::RunningApp;

use crate::anim::{drop_slot, reordered, CardInput, CardMotion, SpaceFrame, CARD_PITCH};
use crate::color::system_accent_color;
use crate::report::{ReportError, ReportRequest};

/// Título de una pestaña: automático (lo fija el cwd) o bloqueado por el plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabTitle {
    /// Se actualiza con el nombre de la carpeta cuando cambia el cwd.
    Auto(String),
    /// Fijado por el plugin (por ejemplo el nombre del subagente en el visor).
    Locked(String),
}

impl TabTitle {
    /// Texto visible del título.
    pub fn text(&self) -> &str {
        match self {
            TabTitle::Auto(text) | TabTitle::Locked(text) => text,
        }
    }

    /// `true` si el título está fijado y no debe renombrarse por cwd.
    pub fn is_locked(&self) -> bool {
        matches!(self, TabTitle::Locked(_))
    }

    /// Reemplaza el texto solo cuando el título es automático.
    fn apply_auto(&mut self, text: String) {
        if let TabTitle::Auto(current) = self {
            *current = text;
        }
    }
}

/// Terminal de una pestaña: todavía no creada o ya viva en el núcleo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabTerminal {
    /// El núcleo aún no creó la sesión.
    Pending,
    /// Sesión viva con su id real.
    Live(usize),
}

impl TabTerminal {
    /// Id de sesión real, si ya existe.
    pub fn session_id(&self) -> Option<usize> {
        match self {
            TabTerminal::Pending => None,
            TabTerminal::Live(id) => Some(*id),
        }
    }
}

/// Terminal y título originales que el visor ocupa, para poder restaurarlos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnSnapshot {
    /// Terminal original de la pestaña.
    pub terminal: TabTerminal,
    /// Título original de la pestaña.
    pub title: TabTitle,
}

/// Ocupante actual de una pestaña: su propio terminal o un visor de subagente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabOccupant {
    /// La pestaña muestra su propio terminal.
    Own(TabTerminal),
    /// La pestaña muestra (o está por mostrar) el visor de un subagente.
    Viewer {
        /// Sesión del visor; `Pending` mientras el núcleo no la crea.
        session: TabTerminal,
        /// Estado original que hay que devolver al salir del visor.
        previous: OwnSnapshot,
    },
}

/// Definición de una pestaña de terminal con su sesión asociada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HerdrTab {
    pub id: usize,
    pub title: TabTitle,
    /// Programa que se está ejecutando en primer plano en esta pestaña.
    pub app: Option<RunningApp>,
    /// Quién ocupa la pestaña ahora mismo.
    pub occupant: TabOccupant,
}

impl HerdrTab {
    /// Sesión mostrada por la pestaña.
    ///
    /// Mientras un visor está pendiente, la pestaña sigue mostrando el terminal
    /// original guardado en `previous`.
    pub(crate) fn session_id(&self) -> Option<usize> {
        match &self.occupant {
            TabOccupant::Own(terminal) => terminal.session_id(),
            TabOccupant::Viewer { session: TabTerminal::Live(id), .. } => Some(*id),
            TabOccupant::Viewer { session: TabTerminal::Pending, previous } => {
                previous.terminal.session_id()
            }
        }
    }

    /// Sesión del visor que ocupa esta pestaña, si el núcleo ya la creó.
    pub(crate) fn viewer_session_id(&self) -> Option<usize> {
        match &self.occupant {
            TabOccupant::Viewer {
                session: TabTerminal::Live(id),
                ..
            } => Some(*id),
            TabOccupant::Own(_)
            | TabOccupant::Viewer {
                session: TabTerminal::Pending,
                ..
            } => None,
        }
    }

    /// Terminal propio de la pestaña (el que conserva su cwd).
    pub(crate) fn own_terminal(&self) -> TabTerminal {
        match &self.occupant {
            TabOccupant::Own(terminal) => *terminal,
            TabOccupant::Viewer { previous, .. } => previous.terminal,
        }
    }

    /// Aplica el nombre de carpeta al título si el título es automático y la
    /// pestaña es candidata (no visor en vivo, no pendiente, nombre por defecto).
    pub(crate) fn apply_cwd_name(&mut self, folder_name: &str) {
        if self.viewer_session_id().is_some() {
            return;
        }
        if self.session_id().is_none() || self.title.is_locked() {
            return;
        }
        let is_default = matches!(self.title, TabTitle::Auto(ref t) if t == "terminal" || t.starts_with("term "));
        if is_default {
            self.title.apply_auto(folder_name.to_string());
        }
    }
}

/// Centinela para `active_session()` cuando no hay sesión real que mostrar.
pub const NO_ACTIVE_SESSION: usize = usize::MAX;
/// Tiempo de vida de la caché del color de acento del sistema en milisegundos.
pub const ACCENT_TTL_MS: u64 = 2_000;
/// Tiempo de vida de la caché de la rama git por directorio en milisegundos.
pub const GIT_BRANCH_TTL_MS: u64 = 3_000;
/// Ancho por defecto de la barra lateral de espacios, en píxeles lógicos.
pub const SIDEBAR_DEFAULT_WIDTH: f32 = 236.0;
/// Ancho mínimo: por debajo el nombre de las ramas deja de caber.
pub const SIDEBAR_MIN_WIDTH: f32 = 170.0;
/// Ancho máximo: evita que el sidebar se coma toda la ventana.
pub const SIDEBAR_MAX_WIDTH: f32 = 520.0;

/// Definición de un espacio de trabajo en Herdr.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HerdrSpace {
    /// Identidad estable del espacio.
    ///
    /// Es la clave del movimiento de su tarjeta y del gesto de reordenamiento.
    /// Nunca se reutiliza: un espacio cerrado no vuelve a existir. Antes la
    /// identidad era el índice en la lista, y por eso cerrar un espacio
    /// intermedio desplazaba la tarjeta equivocada y arrastrar uno cambiaba de
    /// lugar a otro.
    pub id: usize,
    pub name: String,
    pub branch: String,
    pub custom_color: Option<Rgb>,
    pub tabs: Vec<HerdrTab>,
    pub active_tab_index: usize,
}

/// Umbral en píxeles para distinguir un clic de un arrastre al reordenar espacios.
///
/// Por debajo no pasa nada hasta el `mouse_up`: así un clic normal sigue
/// seleccionando al soltar, igual que antes.
pub(crate) const SPACE_DRAG_THRESHOLD: f32 = 6.0;

/// Arrastre de reordenamiento de espacios en curso, si lo hay.
///
/// No toca la lista: guarda qué espacio se agarró, dónde estaba el puntero y a
/// qué ranura iría si se soltara. El orden nuevo se aplica al soltar, cuando los
/// resortes ya asentaron, así que nada más ve una lista a medio reordenar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SpaceDrag {
    /// Id del espacio que se arrastra.
    pub id: usize,
    /// Ranura visual que ocupaba su tarjeta al agarrarla.
    pub grab_slot: usize,
    /// Coordenada Y del puntero al agarrar, en coordenadas de ventana.
    pub grab_y: f32,
    /// Última coordenada Y del puntero, para dibujar la tarjeta siguiéndolo.
    pub pointer_y: f32,
    /// Ranura visual a la que iría si se soltara ahora.
    pub target: usize,
    /// `true` en cuanto el puntero superó el umbral: ya no es un clic.
    pub moved: bool,
}

/// Orden pendiente de aplicar, como ids de espacio en su orden final.
pub(crate) type PendingOrder = Vec<usize>;

impl HerdrSpace {
    /// Corrige `active_tab_index` después de quitar pestañas del espacio.
    pub(crate) fn clamp_active_tab(&mut self) {
        if self.tabs.is_empty() {
            self.active_tab_index = 0;
        } else if self.active_tab_index >= self.tabs.len() {
            self.active_tab_index = self.tabs.len() - 1;
        }
    }

    /// Devuelve el índice de la pestaña que requiere atención en este espacio:
    /// primero la primera con `Blocked`, y si no hay, la primera con `Idle` sin ver.
    /// Ignora pestañas pendientes y pestañas ocupadas por el visor.
    pub(crate) fn attention_tab_index(
        &self,
        agents: &HashMap<usize, (AgentState, bool)>,
    ) -> Option<usize> {
        let candidate_tabs = self.tabs.iter().enumerate().filter(|(_, tab)| {
            tab.session_id().is_some() && tab.viewer_session_id().is_none()
        });

        // 1. Primera pestaña con Blocked
        for (idx, tab) in candidate_tabs.clone() {
            if let Some((AgentState::Blocked, _)) = agents.get(&tab.session_id().unwrap_or(NO_ACTIVE_SESSION)) {
                return Some(idx);
            }
        }

        // 2. Si no hay, primera pestaña con Idle sin ver
        for (idx, tab) in candidate_tabs {
            if let Some((AgentState::Idle, false)) = agents.get(&tab.session_id().unwrap_or(NO_ACTIVE_SESSION)) {
                return Some(idx);
            }
        }
        None
    }

    /// Estado agregado de agente para este espacio a partir del mapa de sesiones.
    pub(crate) fn aggregated_agent_state(
        &self,
        agents: &HashMap<usize, (AgentState, bool)>,
    ) -> Option<(AgentState, bool)> {
        let states = self
            .tabs
            .iter()
            .filter(|t| t.session_id().is_some() && t.viewer_session_id().is_none())
            .filter_map(|t| agents.get(&t.session_id().unwrap_or(NO_ACTIVE_SESSION)));
        aggregate_agent_state(states)
    }
}

/// Petición de visor de un subagente pendiente de que el núcleo cree su sesión.
///
/// La escribe el clic de una fila de AGENTS. Es la primera de las dos
/// preocupaciones del visor: aquí vive lo que el clic sabe (qué sesión seguir,
/// con qué identidad exacta, dónde está su presencia y a qué subagente
/// pertenece). Nunca es una ruta de registro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingWatch {
    /// Hash de la sesión que se va a seguir.
    pub session_hash: String,
    /// Incarnación (UUID v4) de esa sesión.
    pub incarnation: String,
    /// Etiqueta del subagente dueño de la sesión, para titular su pestaña.
    pub agent_label: String,
    /// Directorio donde vive la actividad publicada de esa sesión.
    pub presence_dir: PathBuf,
}

/// Pedido al host para crear una sesión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HostRequest {
    /// Shell nuevo para una pestaña.
    Shell {
        tab_id: usize,
        cwd: Option<PathBuf>,
        /// Panel acuñado al despachar el pedido, para enlazarlo al crear la sesión.
        panel: Option<String>,
    },
    /// Sesión de visor de un subagente.
    Viewer {
        tab_id: usize,
        watch: PendingWatch,
        /// Título que recibirá la pestaña cuando el visor enlace.
        title: TabTitle,
    },
}

impl HostRequest {
    /// Pestaña a la que pertenece este pedido.
    pub(crate) fn tab_id(&self) -> usize {
        match self {
            HostRequest::Shell { tab_id, .. } | HostRequest::Viewer { tab_id, .. } => *tab_id,
        }
    }
}

/// Cola única de pedidos al host y de sesiones en vuelo.
///
/// Toda la política ("visor antes que shell", reintento y descarte de pestañas
/// muertas) vive acá.
#[derive(Debug, Clone, Default)]
pub(crate) struct HostQueue {
    queued: VecDeque<HostRequest>,
    in_flight: Option<HostRequest>,
    close: Option<usize>,
}

impl HostQueue {
    /// Encola un shell para una pestaña.
    pub(crate) fn enqueue_shell(&mut self, tab_id: usize, cwd: Option<PathBuf>) {
        self.queued.push_back(HostRequest::Shell {
            tab_id,
            cwd,
            panel: None,
        });
    }

    /// Encola un visor y reemplaza cualquier visor pendiente previo.
    pub(crate) fn enqueue_viewer(&mut self, tab_id: usize, watch: PendingWatch, title: TabTitle) {
        self.queued
            .retain(|r| !matches!(r, HostRequest::Viewer { .. }));
        self.queued.push_back(HostRequest::Viewer {
            tab_id,
            watch,
            title,
        });
    }

    /// Toma el siguiente shell por defecto (cwd None) para `take_new_session_request`.
    ///
    /// - in_flight Shell: reintento, devuelve el pedido en vuelo.
    /// - in_flight Viewer: el shell espera.
    /// - None: toma el primer shell por defecto cuya pestaña exista.
    pub(crate) fn take_next_shell(
        &mut self,
        tab_exists: &impl Fn(usize) -> bool,
    ) -> Option<&HostRequest> {
        match &self.in_flight {
            Some(HostRequest::Shell { .. }) => self.in_flight.as_ref(),
            Some(HostRequest::Viewer { .. }) => None,
            None => {
                while let Some(pos) = self
                    .queued
                    .iter()
                    .position(|r| matches!(r, HostRequest::Shell { cwd: None, .. }))
                {
                    let mut req = self.queued.remove(pos).expect("posición válida");
                    let HostRequest::Shell {
                        tab_id,
                        ref mut panel,
                        ..
                    } = req
                    else {
                        unreachable!("posición de shell por defecto");
                    };
                    if tab_exists(tab_id) {
                        *panel = Some(panel_id(tab_id));
                        self.in_flight = Some(req);
                        return self.in_flight.as_ref();
                    }
                    // pestaña muerta: descartar y seguir
                }
                None
            }
        }
    }

    /// Toma el siguiente pedido de spawn (visor o shell con cwd).
    ///
    /// - in_flight Shell: espera.
    /// - in_flight Viewer: reintenta si la pestaña existe; si no, descarta.
    /// - None: visor pendiente primero, luego shell con cwd.
    pub(crate) fn take_next_spawn(
        &mut self,
        tab_exists: &impl Fn(usize) -> bool,
    ) -> Option<HostRequest> {
        match &self.in_flight {
            Some(HostRequest::Shell { .. }) => None,
            Some(HostRequest::Viewer { tab_id, .. }) => {
                let tab_id = *tab_id;
                if !tab_exists(tab_id) {
                    // Sin pestaña no hay a dónde enlazar: se descarta el visor entero.
                    self.in_flight = None;
                    self.queued
                        .retain(|r| !matches!(r, HostRequest::Viewer { .. }));
                    return None;
                }
                self.in_flight.clone()
            }
            None => {
                // Visor pendiente primero.
                if let Some(pos) = self
                    .queued
                    .iter()
                    .position(|r| matches!(r, HostRequest::Viewer { .. }))
                {
                    let req = self.queued.remove(pos).expect("posición válida");
                    let tab_id = req.tab_id();
                    if !tab_exists(tab_id) {
                        // pestaña muerta: descartar y seguir buscando.
                        return self.take_next_spawn(tab_exists);
                    }
                    self.in_flight = Some(req.clone());
                    return Some(req);
                }
                // Shell con cwd.
                while let Some(pos) = self
                    .queued
                    .iter()
                    .position(|r| matches!(r, HostRequest::Shell { cwd: Some(_), .. }))
                {
                    let mut req = self.queued.remove(pos).expect("posición válida");
                    let HostRequest::Shell {
                        tab_id,
                        ref mut panel,
                        ..
                    } = req
                    else {
                        unreachable!("posición de shell con cwd");
                    };
                    if tab_exists(tab_id) {
                        *panel = Some(panel_id(tab_id));
                        self.in_flight = Some(req.clone());
                        return Some(req);
                    }
                    // pestaña muerta: descartar y seguir
                }
                None
            }
        }
    }

    /// Toma la sesión en vuelo para consumirla en `on_session_created`.
    pub(crate) fn take_in_flight(&mut self) -> Option<HostRequest> {
        self.in_flight.take()
    }

    /// Olvida pedidos de una pestaña que ya no existe.
    pub(crate) fn forget(&mut self, tab_id: usize) {
        self.queued.retain(|r| r.tab_id() != tab_id);
        if self.in_flight.as_ref().is_some_and(|r| r.tab_id() == tab_id) {
            self.in_flight = None;
        }
    }

    /// Pide cerrar una sesión.
    pub(crate) fn request_close(&mut self, session: usize) {
        self.close = Some(session);
    }

    /// Toma el pedido de cierre pendiente.
    pub(crate) fn take_close(&mut self) -> Option<usize> {
        self.close.take()
    }

    /// Panel del shell en vuelo, si lo hay.
    pub(crate) fn pending_panel(&self) -> Option<&str> {
        match &self.in_flight {
            Some(HostRequest::Shell { panel, .. }) => panel.as_deref(),
            _ => None,
        }
    }

    /// `true` si hay un visor en vuelo.
    pub(crate) fn viewer_in_flight(&self) -> bool {
        matches!(self.in_flight, Some(HostRequest::Viewer { .. }))
    }

    /// Conserva shells con cwd encolados, descarta in_flight y visor, y
    /// reemplaza los shells por defecto por la lista dada.
    pub(crate) fn reset_for_config(&mut self, default_shell_tabs: Vec<usize>) {
        self.in_flight = None;
        self.queued
            .retain(|r| matches!(r, HostRequest::Shell { cwd: Some(_), .. }));
        for tab_id in default_shell_tabs {
            self.enqueue_shell(tab_id, None);
        }
    }

    /// Acceso de solo lectura al pedido en vuelo (para pruebas).
    #[cfg(test)]
    pub(crate) fn in_flight(&self) -> Option<&HostRequest> {
        self.in_flight.as_ref()
    }

    /// Acceso de solo lectura a la cola (para pruebas).
    #[cfg(test)]
    pub(crate) fn queued(&self) -> &VecDeque<HostRequest> {
        &self.queued
    }
}

/// Modo de acento elegido en la configuración: automático (wallpaper de NixOS) o
/// un color fijo ya parseado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccentMode {
    /// Lee el acento del wallpaper (`~/.config/mpvpaper/accent.txt`).
    Auto,
    /// Color fijo elegido en la configuración.
    Fixed(Rgb),
}

impl AccentMode {
    /// Parsea el valor de configuración: `"auto"` o un color `#rrggbb`/`rrggbb`.
    /// Cualquier otro texto cae a `Auto`, igual que antes.
    pub fn parse(raw: &str) -> Self {
        if raw.trim().eq_ignore_ascii_case("auto") {
            Self::Auto
        } else {
            match crate::color::parse_hex_color(raw) {
                Some(rgb) => Self::Fixed(rgb),
                None => Self::Auto,
            }
        }
    }

    /// Valor que se guarda en la configuración.
    pub fn as_config_value(self) -> String {
        match self {
            Self::Auto => "auto".to_string(),
            Self::Fixed(rgb) => format!("#{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b),
        }
    }
}

/// Última muestra del acento publicada para lecturas puras en memoria.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccentSample {
    /// Muestra vigente leída en `fetched_ms`.
    Fresh { rgb: Rgb, fetched_ms: u64 },
    /// El modo cambió después de leer: hay que volver a muestrear, pero se
    /// sigue pintando `rgb` mientras tanto.
    Stale { rgb: Rgb, fetched_ms: u64 },
}

impl AccentSample {
    /// Color publicado.
    pub fn rgb(self) -> Rgb {
        match self {
            Self::Fresh { rgb, .. } | Self::Stale { rgb, .. } => rgb,
        }
    }

    /// Momento de la última lectura.
    pub fn fetched_ms(self) -> u64 {
        match self {
            Self::Fresh { fetched_ms, .. } | Self::Stale { fetched_ms, .. } => fetched_ms,
        }
    }

    /// `true` si el modo cambió y hay que releer.
    pub fn is_stale(self) -> bool {
        matches!(self, Self::Stale { .. })
    }
}

/// Tope de tokens vigentes por panel, copiado del contrato de herdr (C11).
pub(crate) const MAX_PANEL_TOKENS: usize = 32;

/// Vida que se le supone al estado de un informe que no declara `ttl_ms`.
///
/// Basta para que un informe sin vida explícita siga mandando un rato en vez de
/// caducar en el mismo instante en que llegó.
pub(crate) const REPORT_GRACE_MS: u64 = 10_000;

/// Token declarado por un panel, con su vencimiento.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PanelToken {
    value: String,
    /// Momento en que deja de valer; `None` si no caduca.
    deadline_ms: Option<u64>,
}

/// Libro de informes de panel.
///
/// Un panel es una sesión de PORT vista por la aplicación que corre dentro; su
/// identidad la acuña el plugin al lanzar el shell y el enlace con la sesión se
/// cierra cuando el núcleo la crea.
#[derive(Debug, Clone, Default)]
pub(crate) struct PanelReports {
    /// Último `seq` aceptado por par (panel, fuente).
    seq: BTreeMap<(String, String), u64>,
    /// Tokens vigentes por panel.
    tokens: BTreeMap<String, BTreeMap<String, PanelToken>>,
    /// Panel -> sesión, enlazado cuando el núcleo crea la sesión.
    panes: BTreeMap<String, usize>,
    /// Sesiones cuyo estado vino de un informe, con su vencimiento.
    ///
    /// Mientras siga vivo, el informe manda: es una señal exacta de la
    /// aplicación y no una deducción, así que el sondeo del núcleo no puede
    /// pisarla. Sin esto la barra volvería a decir «working» justo cuando el
    /// agente está esperando respuesta, que es el síntoma que se está corrigiendo.
    reported: BTreeMap<usize, u64>,
}

/// Qué pasó al aplicar un informe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PanelOutcome {
    /// El informe se aplicó.
    Applied,
    /// Llegó fuera de orden: se descarta en silencio, como hace herdr.
    Stale,
}

impl PanelReports {
    /// Enlaza un panel con la sesión que el núcleo acaba de crear.
    pub(crate) fn bind(&mut self, pane_id: &str, session_id: usize) {
        self.panes.insert(pane_id.to_string(), session_id);
    }

    /// Sesión de un panel, si está enlazado.
    pub(crate) fn session(&self, pane_id: &str) -> Option<usize> {
        self.panes.get(pane_id).copied()
    }

    /// Marca que el estado de una sesión vino de un informe, hasta `deadline_ms`.
    fn mark_reported(&mut self, session_id: usize, deadline_ms: u64) {
        self.reported.insert(session_id, deadline_ms);
    }

    /// `true` si el estado de la sesión viene de un informe todavía vigente.
    ///
    /// Descarta de paso los vencidos, así que el mapa no crece con sesiones que
    /// ya nadie reporta.
    pub(crate) fn panel_state_live(&mut self, session_id: usize, now_ms: u64) -> bool {
        self.reported.retain(|_, deadline| *deadline > now_ms);
        self.reported.contains_key(&session_id)
    }

    /// Tokens vigentes de un panel.
    ///
    /// Sólo lo usan las pruebas: en producción los tokens se guardan para
    /// vigilar vencimientos y topes, y el estado del agente se lee del mapa de
    /// agentes, no de acá.
    #[cfg(test)]
    pub(crate) fn value(&self, pane_id: &str, key: &str) -> Option<&str> {
        self.tokens
            .get(pane_id)
            .and_then(|tokens| tokens.get(key))
            .map(|token| token.value.as_str())
    }

    /// Descarta los tokens vencidos del panel.
    fn purge_expired(&mut self, pane_id: &str, now_ms: u64) {
        let Some(tokens) = self.tokens.get_mut(pane_id) else {
            return;
        };
        tokens.retain(|_, token| match token.deadline_ms {
            Some(deadline) => deadline > now_ms,
            None => true,
        });
        if tokens.is_empty() {
            self.tokens.remove(pane_id);
        }
    }

    /// `true` si el `seq` es nuevo; lo registra cuando lo es.
    ///
    /// Sin `seq` el informe siempre entra, igual que en herdr: el orden sólo se
    /// vigila para quien lo declara.
    fn accept_seq(&mut self, pane_id: &str, source: &str, seq: Option<u64>) -> bool {
        let Some(seq) = seq else {
            return true;
        };
        let key = (pane_id.to_string(), source.to_string());
        if let Some(last) = self.seq.get(&key) {
            if seq <= *last {
                return false;
            }
        }
        self.seq.insert(key, seq);
        true
    }

    /// Aplica los tokens de una petición ya validada.
    fn apply_tokens(&mut self, request: &ReportRequest, now_ms: u64) -> Result<(), ReportError> {
        self.purge_expired(&request.pane_id, now_ms);
        let existing: Vec<String> = self
            .tokens
            .get(&request.pane_id)
            .map(|tokens| tokens.keys().cloned().collect())
            .unwrap_or_default();
        let adding = request
            .tokens
            .iter()
            .filter(|(key, value)| !value.is_empty() && !existing.contains(key))
            .count();
        if existing.len() + adding > MAX_PANEL_TOKENS {
            return Err(ReportError::TokenLimit);
        }

        let deadline_ms = request.ttl_ms.map(|ttl| now_ms.saturating_add(ttl));
        let tokens = self.tokens.entry(request.pane_id.clone()).or_default();
        for (key, value) in &request.tokens {
            if value.is_empty() {
                tokens.remove(key);
            } else {
                tokens.insert(
                    key.clone(),
                    PanelToken {
                        value: value.clone(),
                        deadline_ms,
                    },
                );
            }
        }
        if tokens.is_empty() {
            self.tokens.remove(&request.pane_id);
        }
        Ok(())
    }
}

/// Dónde publica el plugin su superficie de intercepción.
///
/// Se resuelve una sola vez, al construir el plugin, para que anunciar el
/// entorno de un panel no dependa de mirar el proceso ni el sistema de archivos
/// en cada lanzamiento.
#[derive(Debug, Clone, Default)]
pub(crate) struct PanelEnv {
    /// Socket propio del plugin, si se declaró dónde escuchar.
    pub socket: Option<PathBuf>,
    /// Ejecutable compatible que se anuncia a los paneles.
    pub bin: PathBuf,
}

/// Identidad de panel que el plugin anuncia al lanzar una sesión.
///
/// PORT no copia el formato de herdr (`w1:p2`): el id sólo tiene que ser único
/// y estable mientras viva la sesión, y el de la pestaña ya lo es. Quien lo
/// recibe lo devuelve tal cual, así que la forma no importa.
pub(crate) fn panel_id(tab_id: usize) -> String {
    format!("p{tab_id}")
}

/// Marca de visto que corresponde a un estado reportado por un panel.
///
/// `Working` no le pide nada al usuario, así que no reclama atención; `Blocked`
/// e `Idle` sí, y entran sin ver para que la barra los destaque. `Unknown` no
/// pinta marcador, así que su marca da igual.
fn report_seen(state: AgentState) -> bool {
    matches!(state, AgentState::Working | AgentState::Unknown)
}

/// Estado interno del plugin Herdr.
///
/// No es `Clone`: el movimiento de las tarjetas es estado retenido (trayectorias
/// con velocidad), y duplicarlo daría dos animaciones del mismo objeto.
#[derive(Debug)]
pub struct HerdrState {
    pub active_space_index: usize,
    pub spaces: Vec<HerdrSpace>,
    /// Alfa del fondo de la sidebar y el topbar. Por defecto `0.0` (sin fondo
    /// propio): se ve el fondo de la ventana, igual que en la terminal. La
    /// transparencia global la decide el plugin de la tienda, no herdr; esta
    /// opacidad solo añade un tinte opcional encima (diseño de herdr).
    pub opacity: f32,
    pub(crate) accent_mode: AccentMode,
    pub(crate) accent_sample: AccentSample,
    /// Cola única de pedidos al host.
    pub(crate) host: HostQueue,
    /// Ids de sesiones que el núcleo ya cerró. Nunca se reutilizan, así que el
    /// visor no debe devolver una pestaña a una de ellas.
    pub(crate) closed_sessions: HashSet<usize>,
    /// Ancho actual de la barra lateral, ajustable arrastrando el asidero.
    pub sidebar_width: f32,
    /// Posición X donde empezó el arrastre de ancho, si lo hay.
    pub(crate) resize_anchor_x: Option<f32>,
    /// Ancho que tenía la barra cuando empezó el arrastre.
    pub(crate) resize_start_width: f32,
    pub(crate) next_tab_id: usize,
    pub(crate) next_space_num: usize,
    /// Próximo id de espacio. No se reutiliza nunca (ver `HerdrSpace::id`).
    pub(crate) next_space_id: usize,
    /// Caché del directorio de trabajo de cada sesión para evitar I/O redundante.
    pub(crate) session_cwds: HashMap<usize, PathBuf>,
    /// Caché de la rama git por directorio de trabajo: `(rama, timestamp_ms)`.
    pub(crate) git_branch_cache: HashMap<PathBuf, (String, u64)>,
    /// Estado de agente por sesión con su marca de visto: `(AgentState, seen)`.
    pub(crate) agents: HashMap<usize, (AgentState, bool)>,
    /// Libro de informes de panel: la superficie de herdr que PORT intercepta.
    pub(crate) panel_reports: PanelReports,
    /// Dónde se publica la superficie de intercepción.
    pub(crate) panel_env: PanelEnv,
    /// Arrastre de reordenamiento en curso. Mientras está presente, la sidebar
    /// muestra una capa que sigue al puntero hasta el `mouse_up`.
    pub(crate) space_drag: Option<SpaceDrag>,
    /// Orden nuevo acordado al soltar, a la espera de que los resortes asienten.
    pub(crate) pending_order: Option<PendingOrder>,
    /// Movimiento de las tarjetas de espacio: el desplazamiento que se ve
    /// mientras se arrastra, después de soltar y al entrar una tarjeta nueva.
    pub(crate) space_motion: CardMotion,
    /// Último fotograma calculado, que es lo que pinta el render.
    pub(crate) card_frame: SpaceFrame,
}

/// Espacio inicial: una sola terminal llamada `terminal` sobre la sesión 0.
pub(crate) fn default_space() -> HerdrSpace {
    HerdrSpace {
        id: 1,
        name: "space-1".to_string(),
        branch: "main".to_string(),
        custom_color: None,
        tabs: vec![HerdrTab {
            id: 1,
            title: TabTitle::Auto("terminal".to_string()),
            app: None,
            occupant: TabOccupant::Own(TabTerminal::Live(0)),
        }],
        active_tab_index: 0,
    }
}

impl HerdrState {
    /// Resuelve el color de acento actual como lectura pura en memoria.
    ///
    /// Invariante crítico: **cero llamadas a sistema y cero E/S de disco**.
    /// Nunca invoca `read_to_string`, `metadata` ni comandos externos. Devuelve
    /// directamente el valor publicado por el hilo en segundo plano, por lo que es
    /// completamente seguro llamarlo mientras se retiene un `RwLockReadGuard`.
    pub fn effective_accent(&self) -> Rgb {
        self.accent_sample.rgb()
    }

    /// Modo de acento vigente.
    pub fn accent_mode(&self) -> AccentMode {
        self.accent_mode
    }

    /// Fija el modo de acento desde la configuración.
    ///
    /// Marca la muestra como `Stale` (hay que releer) y, si el modo es un color
    /// fijo, publica ese color ya mismo: el cambio se ve en el siguiente cuadro.
    pub(crate) fn set_accent_mode(&mut self, raw: &str) {
        self.accent_mode = AccentMode::parse(raw);
        let rgb = match self.accent_mode {
            AccentMode::Fixed(rgb) => rgb,
            AccentMode::Auto => self.accent_sample.rgb(),
        };
        self.accent_sample = AccentSample::Stale {
            rgb,
            fetched_ms: self.accent_sample.fetched_ms(),
        };
    }

    /// `true` si toca releer el acento: el modo cambió o venció el TTL.
    pub(crate) fn accent_due(&self, now_ms: u64) -> bool {
        self.accent_sample.is_stale()
            || now_ms.saturating_sub(self.accent_sample.fetched_ms()) >= ACCENT_TTL_MS
    }

    /// Transición única de la muestra: publica el color resuelto y la marca de
    /// tiempo. Solo la llama el hilo de fondo tras resolver el modo.
    pub(crate) fn sample_accent(&mut self, now_ms: u64, resolved: Rgb) {
        self.accent_sample = AccentSample::Fresh {
            rgb: resolved,
            fetched_ms: now_ms,
        };
    }

    /// Ajusta la marca de tiempo de la muestra ya publicada al arranque, para
    /// que el primer refresco del hilo espere el TTL en vez de leer dos veces.
    pub(crate) fn mark_accent_fetched(&mut self, now_ms: u64) {
        let rgb = self.accent_sample.rgb();
        let stale = self.accent_sample.is_stale();
        self.accent_sample = if stale {
            AccentSample::Stale {
                rgb,
                fetched_ms: now_ms,
            }
        } else {
            AccentSample::Fresh {
                rgb,
                fetched_ms: now_ms,
            }
        };
    }

    /// Retargetea la pestaña activa del espacio activo al visor de un subagente
    /// y deja pendiente su petición.
    pub(crate) fn open_watch_tab(
        &mut self,
        presence_dir: &Path,
        session_hash: &str,
        incarnation: &str,
        agent_label: &str,
    ) {
        let space_idx = self.active_space_index;
        // Mientras un visor está en vuelo, cualquier clic se ignora.
        if self.host.viewer_in_flight() {
            return;
        }
        let mut viewer_tab = None;
        let mut previous_viewer = None;
        if let Some(space) = self.spaces.get_mut(space_idx) {
            let tab_idx = space.active_tab_index;
            if let Some(tab) = space.tabs.get_mut(tab_idx) {
                viewer_tab = Some(tab.id);
                if let Some(viewer_id) = tab.viewer_session_id() {
                    // Ya muestra un visor: se conserva el original guardado y se
                    // pide cerrar el visor anterior.
                    previous_viewer = Some(viewer_id);
                    // El ocupante sigue siendo el visor actual con su `previous`
                    // original intacto: no se toca.
                } else {
                    tab.occupant = TabOccupant::Viewer {
                        session: TabTerminal::Pending,
                        previous: OwnSnapshot {
                            terminal: tab.own_terminal(),
                            title: tab.title.clone(),
                        },
                    };
                }
            }
        }
        if let Some(viewer_id) = previous_viewer {
            self.host.request_close(viewer_id);
        }
        if let Some(tab_id) = viewer_tab {
            self.host.enqueue_viewer(
                tab_id,
                PendingWatch {
                    session_hash: session_hash.to_string(),
                    incarnation: incarnation.to_string(),
                    agent_label: agent_label.to_string(),
                    presence_dir: presence_dir.to_path_buf(),
                },
                TabTitle::Locked(agent_label.to_string()),
            );
        }
    }

    /// Encuentra una pestaña por su `id` en cualquier espacio.
    pub(crate) fn tab_by_id_mut(&mut self, tab_id: usize) -> Option<&mut HerdrTab> {
        self.spaces
            .iter_mut()
            .flat_map(|space| space.tabs.iter_mut())
            .find(|tab| tab.id == tab_id)
    }

    /// Olvida todo rastro de una pestaña que se está cerrando.
    pub(crate) fn forget_tab(&mut self, tab_id: usize) {
        self.host.forget(tab_id);
    }

    /// Restaura la pestaña que ocupaba un visor a su terminal original.
    pub(crate) fn restore_watched_tab(&mut self, tab_id: usize) -> bool {
        let Some(tab) = self.tab_by_id_mut(tab_id) else {
            return false;
        };
        let previous = match &tab.occupant {
            TabOccupant::Viewer { previous, .. } => previous.clone(),
            TabOccupant::Own(_) => return false,
        };
        let restored = previous
            .terminal
            .session_id()
            .filter(|id| !self.closed_sessions.contains(id));
        let terminal = match restored {
            Some(id) => TabTerminal::Live(id),
            None => TabTerminal::Pending,
        };
        let needs_shell = matches!(terminal, TabTerminal::Pending);
        if let Some(tab) = self.tab_by_id_mut(tab_id) {
            tab.occupant = TabOccupant::Own(terminal);
            tab.title = previous.title;
        }
        if needs_shell {
            self.host.enqueue_shell(tab_id, None);
        }
        true
    }

    /// Cierra la pestaña `(space_index, tab_index)` con la semántica del visor.
    pub(crate) fn close_tab_at(&mut self, space_index: usize, tab_index: usize) -> bool {
        let viewer_target = self
            .spaces
            .get(space_index)
            .and_then(|space| space.tabs.get(tab_index))
            .map(|tab| (tab.id, tab.viewer_session_id()));
        if let Some((tab_id, Some(viewer_id))) = viewer_target {
            self.host.request_close(viewer_id);
            self.restore_watched_tab(tab_id);
            return true;
        }

        let mut removed_session = None;
        let mut removed_id = None;
        let mut closed = false;
        if let Some(space) = self.spaces.get_mut(space_index) {
            if space.tabs.len() > 1 && tab_index < space.tabs.len() {
                let removed = space.tabs.remove(tab_index);
                if let Some(session_id) = removed.session_id() {
                    removed_session = Some(session_id);
                }
                removed_id = Some(removed.id);
                space.clamp_active_tab();
                closed = true;
            }
        }
        if let Some(tab_id) = removed_id {
            self.forget_tab(tab_id);
        }
        if let Some(session_id) = removed_session {
            self.host.request_close(session_id);
        }
        closed
    }

    /// Crea una pestaña pendiente en el espacio activo y registra su id.
    pub(crate) fn create_pending_tab_in_active_space(&mut self) -> Option<usize> {
        let tab_id = self.next_tab_id;
        self.next_tab_id += 1;
        let inherited_cwd = self
            .spaces
            .get(self.active_space_index)
            .and_then(|space| space.tabs.get(space.active_tab_index))
            .and_then(|tab| {
                let real = tab.own_terminal().session_id()?;
                self.session_cwds.get(&real).cloned()
            });
        let space = self.spaces.get_mut(self.active_space_index)?;
        let title = format!("term {}", space.tabs.len() + 1);
        space.tabs.push(HerdrTab {
            id: tab_id,
            title: TabTitle::Auto(title),
            app: None,
            occupant: TabOccupant::Own(TabTerminal::Pending),
        });
        space.active_tab_index = space.tabs.len() - 1;
        self.host.enqueue_shell(tab_id, inherited_cwd);
        Some(tab_id)
    }

    /// Selecciona el espacio indicado. Si el espacio tiene atención, selecciona
    /// además la primera pestaña que la requiere.
    pub(crate) fn select_space_with_attention(&mut self, space_index: usize) {
        let attention_tab_idx = self
            .spaces
            .get(space_index)
            .and_then(|space| space.attention_tab_index(&self.agents));
        self.active_space_index = space_index;
        if let Some(tab_idx) = attention_tab_idx {
            if let Some(space) = self.spaces.get_mut(space_index) {
                space.active_tab_index = tab_idx;
            }
        }
    }
}

impl HerdrState {
    /// Acuña un id nuevo de espacio.
    pub(crate) fn allocate_space_id(&mut self) -> usize {
        let id = self.next_space_id;
        self.next_space_id += 1;
        id
    }

    /// Índice actual del espacio con ese id dentro de `spaces`.
    pub(crate) fn space_index_of(&self, id: usize) -> Option<usize> {
        self.spaces.iter().position(|space| space.id == id)
    }

    /// Ids de los espacios, en el orden de la lista.
    fn space_ids(&self) -> Vec<usize> {
        self.spaces.iter().map(|space| space.id).collect()
    }

    /// Orden que se está viendo: el pendiente de aplicar si lo hay.
    fn effective_order(&self) -> Vec<usize> {
        self.pending_order
            .clone()
            .unwrap_or_else(|| self.space_ids())
    }

    /// Inicia el posible arrastre de la tarjeta `id` en la coordenada Y dada.
    pub(crate) fn begin_space_drag(&mut self, id: usize, y: f32) {
        let Some(grab_slot) = self.effective_order().iter().position(|other| *other == id) else {
            return;
        };
        self.space_drag = Some(SpaceDrag {
            id,
            grab_slot,
            grab_y: y,
            pointer_y: y,
            target: grab_slot,
            moved: false,
        });
    }

    /// Avanza el arrastre a la coordenada Y indicada y calcula la ranura destino.
    pub(crate) fn move_space_drag(&mut self, y: f32) -> bool {
        let Some(mut drag) = self.space_drag else {
            return false;
        };
        let Some(slot) = self
            .effective_order()
            .iter()
            .position(|other| *other == drag.id)
        else {
            self.space_drag = None;
            return true;
        };
        if slot != drag.grab_slot {
            drag.grab_y += (slot as f32 - drag.grab_slot as f32) * CARD_PITCH;
            drag.grab_slot = slot;
        }
        drag.pointer_y = y;
        if !drag.moved && (y - drag.grab_y).abs() < SPACE_DRAG_THRESHOLD {
            self.space_drag = Some(drag);
            return false;
        }
        drag.moved = true;
        drag.target = drop_slot(drag.grab_slot, y - drag.grab_y, self.spaces.len());
        self.space_drag = Some(drag);
        true
    }

    /// Termina el arrastre: un clic selecciona, un arrastre deja el orden nuevo
    /// pendiente y selecciona la tarjeta soltada.
    pub(crate) fn end_space_drag(&mut self) {
        let Some(drag) = self.space_drag.take() else {
            return;
        };
        let Some(index) = self.space_index_of(drag.id) else {
            return;
        };
        if drag.moved {
            let effective = self.effective_order();
            if let Some(from) = effective.iter().position(|id| *id == drag.id) {
                if drag.target != from {
                    let order = reordered(&effective, from, drag.target);
                    if order != self.space_ids() {
                        self.pending_order = Some(order);
                    }
                }
            }
        }
        self.select_space_with_attention(index);
    }

    /// Aplica el orden pendiente y realinea los resortes con la lista nueva.
    fn apply_pending_order(&mut self) {
        let Some(order) = self.pending_order.take() else {
            return;
        };
        let active_id = self
            .spaces
            .get(self.active_space_index)
            .map(|space| space.id);
        let mut rest: Vec<Option<HerdrSpace>> = self.spaces.drain(..).map(Some).collect();
        let mut arranged = Vec::with_capacity(rest.len());
        for id in order {
            let slot = rest
                .iter()
                .position(|space| space.as_ref().is_some_and(|space| space.id == id));
            if let Some(space) = slot.and_then(|slot| rest[slot].take()) {
                arranged.push(space);
            }
        }
        // Defensivo: un espacio que el orden no nombraba (nació durante el gesto)
        // se queda al final en vez de desaparecer.
        arranged.extend(rest.into_iter().flatten());
        self.spaces = arranged;
        self.active_space_index = active_id
            .and_then(|id| self.space_index_of(id))
            .unwrap_or(0);
        self.space_motion.rebase();
    }

    /// Lo que el motor de movimiento necesita saber de la lista actual.
    fn card_inputs(&self) -> Vec<CardInput> {
        let effective = self.effective_order();
        let slot_of = |id: usize, order: &[usize]| order.iter().position(|other| *other == id);
        let drag = self.space_drag.filter(|drag| drag.moved);
        let settled_order = match drag {
            Some(drag) => {
                let from = slot_of(drag.id, &effective).unwrap_or(drag.target);
                reordered(&effective, from, drag.target)
            }
            None => effective.clone(),
        };
        self.spaces
            .iter()
            .enumerate()
            .map(|(index, space)| {
                let start = slot_of(space.id, &effective).unwrap_or(index);
                let end = slot_of(space.id, &settled_order).unwrap_or(index);
                let placement = match drag.filter(|drag| drag.id == space.id) {
                    Some(drag) => crate::anim::Placement::Dragging {
                        offset: (start as f32 - index as f32) * CARD_PITCH
                            + (drag.pointer_y - drag.grab_y),
                    },
                    None => crate::anim::Placement::Settled,
                };
                CardInput {
                    id: space.id,
                    active: index == self.active_space_index,
                    placement,
                    slot_delta: end as i32 - index as i32,
                }
            })
            .collect()
    }

    /// Avanza un cuadro de la barra lateral y responde si queda algo en
    /// movimiento.
    pub(crate) fn step_space_motion(&mut self, now_ms: u64) -> bool {
        let lifting = self.space_drag.is_some_and(|drag| drag.moved);
        let inputs = self.card_inputs();
        let mut frame = self.space_motion.sample(now_ms, &inputs, lifting, false);
        if !frame.animating && self.space_drag.is_none() && self.pending_order.is_some() {
            self.apply_pending_order();
            let inputs = self.card_inputs();
            frame = self.space_motion.sample(now_ms, &inputs, lifting, false);
        }
        self.card_frame = frame;
        self.card_frame.animating
    }

    /// `true` mientras haya movimiento que dibujar o un orden por aplicar.
    pub(crate) fn space_motion_active(&self) -> bool {
        self.card_frame.animating || self.pending_order.is_some()
    }

    /// Entorno que se anuncia al panel que está por lanzarse.
    pub(crate) fn pending_panel_env(&self) -> Vec<(String, String)> {
        let (Some(socket), Some(pane)) = (self.panel_env.socket.as_ref(), self.host.pending_panel())
        else {
            return Vec::new();
        };
        vec![
            ("HERDR_ENV".to_string(), "1".to_string()),
            (
                "HERDR_SOCKET_PATH".to_string(),
                socket.to_string_lossy().into_owned(),
            ),
            (
                "HERDR_BIN_PATH".to_string(),
                self.panel_env.bin.to_string_lossy().into_owned(),
            ),
            ("HERDR_PANE_ID".to_string(), pane.to_string()),
        ]
    }

    /// Aplica un informe de panel ya validado.
    pub(crate) fn apply_panel_report(
        &mut self,
        request: &ReportRequest,
        now_ms: u64,
    ) -> Result<PanelOutcome, ReportError> {
        let session = self
            .panel_reports
            .session(&request.pane_id)
            .ok_or_else(|| ReportError::PaneNotFound(request.pane_id.clone()))?;

        // Fuera de orden: se descarta sin tocar los tokens ni el estado.
        if !self
            .panel_reports
            .accept_seq(&request.pane_id, &request.source, request.seq)
        {
            return Ok(PanelOutcome::Stale);
        }

        self.panel_reports.apply_tokens(request, now_ms)?;

        if let Some(state) = request.agent_state() {
            self.agents.insert(session, (state, report_seen(state)));
            let deadline = request
                .ttl_ms
                .map(|ttl| now_ms.saturating_add(ttl))
                .unwrap_or_else(|| now_ms.saturating_add(REPORT_GRACE_MS));
            self.panel_reports.mark_reported(session, deadline);
        }

        Ok(PanelOutcome::Applied)
    }
}

impl Default for HerdrState {
    fn default() -> Self {
        Self {
            active_space_index: 0,
            spaces: vec![default_space()],
            opacity: 0.0,
            accent_mode: AccentMode::Auto,
            host: HostQueue::default(),
            closed_sessions: HashSet::new(),
            sidebar_width: SIDEBAR_DEFAULT_WIDTH,
            resize_anchor_x: None,
            resize_start_width: SIDEBAR_DEFAULT_WIDTH,
            next_tab_id: 2,
            next_space_num: 2,
            next_space_id: 2,
            accent_sample: AccentSample::Fresh {
                rgb: system_accent_color(),
                fetched_ms: crate::agents::now_ms(),
            },
            session_cwds: HashMap::new(),
            git_branch_cache: HashMap::new(),
            agents: HashMap::new(),
            space_drag: None,
            pending_order: None,
            space_motion: CardMotion::default(),
            card_frame: SpaceFrame::default(),
            panel_reports: PanelReports::default(),
            panel_env: PanelEnv::default(),
        }
    }
}

fn agent_state_priority(state: AgentState, seen: bool) -> (u8, bool) {
    let p = match (state, seen) {
        (AgentState::Blocked, _) => 4,
        (AgentState::Idle, false) => 3,
        (AgentState::Working, _) => 2,
        (AgentState::Idle, true) => 1,
        (AgentState::Unknown, _) => 0,
    };
    (p, !seen)
}

/// Estado agregado de un espacio según la prioridad de herdr:
/// Blocked (4) > Idle sin ver (3) > Working (2) > Idle visto (1) > Unknown (0).
pub(crate) fn aggregate_agent_state<'a>(
    states: impl Iterator<Item = &'a (AgentState, bool)>,
) -> Option<(AgentState, bool)> {
    states
        .max_by_key(|(state, seen)| agent_state_priority(*state, *seen))
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::STATE_TOKEN;

    /// Petición ya validada, como la entregaría el protocolo.
    fn request(
        pane: &str,
        tokens: &[(&str, &str)],
        seq: Option<u64>,
        ttl_ms: Option<u64>,
    ) -> ReportRequest {
        ReportRequest {
            id: "cli:request".to_string(),
            pane_id: pane.to_string(),
            source: "gentle:activity".to_string(),
            tokens: tokens
                .iter()
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect(),
            seq,
            ttl_ms,
        }
    }

    /// Un estado reportado llega al mapa de agentes con la marca correcta.
    #[test]
    fn el_estado_reportado_llega_con_su_marca_de_visto() {
        let mut state = HerdrState::default();
        state.panel_reports.bind("w1:p1", 7);

        for (reported, expected) in [
            ("working", (AgentState::Working, true)),
            ("blocked", (AgentState::Blocked, false)),
            ("idle", (AgentState::Idle, false)),
        ] {
            let request = request("w1:p1", &[(STATE_TOKEN, reported)], None, None);
            assert_eq!(
                state.apply_panel_report(&request, 1_000),
                Ok(PanelOutcome::Applied)
            );
            assert_eq!(state.agents.get(&7), Some(&expected), "estado {reported}");
        }
    }

    /// Un token con vida deja de valer cuando vence.
    #[test]
    fn los_tokens_vencen() {
        let mut state = HerdrState::default();
        state.panel_reports.bind("w1:p1", 1);

        let con_vida = request("w1:p1", &[("summary", "leyendo")], None, Some(100));
        assert_eq!(
            state.apply_panel_report(&con_vida, 1_000),
            Ok(PanelOutcome::Applied)
        );
        assert_eq!(
            state.panel_reports.value("w1:p1", "summary"),
            Some("leyendo")
        );

        // Antes del vencimiento sigue vigente.
        let otro = request("w1:p1", &[("otro", "x")], None, None);
        assert!(state.apply_panel_report(&otro, 1_099).is_ok());
        assert_eq!(
            state.panel_reports.value("w1:p1", "summary"),
            Some("leyendo")
        );

        // Pasado el vencimiento se descarta.
        assert!(state.apply_panel_report(&otro, 1_101).is_ok());
        assert_eq!(state.panel_reports.value("w1:p1", "summary"), None);
        assert_eq!(state.panel_reports.value("w1:p1", "otro"), Some("x"));
    }

    /// No se acumulan más tokens de los que el contrato permite por panel.
    #[test]
    fn el_tope_de_tokens_por_panel_se_respeta() {
        let mut state = HerdrState::default();
        state.panel_reports.bind("w1:p1", 1);

        // Dos peticiones llenan el panel hasta el tope.
        for start in [0, 16] {
            let claves: Vec<String> = (start..start + 16).map(|n| format!("k{n}")).collect();
            let tokens: Vec<(&str, &str)> = claves.iter().map(|key| (key.as_str(), "v")).collect();
            let request = request("w1:p1", &tokens, None, None);
            assert!(state.apply_panel_report(&request, 1_000).is_ok());
        }

        // El token número 33 no entra.
        let extra = request("w1:p1", &[("k99", "v")], None, None);
        assert_eq!(
            state.apply_panel_report(&extra, 1_000),
            Err(ReportError::TokenLimit)
        );

        // Reescribir uno que ya existe no cuenta como nuevo.
        let repetido = request("w1:p1", &[("k0", "otro")], None, None);
        assert!(state.apply_panel_report(&repetido, 1_000).is_ok());
        assert_eq!(state.panel_reports.value("w1:p1", "k0"), Some("otro"));
    }
}
