# port-plugin-mobile

Cliente móvil de PORT: sirve la PWA por HTTP, habla el protocolo por WebSocket y
traduce los cuadros que entrega el anfitrión.

## API pública

`src/lib.rs` declara los módulos `bridge`, `http`, `plugin`, `protocol`, `server` y
`socket`. Lo que usa PORT es `MobilePlugin`; el resto se prueba directo:
`Bridge`, `ServerConfig`, `serve_socket`, `ServerMessage`, `ClientMessage`,
`parse_request`, `route`, `resolve_asset`.

## Qué puede importar

Solo `port_plugin_api` (hooks y tipos del núcleo: `Frame`, `Row`, `Run`, `Style`,
`GridSize`, `Rgb`), `serde`/`serde_json` y `tungstenite` para el apretón de manos.
El modelo de espacios lo pide por servicio (`herdr`/`layout`), nunca importa `herdr`.

## Invariantes y dónde añadir

- `protocol.rs` es puro: define lo que viaja y no toca sockets ni HTTP. El campo del
  cable es contrato con la PWA (`data`, `type`, `session`); el nombre en Rust puede
  ser distinto con `#[serde(rename)]`.
- Solo viaja lo que cambió (`changed_rows`, `changed_slice`).
- Lo nuevo del protocolo va en `protocol.rs` con su prueba; lo nuevo de red en
  `server.rs` o `http.rs`; el estado compartido, en `bridge.rs` bajo un solo candado.
