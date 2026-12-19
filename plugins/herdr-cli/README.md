# port-herdr (herdr-cli)

Reemplazo liviano de la CLI de herdr: intercepta las llamadas de metadatos de
paneles que PORT recibe por su socket y las reenvía al plugin `herdr`.

## API pública

`src/lib.rs`: `parse_args`, `build_frame`, `evaluate_response`, `send_frame`, `run`,
`CliError`, `ReportMetadataArgs`, `EXIT_SUCCESS`, `EXIT_RUNTIME_ERROR` y
`EXIT_USAGE_ERROR`. `src/main.rs` solo llama a `run` con los argumentos del proceso.

## Qué puede importar

Solo `serde_json` y la biblioteca estándar. Este crate tiene su propio workspace y
su propio `Cargo.lock` a propósito: PORT lo construye solo desde su fuente, sin
compartir dependencias con el resto del repositorio.

## Invariantes y dónde añadir

- Los códigos de salida son parte del contrato: `0` éxito, `1` error de runtime,
  `2` uso incorrecto.
- La ruta del socket sale de `HERDR_SOCKET_PATH`; sin ella el CLI falla con error de
  runtime, no inventa una ruta.
- Método o campo nuevo del protocolo: en `parse_args`/`build_frame`, con su prueba
  en `src/lib.rs`.
