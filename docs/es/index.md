---
title: ARGVUS Files
description: Explore, abra y cambie archivos y carpetas, elija archivos para las aplicaciones y dé a las carpetas sus propios colores.
---

# ARGVUS Files

ARGVUS Files es el gestor de archivos del escritorio ARGVUS. También ofrece el selector de archivos, la ventana que las aplicaciones muestran cuando abren o guardan un archivo. Ambos funcionan solo en su equipo.

ARGVUS Files es un proyecto independiente. Funciona sin el escritorio ARGVUS. Con el paquete `argvus`, usa el tema y el idioma de ARGVUS, y `argvus files` lo inicia.

El paquete tiene dos programas:

- **El gestor de archivos**, `argvus-files`. Cada inicio abre su propia ventana.
- **El selector de archivos**, `xdg-desktop-portal-argvus`. Usted no lo inicia. Una aplicación lo inicia cuando pide un archivo.

## Iniciar el gestor de archivos

Abra **ARGVUS Files** desde el menú de aplicaciones, o ejecute uno de estos comandos en una terminal:

```bash
argvus-files                      # la carpeta personal
argvus files                      # lo mismo, con el paquete argvus
```

Otras opciones están en [Línea de comandos](#línea-de-comandos).

## La ventana

- **Lista lateral**: en este orden, **Recientes**, **Carpeta personal**, las carpetas habituales que existan (**Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**), **Papelera**, luego el encabezado **Favoritos** y el encabezado **Dispositivos**. **Sistema de archivos** es la primera entrada en **Dispositivos**, seguida de los volúmenes montados. Pulse `F9` (**Lista lateral**) para mostrar u ocultar la lista.
- **Favoritos**: `Ctrl+D` (**Añadir o quitar de favoritos**) actúa sobre la carpeta seleccionada, o sobre la carpeta abierta cuando no hay una única carpeta seleccionada. Los favoritos se comparten con las aplicaciones GTK.
- **Barra de ruta**: `Alt+Left` y `Alt+Right` vuelven y avanzan, `Alt+Up` va a la **Carpeta superior**, y `Alt+Home` va a la carpeta personal.
- **Pestañas**: `Ctrl+T` (**Pestaña nueva**), `Ctrl+W` (**Cerrar la pestaña**), `Ctrl+Shift+T` (**Reabrir la pestaña cerrada**). `Ctrl+Tab` y `Ctrl+Page_Down` van a la pestaña siguiente, `Ctrl+Shift+Tab` y `Ctrl+Page_Up` a la anterior.
- **Dos paneles**: `F3` (**Dos paneles**) divide la ventana, y `F6` (**Otro panel**) cambia entre los paneles. `Shift+F5` y `Shift+F6` copian o mueven los archivos seleccionados al otro panel.
- **Línea de estado**: muestra **Elementos: {count}**, **Seleccionados: {count}** y el espacio libre del disco.

### Lista, cuadrícula, orden y zoom

- `Ctrl+G` alterna entre la lista y la cuadrícula.
- La lista tiene las columnas **Nombre**, **Tamaño**, **Tipo** y **Modificado**. Una búsqueda añade **Ubicación**. Haga clic en el encabezado de una columna para ordenar por ella.
- La vista tiene cinco tamaños de zoom. `Ctrl+Plus` (**Más grande**), `Ctrl+Minus` (**Más pequeño**) y `Ctrl+0` (**Tamaño normal**) lo cambian.
- `Ctrl+H` (**Archivos ocultos**) muestra u oculta los archivos ocultos. **Carpetas primero** es un interruptor del menú de la ventana.

### Menú de la ventana, menú contextual y lista de comandos

El menú de la ventana tiene **Pestaña nueva**, **Ventana nueva**, **Carpeta nueva**, **Archivo nuevo**, **Deshacer**, **Rehacer**, los cambios de vista, los elementos de zoom, **Color de todas las carpetas**, **Abrir un terminal aquí**, **Comandos y atajos** y **Acerca de**. El interruptor **Reabrir las últimas pestañas** también está ahí.

Haga clic derecho en un archivo o carpeta, o pulse `Menu` o `Shift+F10`, para abrir el menú contextual. Muestra los comandos que corresponden a la selección. Una carpeta muestra **Abrir en una pestaña nueva**, **Abrir en una ventana nueva** y **Color de esta carpeta**. Un elemento de la papelera muestra **Restaurar**, **Eliminar permanentemente** y **Propiedades**.

Pulse `F1` o `Ctrl+Shift+P` para la lista de comandos. Escriba para filtrarla, `Enter` ejecuta el comando seleccionado, y `Down` pasa de la búsqueda a la lista.

## Abrir, previsualizar e inspeccionar

- **Abrir**: `Enter` abre los elementos seleccionados. `Ctrl+Enter` abre una carpeta en una pestaña nueva, y `Shift+Enter` en una ventana nueva.
- **Abrir con**: `Ctrl+O`. Elija una aplicación de la lista de aplicaciones para este tipo de archivo.
- **Abrir un terminal aquí**: `F4`. ARGVUS Files usa la primera terminal que encuentre, en este orden: `argvus terminal`, `xdg-terminal-exec`, `kitty`, `foot`, `alacritty`, `ghostty`, `wezterm`, `gnome-terminal`, `konsole` y `xterm`.
- **Vista previa**: seleccione un archivo y pulse `Space`. Un archivo de texto muestra sus primeros 128 KiB. Una carpeta muestra su número de archivos, su número de carpetas y su tamaño.
- **Propiedades**: pulse `Alt+Enter`. La página muestra los datos y las fechas del elemento. Para un archivo muestra también **Propietario y grupo** y **Permisos**, divididos en **Leer**, **Escribir** y **Ejecutar** para **Propietario**, **Grupo** y **Otros**. Pulse **Calcular** para obtener la suma **SHA-256**.

### Búsqueda y ruta escrita

- `Ctrl+F` busca en la carpeta abierta. `Ctrl+Shift+F` busca en la carpeta y en sus subcarpetas.
- Una búsqueda muestra como máximo 5000 archivos. Escriba más del nombre cuando indique que hay demasiados resultados.
- `Ctrl+L` escribe una ruta. Con la lista enfocada, `/` o `~` también inician una ruta.

## Crear, renombrar y copiar

- **Carpeta nueva**: `Ctrl+Shift+N`, y después el **Nombre de la carpeta:**. **Archivo nuevo**: `Ctrl+Alt+N`, y después el **Nombre del archivo:**.
- Un nombre que no se puede usar muestra **Este nombre no se puede usar**. Un nombre ya ocupado muestra **Este nombre ya está en uso**.
- **Cambiar el nombre**: `F2`. Para un archivo, escriba el **Nombre nuevo:**.

### Renombrar varios archivos

Seleccione varios archivos y pulse `F2`. La página tiene tres campos:

- **Buscar**: el texto que se busca en cada nombre.
- **Reemplazar por**: el texto que lo sustituye.
- **Nombre nuevo**: una plantilla. `{name}` es el nombre antiguo sin la extensión, y `{n}` es el número del archivo, desde 1. Repita la `n` para completar con ceros: `{nnn}` da `001`.

La extensión se conserva. La página muestra el nombre nuevo de cada archivo antes de aplicarlo. Un nombre que no se puede usar, o que dos archivos compartirían, se rechaza y no se aplica.

### Copiar, cortar, pegar y enlaces

- **Copiar** `Ctrl+C`, **Cortar** `Ctrl+X`, **Pegar** `Ctrl+V`.
- **Pegar como enlace**: `Ctrl+Shift+V`. **Duplicar**: `Ctrl+Shift+D`. **Copiar la ruta**: `Ctrl+Shift+C`.
- El portapapeles usa los formatos de los gestores de archivos GNOME y KDE.

### Conflictos de nombres

Cuando la carpeta de destino ya tiene un archivo con el mismo nombre, la página **«{name}» ya existe en esta carpeta** ofrece **Reemplazar**, **Omitir**, **Conservar ambos** (el archivo nuevo recibe un nombre como `name (1)`) y **Cancelar**. Cuando una carpeta tiene el mismo nombre, la opción es **Unir**, que combina las dos. Marque **Hacer lo mismo con los siguientes** para usar la respuesta en los demás.

## Operaciones, errores y la cola

Las copias, los traslados, las eliminaciones y trabajos similares se ejecutan uno tras otro en una cola. Cada uno tiene una fila con su progreso y un botón para cancelarlo.

Al cerrar una ventana con trabajo sin terminar, primero aparece la pregunta **Operaciones sin terminar: {count}. ¿Detenerlas y cerrar la ventana?**.

Un archivo que falla muestra un mensaje breve con el motivo, como **No hay espacio suficiente** o **No tiene permiso**. Varios archivos con fallos abren la página **Archivos con problemas**, que enumera cada archivo y su motivo.

## Papelera

- **Mover a la papelera**: `Delete`. Los archivos permanecen en la papelera hasta que la vacíe.
- **Papelera** en la lista lateral muestra la papelera. Seleccione un elemento y elija **Restaurar** para devolverlo a su lugar.
- **Vaciar la papelera** pregunta antes: **¿Eliminar permanentemente los elementos de la papelera ({count})? No se puede deshacer.**
- **Eliminar permanentemente**: `Shift+Delete`. Antes pregunta **¿Eliminar «{name}» permanentemente? No se puede deshacer.**.

## Deshacer y rehacer

- `Ctrl+Z` (**Deshacer**) y `Ctrl+Shift+Z` o `Ctrl+Y` (**Rehacer**). El historial guarda 100 pasos mientras la ventana esté abierta.
- Deshacer un traslado o un cambio de nombre devuelve los archivos. Deshacer una copia, un enlace, una compresión o una extracción mueve los archivos nuevos a la papelera. Deshacer un envío a la papelera los restaura.
- Una eliminación permanente y **Vaciar la papelera** no se pueden deshacer.

## Comprimir y extraer

- **Comprimir**: `Ctrl+Alt+C`, para archivos de una misma carpeta. Escriba el **Nombre del archivo comprimido:**. El nombre debe terminar en `zip`, `tar.zst`, `tar.gz`, `tar.xz` o `7z`. No está disponible en una búsqueda en las subcarpetas.
- **Extraer aquí**: `Ctrl+Alt+E`. Está disponible cuando todos los archivos seleccionados son comprimidos. ARGVUS Files lee los archivos comprimidos con `bsdtar` (de `libarchive`). Un comprimido con un único elemento coloca ese elemento en la carpeta. Los demás se extraen en una carpeta con el nombre del comprimido. Un nombre ya ocupado recibe un número, como `name (1)`.

## Iconos

ARGVUS Files tiene dibujos propios, guardados en `/usr/share/argvus/files/icons/` en tres conjuntos:

- Dibujos a color **dark** y **light**. Un fondo de tema claro usa el conjunto light, y un fondo de tema oscuro usa el conjunto dark.
- Dibujos **symbolic** para la lista lateral y los botones. La lista lateral los dibuja en el color de acento del tema, y los botones en el color del texto. Ambos siguen al tema.

Las carpetas reciben un dibujo según su nombre:

- Su carpeta personal tiene dibujo propio, y también **Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**, **Templates** y **Public**, en el idioma de su sistema.
- Los nombres habituales tienen dibujo propio. `Projects` muestra `folder-projects`, `.git` muestra `folder-git`, `Scripts` o `bin` muestran `folder-scripts`, `Notes` muestra `folder-notes`, y `Backups` muestra `folder-backup`.
- Una carpeta que no puede leer muestra un candado. Un enlace simbólico a una carpeta y una carpeta oculta tienen dibujos propios. Cualquier otra carpeta muestra el dibujo sencillo de carpeta.

Los archivos reciben el dibujo de su tipo. Un PDF, un comprimido, un archivo de código fuente o una fuente tiene dibujo propio, y también un enlace simbólico roto.

Cuando falta un dibujo, ARGVUS Files usa el icono del tema de iconos del sistema. Las imágenes muestran una miniatura.

## Colores de carpetas

Un color de carpeta cambia solo el dibujo de la carpeta. Otros programas no lo ven.

### Dar color a una o varias carpetas

1. Seleccione las carpetas. Haga clic derecho en ellas, o pulse `F1` y busque el comando. Elija **Color de esta carpeta**.
2. En la página de colores, el color actual aparece seleccionado. Elija un color, y las carpetas cambian de inmediato.

### Dar color a todas las carpetas

Abra el menú de la ventana y elija **Color de todas las carpetas**, o encuéntrelo con `F1`. La página es la misma. Se aplica a cada carpeta que no tenga color propio.

### La página de colores

La página ofrece **Predeterminado**, **Color del tema** (el acento de su tema ARGVUS), **Azul**, **Cian**, **Verde**, **Amarillo**, **Naranja**, **Rojo**, **Rosa**, **Morado**, **Marrón** y **Gris**. **Predeterminado** quita la elección.

Muévase entre los colores con las teclas de flecha y pulse `Enter`, o haga clic en un color. La página se cierra al elegir.

La indicación de **Color de esta carpeta** dice **Solo para las carpetas seleccionadas. Predeterminado sigue el color de todas las carpetas.** La indicación de **Color de todas las carpetas** dice **Para todas las carpetas sin color propio. Predeterminado da a cada tipo de carpeta su color.**

### Qué color gana

Una carpeta muestra el primero de estos que esté definido:

1. Su color propio.
2. El color de todas las carpetas.
3. Su color dibujado.

### Qué pasa con un color

- **Renombrar o mover** en ARGVUS Files: el color va con la carpeta y con las carpetas que contiene.
- **Deshacer** un cambio de nombre o un traslado: el color también vuelve.
- **Mover a la papelera**: el color se conserva, y vuelve cuando la carpeta se restaura.
- **Eliminar permanentemente**: el color se elimina.
- **Copiar**: la copia no recibe el color.
- **Otro programa** mueve o renombra la carpeta: el color se queda con la ruta antigua, y la carpeta muestra el color de todas las carpetas o su color dibujado.

Los colores se guardan en `$XDG_STATE_HOME/argvus/files/folder-colors.toml` (por defecto, `~/.local/state/argvus/files/folder-colors.toml`). Las otras ventanas abiertas muestran un cambio cuando se vuelven a abrir. El selector de archivos usa los mismos colores.

## Selector de archivos

Las aplicaciones abren el selector cuando piden un archivo a través del portal. Usted no lo inicia a mano.

- **Abrir** uno o varios archivos o una carpeta, o **guardar** un archivo con un **Nombre:**, o varios archivos a la vez.
- La lista **Mostrar:** tiene los filtros, por patrón o por tipo. La aplicación puede añadir casillas y menús debajo de la lista.
- **Abrir en solo lectura** aparece al abrir archivos.
- Guardar sobre un nombre ya ocupado pregunta **«{name}» ya existe. ¿Reemplazarlo?** con **Reemplazar** y **Cancelar**. Guardar varios archivos da un número a un nombre ya ocupado, como `name (1)`.
- El selector muestra los lugares del gestor de archivos, salvo la **Papelera** y los volúmenes que no están montados. Tiene la misma búsqueda, las mismas vistas, los mismos archivos ocultos, la misma ordenación, los mismos iconos y los mismos colores de carpeta.

| Tecla | Acción |
|---|---|
| `Ctrl+Enter` | Elegir los archivos seleccionados |
| `Escape` | Cerrar primero la pregunta o la ruta, luego borrar la búsqueda, luego cerrar el selector |
| `Ctrl+L` | Escribir una ruta |
| `Ctrl+F` | Buscar en la carpeta |
| `Ctrl+H` | Mostrar u ocultar los archivos ocultos |
| `Ctrl+G` | Cambiar entre lista y cuadrícula |
| `Ctrl+Shift+N` | Carpeta nueva |
| `Alt+Up`, `Alt+Left`, `Alt+Right`, `Alt+Home` | Carpeta superior, atrás, adelante, carpeta personal |
| `Backspace` | Carpeta superior, con la lista enfocada |
| `/`, `~` | Escribir una ruta, con la lista enfocada |
| `F5` | Volver a leer la carpeta |
| `Down` | Salir de la búsqueda a la lista de archivos |

### Hacer que el selector de ARGVUS sea el que usan las aplicaciones

El escritorio ARGVUS prefiere este selector, con GTK como alternativa:

```text
org.freedesktop.impl.portal.FileChooser=argvus;gtk
```

Para volver al selector GTK, cree `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Reemplaza el archivo del sistema, así que debe contener la configuración completa:

```ini
[preferred]
default=hyprland;gtk
org.freedesktop.impl.portal.FileChooser=gtk
```

Después ejecute `systemctl --user restart xdg-desktop-portal`.

## Gestor de archivos predeterminado

1. Abra el **Centro de control** y después **Aplicaciones predeterminadas**.
2. Elija la categoría **Gestor de archivos**.
3. Seleccione **ARGVUS Files**.

La categoría enumera primero **superfile**. ARGVUS Files no registra `org.freedesktop.FileManager1`, así que las aplicaciones no pueden pedirle que muestre un archivo. Para eso, use `argvus-files --select FILE`.

## Línea de comandos

```bash
argvus-files [PATH]...
argvus-files --select FILE
argvus-files --split DIR1 DIR2
argvus-files --completions zsh
```

| Opción | Acción |
|---|---|
| `PATH` | Una carpeta, un archivo o una dirección como `trash:///` o `sftp://host/`. Cada uno se abre en una pestaña |
| `-s`, `--select` | Abre la carpeta de cada ruta con el archivo elegido |
| `--split` | Abre las dos primeras carpetas una al lado de la otra |
| `--completions SHELL` | Imprime el script de autocompletado de un shell |
| `-h`, `--help` | Muestra la ayuda |
| `-V`, `--version` | Muestra la versión |

Sin ruta, se abre la carpeta personal o, cuando **Reabrir las últimas pestañas** está activo, las carpetas de la última ventana que aún existan. Una ruta que no es un archivo existente se abre como carpeta.

El programa del selector solo acepta `-h` y `-V`: `/usr/lib/xdg-desktop-portal-argvus --help`.

## Atajos de teclado

La primera tecla de cada fila es la que muestran los menús. Las teclas que actúan sobre archivos no hacen nada mientras un campo de texto tenga el teclado.

### Abrir y ver

| Tecla | Acción |
|---|---|
| `Enter` | Abrir los elementos seleccionados |
| `Ctrl+Enter` | Abrir en una pestaña nueva |
| `Shift+Enter` | Abrir en una ventana nueva |
| `Ctrl+O` | Abrir con |
| `Space` | Vista previa |
| `Alt+Enter` | Propiedades |
| `F4` | Abrir un terminal aquí |
| `F1`, `Ctrl+Shift+P` | Comandos y atajos |
| `Ctrl+H` | Archivos ocultos |
| `Ctrl+G` | Lista o cuadrícula |
| `Ctrl+Plus`, `Ctrl+=`, `Ctrl+KP_Add` | Más grande |
| `Ctrl+Minus`, `Ctrl+KP_Subtract` | Más pequeño |
| `Ctrl+0`, `Ctrl+KP_0` | Tamaño normal |
| `F9` | Lista lateral |
| `F5`, `Ctrl+R` | Actualizar |

### Moverse

| Tecla | Acción |
|---|---|
| `Alt+Left`, `Alt+Right` | Atrás, adelante |
| `Alt+Up` | Carpeta superior |
| `Alt+Home` | Carpeta personal |
| `Ctrl+L` | Escribir la ruta |
| `Ctrl+F` | Buscar en la carpeta |
| `Ctrl+Shift+F` | Buscar en las subcarpetas |
| `Backspace` | Carpeta superior, con la lista enfocada |
| `/`, `~` | Iniciar una ruta, con la lista enfocada |

### Pestañas, ventanas y paneles

| Tecla | Acción |
|---|---|
| `Ctrl+T` | Pestaña nueva |
| `Ctrl+W` | Cerrar la pestaña |
| `Ctrl+Shift+T` | Reabrir la pestaña cerrada |
| `Ctrl+Tab`, `Ctrl+Page_Down` | Pestaña siguiente |
| `Ctrl+Shift+Tab`, `Ctrl+Page_Up` | Pestaña anterior |
| `Ctrl+N` | Ventana nueva |
| `F3` | Dos paneles |
| `F6` | Otro panel |
| `Shift+F5` | Copiar al otro panel |
| `Shift+F6` | Mover al otro panel |
| `Ctrl+Q` | Cerrar la ventana |

### Crear y cambiar archivos

| Tecla | Acción |
|---|---|
| `Ctrl+Shift+N` | Carpeta nueva |
| `Ctrl+Alt+N` | Archivo nuevo |
| `F2` | Cambiar el nombre |
| `Ctrl+X`, `Ctrl+C`, `Ctrl+V` | Cortar, copiar, pegar |
| `Ctrl+Shift+V` | Pegar como enlace |
| `Ctrl+Shift+D` | Duplicar |
| `Ctrl+Shift+C` | Copiar la ruta |
| `Ctrl+D` | Añadir o quitar de favoritos |
| `Delete`, `KP_Delete` | Mover a la papelera |
| `Shift+Delete`, `Shift+KP_Delete` | Eliminar permanentemente |
| `Ctrl+Alt+C` | Comprimir |
| `Ctrl+Alt+E` | Extraer aquí |
| `Ctrl+Z` | Deshacer |
| `Ctrl+Shift+Z`, `Ctrl+Y` | Rehacer |
| `Ctrl+A`, `Ctrl+Shift+A`, `Ctrl+I` | Seleccionar todo, quitar la selección, invertir la selección |
| `Menu`, `Shift+F10` | Menú contextual |

`Escape` cierra lo que esté abierto, en este orden: una pregunta, una página, la ruta o la búsqueda, el mensaje y, por último, la selección. Nunca cierra la ventana.

## Dónde se guardan los datos

```text
$XDG_STATE_HOME/argvus/files/manager.toml        (por defecto: ~/.local/state/argvus/files/manager.toml)
$XDG_STATE_HOME/argvus/files/chooser.toml        (por defecto: ~/.local/state/argvus/files/chooser.toml)
$XDG_STATE_HOME/argvus/files/folder-colors.toml  (por defecto: ~/.local/state/argvus/files/folder-colors.toml)
$XDG_CONFIG_HOME/gtk-3.0/bookmarks               (por defecto: ~/.config/gtk-3.0/bookmarks)
```

- `manager.toml` guarda la vista, los archivos ocultos, las carpetas primero, el zoom, la lista lateral, el orden, las carpetas de las últimas pestañas y **Reabrir las últimas pestañas**.
- `chooser.toml` guarda la vista del selector, los archivos ocultos, el orden y la última carpeta.
- `folder-colors.toml` guarda los colores de las carpetas.
- `gtk-3.0/bookmarks` guarda los favoritos.

El tamaño de la ventana no se guarda, porque lo decide el compositor.

## Dependencias

Obligatorias: `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme`, `libarchive`, `pango` y `xdg-desktop-portal`.

Opcionales: `argvus` (el tema y el idioma de ARGVUS, y `argvus files`) y `gvfs` (la papelera, los dispositivos y los lugares de red).

## Límites

- El historial de deshacer tiene 100 pasos y se mantiene solo mientras la ventana esté abierta.
- Una búsqueda muestra como máximo 5000 archivos. Una vista previa de texto muestra los primeros 128 KiB.
- Una eliminación permanente no se puede deshacer.
- Las aplicaciones que no usan el portal mantienen su propio cuadro de diálogo de archivos.

## Solución de problemas

- **Faltan la papelera, los dispositivos o los lugares de red**: instale `gvfs`. Sin él, la papelera muestra **No se puede leer la papelera**, y estos lugares muestran **Los archivos de este lugar no están disponibles sin la carpeta de GVfs**.
- **Mover a la papelera muestra "Este lugar no tiene papelera. No se eliminó nada."**: instale `gvfs`.
- **Abrir un terminal aquí muestra "No se pudo abrir un terminal"**: ninguna de las terminales de la lista está instalada. Instale una, como `kitty` o `foot`.
- **Abrir muestra "Ninguna aplicación abre: {name}"**: no hay aplicación definida para este tipo de archivo. Use **Abrir con**.
- **Una carpeta muestra "La carpeta de este archivo no existe"**: el archivo se movió o se eliminó.
- **Un cambio muestra "No puede escribir aquí" o "El disco es de solo lectura"**: revise los permisos de la carpeta, o del disco.
- **Una aplicación muestra su propio cuadro de diálogo**: no usa el portal, así que no usa el selector de ARGVUS. Compruebe que `xdg-desktop-portal` se está ejecutando.
- **GTK se abre en lugar del selector de ARGVUS**: revise `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Cuando existe, reemplaza la configuración del sistema.
- **Una carpeta perdió su color después de que otro programa la moviera**: el color se queda con la ruta antigua. Elija el color de nuevo.
