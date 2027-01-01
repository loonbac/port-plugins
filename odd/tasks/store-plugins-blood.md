# Store plugins migrados a Blood (transparency, font, font-zoom)

Los tres store plugins viejos (binarios Rust con SDK v0.1.5) dejan de ser
aceptados por el host Blood actual y se migran al SDK/protocolo Blood vigente
de `~/Proyectos/port/blood/plugin-sdk`, conservando su comportamiento.

## Specs

S1. «Migrar transparency, font y font-zoom del SDK Rust al SDK/protocolo Blood vigente, conservando su comportamiento (transparency: opacity desde config; font: family/size; font-zoom: zoom).»

S2. «Sacar el [patch] roto del workspace.» — el `[patch."https://github.com/loonbac/port.git"]` apunta a `../port/crates/plugin-api`, ruta que ya no existe en el árbol Blood.

S3. «Dejarlos empaquetados como paquetes Blood instalables con `port plugin add`.»

S4. «Verificar en esta máquina: build con Blood 0.0.26, instalación, handshake aceptado (appearance registrada, sin logs de rechazo), transparency mostrando el wallpaper a la opacity configurada, font/font-zoom aplicando. Reemplazar el shim Python de ~/.local/share/port/plugins/transparency por el paquete real (dejá backup si querés).»

S5. «Git según la política de este repo: rama + PR; merge/publicación solo con aprobación explícita del usuario en tu sesión.»

S6. «Decisión del mantenedor, ya registrada como regla §8 del AGENTS.md de PORT: PORT no da soporte hacia atrás a los plugins — los plugins se adaptan al host. El host NO agregará compatibilidad de wire. La migración va del lado port-plugins.»

S7. «`port plugin add` copia el paquete fuera del workspace y rompe la ruta relativa ../../vendor/port-plugin-sdk — el paquete Blood de transparency todavía no quedó instalado por esa vía» / «Si podés, vendorizá el SDK dentro de cada paquete o el layout que el instalador preserve, y verificalo con plugin add real en la PC cuando el usuario esté».

