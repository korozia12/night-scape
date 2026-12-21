# Night Scape 🌴✨

![Night Scape Banner](assets/banner.jpg)

A cozy 2D retro coastal farming & fishing game inspired by Stardew Valley with a vibrant **GTA 6 / Vice City sunset palette**.

## 🌐 Links
- **Download Page:** https://korozia12.github.io/night-scape/
- **Direct Offline Download:** [`downloads/night_scape.html`](downloads/night_scape.html) (272 KB single file with embedded WASM — double-click to play!)
- **ZIP Bundle:** [`downloads/night-scape-offline.zip`](downloads/night-scape-offline.zip) (112 KB)
- **Play Standalone in Browser:** https://korozia12.github.io/night-scape/play.html (15 KB shell + 193 KB `pkg/night_scape.wasm`)
- **Play Online Multiplayer:** https://night-scape-261753695697.europe-west2.run.app

## ⚡ Rust/WASM Fast-Launch Engine
Night Scape is powered by a **zero-dependency Rust core** (`rust/`) that renders the full 400×240 RGBA pixel framebuffer natively and compiles to both **WebAssembly** and a **native binary runner**:
- **Cold init:** `0.567 ms` (native release)
- **Frame time:** `3.8 ms` avg (`263 FPS` headroom on CPU software rendering)
- **Build & run:**
  ```bash
  ./scripts/build_rust.sh                     # build WASM, native binary, play.html & offline ZIP
  ./rust/target/release/night-scape --bench   # run 600-frame benchmark + Scarlett/save tests
  ./rust/target/release/night-scape --serve   # launch zero-dep local HTTP server for play.html
  ```

## ✨ Features
- **4 Connected Maps:** Vice Farm, Vice Beach, Palmetto Woods, and Neon Quarry
- **Meet Scarlett (NPC):** Chat daily, gift crops/forageables/fish, build up to 5 friendship hearts for milestone rewards, and catch her strolling Vice Farm in the morning or Vice Beach in the afternoon
- **Farming & Crops:** Till, plant, water, harvest & ship Parsnips, Potatoes, Cauliflower, and Blueberries
- **Fishing Dock:** Reel in Carp, Sunfish, Perch, Trout, and Bass from the ocean pier
- **9-Quest Journal:** Press `J` to track objectives and claim gold rewards
- **3 Persistent Save Slots:** Full-state autosaving across all maps (compact `NS2` format)
- **Per-Save Character Customization:** Customize every farmer look per save slot
- **Online Multiplayer Edition:** Google Sign-In cloud saves, custom room codes, live avatars & chat

## 🎮 Controls
- `WASD` / Arrow Keys — Move
- `Space` / `C` / Click — Use tool, fish, harvest, or talk
- `J` — Open Quest Journal
- `1`–`9` — Select hotbar item / tool
