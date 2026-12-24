# Migración de plugins in-process a Blood (hot dylibs) — auditoría

Estado al 2026-12-24, contra el host PORT Blood instalado
(`/run/current-system/sw/bin/port`, store `port-blood-0.1.13`) y el árbol
`port` master. Esta sesión no tocó el repo `port`: todo gap de host se
reporta acá y en el cierre, no se parchea.

## El contrato hot que la ventana cablea hoy

- Imagen `*.dylib`/`*.so` con `@export("plugin_hook") fn(state, op, arg) -> u64`;
  el host la abre con `dlopen`/`dlsym` (`port/blood/hot-plugins/src/loader.blood`).
- Ops invocadas desde la ventana: **0 install** (crea la caja `std.hot`),
  **1 tick** (antes del pump de la PTY), **2 key** (antes del registry y de la
  PTY; respuesta = decisión en bits 63..32 — 0 pass / 1 consume / 2 replace —
  y payload en bits 31..0) — `port/blood/ui/src/hot_plugins.blood`,
  despachado en `port/blood/ui/src/main.blood` (`dispatch_key`, `tick_all`).
- Descubrimiento: `PORT_HOT_PLUGINS_DIR` o `~/.local/share/port/hot-plugins/`;
  el id del plugin es el nombre del archivo, y el bloque `enabled = false` en
  la config lo apaga en tiempo real (`sync_all` en cada reload de config).
- Reload por mtime en cada tick; la caja de estado sobrevive al swap
  (`dlclose`+`dlopen` conservando el handle).
- Sidecar `<imagen>.state-abi.json` con `blood.hot_state_abi.v3`. El schema
  se exige siempre; el hash solo si el host trae su propio sidecar junto al
  exe. **El binario instalado no trae sidecar** (en `bin/` solo está `port`),
  así que hoy la verificación es schema-only. Corolario: un layout de estado
  privado del plugin funciona hoy, pero si el host empieza a distribuir su
  sidecar, solo se aceptaría el layout exacto del demo
  (`port.hot_plugins.PluginState {calls,total}`) — ver el gap G5.
- El host nunca interpreta la caja: solo pasa el handle `u64`. El layout del
  estado es privado de cada plugin pero debe ser estructuralmente estable
  entre generaciones recargadas.
- La fn `@export` rechaza `provide` y `needs` que no sean servicios extern
  (`extern_signature`): desde el hook no hay `std.sys.Fs`/red salvo declarar
  servicios extern propios en el paquete.

## Veredicto por plugin

