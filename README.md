# Iron Chests Next

Larger tiered single chests and in-place upgrade items for **Minecraft Horizon** (Rust / sandboxed WebAssembly, `horizon-mod-api 0.2`, targeting Horizon Nightly `2026-12-29` / `fbf1ec3`).

Inspired by **Iron Chests** (no upstream code or assets are included — all code and textures were written from scratch for Horizon).

## Features
- **7 Tiered Chests**:
  - Copper Chest (45 slots)
  - Iron Chest (54 slots)
  - Gold Chest (81 slots)
  - Diamond Chest (108 slots)
  - Crystal Chest (108 slots, transparent glass with floating top-8 display items)
  - Obsidian Chest (108 slots, blast-resistant)
  - Dirt Chest (1 slot for dirt variants)
- **7 In-Place Upgrades**: Shift + Right-Click a single chest to upgrade it without losing items, facing direction, or custom name.
- **Localization**: English (`en_us`) and Russian (`ru_ru`).

## Building
```bash
cargo horizon-mod build --wasm
cargo horizon-mod check target/horizon-mod/iron_chests_next.hmod
```

## License
MIT License — Copyright (c) 2026 Reizyk. See `LICENSE`.
