# Migrar los plugins in-process a Blood (hot dylibs)

Feature: port-plugins · Branch: feat/blood-hot-plugins · Host: PORT Blood (`/run/current-system/sw/bin/port`, store port-blood 0.1.13), toolchain Blood 0.0.22 en `~/.local/blood` (compilación local por excepción PORT vigente).

## Specs

S1. "la terminal Blood ya carga dylibs en caliente con enable/disable en tiempo real y reload por mtime (blood/ui/src/hot_plugins.blood; descubrimiento PORT_HOT_PLUGINS_DIR o ~/.local/share/port/hot-plugins/)"
S2. "Referencia de formato: blood/hot-plugins/ en loonbac/port (LoadedPlugin, loader, capas de compatibilidad entre plugins, sidecar blood.hot_state_abi.v3, demo scripts/run-demo.sh)"
S3. "Hooks cableados hoy en la ventana: key/tick de hot plugins y contribuciones de apariencia (font-zoom ya funciona en vivo vía registry)"
S4. "Gaps conocidos del host que pueden afectarte: el overlay de plugins (PluginRegistry.overlay) todavía no se invoca desde draw, y los hooks de ciclo de vida de sesión tampoco; si un plugin los necesita, reportalo como gap en vez de parchearlo"
S5. "inventariá tus plugins (herdr, smooth-cursor, mobile y los que haya), migralos uno por uno a dylibs Blood con sidecar, verificá cada uno en la ventana de PORT Blood (la app del sistema ya es Blood: /run/current-system/sw/bin/port; compilá local según tu AGENTS.md — toolchain Blood 0.0.22 en ~/.local/blood). Sin tocar el repo port desde tu sesión: si falta un hook del host, pedilo en tu respuesta de cierre."
S6. "Al cerrar, responder a esta sesión con: por plugin (ruta/commits exactos en tu repo, qué funciona verificado en vivo y qué no, gaps del host que bloquean)."

## Tasks

T1 · S1,S2,S5 · shortcuts → hot dylib Blood `hot-plugins/shortcuts/` (op 0 install / 1 tick / 2 key; bindings por defecto compilados; consume en match, pass en miss) · commit: d2b5a60
T2 · S4,S5,S6 · Auditoría por plugin en `hot-plugins/MIGRATION.md`: herdr, smooth-cursor, port-mobile, selection, close-guard, store (transparency/font/font-zoom/herdr-cli); gap exacto del host por bloqueado, sin código muerto ni parches al repo port · commit: este commit (docs)
T3 · S5 · Verificación en vivo: host demo dlopen (determinista) + ventana PORT Blood aislada (PORT_CONFIG propio, PORT_HOT_PLUGINS_DIR propio): carga sin error, reload por mtime, enable/disable por bloque de config, efecto de tecla observable · commit: n/a (evidencia)
T4 · S6 · Commit(s) de unidad en la rama, push, assess RDD, cierre a la sesión de origen con commits exactos y gaps · commit: d2b5a60 + docs

## Log

L1. Orden de trabajo recibida por mensaje entre sesiones (01a2a121, corr b14636…), transcript en S1–S6 verbatim arriba.
L2. Evidencia del contrato hot (explorador + lectura directa): `plugin_hook(state,op,arg)->u64` `@export`; ops 0/1/2 solamente (`port/blood/ui/src/hot_plugins.blood:90-99`); respuesta key = decisión en bits 63..32 (0 pass/1 consume/2 replace) + payload bits 31..0; sidecar `blood.hot_state_abi.v3` siempre exigido, hash solo si el host trae su sidecar junto al exe (el binario del sistema NO lo trae: `bin/` solo contiene `port` → schema-only); el host nunca interpreta la caja de estado (solo pasa el handle u64), así que el layout del estado es privado del plugin y debe ser estable entre generaciones.
L3. Experimento scratch (fuera del repo): un dylib Blood con estado propio `{calls,hits,Vec<u32>}` compila con `blood build … --emit dylib --state-type …`, exporta `plugin_hook`, y un host `--export-rt --state-type port.hot_plugins.PluginState` (copia del demo en /tmp) lo carga y recibe exactamente `(1<<32)|packed` en un match y pass en un miss. `provide`/`needs {std.sys.Fs}` están rechazados en la fn `@export` (extern_signature): sin escritura de archivos desde el hook.
L4. Decisión (reversible): migrar hoy lo que el tier hot cableado puede ejecutar de verdad — shortcuts (key op) — y reportar el resto como gap del host con la op/hook exacto que falta, sin portar lógica muerta que ningún hook invoca. Los plugins store ya funcionan sin cambios vía registry (font-zoom en vivo). Selección ya la implementa la ventana Blood nativamente (term_view).
L5. Rama creada `feat/blood-hot-plugins` desde `herdr-layout-cwd` (b42ba7b). Trabajo ajeno preservado intacto y fuera de mis commits: `in-process/port-mobile/assets/index.html` modificado sin commitear, `AGENTS.md` y `odd/registration-patch.md` untracked.
L6. Test determinista del host (`hot-plugins/shortcuts/test.sh`, host demo en tempdir sin tocar el repo port): `key_hit=4378853483 key_miss=120 tick=0`, exit 0. El consume es exacto: `(1<<32)|(ctrl|shift|k)`.
L7. Vivo contra el binario del sistema 0.1.13 (instancia aislada propia, ventana por id verificado por exe): carga sin error en stderr; `abx` tipeat en fish (pass); reemplazo atómico del `.dylib` → `hot plugin recargado:` en stderr. La copia in-place (`cp` sobre el mismo inode) tumbó la ventana con SIGSEGV en `LoadedPlugin.reload` → gap G7 en MIGRATION.md.
L8. Defecto propio corregido antes de desplegar: la primera versión guardaba la tabla de bindings en el estado recargable; al recargar una variante, la tabla vieja sobrevivía y el cambio de código no aplicaba (`abxx` en vez de replace). Tabla movida a código (`is_bound`); el estado solo guarda contadores. Test del host re-corrido en verde tras el cambio.
L9. Actualización del host (mensaje de la sesión de origen): master 24d994d con menú de plugins por ambos Shift simultáneos. Compilé el dev desde `port/scripts/build-blood.sh` (salida en /tmp, repo port sin tocar) y verifiqué: descubrimiento por defecto (sin `PORT_HOT_PLUGINS_DIR`, contra `~/.local/share/port/hot-plugins/` desplegado), `abx` visible, reload atómico con log, menú ambos-Shift (ydotool 42+54 simultáneos) listando `● shortcuts`, Enter → `○ shortcuts` y `enabled = false` persistido en la config aislada. La variante replace x→y de prueba dio `abxsx` en vez de `abxy`: inconcluso (ruta de prueba, no del plugin shipped que nunca emite replace); queda declarado, no se persiguió por presupuesto. Overlay y lifecycle siguen sin invocarse en 24d994d (confirmado por la sesión de origen): G1/G2/G3 vigentes.

L10. Slice: mis dos commits suman 320 líneas autorales; el conteo contra origin/master (793) arrastra los commits ajenos de herdr-layout-cwd que son la base de esta rama. Al publicar, esta rama debe rebasearse sobre master cuando herdr-layout-cwd aterrice, o el PR debe pedir solo estos dos commits.
