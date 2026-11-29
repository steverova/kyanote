# Kyanote — plan de producto y técnico

> **Kyanote** = *Kyanita* (cianita, el mineral azul) + *notes*.
> Tus notas, en cristal. Un clon de Obsidian, local-first, sobre Rune.

---

## 1. Concepto

Un editor de notas personales donde **el vault es una carpeta normal de archivos `.md`**.
Sin cuenta, sin base de datos propietaria, sin nube obligatoria. Kyanote solo lee, indexa y
edita lo que ya es tuyo.

Principios que no se negocian:

1. **Local-first**: si borrás Kyanote, tus notas siguen ahí, legibles en cualquier editor.
2. **Markdown plano**: `.md` + frontmatter YAML opcional + adjuntos.
3. **Teclado primero**: abrir, buscar y navegar sin tocar el mouse.
4. **Rápido**: abrir una nota < 100 ms, tecla < 16 ms, vault de 10.000 notas usable.
5. **Silencioso**: guarda solo, sin diálogos ni interrupciones.

---

## 2. Alcance por versiones

> **Estado (2026-11-28):** Fases 0, 1, 2 y 3 completas: vault, renombrar/mover con reescritura de
> enlaces, autocompletado de `[[`, búsqueda full-text, etiquetas, pestañas, menú contextual,
> imágenes locales y remotas, toolbar, fijar/colorear iconos, watcher, fuentes del sistema, icono
> de app, command palette, historial, nota diaria, propiedades/frontmatter, grafo, drag & drop,
> formateador JSON, export HTML, empaquetado Linux, multi-vault, resaltado de sintaxis en el
> editor, instancia única, números de línea, ajuste de línea, ancho de lectura y zoom de fuente con
> scroll.

### v0.1 — MVP: "Vault funcional"

- [x] Abrir una carpeta como vault y recordarla entre sesiones.
- [x] Árbol de archivos con carpetas plegables, orden y selección.
- [x] Crear, eliminar, renombrar y mover notas; los enlaces se reescriben solos.
- [x] Editor Markdown con guardado automático y estado "Guardado / Guardando…".
- [x] Números de línea, ajuste de línea, ancho de lectura y zoom de fuente con `⌘/Ctrl + scroll`.
- [x] Acento de color en la vista previa (títulos, enlaces, citas y separadores).
- [x] Vista previa renderizada (toggle fuente ↔ lectura).
- [x] `[[wikilinks]]`: navegación y creación de notas faltantes.
- [x] `[[wikilinks]]`: autocompletado mientras se escribe.
- [x] Panel de **backlinks** (quién enlaza a esta nota) y enlaces salientes.
- [x] Diagramas Mermaid nativos (renderer `rune-mermaid`, sin JS).
- [x] **Pestañas** con buffers independientes y cierre individual.
- [x] **Menú contextual**: pestaña nueva, ventana nueva, renombrar, eliminar, copiar ruta y
      mostrar en el explorador.
- [x] **Imágenes locales** en la vista previa (`![[...]]` y `![](...)`); las remotas quedan
      pendientes.
- [x] **Fuentes del sistema** para el editor desde Ajustes.
- [x] Icono de app e imagen de bienvenida propios.
- [ ] Pestañas: arrastrar para reordenar y separar en paneles.
- [x] **Quick switcher** (`Ctrl/Cmd+O`) difuso, con creación por nombre.
- [x] Tema sistema/claro/oscuro y seis acentos.
- [x] Toolbar de formato en modo fuente.
- [x] Fijar notas/carpetas y color de icono por elemento.
- [x] Búsqueda full-text y etiquetas `#tag`.
- [x] Watcher de cambios externos.
- [x] Command palette, historial atrás/adelante y nota diaria.
- [x] Propiedades/frontmatter con UI.
- [x] Grafo local y global.
- [x] Drag & drop de adjuntos e imágenes remotas.
- [x] Formateador JSON y export HTML.
- [x] Empaquetado Linux (binario + icono + `.desktop`).
- [x] Multi-vault: cambiar y quitar vaults del listado; última nota y pines por vault.
- [x] Resaltado de sintaxis Markdown en el editor.
- [x] Vaults al pie del sidebar, agregar/quitar y cambiar.
- [x] Modo Híbrido por bloques y editor de tablas en grilla.
- [x] Icono de app con el cristal facetado.
- [x] Instancia única: relanzar enfoca la ventana; `--new-instance` para una ventana aparte.
- [x] Fuente del sistema aplicada a interfaz y editor.
- [x] Ocultar/mostrar sidebar y panel derecho, con botones, atajos y persistencia.
- [x] Task lists interactivas y copiar bloques de código en la vista previa.
- [x] Reordenar pestañas desde el menú contextual.
- [x] App id (`dev.kyanote.app`) para que el icono de ventana coincida con el `.desktop`. Con la toolbar sin _popovers_ colgados; los overlays cierran al hacer clic afuera.
- [x] Iconografía Lucide.
- [x] Persistencia de última nota, última vault, tema, idioma, fuente y ancho de paneles
      (posición de scroll pendiente).
