# Firma de código para Windows

El instalador y la aplicación 0.9.0 se publicaron sin firma de editor. Este procedimiento prepara una **versión nueva** en Windows y termina si no hay un certificado válido. No cambia la confianza de Windows y no sube claves ni archivos a GitHub.

## Antes de firmar

- Necesitas un certificado de firma de código de una autoridad de confianza pública. Configura el proveedor de la clave o el token de hardware para que el certificado aparezca en el almacén Personal del usuario actual. Comprueba con la entidad emisora que sirve para distribuir software al público. Una cadena válida en un equipo corporativo podría no serlo en otros equipos.
- Instala Git, PowerShell 7.2 o posterior, Rust, las herramientas de compilación de Windows, [SignTool del Windows SDK](https://learn.microsoft.com/windows/win32/seccrypto/signtool) e Inno Setup 6.7.4. Comprueba que signtool.exe e ISCC.exe estén en el PATH.
- Trabaja desde una copia Git limpia y revisada. Actualiza Cargo.toml, Cargo.lock y NOTAS.md en un commit con una versión nueva. El script compila el contenido de HEAD. No incluyas certificados privados, contraseñas ni tokens en el repositorio.

## Preparar los paquetes

Abre PowerShell en la raíz y ejecuta estos comandos. La huella identifica el certificado público. No es la clave privada.

~~~powershell
./installer/firmar.ps1 -Comprobar
$huella = Read-Host 'Huella del certificado seleccionado'
./installer/firmar.ps1 -Huella $huella
~~~

El proceso prueba el código, firma ksn-tar.exe y solicita un sello RFC 3161 a DigiCert. Usa SHA-256 para el archivo y el sello. El parámetro /sha1 de SignTool solo selecciona el certificado por su huella. [Inno Setup](https://jrsoftware.org/ishelp/topic_setup_signtool.htm) llama al mismo verificador al firmar el desinstalador integrado y el instalador. Al final se comprueba que la copia del ZIP coincide con el ejecutable firmado.

La salida se guarda en una carpeta nueva bajo target. Utiliza únicamente la carpeta packages de una ejecución terminada con éxito. La copia SmoothLocal.exe mantiene la compatibilidad con el actualizador 0.7.0. El log muestra el commit y los hashes.

## Comprobar antes de publicar

Prueba el instalador en una máquina virtual limpia sin raíces de confianza adicionales. Desde la raíz del proyecto puedes verificar varias rutas a la vez.

~~~powershell
$dir = Read-Host 'Ruta de la carpeta packages'
$archivos = Get-ChildItem -LiteralPath $dir -Filter *.exe -File
./installer/firmar.ps1 -Verificar $archivos.FullName -Huella $huella
~~~

Comprueba también la firma del desinstalador unins000.exe en la carpeta de instalación. Instala y desinstala desde Configuración de Windows antes de distribuir.

Para distribuir una versión firmada, crea un borrador de GitHub Releases para el commit y la etiqueta vX.Y.Z correspondientes. Adjunta los cuatro archivos de packages y las notas. Publica el borrador después de revisar los archivos. No uses el flujo automático de compilación para esa misma versión porque generaría binarios sin tu firma. No sustituyas los archivos publicados con otra compilación de la misma versión.

[SmartScreen](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation) también tiene en cuenta la reputación del editor y de cada archivo. Una firma válida no garantiza la ausencia de avisos.
