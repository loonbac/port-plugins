# port-plugin-close-guard

Plugin in-process que pide confirmación antes de cerrar la ventana cuando hay
programas en primer plano en las sesiones de PORT.

## API pública

`CloseGuardPlugin` (`LifecycleHook` + `Plugin`).

## Qué puede importar

Solo `port_plugin_api` (`CloseDecision`, `LifecycleHook`, `Plugin`, `PluginConfig`).
No depende de GPUI ni de los internos de PORT.

## Invariantes y dónde añadir

- Sin programas en primer plano la ventana se cierra sin preguntar; con ellos, el
  cierre se cancela y se muestra el diálogo (teclado y ratón).
- `IGNORED` es la lista de programas que no cuentan como trabajo en curso.
- Programa nuevo a ignorar: en `IGNORED`; regla nueva de cierre: en
  `impl LifecycleHook`, con su prueba en el mismo archivo.
