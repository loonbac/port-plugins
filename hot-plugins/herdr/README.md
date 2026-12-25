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

## Espacio reservado dinámico en `config.toml`

`herdr` sincroniza automáticamente `padding_left` (`246`) y `padding_top`
(`50`) en la sección `[appearance]` de `~/.config/port/config.toml`
(o `PORT_CONFIG` / `$XDG_CONFIG_HOME/port/config.toml`) con escritura
atómica (`rename`) cada vez que cambia la visibilidad de los paneles,
preservando el resto de las secciones y comentarios intactos:

- `Hidden` (1 espacio, 1 ventana): elimina `padding_left` y `padding_top`
  (el host vuelve al margen normal de `10pt` a pantalla completa).
- `TopbarOnly` (`Ctrl+Shift+T`): escribe `padding_top = 50`.
- `SidebarOnly` (`Ctrl+Alt+T`): escribe `padding_left = 246`.
- `SidebarAndTopbar`: escribe ambos (`padding_left = 246`, `padding_top = 50`).

El host (`loonbac/port` ≥ `ab1d292`) recarga la config en el siguiente
tick (~16 ms), redimensiona la grilla PTY y desplaza texto, imágenes kitty,
`smooth-cursor` y puntero sin reiniciar.

**Interruptor de emergencia**: si pones `enabled = false` dentro de
`[appearance]`, el host ignora toda la sección y mantiene el margen por
defecto de `10pt` aunque `herdr` actualice las claves.

```toml
[appearance]
enabled = false
```

## Visibilidad bajo demanda (`ChromeLayout`)

- Al abrir la terminal (1 espacio, 1 ventana): **no se dibuja ningún panel** (`Hidden`).
- Al abrir una nueva ventana con `Ctrl+Shift+T`: aparece **solo la barra superior** de pestañas (`TopbarOnly`).
- Al abrir un nuevo workspace con `Ctrl+Alt+T`: aparece **el panel lateral izquierdo** (`SidebarOnly`, o `SidebarAndTopbar` si ese workspace tiene más de 1 ventana).
- Al cerrar ventanas/workspaces con `Ctrl+W` hasta volver a 1, los paneles se ocultan automáticamente.

## Teclas

| Tecla | Acción |
|---|---|
| `Ctrl+Alt+T` | Nuevo workspace (máx. 9), queda activo |
| `Alt+1..9` | Cambiar a ese workspace |
| `Ctrl+Shift+T` | Nueva ventana en el workspace activo (máx. 9) |
| `Ctrl+W` | Cerrar ventana activa; si era la única del workspace y hay > 1 workspaces, cierra ese workspace; en la última ventana del último workspace pasa a la PTY |
| `Alt+Right` / `Alt+Left` | Ventana siguiente / anterior |

Todas consumen el chord cuando aplican; el resto de las teclas pasa intacto a la PTY.

## Build y test

```bash
./build.sh   # → dist/herdr.dylib (+ sidecar)
./test.sh    # verifica modos transparente/sólido, fondo negro, teclas y límites
```

## Alcance y límites

- Los nombres son índices (`Espacio N`, `Ventana N`): el host todavía
  no publica sesiones PTY independientes ni notificaciones `on_session_exit`
  (gap G2 en `../MIGRATION.md`), así que cerrar pestañas/workspaces al
  escribir `exit` en el shell requiere soporte multi-sesión en el host.
  La franja de paneles se reserva mediante `[appearance]` (`padding_left` /
  `padding_top`) en `config.toml`.
- `src/paint.blood` es copia textual del host con el mismo namespace
  (la caja es nominal: otro namespace revienta `hot_check`).
