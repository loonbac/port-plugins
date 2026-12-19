# port-plugin-font-zoom

Plugin de tienda dueño del tamaño de fuente vigente y de sus atajos: `Ctrl+=`,
`Ctrl+-` y `Ctrl+0`, configurables.

## API pública

`PLUGIN_ID = "font-zoom"`, las constantes `DEFAULT_SIZE`, `DEFAULT_STEP`,
`DEFAULT_MIN_SIZE`, `DEFAULT_MAX_SIZE`, `DEFAULT_ZOOM_*` y `FontZoomPlugin`
(`port_plugin_sdk::runtime::Plugin`).

## Qué puede importar

Solo `port_plugin_sdk` (`protocol`, `runtime`) y `serde_json`. Nada de GPUI ni de
`port_plugin_api`.

## Invariantes y dónde añadir

- El plugin resuelve sus propios atajos: los declara en el saludo y responde a
  `zoom_in`, `zoom_out`, `reset` y `size`.
- El tamaño se mantiene dentro de `[min_size, max_size]`; un tamaño fuera de rango
  se limita, no se rechaza en silencio.
- Atajo o acción nueva: en el saludo y el `invoke` del plugin, con su prueba en
  `src/lib.rs` o `tests/protocol.rs`.
