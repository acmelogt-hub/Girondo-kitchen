# Girondo-kitchen

Máquina de escribir pixel art en Rust (macroquad).

## Usar

```
cargo run --release
```

| Atajo | Qué hace |
|---|---|
| Shift+Enter | Arranca la hoja y abre el menú para guardar |
| Ctrl+Z | Deshace lo último que escribiste (la escritura seguida es un solo paso) |
| Ctrl+Retroceso | Borra la palabra anterior al cursor (con modo tachado, la tacha) |
| Ctrl+D | Hoja negra, letra blanca |
| Esc | Opciones |
| F11 | Pantalla completa |
| Ctrl+F | Modo foco (línea, ocultar todo, ambos, nada) |
| Ctrl+R | Cinta negra / roja |
| RePág / AvPág | Leer las hojas anteriores (otra tecla vuelve) |

Todos los atajos se cambian en Opciones > Atajos.

## Carpetas (en `~/.local/share/girondo-kitchen/`)

- `fuentes/`: tus letras `.ttf` u `.otf`.
- `fondos/`: tus fondos `.png`, `.jpg` o `.gif` animado.
- `diccionarios/`: diccionarios Hunspell (`es.aff` y `es.dic`). En Linux, también los toma de `/usr/share/hunspell`.
- `papelera/`: hojas descartadas. Opciones > General las recupera.
- `autosave.json` y `config.json` (se escriben de forma segura; si alguno no se puede leer, se aparta como `<nombre>-dañado-<fecha>.json` en lugar de borrarse).

## Licencias de terceros

- Fuentes: Courier Prime, VT323 y Press Start 2P (SIL OFL 1.1); Special Elite (Apache 2.0). Textos en `assets/fonts/`.
- `vendor/miniquad`: miniquad 0.4.11 (MIT/Apache-2.0), con un parche para las teclas muertas (acentos) en X11.
- Los sonidos se generan en el código; no hay audio de terceros.
- Dependencias: casi todas MIT, Apache-2.0 o Zlib. `spellbook` y `option-ext` son MPL-2.0: se pueden usar en una app cerrada, pero al venderla hay que avisar que usa esas librerías y ofrecer su código fuente (sin cambios). Revisar con `cargo metadata` antes de publicar.
