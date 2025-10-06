# hope4

A simple 2D Connect 4 built with Bevy.

## Run
- Prerequisites: Rust toolchain (`rustup`), a working Vulkan/Metal/DirectX driver.
- Run the game:
  - `cargo run --release`

## Play
- Click a column to drop a piece.
- Red goes first. Alternate turns until someone connects 4.
- Press `R` to reset after a win/draw.
 - After a win, the four-in-a-row is highlighted.

## Notes
- Grid is 7x6. Pieces render as colored circles.
- Window is fixed size to keep coordinates simple.
