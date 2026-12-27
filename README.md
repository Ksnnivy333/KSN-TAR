<div align="center">
  <img src="docs/hero.svg" width="100%" alt="ksn-tar · Tu barra de tareas en cristal para Windows 11 x64">
  <br><br>
  <a href="https://github.com/Ksnnivy333/KSN-TAR/releases/latest/download/ksn-tar-Setup-x64.exe"><img src="docs/descargar.svg" width="330" alt="Descargar instalador EXE para Windows 11 x64"></a>
  <br><br>
  <a href="https://github.com/Ksnnivy333/KSN-TAR/releases/latest/download/ksn-tar-Windows-x64.zip">Versión portátil</a>　·　<a href="https://github.com/Ksnnivy333/KSN-TAR/releases">Novedades</a>　·　<a href="#desinstalar">Desinstalar</a>　·　<a href="https://github.com/Ksnnivy333/KSN-TAR/issues">Informar de un problema</a>
</div>

<br>

![Vista de la barra con aplicaciones, música y estadísticas de tamaños distintos](docs/barra.png)

**ksn-tar** es una barra de tareas de código abierto para Windows 11. Agrupa tus aplicaciones, música y controles del sistema en paneles de cristal. Puedes ajustar cada grupo por separado y hacer que el color siga la animación del fondo de cada monitor.

## Instalar

1. [Descarga ksn-tar-Setup-x64.exe](https://github.com/Ksnnivy333/KSN-TAR/releases/latest/download/ksn-tar-Setup-x64.exe) y ábrelo en Windows 11 x64.
2. Elige el idioma y sigue el asistente. Se instala para tu usuario y puedes añadir un acceso al escritorio.
3. Abre **ksn-tar** desde Inicio. Si quieres probarlo junto a la barra de Windows, desmarca la opción de abrir al terminar y busca **ksn-tar (probar junto a la barra de Windows)** en Inicio.

> [!NOTE]
> El instalador no tiene firma de editor. Windows puede mostrar un aviso. Descárgalo desde este repositorio y comprueba el SHA-256 en los archivos de la publicación si necesitas verificar la descarga.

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

## Actualizar

Al iniciar, la aplicación comprueba si hay una versión estable más reciente en GitHub. Pulsa el aviso para leer las novedades y **Actualizar ahora** para instalar. La descarga se verifica por tamaño y SHA-256 antes de reiniciar.

Puedes desactivar la consulta al inicio en **Ajustes → Acerca de** y usar **Buscar actualización** cuando quieras.

<details>
<summary>Ver los controles de actualización</summary>

![Ajustes de actualización](docs/actualizaciones.png)

</details>

## Desinstalar

Abre **Configuración de Windows → Aplicaciones → Aplicaciones instaladas**. Busca **ksn-tar**, abre el menú **⋯** y elige **Desinstalar**. El asistente retira el programa y sus accesos. Tus preferencias y datos locales se conservan en **%LOCALAPPDATA%\SmoothLocal**.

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
cargo build --locked --profile fast -p smooth-shell
Copy-Item target/fast/ksn-tar.exe ./ksn-tar.exe
$version = ((cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages | Where-Object name -eq 'smooth-shell').version
ISCC.exe "/DAppVersion=$version" installer/ksn-tar.iss
~~~

Para preparar una versión con certificado de editor, consulta la [guía de firma de código](installer/FIRMA.md). El flujo automático actual genera archivos sin firma de editor.

El último paso requiere Inno Setup 6.7.4 en el PATH y genera **ksn-tar-Setup-x64.exe**. El binario portátil se puede usar directamente tras la compilación.

Para publicar, actualiza la versión en Cargo.toml, regenera Cargo.lock con cargo check y escribe las novedades en NOTAS.md. Sube el cambio a main y ejecuta [Publicar ksn-tar](https://github.com/Ksnnivy333/KSN-TAR/actions/workflows/release.yml) o envía la etiqueta vX.Y.Z correspondiente. El flujo compila, prueba la instalación y desinstalación en Windows y publica los archivos de la versión.

</details>

---

**[GPL-3.0-only](LICENSE)** · Proyecto independiente derivado de [Smooth](https://github.com/fursonek/smooth/tree/f8599a83c7216d11eca02cb884f4af203839281f), de Smooth contributors. Modificado el 27 de diciembre de 2026 para personalizar el cristal, la barra, los controles de privacidad, la distribución y el actualizador.
