# smooth-cursor — hot dylib Blood

Versión Blood (hot dylib) del plugin in-process de la rama
`feat/smooth-cursor-plugin-clean`, portada a la superficie genérica de
pintura del host: en su tick recibe la caja `TickCtx` (FrameInfo +
cmds), anima el cursor con su propio estado y pushea Rects (estela +
cursor animado); el draw de la ventana los ejecuta tras la capa de
texto. Sin soporte por-feature en el host. Ver `../MIGRATION.md`.

## Build y test

```bash
./build.sh            # → dist/smooth-cursor.dylib (+ sidecar)
./test.sh             # host demo: primera aparición 0 cmds, salto 2 cmds
```

## Notas de la migración

- `src/paint.blood` es copia textual de
  `port/blood/hot-plugins/src/paint.blood`: la caja va tipada nominalmente
  como `port.hot_plugins.paint.TickCtx` y un espejo con otro namespace
  revienta en `std.hot.hot_check`. Recopiar si el host cambia el formato.
- Animador fiel al Rust (`anim.rs`): 120 ms, `ease_out_cubic`, estela
  con opacidad `(1-raw)*0.30`. El tiempo se aproxima por ticks (16 ms).
- No portan: formas Beam/Underline ni el color del cursor del host
  (`FrameInfo` no los publica) y no hay supresión del cursor nativo —
  gap G8 en `../MIGRATION.md`, que también pide `cell_width`/
  `cell_height` en `FrameInfo`: hoy son constantes calibradas
  (`CELL_W`/`CELL_H` en `src/main.blood`), válidas para la métrica por
  defecto y no para otros tamaños de fuente.
