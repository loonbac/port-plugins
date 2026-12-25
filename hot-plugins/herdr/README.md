# herdr — hot dylib Blood (shell visual: workspaces + ventanas)

Panel lateral izquierdo de workspaces y barra superior de ventanas,
dibujados sobre la capa de ventana completa `TickCtx.chrome_cmds` con
`RoundedRect` y `StyledText`. La lógica de workspaces/ventanas vive en
el estado del plugin (`HerdrState`) y se opera con teclas; el cursor
nativo no se toca (`hide_cursor` queda en false).

## Apariencia y transparencia

El plugin toma los datos efectivos de apariencia desde `FrameInfo`:

- **Fondo de la terminal (`bg_color` / `fg_color`)**: se adapta al
  fondo real (incluido negro puro `0xFF000000`) y a temas oscuros o
  claros, generando bordes, tarjetas y divisores coherentes.
- **Detección automática de transparencia (`bg_opacity`)**:
  - `bg_opacity < 1.0` (plugin `transparency` activo): modo
    `Transparent` — no pinta un fondo redundante sobre el panel lateral
    ni sobre la barra superior (evitando doble composición alfa), de
    modo que comparte exactamente el fondo y la transparencia de la
    terminal, con tarjetas, pestañas, badges y divisores translúcidos.
  - `bg_opacity >= 1.0` (plugin `transparency` desactivado o no
    instalado): modo `Solid` — pinta paneles sólidos con el color de
    fondo exacto de la terminal y superficies elevadas sólidas.

## Espacio reservado en `config.md`

El host de PORT (`loonbac/port` ≥ `f8361dd`) reserva el área del panel
lateral (`236pt`) y la barra superior (`40pt`) mediante el bloque nativo
`appearance` en `~/.config/port/config.md` (+ `10pt` de margen interno):

```markdown
```appearance
enabled = true
padding_left = 246
padding_top = 50
```
```

Con ese bloque activo, la grilla del PTY, el texto, las imágenes kitty
(`fastfetch`), el cursor animado (`smooth-cursor`) y la selección con
ratón nacen desplazados a la derecha del sidebar y debajo de la barra
de pestañas sin solaparse.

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
./test.sh    # verifica modos transparente/sólido, fondo negro, teclas y límites
```

## Alcance y límites

- Los nombres son índices (`Espacio N`, `Ventana N`): el host todavía
  no publica datos de sesión (gap G2 en `../MIGRATION.md`), así que los
  workspaces son listas del plugin —no crean sesiones PTY— y la franja
  del panel se reserva mediante `appearance` (`padding_left` / `padding_top`)
  en `config.md`.
- `src/paint.blood` es copia textual del host con el mismo namespace
  (la caja es nominal: otro namespace revienta `hot_check`).
