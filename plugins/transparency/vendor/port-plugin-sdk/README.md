# port_plugin_sdk (vendorizado dentro del paquete)

Copia **verbatim** del paquete `blood/plugin-sdk` del repo PORT
(`https://github.com/loonbac/port.git`, rev
`e278e835081be236fa6dc286f515407717850f66`; sin cambios en esa ruta hasta
`345324d` (origin/master), verificado con `diff -r`), incluidos sus tests. Verificable con `diff -r` contra esa rev
(salvo este README).

Por qué adentro de cada paquete y no en la raíz del repo: `port plugin add`
copia el paquete fuera de este árbol y una dependencia `.Path` a
`../../vendor/...` se rompe (no resuelve a un miembro de workspace). Con el
SDK adentro y el `workspace.blood` de este directorio, el paquete compila
solo en cualquier copia.

Por qué vendorizado y no dependencia `.Git`: como paquete externo fetcheado,
Blood exige que los namespaces empiecen con el nombre del paquete
(`port_plugin_sdk.*`), y el SDK declara `port.plugin_sdk.*` — válido dentro
del workspace de PORT, rechazado fuera.

Actualizar = volver a copiar estos archivos desde la rev nueva de PORT y
correr `blood test` en este directorio.