| Plugin | Estado | Qué se migró / qué queda |
|---|---|---|
| `shortcuts` (in-process, 316 LOC) | **Migrado** (`hot-plugins/shortcuts/`) y desplegado en `~/.local/share/port/hot-plugins/` | Tabla de bindings en código (hoy `ctrl+shift+k`: editar + recompilar + reload por mtime la aplica), consume/pass por op 2, contadores en op 1 y op 2. Verificado con host demo y en ventana (abajo). Callbacks y bindings a servicios de otros plugins: **no portables** (no hay directorio de servicios en el tier hot) — gap G4. |
| `selection` (in-process, 396 LOC) | **Bloqueado en hot; ya cubierto por el host** | Es un `MouseHook`: decide cuándo un gesto va al programa y cuándo a la selección local. El tier hot no tiene op de mouse. La ventana Blood ya implementa esa política nativamente (`mouse_policy` del registry aplicada por gesto, `main.blood`), así que portar la tabla como dylib hoy sería código muerto. Gap: G3 (op de mouse). |
| `close-guard` (in-process, 231 LOC) | **Bloqueado en hot** | Es un `LifecycleHook` (`on_close_request`/`on_close_confirmed` + diálogo). El tier hot no tiene op de ciclo de vida y no hay canal de diálogo. El registry Blood sí consulta `close_decision` al cerrar, pero es otro tier, disjunto del hot. Gap: G3 (op close) + G1 (overlay para el diálogo). |
| `smooth-cursor` (rama `feat/smooth-cursor-plugin-clean`, no en este árbol) | **Migrado** (`hot-plugins/smooth-cursor/`) sobre la superficie genérica de pintura del host (master c3938b1) | En su tick toma la caja `TickCtx` (arg de op 1), lee `FrameInfo.cursor_*`, corre el animador Rust (120 ms, ease-out cúbico, estela 0.30) y pushea Rects que el draw ejecuta tras la capa de texto. Verificado en vivo (estela visible en plena animación con variante de 3000 ms; test determinista first=0/second=2). Limitaciones: forma siempre Block, color blanco fijo, sin supresión del cursor nativo y celda calibrada por constantes — gap G8. `paint.blood` va vendored textual (mismo namespace: un espejo rompe `hot_check`). |
| `herdr` (in-process, ~8.8k LOC Rust+GPUI) | **Bloqueado** | `LayoutHook` devuelve `AnyElement` de GPUI (sidebar/topbar); los slots de elementos están diferidos en la API Blood (`hooks.blood`). Además las notificaciones de sesión (frame/cwd/app/agent) no están cableadas en la ventana. La lógica sin GPUI (presencia, watch, layout_service, panel_socket) es portable en principio, pero sin frames ni layout no hay entrada ni salida: no se portó lógica muerta. Gap: G2 (la superficie de pintura genérica alcanza como primitiva; falta el contexto de sesión/layout). |
| `port-mobile` (in-process, ~2.5k LOC, sin GPUI) | **Bloqueado** | Consume `SpaceHook`: frames de sesión, cwd, app, agente. La ventana declara esas notificaciones no cableadas en este slice (`main.blood`, cabecera). Sin frames, sus servidores TCP/HTTP/Unix no tienen qué servir; y desde un `@export` Blood no hay Fs/red salvo servicios extern propios. Gap: G2 (+ G6 si se quiere verificar red desde el hook). Su `index.html` tiene trabajo ajeno sin commitear en esta rama: intacto. |
| `transparency` (store) | **Sin cambios de plugin; gap de host** | Ya es externo de registry: contribuye `appearance.opacity` y la ventana Blood lo lee y lo aplica al `Style.opacity` raíz. Verificado en vivo A/B contra dev c3938b1 (opacity 0.5: fondo `(13,13,14)` con el proceso corriendo; apagado: `(0,0,0)` sin proceso). La ventana estándar ahora es premultiplied alpha-capable en Wayland (resuelto del lado host, ver G9). |
| `font`, `font-zoom` (store) | **Sin migración necesaria** | Ya son plugins externos de registry (JSON Lines); la ventana Blood los carga igual y `font-zoom` ya funciona en vivo vía su contribución `appearance`. No son in-process. |
| `herdr-cli` (store, excluido del workspace) | **Sin migración necesaria** | CLI standalone contra el socket de panel que sirve `herdr`. Host-independiente; bloqueado aguas arriba por `herdr` (G2). |

## Gaps del host pedidos (orden de trabajo: reportar, no parchear)

- **G1 — Superficie genérica de pintura para el tier hot: RESUELTA**
  (master c3938b1, Log L100–L101 del repo port). El tick recibe la caja
  `port.hot_plugins.paint.TickCtx` (cmds + FrameInfo) como arg de op 1;
  el plugin pushea `PaintCmd`s y el draw los ejecuta tras la capa de
  texto, antes del menú. Sin soporte por-feature, como se decidió.
  `smooth-cursor` ya la usa en producción (arriba).
- **G9 — Superficie alpha-capable: RESUELTO del lado host** (port
  3429eeb, L103). La ventana estándar Wayland ahora es premultiplied;
  verificado en vivo contra dev ebd430f: con `opacity = 0.5` el píxel
  de fondo captura alpha 0.502 en el buffer. El plugin no requirió
  cambios, como se anticipó.
