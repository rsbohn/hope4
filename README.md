# hope4

A small Bevy playground that bundles Connect 4 and Reversi behind a simple start menu.

## Run
- Prerequisites: Rust toolchain (`rustup`) and a working Vulkan/Metal/DirectX driver.
- Launch the app with `cargo run --release`.

## Play
- Start Menu
  - `1` launches Connect 4, `2` launches Reversi.
  - Press `Esc` from any game to return to the menu.

- Connect 4
  - Click a column to drop a disc; Red starts.
  - Press `R` to clear the board after a win or draw. The winning four are highlighted.

- Reversi
  - Legal moves are shown with soft highlights; click one to place a disc. Black starts.
  - If a player has no legal moves the turn passes automatically; both stuck ends the game.
  - Press `R` to reset the board; `Esc` returns to the menu.

## Notes
- Both boards share a fixed camera to keep coordinates predictable.
- Reversi uses the same meshes/materials as Connect 4 to keep assets lightweight.
