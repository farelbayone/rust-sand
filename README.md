# Rust Sand Simulator (WASM)

Interactive falling sand & physics sandbox built 100% with **Rust** (`macroquad`) and compiled to **WebAssembly** for GitHub Pages.

## Controls
- `1` Sand
- `2` Water
- `3` Stone
- `4` Wood
- `5` Fire
- `6` Eraser
- `C` Clear Canvas

## Build & Deploy to GitHub Pages
```bash
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/rust_sand_sim.wasm docs/
```
