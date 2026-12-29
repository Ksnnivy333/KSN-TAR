<div align="center">
  <img src="docs/hero.svg" width="100%" alt="ksn-tar · Tu barra de tareas en cristal para Windows 10 y 11 x64">
  <br><br>
  <a href="https://github.com/Ksnnivy333/KSN-TAR/releases/latest/download/ksn-tar-Setup-x64.exe"><img src="docs/descargar.svg" width="330" alt="Descargar instalador EXE para Windows 10 y 11 x64"></a>
  <br><br>
  <a href="https://github.com/Ksnnivy333/KSN-TAR/releases/latest/download/ksn-tar-Windows-x64.zip">Versión portátil</a>　·　<a href="https://github.com/Ksnnivy333/KSN-TAR/releases">Novedades</a>　·　<a href="#desinstalar">Desinstalar</a>　·　<a href="https://github.com/Ksnnivy333/KSN-TAR/issues">Informar de un problema</a>
</div>

<br>

![Vista de la barra con aplicaciones, música y estadísticas de tamaños distintos](docs/barra.png)

**ksn-tar** es una barra de tareas de código abierto para Windows 10 y 11. Agrupa tus aplicaciones, música y controles del sistema en paneles de cristal. Puedes ajustar cada grupo por separado y hacer que el color siga la animación del fondo de cada monitor.

<details>
<summary>Novedades de la versión 0.9.6</summary>