- **G8 — Métricas de celda: RESUELTO del lado host** (port d773537,
  L104): `FrameInfo` publica `cell_width`/`cell_height` como campos
  append (geometría cruda del frame, misma categoría que cols/rows).
  El plugin re-vendoreó `paint.blood`, usa esas métricas con fallback
  a constantes si vienen en 0, y fue redesplegado antes del bump del
  binario del sistema. Fuera sigue, por filosofía: color del cursor,
  forma y supresión del cursor nativo (el plugin usa blanco fijo y
  forma Block siempre). Nota de layout: como la caja es nominal, cada
  cambio de layout de `TickCtx`/`FrameInfo` exige re-vendored +
  rebuild + redeploy sincronizados con el bump. Fila del prompt al
  fondo (re-medido por el plugin, confirmando L105 del host): sonda
  con barras a alturas `cursor_row`/`trow` durante tecleo con la
  pantalla llena — ambas 954px (fila 45, offset 0): la fila publicada
  ES la del cursor nativo. El desplazamiento anterior era artefacto
  de la constante calibrada vieja (16.8pt vs 21pt reales) más
  capturas a mitad de frame; con métricas reales y Y-snap el bloque
  comparte la fila del nativo, incluida la última. En reposo tras
  scroll el host publica `cursor_visible=false` (frame.cursor None
  con fila+offset fuera de rango) y el plugin no pinta: consistente.
- **G2 — Notificaciones de sesión cableadas.** Frame/cwd/app/agent/resize
  hacia los hooks de espacio, en la ventana. Desbloquea: port-mobile, herdr.
- **G3 — Ops hot más allá de key/tick.** Un protocolo de ops estable para
  mouse y para close-request (allow/confirm) despachado antes de actuar.
  Desbloquea: selection, close-guard.
- **G4 — Directorio de servicios accesible desde el tier hot** (o una op que
  invoque `service/action` publicados). Desbloquea: bindings
  `bind_service` de shortcuts.
- **G5 — Sidecar del host junto al exe (o layouts de estado por plugin).**
  Hoy el hash se degrada a schema-only porque el binario instalado no trae
  `<exe>.state-abi.json`. Si se distribuye, los dylibs con estado privado
  (este `shortcuts`) serían rechazados: hace falta decidir si el contrato es
  «un solo layout demo para todos» o «sidecar por plugin con layout estable».
- **G6 — (menor) Servicios extern desde `@export` documentados**: hoy hay
  que declarar `extern service` propios para Fs/red; un ejemplo en
  blood/hot-plugins ahorraría el tropiezo.
- **G7 — Reload robusto ante una imagen a medio escribir (observado).**
  Reemplazar el `.dylib` con una copia in-place (`cp` sobre el mismo inode)
  mientras la ventana corre la tumbó con SIGSEGV dentro de
  `LoadedPlugin.reload` (backtrace en el Log de la feature). Con reemplazo
  atómico (`mv` tras escribir a otro nombre) el reload funciona y loguea
  `hot plugin recargado:`. Pedido: documentar el reemplazo atómico o
  tolerar una lectura parcial sin tumbar la ventana.

## Verificación

- `hot-plugins/shortcuts/test.sh`: host `--export-rt` armado desde la copia
  del demo (`blood/hot-plugins` de `port`, en tempdir, sin tocar ese repo) +
  driver `tests/host_main.blood`. Salida exigida exacta:
  `key_hit=4378853483 key_miss=120 tick=0` (consume = `(1<<32)|(ctrl|shift|k)`,
  pass = payload intacto, tick = 0), exit 0.
- Ventana PORT Blood aislada (`PORT_CONFIG` propio + `PORT_HOT_PLUGINS_DIR`
  propio), binario del sistema 0.1.13: el dylib carga sin línea
  `hot plugin no cargado` en stderr; tipear `abx` en fish se ve en pantalla
  (pass correcto: el binding es `ctrl+shift+k`); el reemplazo atómico del
  archivo dispara el reload (`hot plugin recargado:` en stderr); la copia
  in-place previa tumbó la ventana (G7). Un primer diseño guardaba la
  tabla en el estado recargable y el reload no la cambiaba: corregido a
  tabla en código antes de desplegar. Contra un dev compilado desde
  `port` master 24d994d (script `build-blood.sh`, salida en /tmp):
  descubrimiento por defecto sin `PORT_HOT_PLUGINS_DIR`, reload atómico
  con log, y menú ambos-Shift listando `● shortcuts`; Enter lo pasa a
  `○ shortcuts` y persiste `enabled = false` en la config. La variante
  replace x→y de prueba no dio el resultado esperado (`abxsx` vs `abxy`):
  inconcluso y solo afecta a la scaffolding de prueba — el plugin
  desplegado nunca emite replace. Detalle en el Log de la feature
  (`odd/tasks/blood-hot-plugins.md`, L6–L9).
