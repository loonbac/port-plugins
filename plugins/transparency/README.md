# port-plugin-transparency

Plugin de tienda que controla la opacidad del fondo de la ventana para que los
compositores Wayland (Niri, Hyprland, Sway) muestren el fondo o el blur.

## Paquete Blood

- `package.blood`: manifiesto Blood (entry `transparency.main.main`, dependencia
  `.Path` al SDK vendorizado dentro del paquete, `vendor/port-plugin-sdk`, copia
  verbatim de PORT@`e278e83`). `workspace.blood` propio (toolchain 0.0.30): el
  paquete compila solo en cualquier copia que haga `port plugin add`.
- `Cargo.toml`: solo metadatos para `port plugin add` (`[package.metadata.port]`
  y `[[bin]].name`); no es un crate de Rust y está excluido del workspace.
- `src/main.blood`: `TransparencyPlugin` (`port.plugin_sdk.runtime.Plugin`).

## Instalación y desarrollo

- Instalar: `port plugin add https://github.com/loonbac/port-plugins#plugins/transparency`
  (clona `master`; la forma URL `https://github.com/loonbac/port-plugins/plugins/transparency` también vale).
- Probar: `blood test` desde este directorio.
- Compilar a mano: `blood build --release -o target/release/transparency`.

## Invariantes y dónde añadir

- Declara la capacidad `appearance` en el saludo, igual que en
  `[package.metadata.port]`; las pruebas de `src/main_tests.blood` lo verifican.
- La opacidad se publica en la apariencia (`appearance.opacity`), no se pinta acá.
  Clave de configuración `opacity` (default 0.85, limitada a 0.0..=1.0; un valor
  ilegible se ignora).
- Opción nueva: en el bloque de configuración del plugin, con su prueba en
  `src/main_tests.blood`.
