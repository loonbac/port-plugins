# port-plugin-transparency

Plugin de tienda que controla la opacidad del fondo de la ventana para que los
compositores Wayland (Niri, Hyprland, Sway) muestren el fondo o el blur.

## API pública

`PLUGIN_ID = "transparency"` y `TransparencyPlugin`
(`port_plugin_sdk::runtime::Plugin`).

## Qué puede importar

Solo `port_plugin_sdk` (`protocol`, `runtime`) y `serde_json`. Nada de GPUI ni de
`port_plugin_api`.

## Invariantes y dónde añadir

- Declara la capacidad `appearance` en el saludo, igual que en
  `[package.metadata.port]`; la prueba de contrato lo verifica.
- La opacidad se publica en la apariencia (`appearance.opacity`), no se pinta acá.
- Opción nueva: en el bloque de configuración del plugin, con su prueba en
  `src/lib.rs` o `tests/protocol.rs`.
