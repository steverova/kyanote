# Packaging

## Linux

```sh
./packaging/install-linux.sh
```

Instala el binario en `~/.local/bin/kyanote`, el icono y el `.desktop` para el menú de
aplicaciones. Usá `PREFIX=/usr/local` para una instalación del sistema (con permisos).

El icono `.png` es el mismo que usa la app en runtime; para un paquete real conviene generar
también los tamaños 16–512 y, en macOS, un `.icns`.


## Integrar un AppImage en el escritorio

Un AppImage muestra su icono en el administrador de archivos, pero **la ventana que abre no
hereda ese icono automáticamente**. En GNOME/Wayland el compositor asocia la ventana a una
entrada `.desktop` instalada, no al icono embebido. Opciones:

1. **AppImageLauncher** o **Gearlever**: integran el AppImage, copian su `.desktop` e icono, y
   el lanzador del menú/dock abre el AppImage.
2. Instalar la entrada manualmente:
   ```sh
   ./packaging/install-linux.sh
   ```
   La app declara `StartupWMClass=dev.kyanote.app`, así que la ventana del AppImage coincide con
   esa entrada. Ojo: el `Exec` del `.desktop` apunta a `kyanote`, no al AppImage.
3. En X11 el icono de ventana (`_NET_WM_ICON`) se usa directamente; en KDE/Wayland también
   `xdg-toplevel-icon-v1`. En GNOME hace falta la integración anterior.

## Windows

El `.exe` se compila con `cargo-xwin`:

```sh
./scripts/build-windows.sh
# dist/Kyanote.exe
```

El binario lleva embebidos el icono (`assets/kyanote.ico`), la información de versión y un
manifest con DPI awareness. En release usa el subsistema GUI, así que no abre una consola.

Para generar el instalador MSI (instala en `Program Files\Kyanote` y crea accesos en el menú
inicio y el escritorio):

```sh
# Linux: necesita msitools (wixl)
./scripts/build-msi.sh
# dist/Kyanote-<version>-x64.msi
```

En Windows se puede abrir el MSI directamente; también se puede construir con WiX Toolset
(`candle` + `light`) o con `msitools` en Linux. `WIXL=/ruta/a/wixl` permite usar una copia
local.

## Instancia única

La app usa un socket en `$XDG_RUNTIME_DIR` (Linux/macOS) o un puerto loopback (Windows). Una
segunda ejecución normal enfoca la ventana existente; `open_in_new_window` pasa
`--new-instance` para abrir otra de verdad.
