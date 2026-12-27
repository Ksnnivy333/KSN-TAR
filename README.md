# ksn-tar para Windows 11 x64

Una barra de tareas de cristal con controles de música, aplicaciones y estado del equipo. Elige qué mostrar y ajusta cada apartado en tiempo real. Si usas Wallpaper Engine, cada pantalla puede tomar el color de su propia animación.

![Ejemplo de barra con tamaños independientes](docs/barra.png)

**[Descargar el ZIP de la última versión](https://github.com/Ksnnivy333/KSN-TAR/releases/latest/download/ksn-tar-Windows-x64.zip)** · [Todas las versiones](https://github.com/Ksnnivy333/KSN-TAR/releases)

## Cambiar desde SmoothLocal

Desde la versión 0.7.0 también puedes actualizar con el botón de Acerca de. El archivo SmoothLocal.exe de la publicación sirve para esa transición. El ZIP incluye ksn-tar.exe. Se conserva la carpeta de preferencias anterior. Si utilizabas una regla de cortafuegos para el nombre antiguo, aplica el bloqueo al nuevo ejecutable con el script incluido en el ZIP.

## Origen y licencia

Modificación independiente del 27 de diciembre de 2026 de [Smooth](https://github.com/fursonek/smooth/tree/f8599a83c7216d11eca02cb884f4af203839281f), de Smooth contributors. Licencia GPL-3.0-only incluida en LICENSE. Se incluyen los fuentes modificados. Los cambios se concentran en la red, las acciones externas, la privacidad, las preferencias y la identificación de la copia.

## Uso

1. Extrae toda la carpeta en una ubicación local. Cierra Smooth original si ya lo usas. Ambas versiones comparten el control de la barra de Windows.
2. Prueba **Probar.cmd**. Ejecuta ksn-tar.exe con --try junto a la barra de Windows, sin apropiarse de sus atajos.
3. Sal desde Ajustes → Acerca de → Salir. Para usar la barra completa abre **ksn-tar.exe** sin argumentos. En ese modo puede ocultar la barra de Windows y gestionar atajos. Para salir desde PowerShell usa .\ksn-tar.exe --quit. Si la barra de Windows no reaparece tras un fallo, usa .\ksn-tar.exe --restore.

## Actualizaciones

Al arrancar, ksn-tar consulta la última versión estable de este repositorio en GitHub. Si hay una nueva, aparece un aviso en la barra. Pulsa el aviso para revisar los cambios. La descarga y la instalación requieren que pulses **Actualizar ahora**.

Puedes desactivar **Ajustes → Acerca de → Buscar actualizaciones al iniciar**. La búsqueda manual seguirá disponible. Cuando juegues o tengas activado No molestar, el aviso esperará hasta que termines.

Abre **Ajustes → Acerca de → Buscar actualización**. La consulta manual muestra la última versión estable de este repositorio. El botón **Copiar enlace** permite compartir la versión. Revisa las notas y pulsa **Actualizar ahora** para descargarla. El programa comprueba el tamaño y el SHA-256 indicado por GitHub antes de sustituir el ejecutable y reiniciarse. Se conserva el archivo anterior con extensión .exe.previous. Usa una carpeta en la que puedas escribir. Si tu copia no tiene este botón, descarga el ZIP una primera vez.

![Botón de actualización](docs/actualizaciones.png)

## Privacidad y alcance

- El actualizador consulta GitHub al iniciar si el interruptor está activado y cuando lo solicitas. GitHub y su servicio de descarga reciben la IP y los datos técnicos de la conexión. La app no envía preferencias, imágenes ni telemetría al creador. Las consultas de meteorología, contribuciones, calendarios y cuotas remotas siguen desactivadas. La búsqueda de Inicio es local. Se filtran enlaces web y rutas UNC directas en el lanzador.
- Se conservan el motor gráfico, los temas y las animaciones. Cambian el nombre, las opciones de servicios remotos y algunos controles. Red y Bluetooth muestran estado local y abren los ajustes del sistema. Para calendarios y cuotas personalizadas usa rutas absolutas locales de archivos .ics y JSON.
- Los datos de usuario se guardan por defecto en %LOCALAPPDATA%\SmoothLocal. Revisa las preferencias de historial del portapapeles, capturas, notificaciones, tiempo de pantalla y lectura de cuotas locales si compartes el equipo. La aplicación marca sus escrituras de portapapeles con CanUploadToCloudClipboard a cero.
- Windows, proveedores de almacenamiento sincronizado, accesos directos y programas que abras pueden tener actividad de red propia. Usa archivos locales fuera de carpetas sincronizadas. Esta versión no aísla Windows ni los procesos de terceros.

## Bloqueo adicional opcional

El bloqueo también impide consultar y descargar actualizaciones. Con la carpeta en su ubicación definitiva, abre PowerShell como administrador en ella y ejecuta **.\Bloquear-red.ps1**. La regla bloquea la salida del ejecutable portátil en esa ruta con el Firewall de Windows activo. Para retirarla ejecuta **.\Bloquear-red.ps1 -Quitar**. Si mueves la carpeta, quita y vuelve a crear la regla. No cubre una copia instalada en otra ruta, otros procesos ni servicios de Windows.

## Compilación

Rust estable desde 1.90, Windows x64 y herramientas de enlace de Visual Studio o MinGW. Ejecuta **cargo build --locked --profile fast** y copia target\fast\ksn-tar.exe a tu carpeta de uso. Cargo puede descargar dependencias al compilar. Con las dependencias en caché puedes añadir --offline.

## Actualización de cristal y barra de tareas

Con la barra inferior de tamaño normal y la reserva de espacio activada, ksn-tar aprovecha la franja de Windows de 48 unidades a escala del 100 %. Si falta espacio, solicita una reserva por monitor. No modifica la resolución.

Con los efectos de transparencia de Windows desactivados, el modo de cristal en vivo usa el fondo desenfocado de cada monitor con una capa translúcida. El modo sólido sigue disponible y el control de tinte regula la intensidad del color.

La aplicación espera a que el proceso de recuperación esté listo antes de ocultar la barra. El cierre normal y la terminación del proceso principal devuelven las barras de Windows. Si terminan los dos procesos a la vez, abre Restaurar-barra.cmd. Este acceso pide salir a ksn-tar y fuerza la barra de Windows visible, desactivando su ocultación automática. Para el cierre habitual utiliza Salir.

## Controles de cristal en tiempo real

Abre Ajustes → Apariencia → Cristal y selecciona En vivo o Fondo de pantalla. Arrastra los controles para cambiar la transparencia del cristal, el oscurecimiento y el desenfoque en todos los monitores. Los porcentajes se guardan automáticamente. Restablecer devuelve esos tres valores a 30 %, 18 % y 55 %, los reflejos a 70 % y el brillo de los bordes a 74 %. También desactiva el subcolor. Elige un color en Subcolor del cristal para mostrar el control de intensidad. Pulsa Desactivado para volver al cristal neutro. El cristal usa reflejos blancos y sombras neutras. El acento de los controles no tiñe el cristal. Sólido oculta los controles sin borrar los valores.



Al pulsar Windows, Inicio se abre desde el grupo de aplicaciones. Con paneles flotantes se sitúa sobre el botón Inicio.

## Apartados visibles

En Ajustes → Barra puedes ocultar y volver a mostrar las secciones sin perder su posición. Si ocultas todos los apartados, se recupera la barra de Windows. Vuelve a abrir ksn-tar.exe para mostrar los ajustes de la copia en ejecución.

Música compacta reduce el ancho de la cápsula al 50 % mientras muestra una canción. Pasa el puntero por encima para consultar el título y el artista. Música en la barra oculta solo la información musical y conserva los avisos. Ajustes → Panel de inicio permite elegir qué secciones aparecen al desplegar la cápsula.

## Tamaños por apartado

En Ajustes → Barra → Apartados visibles, arrastra el deslizador de cada apartado para cambiar su tamaño entre el 50 % y el 150 %. Pulsa el porcentaje para volver al 100 % o usa Restablecer tamaños. Música en la barra tiene su propia escala que se aplica después del modo compacto. Las preferencias se guardan automáticamente. Al ampliar la barra puede reservarse más espacio para las ventanas. En monitores estrechos la barra adapta el contenido al espacio disponible.

## Wallpaper Engine

En Ajustes → Apariencia → Cristal, activa Wallpaper Engine con fondo En vivo o Fondo de pantalla. ksn-tar toma una muestra del fondo animado de cada pantalla cada 250 ms y suaviza las transiciones. El indicador muestra cuántas pantallas reciben color en vivo. Un aro identifica los colores dinámicos. Cuando falta un fondo animado compatible, se utiliza la imagen de Windows de esa pantalla. Si Wallpaper Engine pausa la animación, también se estabiliza el color.

La lectura se limita a las superficies de Wallpaper Engine. Las muestras se procesan en memoria en el equipo. Ajusta la intensidad del subcolor para graduar el efecto o desactívalo para recuperar el ajuste manual.


## Cómo publicar otra versión

Para responsables del repositorio. Cambia la versión del espacio de trabajo en Cargo.toml, ejecuta cargo check para renovar Cargo.lock y actualiza NOTAS.md. Sube esos cambios a main. En GitHub, abre Actions → Publicar ksn-tar → Run workflow y selecciona main. También se puede enviar una etiqueta vX.Y.Z correspondiente a la versión. El flujo prueba y compila el código y publica el ZIP y ksn-tar.exe. Usa un número nuevo en cada publicación. Los usuarios no necesitan una cuenta de GitHub.
