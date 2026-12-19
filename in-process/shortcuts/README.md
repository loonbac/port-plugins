# port-plugin-shortcuts

Plugin in-process de atajos de teclado personalizados: combina modificadores y
tecla y los liga a acciones propias o a servicios que publican otros plugins.

## API pública

`ShortcutsPlugin` (`InputHook` + `Plugin`) y `Shortcut` (la combinación y su
destino).

## Qué puede importar

Solo `port_plugin_api` (`InputHook`, `KeyAction`, `Plugin`, `Services`, `Key`).
Las acciones ajenas se invocan por el directorio de servicios, nunca por import.

## Invariantes y dónde añadir

- El parseo de la combinación (`ctrl+shift+t`) y las acciones son locales al
  archivo; no hay estado global.
- Una combinación inválida se rechaza al cargar; nunca se registra a medias.
- Atajo o acción nueva: en `Shortcut` y su parser; prueba junto al archivo.
