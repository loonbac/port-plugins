# port-plugin-selection

Plugin in-process que es dueño de la política de ratón y selección que PORT aplica
a cada sesión: cuándo un gesto vuelve a la terminal y con qué color y opacidad se
resalta lo seleccionado.

## API pública

`SelectionPlugin` (`MouseHook` + `Plugin`) y `parse_hex_color` (re-export del
parser del anfitrión, `port_plugin_api::native`).

## Qué puede importar

Solo `port_plugin_api` (`MouseHook`, `Plugin`, `PluginConfig`, `MousePolicy`,
`Rgb`). No depende de GPUI ni de otros plugins.

## Invariantes y dónde añadir

- La política vigente vive en `SelectionPlugin`; se configura con su bloque en
  `~/.config/port/config.md`.
- Una clave ilegible conserva el default y se reporta por stderr; no se ignora en
  silencio.
- Regla nueva de gesto: en `impl MouseHook`; clave nueva de configuración: en
  `load_config`/`save_config`, con su prueba al lado.