- [x] Atajos base: nueva nota, guardar, buscar, toggle preview, panel, refrescar, ajustes.
- [x] **Idioma**: detección del idioma del sistema + selector ES/EN.
- [x] **Ajustes** (`⌘,`): idioma, tema, acento, fuente del editor y tamaño de texto.

**Criterio de terminado:** abro un vault real, creo una nota, escribo, cierro la app, la vuelvo
a abrir y todo está igual; los `.md` en disco reflejan exactamente lo editado.

### v0.2 — "Conocimiento conectado"

- [x] Búsqueda full-text incremental con extractos.
- [x] Etiquetas `#tag` + panel de etiquetas.
- [x] Propiedades/frontmatter con UI.
- [x] Grafo local y global.
- [x] Command palette, historial y nota diaria.
- [ ] Grafo local (vecinos de la nota) y grafo global.
- [ ] Pestañas y paneles divididos.
- [ ] Historial atrás/adelante.
- [ ] Command palette (`Ctrl/Cmd+P`).
- [ ] Plantillas y nota diaria.
- [ ] Propiedades/frontmatter con UI.
- [ ] Imágenes y adjuntos embebidos (`![[imagen.png]]`).

### v1.0 — "Producto"

- [ ] Historial de versiones local (file recovery).
- [ ] Exportar a PDF/HTML.
- [ ] Multi-vault.
- [ ] Canvas (tablero de notas).
- [ ] Consultas tipo "Bases" sobre propiedades.
- [ ] Temas y comandos internos (sin ecosistema de plugins de terceros todavía).
- [ ] Sync opcional vía Git.
- [ ] Empaquetado Linux / macOS / Windows.

### Fuera de alcance (por ahora)

- Plugins de terceros y tienda de comunidad.
- Colaboración en tiempo real.
- App móvil.
- Sync propio en la nube.

---

## 3. Experiencia y layout

```
┌────────────────────────────────────────────────────────────────┐
│ Kyanote        ⌘O Buscar   ⌘P Comandos              ─  □  ✕   │
├───────────────┬────────────────────────────────┬───────────────┤
│ 🔍 Buscar     │  Idea.md                ● Guardado │ Backlinks  │
│ ▾ Notas       │                                 │ • Diario   │
│   • Idea      │  # Idea                         │ • Proyecto │
│   • Diario    │                                 │            │
│ ▸ Adjuntos    │  Texto con [[otra nota]]…       │ Esquema    │
│               │                                 │ 1. Intro   │
├───────────────┴────────────────────────────────┴───────────────┤
│ 1.234 palabras · Markdown · UTF-8                              │
└────────────────────────────────────────────────────────────────┘
```

- **Izquierda**: buscador, árbol del vault, etiquetas.
- **Centro**: pestañas + editor/preview.
- **Derecha**: backlinks, enlaces salientes, esquema (outline), propiedades.
- **Overlays**: quick switcher, command palette, menú contextual, selector de enlaces.
- Paneles laterales colapsables y redimensionables; layout recordado.

Detalle de marca: acento cian/kyanita, wordmark "Kyanote", icono de cristal facetado.
Interfaz en español, con estructura preparada para i18n.

---

## 4. Modelo de datos

```
MiVault/
├── .kyanote/              # metadatos (ignorables, reconstruibles)
│   ├── workspace.json     # layout, última nota, paneles
│   └── index.json         # caché del índice (opcional)
├── Notas/
│   ├── Idea.md
│   └── Diario/
│       └── 2026-11-28.md
└── Adjuntos/
    └── foto.png
```

- **Identidad de nota**: ruta relativa al vault.
- **Formato**: Markdown + frontmatter YAML opcional.
- **Resolución de wikilinks**: por nombre de archivo (case-insensitive), luego por ruta.
  Si hay ambigüedad, se muestra un selector; si no existe, se ofrece crearla.
- **Índice en memoria** por nota: título, ruta, mtime, tags, links salientes, headings,
  tamaño, extracto. Se reconstruye al abrir; caché en `.kyanote/index.json` es solo un acelerador.
- **Escritura atómica**: archivo temporal + rename, nunca a medias.
- **Nada de estado crítico en `.kyanote/`**: borrarlo no pierde notas.

---

## 5. Arquitectura sobre Rune

La app actual es un scaffold (`State { on: bool }` + un switch). Se reemplaza por módulos:

```
src/
├── main.rs          # AppSpec, atajos globales, arranque
├── state.rs         # State raíz y acciones
├── theme.rs         # paleta Kyanote (tok) + tokens de kit
├── vault/
│   ├── mod.rs       # modelo del vault, comandos
│   ├── io.rs        # worker de disco (hilo aparte)
│   ├── scan.rs      # recorrido y watcher
│   └── links.rs     # parser de wikilinks/tags/frontmatter
├── index.rs         # índice, búsqueda full-text, fuzzy
├── ui/
│   ├── mod.rs       # layout raíz
│   ├── sidebar.rs   # árbol + tags
│   ├── editor.rs    # fuente, preview, guardado
│   ├── panels.rs    # backlinks, outline, propiedades
│   ├── palette.rs   # quick switcher + comandos
│   └── graph.rs     # grafo (v0.2)
└── view.rs          # composición (hot reload)
```