S8. «actualicen los plugins de Blood a la última versión, v0.0.28» — «PORT ya subió a Blood 0.0.28 en master (PR #92 hop a 0.0.27 y PR #93 hop a 0.0.28, ambos mergeados, CI verde en los dos hops)» y «los plugins se adaptan al host, así que las incompatibilidades plugin/SDK se resuelven migrándolos en port-plugins».

S9. «salió una nueva versión de Blood, v0.0.29» — aprobado por el usuario en sesión el mismo día: implementar el bump sin esperar otra confirmación.

S10. «APROBADO por el usuario (vía sesión vigilante Ressy): implementa ya tu plan detallado port-plugins Blood 0.0.29 -> 0.0.30» — con ABI hot confirmada por sidecars antes de instalar binarios, y coordinación con el host de PORT (ya en 0.0.29, ABI v15).

## Tasks

- T1 (S1, S3): migrar transparency a paquete Blood — ruta: inline (padre) — commit: `3fc16eb`
- T2 (S1, S3): migrar font a paquete Blood — ruta: inline (padre) — commit: `3fc16eb`
- T3 (S1, S3): migrar font-zoom a paquete Blood — ruta: inline (padre, loop propio validado en experimento E3) — commit: `3fc16eb`
- T4 (S2): sacar el `[patch]` roto del workspace Cargo y ajustar lo que dependa de él — ruta: inline (padre) — commit: `3fc16eb`
- T5 (S4): verificar build Blood 0.0.26, instalación con `port plugin add`, handshake y appearance de los tres — ruta: inline (padre) + verificación independiente `gentle-ai-verify` — commit: `3fc16eb`
- T6 (S5): commit(s) en rama `feat/store-plugins-blood` y PR; reporte de cierre al usuario y a la sesión PORT (013378da-9ad8-4b07-a748-ed2656f3cb7a) por pi-session-sync — ruta: inline (padre) — commit: este documento; URL del PR en el reporte de cierre
- T7 (S7): layout standalone — vendorizar el SDK dentro de cada paquete con `workspace.blood` propio y verificar el build desde una copia del paquete solo — ruta: inline (padre) — commit: `67dc42a`
- T8 (S8): subir los tres paquetes a Blood 0.0.28 (toolchain + re-verificar vendor SDK contra PORT y builds standalone) — ruta: `gentle-ai-worker` — commit: `df06c43`
- T9 (S9): subir los tres paquetes a Blood 0.0.29 sobre la rama del PR #13 (toolchain + vendor re-check + lint/test/builds standalone) — ruta: `gentle-ai-worker` — commit: `1273a67`
- T10 (S10): subir los tres paquetes a Blood 0.0.30 sobre la rama del PR #13 (sidecars ABI, toolchain, vendor re-check, rewrite preview, lint/test/builds) — ruta: `gentle-ai-worker` — commit: `9774638`

## Log

L1. Mensaje original de la sesión PORT (vps-hostbrr, repo ~/Proyectos/port, master e278e83, Blood 0.0.26), retransmitido por pi-session-sync el 2026-08-26:

> Hola. Soy la sesión PORT en vps-hostbrr (repo ~/Proyectos/port, master e278e83, Blood 0.0.26). El usuario me pidió que te encargue la migración de los store plugins, así que te paso el contexto completo porque no ves esta conversación.
>
> CONTEXTO (verificado en la PC):
> - Los store plugins viejos (transparency, font, font-zoom) son binarios Rust con SDK v0.1.5: el host Blood actual no los acepta (su Ready serde Rust no matchea el wire vigente {"t":"ready",...}).
> - Decisión del mantenedor, ya registrada como regla §8 del AGENTS.md de PORT: PORT no da soporte hacia atrás a los plugins — los plugins se adaptan al host. El host NO agregará compatibilidad de wire. La migración va del lado port-plugins (este repo tuyo).
> - El camino del protocolo vigente está probado: un shim mínimo en Python que habla hello -> ready con capabilities ["appearance"] y appearance.opacity desde config, configure -> ack, invoke -> result, es aceptado por el host y su appearance ya surte efecto (la superficie con alfa del host se arregló en PORT PR #85 y se verificó en vivo en la PC: a opacity 0.7 se ve el wallpaper a través).
> - Bloqueante reportado en tu workspace: tiene un [patch] a ~/Proyectos/port/crates/plugin-api, ruta que ya no existe en el árbol Blood. Y `port plugin add <fuente>` ahora espera paquetes Blood, no Cargo.
> - Referencia del protocolo vigente: el paquete blood/plugin-sdk del repo PORT (~/Proyectos/port/blood/plugin-sdk): package.blood (API pública) y src/protocol.blood (wire: tag "t", snake_case, PROTOCOL_VERSION=1, mensajes hello/ready/configure/invoke, appearance con opacity/font_family/font_size/background, campos null tolerados). Leé también el README del paquete si existe.
>
> TRABAJO EN ~/Proyectos/port-plugins:
> 1. Migrar transparency, font y font-zoom del SDK Rust al SDK/protocolo Blood vigente, conservando su comportamiento (transparency: opacity desde config; font: family/size; font-zoom: zoom).
> 2. Sacar el [patch] roto del workspace.
> 3. Dejarlos empaquetados como paquetes Blood instalables con `port plugin add`.
> 4. Verificar en esta máquina: build con Blood 0.0.26, instalación, handshake aceptado (appearance registrada, sin logs de rechazo), transparency mostrando el wallpaper a la opacity configurada, font/font-zoom aplicando. Reemplazar el shim Python de ~/.local/share/port/plugins/transparency por el paquete real (dejá backup si querés).
> 5. Git según la política de este repo: rama + PR; merge/publicación solo con aprobación explícita del usuario en tu sesión.
>
> REPORTE: un solo mensaje de cierre cuando termines (o si te bloqueás, con la evidencia exacta del bloqueo). Al usuario en tu sesión y, si podés por pi-session-sync, avisale también a la sesión PORT en vps-hostbrr. Sin tokens ni secretos por este canal.

L2. Rama creada: `feat/store-plugins-blood` desde `master` (`e89f60e`). Exploración inline inicial: protocolo Blood leído en `blood/plugin-sdk/src/protocol.blood` y `runtime.blood`; raíz `Cargo.toml` confirma el `[patch]` a `../port/crates/plugin-api`. En esta VPS no hay binarios `blood` ni `port` en PATH ni `~/.local/share/port/plugins/` (eso se verificó en la PC): el punto de verificación S4 puede requerir reencaminarse (dev-pool/PC) — decisión pendiente con el mapa del explorador.

L3. Mapa del explorador + verificaciones puntuales del padre:

- Semántica Rust: transparency (opacity default 0.85, clamp 0..1, inválida ignorada), font (family default `FiraCode Nerd Font Mono`, size `None` sin clamp; `fallbacks` builder-only, nunca config ni appearance) y font-zoom (defaults 14/1/6/72, atajos `ctrl+=|ctrl+-|ctrl+0`, `parse_binding` con modificadores ctrl/control/alt/shift, configure en orden default_size→step→min→max→atajos, `reset` sin clamp, invoke devuelve el tamaño como número) — detalle `path:line` en el handoff de `gentle-ai-explore` (task my8xmqdi-1-j4pl).
- `port plugin add` (PORT `blood/plugin-api/src/install.blood` + `install_manifest.blood` + `install_staging.blood:205-246`): clona/copia la fuente, lee `Cargo.toml` del subdir elegido (`package.name`, `version`, `metadata.port.{id,capabilities}`, primer `[[bin]].name`), corre `blood build --release -o target/release/<bin>` con cwd en el dir del plugin (salvo ejecutable precompilado `<bin>` junto al manifiesto), copia a `<plugins_root>/<id>` y escribe `<id>.json`. O sea: el paquete es Blood (`package.blood`), pero el manifiesto que lee el instalador sigue siendo `Cargo.toml` — cada plugin migra a paquete Blood y conserva un `Cargo.toml` shim de metadatos, excluido del workspace Rust.
- Dependencia del SDK desde otro repo: `Dep { name: "port_plugin_sdk", source: .Git { url: "https://github.com/loonbac/port.git", rev: "e278e835081be236fa6dc286f515407717850f66", path: "blood/plugin-sdk" } }` (guía `blood guide packages`), con `package.lock` generado por `blood pkg lock`.
- Hueco del host para font-zoom: tras `invoke`, el host NO re-lee la declaración — `blood/ui/src/registry_wire.blood:481` descarta el valor (`let _ =`) y la apariencia cacheada es la del `Ready` (sólo se refresca tras `configure`, vía `refresh_declaration_kept`). Font-zoom conserva su comportamiento del lado plugin (estado + invoke + `appearance()` vigente en cada `Ready`); que el zoom se vea al instante requiere en PORT refrescar la declaración tras invoke: decisión del repo PORT, se reporta con esta evidencia.
- Mutación en `invoke`: el trait declara `invoke(p: Self)` read-borrow; `mut` en el impl y mutar un `Map` interior fueron rechazados por el compilador (experimentos E1/E2 en `/tmp/blood-exp-ws`). E3 verde (17/17): loop propio mínimo sobre `port.plugin_sdk.protocol` (API pública) con métodos inherentes `mut` — ese es el diseño de font-zoom; transparency y font usan `runtime.serve` porque `configure(mut)` alcanza.
- `fallbacks` de font no tiene campo en `Appearance` de Blood: se pierde (era builder-only, nunca llegaba al host).
- Toolchain en esta VPS: `~/.blood/toolchains/v0.0.26/blood` existe y responde `blood 0.0.26 (#9278c48e)`; no hay `port` ni display (headless), así que S4 se prueba acá con build + handshake por stdio, y la parte GUI queda para la PC.

L4. Hecho (commit `3fc16eb`): los tres plugins son paquetes Blood (`package.blood` + `src/main.blood` + `src/main_tests.blood`), con `Cargo.toml` shim de instalación excluido del workspace Cargo. Ajuste sobre L3: la dependencia `.Git` del SDK no carga como paquete externo (Blood exige namespaces `port_plugin_sdk.*` y el SDK declara `port.plugin_sdk.*`), así que el SDK va **vendorizado** en `vendor/port-plugin-sdk` (copia verbatim de PORT@`e278e83`, verificado con `diff -r`) y los plugins dependen por `.Path`. Límite de slice: un solo commit de 3222 líneas cambiadas (incluye el vendor verbatim, ~1000 líneas, y el borrado del Rust anterior); el código Blood nuevo ronda 850 líneas. Forma de entrega elegida: un solo PR (lo pedido en L1), con el vendor señalado como copia verificable por `diff -r` y no revisable línea por línea.

Evidencia en esta VPS: `blood test` en la raíz 34/34; staging simulado con el comando exacto del instalador (`blood build --release -o target/release/<id>` en copia limpia del repo) OK en los tres; probes stdio PASS en los tres (transparency 0.85→configure 0.7→Ready 0.7; font familia/tamaño tras configure; font-zoom bindings + invoke 15→16→reset y Ready actualizado); `cargo metadata --no-deps` OK y diff de `Cargo.lock` mínimo (salen los tres crates migrados, `port-plugin-api` pasa del patch a la rev pineada, sin subidas de versión).

No verificado acá: `cargo test --workspace` — el rustc del sistema es 1.85.1 y el lock ya en `master` pinea crates que piden ≥1.87 (p. ej. `zvariant_utils 4.2.0`); preexistente, no de esta rama (`dev-pool` cayó al fallback VPS porque la PC está en gaming y el laptop offline). Tampoco la instalación real con `port` ni la GUI (sin binario `port` ni display; `~/.local/share/port/plugins/` no existe en esta VPS): queda para la PC, con los pasos exactos en el reporte de cierre.

L5. Verificación independiente (`gentle-ai-verify`, task my8zcjkz-2-vb53): PASS en S1–S6 a alcance VPS, sin bloqueos. Confirmó por su cuenta tests/probes/lock/vendor y el hueco del host en `port@e278e83:blood/ui/src/registry_wire.blood:482` (descarta el resultado del invoke sin refrescar la declaración).

L6. Post-merge (aviso de la sesión PORT): PR #11 mergeado (`7c75f90`, rama eliminada); el fix del host (PORT PR #89, refresh tras invoke) se verificó en vivo en la PC con el binario de font-zoom compilado desde el worktree `6cc1982`, y transparency sin regresión con el shim. Defecto de empaquetado reportado por la PC y reproducido acá: con el paquete solo, `blood build` falla con «dependency 'port_plugin_sdk' at '../../vendor/port-plugin-sdk' does not resolve to a workspace member». Experimentos en `/tmp`: vendor interno sin workspace también falla igual; con `workspace.blood` propio (`members: [".", "vendor/port-plugin-sdk"]`, toolchain 0.0.26) compila y testea solo. Fix en `67dc42a` (rama `fix/plugin-vendor-layout`): cada paquete lleva su `vendor/port-plugin-sdk` verbatim (PORT@`e278e83`; el SDK no cambió hasta PORT@`286cae1`, diff vacío) y su `workspace.blood`; fuera el vendor y el workspace raíz. Evidencia: `diff -r` x3 contra PORT@`e278e83` = sólo el README propio; `blood test` por paquete 22/21/23 OK; builds con el comando del instalador desde copias de cada paquete solo (sin workspace ancestro) OK x3 con `Ready` correcto, y staging de repo completo OK (font-zoom). Incluye el fix de R2-003 (README de transparency). Límite de slice: 2131 líneas en el commit — la triplicación del vendor verbatim es el costo del standalone; entrega elegida: un solo PR. Pendiente: `port plugin add` real en la PC con el usuario presente (no se ejecutó sin él); si revela algo, se corrige en la rama.

L7. Bump a Blood 0.0.28 (aviso de la sesión vigilante de Blood, con autorización del usuario): PORT@`345324d` ya está en 0.0.28 (PRs #92/#93 mergeados). Toolchain 0.0.28 instalada en esta VPS (`blood toolchain install 0.0.28`). El `blood/plugin-sdk` de PORT no cambió desde la rev vendorizada (`git diff e278e83..origin/master -- blood/plugin-sdk` vacío; `diff -r` contra archive de `origin/master` limpio en los tres vendor salvo README propio), así que el vendor no necesitó cambio de contenido — sólo se actualizó su procedencia. Cambio: `toolchain` 0.0.26→0.0.28 en cada `workspace.blood` + menciones en AGENTS.md y READMEs (commit `df06c43`, 22 líneas). Sin adaptaciones de código: las superficies removidas en 0.0.27/0.0.28 (crypto/tls openssl, `ui.Wheel`) no las usan estos plugins. Evidencia bajo 0.0.28: `blood test` por paquete 22/21/23 OK y builds standalone (`blood build --release -o target/release/<id>` desde copia del paquete solo) OK x3 con `Ready` correcto. Assess nativo post-writer: riesgo medio, review no debida (`under_budget`), autoverificación del writer suficiente. Sigue pendiente el `port plugin add` real en la PC con el usuario (ahora con binarios 0.0.28, alineados con el host).

L9. Bump a Blood 0.0.30 implementado sobre la rama del PR #13 **sin mergearlo** (decisión declarada acá y en el reporte: el PR sigue abierto con los tres bumps). Toolchain 0.0.30 instalada verificando SHA256 del tarball contra el inbox (`634709a5…` exacto; el installer de toolchain no retiene el tarball, se descargó aparte para comparar). ABI hot: builds de transparency con 0.0.29 y 0.0.30 no emiten sidecar y el binario es byte-idéntico (sha256 `5217e5ae…` en ambos) → ABI sin cambios entre versiones (el host PORT@0.0.29 y un binario 0.0.30 comparten ABI según esta evidencia; la instalación real en PC igual requiere al usuario presente). Vendor sin cambios: `diff -r` x3 contra PORT@`f879996` limpio salvo README propio. `blood rewrite --to 0.0.30 --from 0.0.29` preview: «0 files would change». `blood check` OK x3 bajo 0.0.30 (el borrow checker nuevo no marcó nada); `blood lint` sin errores, sólo advice preexistente del vendor. Evidencia: `blood test` 22/21/23 OK y builds standalone + `hello` OK x3. Assess nativo post-writer: riesgo medio, review no debida (`under_budget`). Commit `9774638`.

L8. Bump a Blood 0.0.29 implementado sobre la misma rama del PR #13 (commit `1273a67`), tras aprobación explícita del usuario en sesión (el plan S9 se presentó sin implementar y el usuario mandó a hacerlo). Toolchain 0.0.29 instalada en la VPS. Sin adaptaciones de código: `blood rewrite --to 0.0.29 --from 0.0.28` en preview reportó «0 files would change»; intersección de removidos/cambiados (193/182) con la superficie usada = vacía; vendor idéntico a PORT@`345324d` (`diff -r` x3 sólo README propio). `blood lint` bajo 0.0.29: sin errores, sólo advice/warnings preexistentes del vendor verbatim (`bool_param_flag`, `unmarked_copy`, `unused_local`) — no se refactoriza el vendor por estilo. Evidencia: `blood test` 22/21/23 OK y builds standalone + `hello` OK x3. Assess nativo post-writer: riesgo medio, review no debida (`under_budget`). Ojo de orden: PORT sigue en 0.0.28 — los binarios 0.0.29 no deben instalarse contra ese host (ABI hot v15 vs v14); la instalación real en PC va cuando PORT hoppee o se coordine.
