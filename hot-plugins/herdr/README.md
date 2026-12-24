# herdr — hot dylib Blood (shell visual: workspaces + ventanas)

Panel lateral izquierdo de workspaces y barra superior de ventanas,
dibujados con la superficie genérica de pintura del host. La lógica
de workspaces/ventanas vive en el estado del plugin y se opera con
teclas; el cursor nativo no se toca (`hide_cursor` queda en false).

## Teclas

| Tecla | Acción |
|---|---|
| `Alt+N` | Nuevo workspace (máx. 9), queda activo |
| `Alt+1..9` | Cambiar a ese workspace |
| `Alt+T` | Nueva ventana en el workspace activo (máx. 9) |
| `Alt+W` | Cerrar ventana activa (el workspace conserva ≥1) |
| `Alt+Right` / `Alt+L` | Ventana siguiente |
| `Alt+Left` / `Alt+H` | Ventana anterior |

Todas consumen el chord (no llega a la PTY); el resto de las teclas
pasa intacto.

## Build y test

```bash
./build.sh   # → dist/herdr.dylib (+ sidecar)
./test.sh    # conteos de cmds + decisiones de tecla contra host demo
```

## Alcance y límites

- Los nombres son índices (`espacio N`, `ventana N`): el host todavía
  no publica datos de sesión (gap G2 en `../MIGRATION.md`), así que los
  workspaces son listas del plugin —no crean sesiones PTY— y el panel
  se pinta sobre las primeras columnas de la terminal (el grid del host
  no se achica).
- `src/paint.blood` es copia textual del host con el mismo namespace
  (la caja es nominal: otro namespace revienta `hot_check`).