Decisiones técnicas:

- **IO fuera del frame loop** (regla de Rune): un hilo worker recibe comandos
  (`Scan`, `Read`, `Write`, `Rename`, `Delete`) por canal y devuelve eventos;
  el hilo UI solo aplica estado con `AppHandle::update` / `Tx`.
- **File watcher** (`notify`) con debounce para cambios externos; se ignoran los
  ecos de nuestras propias escrituras.
- **Autosave** con debounce (~500 ms) + guardado al perder foco/cerrar.
- **Editor**: `rune::TextEdit` + `text_input` multilínea y monoespaciado.
  Si el resaltado por spans no alcanza, v0.1 sale con fuente plana y el resaltado
  sintáctico se evalúa como mejora aparte.
- **Preview**: `rune_kit::Markdown` con las features `markdown` (+ `mermaid`/`math` opcionales).
- **Árbol**: `rune_kit::{Tree, TreeModel, FileTree}` (virtualizado).
- **Búsqueda**: `rune_kit` search para el switcher + índice invertido propio para contenido.
- **Persistencia de ajustes**: `rune::prefs::Prefs` y `dirs::AppDirs` (app id `dev.kyanote.app`).
- **Selector de carpeta**: `Tx::open_folder` con la feature `native-file-dialog`.
- **Tema**: paleta propia en OKLCH sobre `tok`, y un `Kit` para los componentes de `rune-kit`.

Dependencias nuevas previstas: `rune-kit` (git, mismo rev que `rune`), `serde`/`serde_json`,
`notify`. `pulldown-cmark` llega vía `rune-kit`.

---

## 6. Fases de ejecución

| Fase | Entregable | Talla | Estado |
|------|------------|-------|--------|
| 0 | Esqueleto: módulos, pantalla "Abrir vault", layout de 3 columnas, tema | S | ✅ |
| 1 | Lectura del vault + árbol + abrir nota + editor + autosave | M | ✅ (falta renombrar/mover) |
| 2 | Preview Markdown + wikilinks + backlinks | M | ✅ |
| 3 | Quick switcher + búsqueda full-text + tags | M | ✅ |
| 4 | Pestañas/splits + historial + command palette + nota diaria | L | ◐ faltan splits |
| 5 | Grafo + propiedades + adjuntos + export | L | ◐ falta PDF |
| 6 | Canvas, multi-vault, sync Git, empaquetado | L | ◐ multi-vault y empaquetado Linux listos |

Cada fase termina con: `cargo test`, `rune check`, un `--snap` de la pantalla nueva y
una prueba manual con un vault de ejemplo de ~50 notas.

### Fase 0 — completada

1. ✅ Reemplazar el scaffold por `State` real (vault, notas abiertas, layout).
2. ✅ `theme.rs` con paleta Kyanote y seis acentos.
3. ✅ Pantalla de bienvenida: "Abrir carpeta como vault" + vaults recientes.
4. ✅ Persistir el último vault en `Prefs`.
5. ✅ Layout raíz con sidebar/centro/panel derecho redimensionables.
6. ✅ Tests de arranque, snapshots y autosave de extremo a extremo.

---

## 7. Calidad y rendimiento

- **Tests unitarios**: resolución de links, parser de tags/frontmatter, índice, fuzzy match.
- **Tests de runtime Rune**: clic en árbol abre nota, editar dispara guardado, backlinks aparecen.
- **Snapshots** (`cargo run -- --snap`) para las pantallas clave en claro y oscuro.
- **Presupuestos**: arranque < 300 ms, abrir nota < 100 ms, tecla < 16 ms,
  scan de 10k notas < 1 s, búsqueda < 50 ms.
- **Sin IO ni `stat` en el hilo de UI**; cachés acotadas por entradas y bytes.

---

## 8. Riesgos y deudas conocidas

1. **Live preview inline** (WYSIWYG como Obsidian) es lo más caro. v0.1 usa fuente + preview;
   el inline se evalúa después de validar el editor.
2. **Resaltado sintáctico dentro del editor** depende de las capacidades de spans de `rune-edit`;
   si no alcanza, se posterga sin bloquear el MVP.
3. **Watcher vs autosave**: riesgo de bucles; se resuelve con debounce y comparación de mtime/hash.
4. **Links ambiguos** con nombres repetidos: política explícita + selector.
5. **Scope creep**: canvas, plugins y sync tentarán; quedan fuera de v0.1 por diseño.
6. **Rutas no-UTF8** y permisos: manejar errores por nota, nunca tumbar el vault.

---

## 9. Decisiones tomadas

- ✅ Vault real en disco: carpeta de `.md`, sin base interna.
- ✅ Editor fuente + preview; el live preview inline queda para después.
- ✅ Solo escritorio por ahora (Rune permite web más adelante).
- ✅ Nombre Kyanote y paleta cian/kyanita.
- ✅ UI bilingüe ES/EN desde el día uno, con detección del idioma del sistema.
- ✅ Diagramas con el renderer Mermaid nativo de Rune (`rune-mermaid`); Pele es JavaScript y
  no hace falta un motor JS en la app.
