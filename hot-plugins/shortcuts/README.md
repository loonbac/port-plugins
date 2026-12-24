# shortcuts — hot dylib Blood

Versión Blood (hot dylib) del plugin in-process `in-process/shortcuts`.
La ventana PORT Blood la descubre en `PORT_HOT_PLUGINS_DIR` o en
`~/.local/share/port/hot-plugins/` como `shortcuts.dylib`, la carga al
arrancar, la apaga con `enabled = false` en su bloque de config y la
recarga sola cuando el archivo cambia. Ver `../MIGRATION.md` para el
contrato completo y el gap de servicios (G4): un binding que matchea
consume la tecla; no hay callbacks ni invocación a otros plugins.

## Build

```bash
./build.sh            # → dist/shortcuts.dylib (+ shortcuts.dylib.state-abi.json)
./build.sh /ruta/dir  # a un directorio de hot-plugins concreto
```

Usa el toolchain local (`~/.local/blood`, Blood 0.0.22) y `clang` como
`BLOOD_CC`, con los mismos flags del demo del host
(`--emit dylib --state-type …`).

## Test

```bash
./test.sh   # host demo en tempdir; exige key_hit/key_miss/tick exactos
```

## Bindings

La tabla vive en código (`is_bound()` en `src/main.blood`), hoy solo
`ctrl+shift+k` (ctrl 1<<24 | shift 1<<26 | `k`), el ejemplo canónico del
plugin Rust. Para cambiarla: editar, recompilar, y la ventana recarga el
dylib por mtime aplicando la tabla nueva (el estado que sobrevive solo
guarda contadores). El layout de `ShortcutsState` no debe cambiar entre
generaciones recargadas.
