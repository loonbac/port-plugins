# port-plugins

Plugins de tienda para PORT, la terminal escrita en Blood. Cada plugin es un
paquete Blood autocontenido en su propia carpeta: `port plugin add` clona este
repo, compila la carpeta del paquete por sí sola, instala el binario y lo
habilita; el watcher de config de PORT reconcilia los externos en vivo
(arranca/detiene/reconfigura y recompone la apariencia sin reiniciar la
terminal).

## Plugins

| Carpeta | Qué hace |
| :--- | :--- |
| `plugins/transparency/` | Opacidad del fondo de la ventana (`opacity` en config, default 0.85) para que los compositores Wayland muestren el escritorio detrás de la terminal. |
| `plugins/font/` | Familia tipográfica y tamaño de la terminal desde config. |
| `plugins/font-zoom/` | Tamaño de fuente dueño del plugin: `Ctrl+=` / `Ctrl+-` / `Ctrl+0` (configurables), con límites mínimo/máximo. |

Cada carpeta de paquete lleva todo lo que necesita: `package.blood`,
`workspace.blood` (pin de toolchain, hoy 0.0.30), `src/*.blood`, el manifiesto
de instalación `Cargo.toml` (lo lee `port plugin add`; no es un crate de Rust)
y el SDK `port_plugin_sdk` vendorizado en `vendor/` — vendorizado dentro de
cada paquete porque el instalador copia el paquete solo.

## Instalación

Desde cualquier máquina con `port` y `blood` en el PATH:

```sh
port plugin add https://github.com/loonbac/port-plugins#plugins/transparency
port plugin add https://github.com/loonbac/port-plugins#plugins/font
port plugin add https://github.com/loonbac/port-plugins#plugins/font-zoom
```

(La forma URL con path `https://github.com/loonbac/port-plugins/plugins/<id>`
también vale. La forma corta `owner/repo#...` sin esquema no: el instalador
pasa la base directo a `git clone`.)

## Desarrollo

Dentro de cada carpeta de paquete, con la toolchain fijada (`blood` cambia a
ella automáticamente desde el `workspace.blood`):

```sh
blood test     # pruebas del plugin + tests del SDK vendorizado
blood check    # chequeo de tipos
blood lint     # lint (sólo advice en la copia verbatim del vendor)
blood build --release -o target/release/<id>
```

Historia: los plugins Rust anteriores a Blood (los in-process con GPUI y el CLI
`port-herdr`) se eliminaron cuando PORT pasó a ser una terminal Blood; quedan
en el historial git (ver `odd/tasks/` para el registro de la migración).
