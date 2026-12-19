# port-plugin-font

Plugin de tienda que configura la tipografía de PORT: familia, tamaño y fuentes de
respaldo preferidas. Corre como proceso aparte y enlaza solo el SDK.

## API pública

`PLUGIN_ID = "font"`, `DEFAULT_FAMILY` y `FontPlugin` (implementa
`port_plugin_sdk::runtime::Plugin`); `src/main.rs` solo arranca `serve`.

## Qué puede importar

Solo `port_plugin_sdk` (`protocol`, `runtime`) y `serde_json`. Nada de GPUI ni de
`port_plugin_api`: eso haría que el plugin dejara de ser instalable desde la tienda.

## Invariantes y dónde añadir

- El saludo declara exactamente las capacidades de `[package.metadata.port]`
  (`capabilities = ["appearance"]`); la prueba de contrato las compara.
- Toda petición y su respuesta van por JSON Lines sobre stdio; `main.rs` no tiene
  lógica.
- Opción nueva: en el bloque de configuración del plugin, con su prueba en
  `src/lib.rs` o `tests/protocol.rs`.
