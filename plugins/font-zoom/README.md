# port-plugin-font-zoom

Plugin de tienda dueño del tamaño de fuente vigente y de sus atajos: `Ctrl+=`,
`Ctrl+-` y `Ctrl+0`, configurables.

## Paquete Blood

- `package.blood`: manifiesto Blood (entry `font.zoom.main.main`, dependencia
  `.Path` al SDK vendorizado dentro del paquete, `vendor/port-plugin-sdk`, copia
  verbatim de PORT@`e278e83`). `workspace.blood` propio (toolchain 0.0.30): el
  paquete compila solo en cualquier copia que haga `port plugin add`.
- `Cargo.toml`: solo metadatos para `port plugin add` (`[package.metadata.port]`
  y `[[bin]].name`); no es un crate de Rust y está excluido del workspace.
- `src/main.blood`: `FontZoomPlugin`, sus constantes `DEFAULT_*` y el loop del
  plugin.

## Instalación y desarrollo

- Instalar: `port plugin add https://github.com/loonbac/port-plugins#plugins/font-zoom`
  (clona `master`; la forma URL `https://github.com/loonbac/port-plugins/plugins/font-zoom` también vale).
- Probar: `blood test` desde este directorio.
- Compilar a mano: `blood build --release -o target/release/font-zoom`.

## Invariantes y dónde añadir

- El plugin resuelve sus propios atajos: los declara en el saludo y responde a
  `zoom_in`, `zoom_out`, `reset` y `size` (con el tamaño como número JSON).
- El tamaño se mantiene dentro de `[min_size, max_size]` al acercarse a los
  límites; `reset` vuelve a `default_size`. Un tamaño fuera de rango se limita,
  no se rechaza en silencio.
- Claves de configuración, en este orden: `default_size`, `step`, `min_size`,
  `max_size`, `key_zoom_in`, `key_zoom_out`, `key_reset`. Una plantilla de
  atajo inválida (modificador desconocido o tecla vacía) conserva la anterior.
- El loop no es `runtime.serve`: su `invoke` recibe el plugin en sólo lectura
  y el zoom necesita mutar. `run` despacha a métodos `mut` sobre el módulo
  `protocol` del SDK; ver el comentario en `src/main.blood`.
- Atajo o acción nueva: en el saludo y en `FontZoomPlugin.act`, con su prueba
  en `src/main_tests.blood`.
