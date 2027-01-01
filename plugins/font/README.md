# port-plugin-font

Plugin de tienda que configura la tipografía de PORT: familia y tamaño. Corre
como proceso aparte y enlaza solo el SDK de Blood.

## Paquete Blood

- `package.blood`: manifiesto Blood (entry `font.main.main`, dependencia `.Path`
  al SDK vendorizado dentro del paquete, `vendor/port-plugin-sdk`, copia verbatim
  de PORT@`e278e83`). `workspace.blood` propio (toolchain 0.0.30): el paquete
  compila solo en cualquier copia que haga `port plugin add`.
- `Cargo.toml`: solo metadatos para `port plugin add` (`[package.metadata.port]`
  y `[[bin]].name`); no es un crate de Rust y está excluido del workspace.
- `src/main.blood`: `FontPlugin` (`port.plugin_sdk.runtime.Plugin`) y
  `DEFAULT_FAMILY`.

## Instalación y desarrollo

- Instalar: `port plugin add https://github.com/loonbac/port-plugins#plugins/font`
  (clona `master`; la forma URL `https://github.com/loonbac/port-plugins/plugins/font` también vale).
- Probar: `blood test` desde este directorio.
- Compilar a mano: `blood build --release -o target/release/font`.

## Invariantes y dónde añadir

- El saludo declara exactamente las capacidades de `[package.metadata.port]`
  (`capabilities = ["appearance"]`); las pruebas de `src/main_tests.blood` las
  verifican.
- Claves de configuración: `family` (tal cual llega; default
  `FiraCode Nerd Font Mono`) y `size` (numérica; sin valor no se emite
  `font_size`, y un valor ilegible conserva el anterior).
- Las fuentes de respaldo de la versión Rust no se portan: nunca viajaron en
  la `Appearance` del protocolo y el `Appearance` de Blood no tiene ese campo.
- Opción nueva: en el bloque de configuración del plugin, con su prueba en
  `src/main_tests.blood`.
