# port_plugin_sdk (vendorizado)

Copia **verbatim** del paquete `blood/plugin-sdk` del repo PORT
(`https://github.com/loonbac/port.git`, rev
`e278e835081be236fa6dc286f515407717850f66`), incluidos sus tests.
Verificado con `diff -r` contra esa rev al copiarlo.

Por qué vendorizado y no dependencia `.Git`: como paquete externo fetcheado,
Blood exige que los namespaces empiecen con el nombre del paquete
(`port_plugin_sdk.*`), y el SDK declara `port.plugin_sdk.*` — válido dentro
del workspace de PORT, rechazado fuera. Como miembro del `workspace.blood`
de este repo, la copia se usa tal cual.

Actualizar = volver a copiar estos archivos desde la rev nueva de PORT y
correr `blood test` en la raíz del repo.
