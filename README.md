# Kyanote

Un clon de Obsidian **local-first** para escritorio, construido con [Rune](https://github.com/anomalyco/rune).

> *Kyanita* (cianita, el mineral azul) + *notes* → **Kyanote**. Tus notas, en cristal.

Un vault es una carpeta normal de archivos Markdown. Sin cuenta, sin base de datos propietaria y
sin nube obligatoria: si borrás la app, tus notas siguen ahí.

## Qué funciona hoy

- **Multi-vault**: sección **Vaults** al pie del sidebar con los vaults cargados, botón `+`
  para agregar otra carpeta y `×` para quitarlos del listado (sin borrar archivos). También hay
  un selector modal haciendo clic en el nombre del vault. Cada vault recuerda su última nota,
  pines y colores.
- Árbol de archivos con carpetas plegables, iconos, selección y refresco.
- **Pestañas** con buffers propios, cierre individual, reordenar desde el menú contextual y
  `＋` para una nota nueva.
- Crear, eliminar, **renombrar y mover** notas. Al renombrar se reescriben los `[[enlaces]]`
  del vault para que nada quede roto.
- **Menú contextual** (clic derecho) en notas, carpetas y vault: abrir en pestaña/ventana nueva,
  renombrar, eliminar, copiar ruta y mostrar en el explorador.
- **Imágenes locales y remotas** en la vista previa: `![[foto.png]]`, `![alt](ruta/foto.png)` y
  `![remota](https://…)`. Las locales se resuelven junto a la nota o en cualquier carpeta del vault;
  las remotas se descargan en el worker con timeout y límite de tamaño.
- Editor Markdown con **autoguardado**, **resaltado de sintaxis** por color y tres modos:
  **Fuente**, **Híbrido** y **Vista previa**.
- **Números de línea** (toggle en Ajustes, visibles en modo **Fuente**), **ajuste de línea** y
  **ancho de lectura** para bloques largos; el acento de color también pinta títulos, enlaces y
  citas en la vista previa. El modo del editor se recuerda entre sesiones.
- **Tamaño de fuente rápido**: `⌘/Ctrl + scroll` sobre el editor.
- **Microanimaciones** con springs de Rune: hover y estados de botones, switches deslizantes,
  menús/popovers con scale + fade, diálogos y transición suave de tema/acento. Se respeta
  **Reduce Motion** del sistema.
- **Modo Híbrido**: cada bloque se ve como preview; hacés clic en uno y solo ese bloque se
  convierte en editor. Las tablas se editan en una **grilla de celdas**, no en pipes.
- **Toolbar de edición** en modo fuente: negrita, cursiva, títulos, listas, cita, código,
  Mermaid, callout, enlaces, imagen, tabla, separador, propiedades, deshacer/rehacer y quitar
  formato. Los formatos en línea son **toggle**: pulsar dos veces negrita, cursiva, subrayado,
  tachado o código vuelve a dejar el texto como estaba.
- **Autocompletado de `[[`**: al escribir un enlace aparece una lista de notas; Enter/Tab inserta
  y las flechas navegan.
- `[[wikilinks]]` con navegación, creación de notas faltantes y panel de **backlinks**.
- **Task lists interactivas** en la vista previa: tildar `- [ ]` actualiza el Markdown.
- **Copiar código** desde cada bloque de código de la vista previa.
- **Diagramas Mermaid nativos** con `rune-mermaid` (flowchart, sequence, state, class, ER,
  gantt, pie, mindmap, timeline, git graph y más). La elección es deliberada: Rune ya trae el
  renderer nativo, así que no hace falta Pele ni un motor JavaScript embebido.
- **Quick switcher** difuso (`⌘O` / `Ctrl+O`), incluso para crear una nota nueva escribiendo su nombre.
- **Búsqueda full-text** con extractos (`⌘⇧F`) y búsqueda por `#etiqueta`.
- **Command palette** (`⌘P`) con todos los comandos y sus atajos.
- **Historial atrás/adelante** (`⌘[` / `⌘]`) y flechas en la barra superior.
- **Nota diaria** (`⌘⇧D`) con plantilla `Plantillas/Diaria.md` o `Templates/Daily.md`.
- **Propiedades/frontmatter**: panel de campos y editor YAML (`Editar propiedades`).
- **Grafo local y global** con nodos clicables.
- **Drag & drop** de imágenes/adjuntos: se copian a `Adjuntos/` y se inserta el enlace.
- **Formateador JSON** (`⌘⇧J`) sobre la nota o la selección.
- **Exportar** la nota desde el botón **⋯** de la esquina superior derecha: **PDF** (maquetado
  para imprenta, con imágenes locales), **Markdown** (el `.md` tal cual) y **HTML** con estilos.
  También están en la command palette.
- **Etiquetas** inline en las notas, con panel de etiquetas de la nota actual.
- **Fijar** notas y carpetas: quedan primeras en el árbol y muestran un pin.
- **Color de icono** por nota/carpeta desde el menú contextual (se guarda por vault).
- Ajustes (`⌘,`): idioma, tema, color de acento, **selector de fuentes del sistema** para el
  editor, tamaño de texto, números de línea, ajuste de línea y ancho de lectura.
- Icono de aplicación: cristal facetado (`assets/kyanote-crystal-icon.png`, versión cuadrada
  del cristal). La gema cuadrada queda como asset alternativo.
- **File watcher**: los cambios externos (otro editor, Git) refrescan el árbol y los enlaces.
- Iconografía oficial de [Lucide](https://lucide.dev) vía `lucide-static-svg` (MIT/ISC).
- **Modo híbrido** por bloques y **editor de tablas** con `pulldown-cmark` para partir bloques
  y un parser propio de GFM para la grilla.
- Resaltado del editor con el lexer **Markdown integrado de Rune** (`rune-kit::syntax`), que usa
  Pierre's Highlights (80 lenguajes) y se aplica como marcas de color del `TextEdit`.
- La vista previa aprovecha `Markdown` de Rune con selección de texto, copiar fuente, menú de
  imagen (guardar/copiar), tablas GFM, **task lists interactivas**, bloques de código con botón
  de copiar, diff fences y Mermaid nativo.
- **Internacionalización** español/inglés. Al arrancar toma el idioma del sistema; se puede forzar
  desde Ajustes.
- Tema claro/oscuro/sistema, seis acentos, panel lateral y derecho redimensionables.
- Persistencia de vault reciente, última nota, tema, idioma, acento, fuente, tamaño, anchos y
  paneles visibles.
- **Paneles ocultables** desde la barra superior o `⌘B` / `⌘⇧B`.

## Atajos

| Atajo | Acción |
| --- | --- |
| `⌘O` / `Ctrl+O` | Quick switcher |
| `⌘⇧F` / `Ctrl+Shift+F` | Buscar en todo el vault |
| `⌘N` / `Ctrl+N` | Nueva nota (en una pestaña nueva) |
| `⌘T` / `Ctrl+T` | Nueva pestaña |
| `⌘W` / `Ctrl+W` | Cerrar pestaña |
| `⌘S` / `Ctrl+S` | Guardar ahora |
| `⌘P` / `Ctrl+P` | Command palette |
| `⌘⇧D` / `Ctrl+Shift+D` | Nota diaria |
| `⌘[` / `⌘]` | Atrás / adelante |
| `⌘⇧J` / `Ctrl+Shift+J` | Formatear JSON |
| Clic en el nombre del vault | Cambiar / quitar vaults |
| Clic en el icono de la app | Enfoca la instancia existente |
| `⌘E` / `Ctrl+E` | Ciclar Fuente → Híbrido → Preview |
| `⌘B` / `Ctrl+B` | Mostrar/ocultar panel derecho |
| `⌘⇧B` / `Ctrl+Shift+B` | Mostrar/ocultar sidebar |
| `⌘R` / `Ctrl+R` | Releer el vault |
| `⌘,` / `Ctrl+,` | Ajustes |

## Desarrollar

```sh
rune dev
```

`src/view.rs` y `src/ui/**/*.rs` se parchean en caliente. Cambios de estado, firmas o módulos
nuevos disparan rebuild y relanzamiento.

## Verificar

```sh
rune check
cargo test
./scripts/test-e2e.sh
cargo clippy --all-targets
cargo run -- --snap /tmp/kyanote.png --scene demo-es
```

`src/e2e.rs` es la suite de extremo a extremo: crea una vault temporal, levanta el worker real y
maneja la UI con clics y teclas headless. Cubre edición/autosave, pestañas, toolbar, menú
contextual, menú de exportación, exportación real a Markdown/HTML/PDF, ajustes, switcher,
búsqueda, command palette, modos, frontmatter, tablas, nota diaria y grafo. El test de PDF se
omite solo si no hay Chrome/Chromium, `wkhtmltopdf` ni `weasyprint` instalados.

Escenas para snapshots: `demo`, `demo-es`, `welcome`, `welcome-es`, `settings-open`, `source`,
`switcher`, `menu`, `rename`, `confirm`, `fonts`, `search`, `links`, `palette`, `graph`,
`properties`, `vaults`, `font`, `hybrid`, `table`.

## Arquitectura

```
src/
├── main.rs        AppSpec y atajos globales
├── e2e.rs         suite de extremo a extremo con vault temporal y UI headless
├── motion.rs      springs y transiciones compartidas de microanimación
├── state.rs       estado, acciones, preferencias, árbol, búsqueda difusa
├── format.rs      acciones de formato Markdown de la toolbar
├── i18n.rs        catálogos ES/EN y detección del idioma del sistema
├── theme.rs       paleta Kyanote y acentos
├── icons.rs       catálogo de iconos Lucide mapeado a Rune
├── vault.rs       worker de disco, índice, autosave, búsqueda y watcher
├── wikilink.rs    parser de [[enlaces]], callouts y backlinks
├── view.rs        composición raíz
└── ui/            sidebar, pestañas/editor, panel, menú contextual, diálogos,
                   selector de fuentes, switcher, ajustes, bienvenida
```

Todo el I/O vive en un hilo worker: la UI manda comandos y drena eventos en `poll`, así que el
frame loop nunca toca el disco. El autosave se agrupa 420 ms dentro del worker y escribe el
último texto, así que tipear nunca espera.

## Estado

El plan completo, fases y pendientes están en [`PLAN.md`](PLAN.md).

## Builds

```sh
./scripts/build-all.sh
```

Genera:

- `dist/Kyanote-x86_64.AppImage`
- `dist/Kyanote.exe` (icono, versión y manifest embebidos; subsistema GUI)
- `dist/Kyanote-<version>-x64.msi` (instalador; requiere `msitools`/`wixl`)

## Instalar en Linux

```sh
./packaging/install-linux.sh
```

Copia el binario a `~/.local/bin/kyanote`, instala el icono y registra el `.desktop` en el menú
de aplicaciones. Ver [`packaging/README.md`](packaging/README.md).

El ícono de ventana en Linux depende de que el **app id** (`dev.kyanote.app`) coincida con el
`.desktop`; la app ya lo declara con `rune::set_app_id`. En GNOME/Wayland conviene ejecutar el
instalador una vez para que exista la entrada `.desktop`; en X11 y KDE/Wayland el ícono de runtime
también se usa directamente.
