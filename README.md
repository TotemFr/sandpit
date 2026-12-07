# sandpit

A falling-sand toy written in Rust and running in the browser through WebAssembly.

![Sand, water, oil and lava pouring into a stone basin while a wooden frame burns](assets/demo.gif)

Play it at https://totemfr.github.io/sandpit/

## Controls

- Drag on the canvas to paint. A finger works too.
- The scroll wheel or `[` and `]` change the brush size.
- Pick a material from the toolbar or with the keys: `1` sand, `2` water, `3` oil, `4` stone, `5` wood, `6` fire, `7` lava, `8` ice, `9` plant, `0` acid, `-` smoke, `=` steam, `g` gunpowder, `w` wind, `e` eraser.
- The wind brush pushes loose particles in the direction you drag it.
- Space pauses, `.` steps one frame while paused and `c` clears the screen.
- Copy link puts the whole scene in the URL, so you can send it to someone.

## Elements

Sand falls, piles up and sinks through anything runnier than itself. Water spreads out until it's level and puts out fire. Oil floats on water and burns well. Stone and wood stay where you draw them, and wood burns slowly.

Fire only lasts a moment, but it catches anything flammable it touches and leaves smoke that drifts up and fades. Steam rises and turns back into water after a while. Lava creeps along, sets things alight and hardens into stone where it meets water, giving off steam. Ice slowly freezes the water around it and melts near fire or lava. Plants grow into water. Acid eats through most things apart from stone and water, and gets used up as it goes. Gunpowder piles up like sand until a spark reaches it, then blows a hole in whatever is around it and sets off any gunpowder nearby.

## Building

You need Rust and [wasm-pack](https://github.com/wasm-bindgen/wasm-pack).

```
wasm-pack build web --target web --out-dir ../www/pkg
python3 -m http.server -d www
```

Then open http://localhost:8000. Any static file server will do, but opening `index.html` straight from disk won't, because browsers only load wasm modules over HTTP.

The tests and the GIF above run natively:

```
cargo test
cargo run --release --example demo -- assets/demo.gif
```

## How it works

The world is a 320 by 200 grid kept in one flat `Vec` of small cells. Each tick walks the grid from the bottom row up, alternating between left-to-right and right-to-left, and lets every cell move or react according to its element. A one-bit clock on each cell stops a particle from being updated twice when it moves into a row that hasn't been visited yet. Falling particles carry a speed that grows every tick, so they cover several cells per frame once they get going. All the randomness comes from a small seeded xorshift generator, which makes runs repeatable.

The simulation crate has no dependencies and knows nothing about the web, so it's tested with plain `cargo test`. The `web` crate wraps it with wasm-bindgen, and the page copies the RGBA buffer straight out of wasm memory into an `ImageData` each frame. A shared link is the grid run-length encoded in Rust, then deflated with the browser's `CompressionStream`, so most scenes fit in a few hundred characters.

## License

MIT
