# Estados explícitos del plugin herdr (auditoría §1)

## Specs

- S1: "HerdrTab/WatchedTab (title_locked + Option-como-fase + sentinel PENDING_SESSION): Titulo: `enum TabTitle { Auto(String), Locked(String) }` — `title_locked: bool` desaparece; update_session_cwd solo muta Auto; visor fija Locked(label); restaurar devuelve el TabTitle previo. Transición: apply_cwd(&mut self, dir_name) y lock(label) / unlock(), una por camino."
- S2: "Terminal: `enum TabTerminal { Pending, Live(usize) }` reemplaza session_id: usize + centinela PENDING_SESSION."
- S3: "Ocupante: `enum TabOccupant { Own(TabTerminal), Viewer { session: TabTerminal, previous: OwnSnapshot } }` con OwnSnapshot { terminal: TabTerminal, title: TabTitle }. `watching: Option<WatchedTab>` y la cuenta `session_id != previo.session_id` desaparecen; viewer_session_id() = match Occupant::Viewer { session: Live(id) => Some(id), _ => None }."
- S4: "HerdrState (pedidos al host repartidos en 7 campos): Unificar en un solo `enum HostRequest { Shell { tab_id: usize, cwd: Option<PathBuf>, panel: Option<String> }, Viewer { tab_id: usize, watch: PendingWatch, title: TabTitle } }` con `struct HostQueue { queued: VecDeque<HostRequest>, in_flight: Option<InFlight>, close: Option<usize> }` y transiciones únicas: `enqueue_shell(tab_id, cwd)`, `enqueue_viewer(...)`, `take_next(&mut self) -> Option<HostRequest>` (decide qué sale según in_flight), `complete_if(tab_id)` (on_session_created), `forget(tab_id)`, `request_close(session)`, `take_close()`. Desaparecen pending_shell_tabs, pending_cwd_shell_tabs, pending_panel (pasa al pedido), pending_watch, pending_viewer_tab, pending_viewer_title, in_flight suelto, close_session_requested. La política de “visor antes que shell”, reintento del host y descarte de pestañas muertas queda en take_next, cubierta con las pruebas actuales (85 en tests.rs)."
- S5: "`enum AccentMode { Auto, Fixed(Rgb) }` (parsea al fijar, sin comparar con \"auto\" en 4 lugares) y `enum AccentSample { Fresh { fetched_ms: u64, rgb: Rgb }, Stale }` que reemplaza accent_stale + last_accent_fetch_ms + published_accent. Transición única sample_accent(now_ms, resolved)."
- S6: "anim.rs: CardInput.drag_offset: Option<f32> -> `enum Placement { Settled, Dragging { offset: f32 } }` (active queda bool, es independiente); SpaceFrame.animating: bool queda bool (salida calculada, ajuste aprobado)."
- S7: "presence.rs: PresenceTask.status: String -> `AgentStatus` parseado al ingerir (agentes.rs ya tiene el enum y el mapeo; evita el segundo parseo); AgentThreadItem::Tool { running, is_error } -> `enum ToolOutcome { Running, Failed, Ok }`; ended_at: Option<u64> -> `enum TaskEnd { Open, Ended(u64) }`; y `enum PresenceActivity { Available, Unavailable }` como campo separado, dejando `Vec<PresenceTask>` donde está hoy (ajuste aprobado: no mover el vector dentro de las variantes)."
- S8: "bridge.rs Client.needs_full: bool -> `enum ClientFeed { NeedsFull, Streaming }`."

## Allowed edit surfaces

in-process/herdr/src/state.rs
in-process/herdr/src/hooks/space.rs
in-process/herdr/src/lib.rs
in-process/herdr/src/tests.rs
in-process/herdr/src/layout_test.rs
in-process/herdr/src/layout_service.rs
in-process/herdr/src/anim.rs
in-process/herdr/src/presence.rs
in-process/herdr/src/agents.rs
in-process/herdr/src/presence_test.rs
in-process/herdr/src/agents_test.rs
in-process/herdr/src/hooks/layout/sidebar.rs
in-process/herdr/src/hooks/layout/topbar.rs
in-process/port-mobile/src/bridge.rs
in-process/port-mobile/src/plugin.rs
in-process/port-mobile/src/socket.rs
in-process/port-mobile/src/protocol.rs
in-process/port-mobile/README.md
in-process/herdr/README.md

## Tasks

T1 (S1-S4): state.rs + hooks/space.rs + lib.rs (+ tests adaptados por API, asserts intactos) — commit.
T2 (S5): AccentMode/AccentSample — commit.
T3 (S6-S8): anim.rs Placement, presence.rs ToolOutcome/TaskEnd/PresenceActivity/AgentStatus, bridge.rs ClientFeed — commit.

## Log

L1: Aprobación de PORT (01a28971-1779-75de-8011-69f16858a1f4, correlation a0e65196eec4bdd774f6f6c958cc671b): "Aprobado el plan del slice (d), con tres ajustes puntuales. ... Verifiqué que e8cc66d existe en tu master remoto. Podés arrancar por (1)+(2) en un solo commit, como proponés. Ajustes: 1. presence.rs: preferí la variante chica `enum PresenceActivity { Available, Unavailable }` como campo separado, dejando `Vec<PresenceTask>` donde está hoy — no muevas el vector dentro de las variantes de ThreadState. Menos churn, misma invariante eliminada. 2. anim.rs: `SpaceFrame.animating` queda bool. Es salida calculada de la animación, no una fase almacenada; lo dejo como está a propósito. El enum Placement para drag_offset sí va. 3. Los 85 tests de tests.rs son la especificación: si al refactorizar (1)+(2) alguno falla por cambio SEMÁNTICO (no por API nueva: nombres de campos/métodos), pará y reportame el diff en vez de ajustar la expectativa. Errores de compilación por renombres se resuelven sin tocar asserts. El resto del plan queda como lo escribiste: TabTitle/TabTerminal/TabOccupant con OwnSnapshot {terminal, title}, HostQueue con take_next como única política (visor antes que shell, reintentos y descarte de muertas en ese solo lugar), AccentMode/AccentSample con transición única sample_accent, ToolOutcome/TaskEnd, AgentStatus reutilizando el enum de agents.rs (un solo parseo), y ClientFeed en bridge.rs. Los nombres propuestos están bien, no los cambio."
