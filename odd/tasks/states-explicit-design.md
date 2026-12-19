# Diseño de T1 (S1-S4) — semántica que debe conservarse

La especificación son las 85 pruebas de `in-process/herdr/src/tests.rs` en
`origin/master`. Este archivo evita repetir el error del intento anterior: en el
clic **la pestaña NO cambia de terminal ni de título todavía**.

## Ciclo de vida del visor (semántica de origin/master)

1. **Clic** (`HerdrState::open_watch_tab`):
   - Si hay un visor en vuelo (`in_flight` es Viewer) → se ignora.
   - Si la pestaña ya muestra un visor real (`viewer_session_id()` Some) → se
     conserva su `previous` y se pide cerrar el visor anterior.
   - Si no: la pestaña pasa a `TabOccupant::Viewer { session: TabTerminal::Pending, previous: OwnSnapshot { terminal: <terminal propio actual>, title: tab.title.clone() } }`.
     El terminal mostrado y el título siguen siendo los originales:
     `session_id()` mientras `session: Pending` devuelve `previous.terminal.session_id()`,
     `viewer_session_id()` devuelve `None` mientras `Pending`.
   - Encola el pedido `HostRequest::Viewer { tab_id, watch, title: TabTitle::Locked(agent_label) }`.
2. **take_new_session_request** (`SpaceHook`):
   - in_flight Shell → `true` (reintento del host, misma pestaña).
   - in_flight Viewer → `false`.
   - None → toma el primer shell por defecto (cwd None) cuya pestaña exista;
     le fija `panel = Some(panel_id(tab_id))`, lo pasa a in_flight y `true`.
     Descarta pestañas muertas. Los shells con cwd NUNCA salen por acá.
3. **take_spawn_session_request**:
   - in_flight Shell → `None`.
   - in_flight Viewer { tab_id } → si la pestaña no existe: descarta in_flight y el
     pedido de visor, `None`. Si existe → reconstruye `watch_command(watch)` (reintento).
   - None → si hay pedido de visor: si la pestaña no existe se descarta; si existe se
     pasa a in_flight (y se limpia el pendiente) y devuelve `watch_command(watch)`.
     Si no hay visor (o se acaba de descartar), toma el primer shell con cwd cuya
     pestaña exista: fija `panel`, in_flight, devuelve `PtyConfig { cwd, env: panel_env(panel), ..default }`.
     Descarta muertas.
4. **on_session_created(id)**:
   - Toma in_flight; si no hay → no toca nada.
   - Si el pedido es Shell: toma `panel` y `panel_reports.bind(panel, id)`; si la
     pestaña existe: `occupant = Own(Live(id))` (título intacto).
   - Si es Viewer: `panel` debe ser None; si la pestaña existe:
     - si su occupant es `Own(terminal)` (se perdió el visor en el camino) se
       sintetiza `Viewer { session: Pending, previous: OwnSnapshot { terminal, title: tab.title.clone() } }`
       sin pisar un `previous` existente;
     - `occupant.session = Live(id)` y `tab.title = Locked(label)` (el `title`
       del pedido).
5. **Restaurar** (`restore_watched_tab`): `Viewer{ previous, .. }` → `Own(previous.terminal)`
   y `tab.title = previous.title`; si el terminal guardado ya está en `closed_sessions`
   (o es Pending) → `Own(Pending)` y encola shell por defecto.
6. **Cerrar pestaña** (`close_tab_at`): si `viewer_session_id()` Some → pide cerrar esa
   sesión y restaura; si no, quita la pestaña, `forget_tab(id)` y pide cerrar su
   `session_id()` si es Some.

## Invariantes derivadas (para los métodos de HerdrTab)

- `display_session(&self) -> Option<usize>` (o `session_id()`):
  - `Own(t)` → `t.session_id()`
  - `Viewer { session: Live(id), .. }` → `Some(id)`
  - `Viewer { session: Pending, previous }` → `previous.terminal.session_id()`
- `viewer_session_id(&self) -> Option<usize>`: solo `Viewer { session: Live(id), .. }` → `Some(id)`.
- `own_terminal(&self) -> TabTerminal` (para heredar cwd): `Viewer{previous,..}` → `previous.terminal`; `Own(t)` → `t`.
- `TabTitle::Auto(text)` es el "no bloqueado"; `Locked(text)` es lo que antes era
  `title_locked = true`. Renombrar por cwd solo toca `Auto`.
- `SpaceHook::active_session() -> usize` no puede devolver Option: devolver
  `tab.session_id().unwrap_or(NO_ACTIVE_SESSION)` con una constante con nombre
  (p. ej. `pub const NO_ACTIVE_SESSION: usize = usize::MAX;` en state.rs); las
  pruebas que comparaban con `PENDING_SESSION` pasan a esperar `None` en
  `session_id()` o `TabTerminal::Pending`, y `active_session()` a `NO_ACTIVE_SESSION`.
- `layout_json` mantiene el forma del cable: `"session"` es el id mostrado; para una
  pestaña pendiente sin sesión el valor numérico debe seguir siendo el centinela
  (`NO_ACTIVE_SESSION`) para no romper a `port-mobile` (deserializa `session: usize`).
  Anotarlo en el reporte como decisión de frontera.

## HostQueue (S4), una sola superficie de transiciones

```rust
pub(crate) enum HostRequest {
    Shell { tab_id: usize, cwd: Option<PathBuf>, panel: Option<String> },
    Viewer { tab_id: usize, watch: PendingWatch, title: TabTitle },
}
pub(crate) struct HostQueue {
    queued: VecDeque<HostRequest>,   // shells y a lo sumo un Viewer
    in_flight: Option<HostRequest>,  // reemplaza in_flight + pending_panel + pending_viewer_title
    close: Option<usize>,
}
```
Métodos (toda la política vive acá):
- `enqueue_shell(tab_id, cwd)`; `enqueue_viewer(tab_id, watch, title)` (reemplaza un Viewer pendiente previo).
- `take_next_shell(&mut self, tab_exists) -> Option<HostRequest>`
- `take_next_spawn(&mut self, tab_exists) -> Option<HostRequest>`
- `take_in_flight(&mut self) -> Option<HostRequest>` (para `on_session_created`).
- `forget(&mut self, tab_id)`: quita pedidos encolados de esa pestaña y si el in_flight es suyo lo descarta.
- `request_close(session)` / `take_close()`.
- `pending_panel(&self) -> Option<&str>`: el panel del in_flight Shell si lo tiene (para `session_env`).
- `reset_for_config(&mut self, default_shell_tabs: Vec<usize>)`: conserva los shells con cwd encolados, descarta in_flight y visor, y reemplaza los shells por defecto por la lista.

`HerdrState.host: HostQueue` reemplaza los 8 campos viejos.

## Ajustes aprobados a los demás sub-slices (NO hacer en T1)

- `SpaceFrame.animating: bool` queda igual; solo `CardInput.drag_offset` → `Placement`.
- `PresenceActivity { Available, Unavailable }` campo separado; el `Vec` queda afuera.
