# RustCraft

Clon voxel estilo **Minecraft 1.8.9** hecho en Rust con [`macroquad`](https://macroquad.rs).
Sin assets externos: texturas y sonidos se generan por código en runtime.

## Qué incluye (versión actual)

- Mundo infinito por chunks (16x64x16) con carga/descarga alrededor del jugador.
- Terreno procedural (Perlin con tabla de gradientes + FBM, biomas, cuevas, menas, agua y árboles).
- Modos Creativo (por defecto) y Supervivencia (`F`), con vuelo en creativo (doble `Space`).
- Inventario real de 36 slots (9 de hotbar) con stacks de 64, drops físicos y auto-pickup.
- Creativo: romper manteniendo click y colocar sin consumir; paleta de bloques con `E`.
- Supervivencia: romper suelta un drop, colocar consume 1 unidad; inventario con `E`.
- Mesa de crafteo (`CRAFTING_TABLE`): click derecho abre recetas (madera, vidrio, ladrillo, antorchas, mesa).
- Atlas de texturas procedural (22 tiles, incluye mesa de crafteo) + sombreado por cara.
- Colisión AABB + gravedad + salto + nado en agua + vuelo creativo sin colisiones.
- Hotbar (1-9 / rueda) con counts, click medio para copiar bloque, raycast DDA.
- Sonidos procedurales (romper, colocar, salto, pasos, click UI).
- Guardar/cargar mundo (`F5` / `F9`, `world.dat` v2 con seed, jugador e inventario; compatible con guardados v1).
- Menú inicial y menú de pausa con botones.
- Nubes/sol simples, HUD, debug F3, distancia de render ajustable.

## Requisitos

- Rust (cargo) instalado: https://rustup.rs
- Windows: Visual Studio Build Tools (o toolchain MSVC instalada).

## Ejecutar

### Windows
```powershell
cd C:\Users\Usuario\Desktop\Rustcraft
cargo run --release
```
O doble click en `play.bat`.

### Linux / macOS
```bash
chmod +x play.sh
./play.sh
```

## Controles

- `WASD`: mover
- `Mouse`: mirar
- `Space`: saltar / subir en vuelo
- `Space` x2: activar/desactivar vuelo (solo creativo)
- `Shift`: agacharse / bajar en vuelo o agua
- `Ctrl`: sprint
- `Click izq`: romper (mantener en creativo, click en supervivencia; suelta drops en supervivencia)
- `Click der`: colocar bloque / abrir mesa de crafteo
- `Click medio`: copiar bloque (creativo) o seleccionar slot con ese bloque (supervivencia)
- `1-9` / rueda: seleccionar slot de hotbar
- `E`: inventario real (supervivencia) / paleta de bloques (creativo)
- `F`: alternar Creativo / Supervivencia
- `R`: respawn en superficie
- `F3`: debug
- `+ / -`: distancia de render
- `F5`: guardar (mundo + inventario)
- `F9`: cargar
- `F11`: pantalla completa
- `Esc`: cerrar inventario/crafteo / pausa

## Notas

- El mundo se guarda en `world.dat` en la carpeta del proyecto.
- Si no hay dispositivo de audio, el juego sigue funcionando sin sonido.
- Proyecto tipo demo/experimental (no es Minecraft oficial).

## Estructura

- `Cargo.toml` - dependencias
- `src/main.rs` - juego completo (generación, chunks, render, física, UI, audio)
- `play.bat` / `play.sh` - lanzadores
