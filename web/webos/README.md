# TraceDraw in WebOS

From a clean checkout, run scripts/web/build-webos.sh with an unused output
directory as its argument. The build uses the locked cargo workspace,
wasm32-unknown-unknown, wasm-bindgen 0.2.129, Binaryen's wasm-opt and the
Debian font packages named in the script. The output is the native browser
package consumed by the WebOS viewer.

The viewer opens this entry with the webos query flag. TraceDraw edits native
drawings in its own canvas, and WebOS Files supplies the bytes and confirms
each saved revision. File > Open, File > Save and File > Save As use Files for
native .tdraw drawings. App-local settings and the shelf are held in the
window. Save drawings through Files before closing the editor.

The browser includes the fonts bundled at build time. Upstream's optional
online font folder and catalog are omitted from this package. The original
standalone and desktop entry points remain available.
