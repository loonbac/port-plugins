# port-plugin-herdr

Plugin in-process de Herdr para PORT: barra lateral de espacios, barra superior,
detección de agentes y subagentes, visor de subagentes y la superficie de reportes
de panel que PORT intercepta.

## API pública

Se exporta desde `src/lib.rs`: `HerdrPlugin` (el `Plugin` que se registra en PORT),
`parse_hex_color` y `system_accent_color`, y los tipos del modelo de espacios
(`HerdrSpace`, `HerdrTab`, `HerdrState`, `PendingWatch`, `TabTitle`, `TabTerminal`,
`TabOccupant`, `NO_ACTIVE_SESSION`, las constantes `SIDEBAR_*`). Responsabilidad y detalle de cada
archivo: encabezado del propio archivo.

## Qué puede importar

Solo `port_plugin_api` (hooks, tipos del núcleo y su fachada) y `gpui` para pintar.
Nada de `port_term_core` ni de otros plugins: el modelo de espacios se publica como
servicio (`LAYOUT_SERVICE_ID = "herdr"`, acción `layout`) y lo consumen por id.

## Invariantes y dónde añadir

- El estado mutable vive en `HerdrState` detrás de un `RwLock`; los hooks son
  lecturas o mutaciones cortas.
- Los ids de espacio y pestaña nunca se reutilizan.
- Un gesto (arrastre, reordenamiento) empieza y termina en `state.rs`; la animación
  vive en `anim.rs` y no conoce `gpui`.
- Capacidad nueva: hook propio en `src/hooks/`, estado en `state.rs`, prueba junto
  al archivo (`*_test.rs` o `tests.rs`).
