# Voxbreak

A small voxel destruction sandbox in Rust.

Currently just a skeleton: the goal is to build a compact, fast voxel world where you can shoot and destroy blocks, without turning into a full engine.

> Status: early prototype.

## Planned

- Chunked voxel grid (32³ / 64³)
- Camera + basic controls
- Raycast destruction (DDA 3D)
- Greedy meshing or face culling
- Simple target/score loop

## Tech

- Rust
- Macroquad (lightweight rendering/input)

## Run

```powershell
cargo run