Desarrollo de la versión 0.9.6 por [MrARL-git](https://github.com/MrARL-git).

- Al cerrar los paneles, la barra libera las superficies gráficas temporales cuando terminan las animaciones. También descarta las miniaturas y los resultados de búsqueda que ya no necesita.
- Inicio agrupa los repintados de iconos y reutiliza las claves del Registro mientras consulta la lista de aplicaciones.
- El lanzador evita que se acumulen identificadores del Registro al abrir accesos directos. Se conserva la opción de ejecutar como administrador.
- El historial de imágenes actualiza la selección sin volver a dibujar toda la cuadrícula.
- Tallgrass y otras aplicaciones que usan una ventana transparente para representar la aplicación vuelven a aparecer en la barra y en Alt+Tab.

</details>

## Instalar

> [!IMPORTANT]
> **¿Por qué aparece «Windows protegió su PC»?** El instalador y la aplicación aún no tienen firma digital, por lo que Windows no puede verificar el editor. [Microsoft Defender SmartScreen](https://learn.microsoft.com/es-es/windows/apps/package-and-deploy/smartscreen-reputation) también tiene en cuenta la reputación de cada archivo y puede mostrar este aviso al abrir una versión nueva.

1. [Descarga ksn-tar-Setup-x64.exe para Windows 10 y 11 x64](https://github.com/Ksnnivy333/KSN-TAR/releases/latest/download/ksn-tar-Setup-x64.exe) desde este repositorio. No necesitas descomprimir nada.
2. Abre el instalador. Si SmartScreen indica que la aplicación es desconocida, pulsa **Más información**. Comprueba que el archivo se llama `ksn-tar-Setup-x64.exe` y que lo descargaste de **Ksnnivy333/KSN-TAR**. Si confías en la descarga, elige **Ejecutar de todas formas**.
3. Elige el idioma. El asistente detecta automáticamente Windows 10 (versión 2004, compilación 19041 o posterior) o Windows 11 de 64 bits. En Windows 10, el cristal usa el fondo desenfocado en lugar de las ventanas que hay detrás. La instalación se realiza para tu usuario y puedes añadir un acceso al escritorio.
4. Abre **ksn-tar** desde Inicio. Para probarla junto a la barra de Windows, desmarca la opción de abrir al terminar y busca **ksn-tar (probar junto a la barra de Windows)** en Inicio.

Si Windows detecta una amenaza concreta o bloquea la ejecución sin ofrecerte la opción de continuar, detén la instalación. Mantén activados SmartScreen y el antivirus.

<details>
<summary>Cómo comprobar la descarga antes de abrirla</summary>

En la carpeta donde guardaste el instalador, haz clic derecho en un espacio vacío, selecciona **Abrir en Terminal** y ejecuta en PowerShell

```powershell
Get-FileHash .\ksn-tar-Setup-x64.exe -Algorithm SHA256
```

Compara el valor de **Hash** con el SHA-256 que GitHub muestra junto al instalador en **Assets** de [la misma versión](https://github.com/Ksnnivy333/KSN-TAR/releases). Si los valores difieren, no abras el archivo.

</details>

## Personaliza tu escritorio

<table>
<tr>
<td width="50%" valign="top">

**Cristal en tiempo real**

Ajusta reflejos, bordes, transparencia, desenfoque y oscurecimiento en **Apariencia**.

<img src="docs/cristal.png" alt="Controles del cristal" width="100%">
</td>
<td width="50%" valign="top">

**Una barra a tu medida**

En **Barra**, oculta módulos y ajusta cada tamaño del 50 % al 150 %. Pulsa el porcentaje para restablecerlo.

<img src="docs/apartados.png" alt="Tamaño y visibilidad por apartado" width="100%">
</td>
</tr>
</table>

| Función | Cómo funciona |
| --- | --- |
| **Wallpaper Engine** | En Apariencia, activa el color dinámico y regula su intensidad. Cada pantalla toma muestras de su fondo cada 250 ms. Si la animación se pausa, el color se estabiliza. |
| **Música compacta** | Reduce a la mitad el ancho del reproductor. Pasa el puntero por encima para consultar el título y el artista. |
| **Inicio** | Pulsa la tecla Windows para abrir el menú desde el grupo de aplicaciones. |
| **Varios monitores** | La barra reserva espacio para las ventanas maximizadas sin cambiar la resolución. |

## Exportar e importar ajustes

En **Configuración → General → Configuración · JSON**, pulsa **Exportar** para guardar tu perfil o **Importar** para abrir uno generado por ksn-tar. Revisa el nombre del archivo y confirma el cambio. La barra aplica los ajustes sin reiniciar.

- El perfil incluye el cristal, la posición y tamaño de los apartados, los dispositivos seleccionados, los atajos y las aplicaciones fijadas. Los programas y archivos de iconos no se copian.
- Revisa el JSON antes de compartirlo. Puede incluir tu nombre, ubicación meteorológica, rutas locales e identificadores de dispositivos. Las cuentas de IA, las fuentes privadas, los calendarios, el portapapeles, el inicio automático y los permisos de administrador permanecen en el equipo.
- **Restaurar** aparece cuando hay una copia anterior. La aplicación conserva una copia en `%LOCALAPPDATA%\SmoothLocal\before-import.json` y la sustituye al aplicar otro perfil. Si necesitas conservar varias, expórtalas con nombres diferentes.

## Baterías de dispositivos

En **Ajustes → Barra → Baterías de dispositivos**, activa la píldora y elige los dispositivos que quieras ver. Puedes ajustar su tamaño y pulsarla para volver a la selección. La barra muestra hasta cuatro porcentajes y un contador si eliges más.

La lectura se hace en tu equipo cada 30 segundos. Funciona con dispositivos Bluetooth que informan de su batería a Windows y con algunos receptores USB. Se ha probado con los **SteelSeries Arctis Nova 5** y el **Logitech G502 X PLUS**. Si aparece «—», el dispositivo no ha comunicado su nivel. «≈» indica una estimación por voltaje.

## Tecla Windows en juegos y permisos

Si un juego se ejecuta como administrador, Windows puede impedir que ksn-tar abra su propio menú de Inicio. Primero comprueba que **Ajustes → Atajos → Tecla Windows** esté activada.

Para pedir permisos cada vez que abras la barra, activa **Ajustes → Atajos → Ejecutar como administrador** y pulsa **Reiniciar ksn-tar**. Windows te pedirá confirmación. Si cancelas, ksn-tar seguirá en modo normal y volverá a preguntarte en el siguiente inicio. El modo de prueba no solicita permisos.

> [!WARNING]
> Esta opción viene desactivada. Actívala solo si la necesitas y confías en el archivo. Las aplicaciones que abras desde la barra podrían heredar sus permisos. Para volver al modo normal, desactiva la opción, pulsa **Salir** y abre ksn-tar desde Inicio.

## Actualizar

Al iniciar, la aplicación comprueba si hay una versión estable más reciente en GitHub. Pulsa el aviso para leer las novedades y **Actualizar ahora** para instalar. La descarga se verifica por tamaño y SHA-256 antes de reiniciar.

Puedes desactivar la consulta al inicio en **Ajustes → Acerca de** y usar **Buscar actualización** cuando quieras.

<details>
<summary>Ver los controles de actualización</summary>

![Ajustes de actualización](docs/actualizaciones.png)

</details>

## Desinstalar

En **Configuración → Aplicaciones**, abre **Aplicaciones y características** en Windows 10 o **Aplicaciones instaladas** en Windows 11. Busca **ksn-tar**, selecciona la aplicación o abre el menú **⋯** y elige **Desinstalar**. El asistente retira el programa y sus accesos. Tus preferencias y datos locales se conservan en **%LOCALAPPDATA%\SmoothLocal**.

Para cerrar la barra sin desinstalarla, usa **Ajustes → Acerca de → Salir**. Si la barra original no reaparece, busca **Restaurar la barra de Windows** en Inicio. Este acceso también desactiva la ocultación automática de la barra nativa.

<details>
<summary>Versión portátil y migración desde SmoothLocal</summary>

Extrae el ZIP en una carpeta con permisos de escritura. Usa **Probar.cmd** para probar la aplicación o **ksn-tar.exe** para abrirla en modo completo. Para quitar la copia portátil, desactiva su inicio con Windows, sal y elimina su carpeta. El ZIP no crea una entrada en Aplicaciones instaladas.

Si ya usabas una copia portátil, ejecuta el instalador una vez para registrarla en Windows. Reutiliza tus preferencias. La descarga adicional SmoothLocal.exe permite actualizar desde la versión 0.7.0. Si usabas reglas de cortafuegos por ruta, revisa la ruta tras cambiar de instalación.

</details>

<details>
<summary>Privacidad y conexiones</summary>

La barra procesa el color de los fondos en memoria en tu equipo. No envía capturas, preferencias ni telemetría al creador. GitHub y su servicio de descargas reciben la dirección IP y los datos técnicos de la conexión cuando se buscan o descargan versiones. Puedes desactivar la comprobación al inicio.

La aplicación guarda las preferencias, el historial y las notas en la carpeta local del usuario. Revisa las opciones de portapapeles y notificaciones si compartes el equipo. El script opcional **Bloquear-red.ps1** requiere permisos de administrador y bloquea también el actualizador para esa ruta.

</details>

<details>
<summary>Compilar y publicar con Rust e Inno Setup</summary>

Con Rust estable 1.90 o posterior y las herramientas de compilación de Windows x64, ejecuta desde la raíz del proyecto:

~~~powershell
cargo test --locked --profile fast -p smooth-core -p smooth-shell
cargo build --locked --release -p smooth-shell
Copy-Item target/release/ksn-tar.exe ./ksn-tar.exe
$version = ((cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages | Where-Object name -eq 'smooth-shell').version
ISCC.exe "/DAppVersion=$version" installer/ksn-tar.iss
~~~

Para preparar una versión con certificado de editor, consulta la [guía de firma de código](installer/FIRMA.md). El flujo automático actual genera archivos sin firma de editor.

El último paso requiere Inno Setup 6.7.4 en el PATH y genera **ksn-tar-Setup-x64.exe**. El binario portátil se puede usar directamente tras la compilación.

Para publicar, actualiza la versión en Cargo.toml, regenera Cargo.lock con cargo check y escribe las novedades en NOTAS.md. Sube el cambio a main y ejecuta [Publicar ksn-tar](https://github.com/Ksnnivy333/KSN-TAR/actions/workflows/release.yml) o envía la etiqueta vX.Y.Z correspondiente. El flujo compila, prueba la instalación y desinstalación en Windows y publica los archivos de la versión.

</details>

---

## Créditos

**ksn-tar** · Hecho por [KSnivy333](https://github.com/Ksnnivy333) con [MrARL-git](https://github.com/MrARL-git) como coautor.

Basado en el proyecto original [Smooth](https://github.com/fursonek/smooth) de [fursonek](https://github.com/fursonek) y sus colaboradores.

Esta versión independiente parte del [código original de Smooth](https://github.com/fursonek/smooth/tree/f8599a83c7216d11eca02cb884f4af203839281f). El 27 de diciembre de 2026 se modificaron el efecto de cristal, la barra, los controles de privacidad, la distribución y el actualizador.

**Licencia** · [GPL-3.0-only](LICENSE)
