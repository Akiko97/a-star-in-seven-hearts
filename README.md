# A Star in Seven Hearts

[**Open the interactive artwork**](https://www.gabzhong.dev/a-star-in-seven-hearts/)

A blue star turns in a field of light. Its points fold into a gem, then open again. This is an unofficial fan artwork inspired by the Third Descender in [Genshin Impact](https://genshin.hoyoverse.com/en/).

## How to watch

**Click or tap anywhere** to set the fragments in motion. They form an octahedron, scatter into a ring, and gather around a red star. Left alone, the star keeps turning.

**Tap again once the red star is spinning** to draw the crystal chains inward and bring back the blue star. The intervals between star and gem vary each time. Taps during a transformation have no effect.

## The title and its sources

In the story, the remains of the [Third Descender](https://wiki.hoyolab.com/m/genshin/entry/11793?lang=zh-cn) became the seven Gnoses. The Chinese term for a Gnosis translates literally as "Heart of God." The title imagines a single star shining through all seven hearts.

The geometry follows [Buyi Yuzhe's four-dimensional interpretation on Bilibili](https://www.bilibili.com/video/BV1k4U7ztExm/). The star comes from two interlocking 24-cells that rotate in four dimensions. As they turn, the projection changes how far each point appears to reach.

[Gameplay footage shared on Reddit](https://www.reddit.com/r/TopCharacterDesigns/comments/1yn7ogt/the_third_descender_genshin_impact/) informed the timing and movement of the fragments. The starfield, the return to the blue star, and the transitions are artistic interpretations. The browser renders the scene in real time without using game files or embedded video.

Genshin Impact and its characters belong to their respective owners. This independent project has no affiliation with or endorsement from HoYoverse.

## Build the website

The browser runs a Rust renderer compiled to WebAssembly. wgpu uses WebGPU when available and falls back to WebGL 2 on compatible devices. Enable hardware acceleration for smooth playback.

Install Rust with [rustup](https://rustup.rs/). The published build uses Rust 1.97.1. The `wasm-bindgen` CLI version must match the crate in `Cargo.lock`.

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked --version 0.2.130 wasm-bindgen-cli
cargo test --locked --release --lib
./scripts/build-web.sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory dist
```

Open [localhost](http://127.0.0.1:8000/) in a browser. The geometry and animation tests run without a graphics device.

## How it works

- [The model](src/model.rs) rotates the two 24-cells in orthogonal planes and finds the visible boundary of each projected spike.
- [Playback](src/starlight.rs) handles the random dwell times and both transitions. [The choreography](src/reunion.rs) controls the fragments, pendants, and final spin.
- [The renderer](src/gpu.rs) draws the starfield, facets, and glints with [WGSL shaders](shaders/). [The browser entry point](web/sky.js) handles the canvas, gestures, and frame timing.

## Publish to GitHub Pages

Push source changes to `main`. The [workflow](.github/workflows/pages.yml) runs the tests, compiles the WebAssembly module, generates its JavaScript bindings, and checks that they load together. It deploys only the assembled `dist/` directory. Both `dist/` and Cargo's `target/` directory stay out of Git.

The build puts `sky.js`, `starlight.js`, and `starlight_bg.wasm` in a single directory named after a hash of their contents. Changing any one of them gives all three a new URL, so browsers cannot combine cached bindings with a different WebAssembly build.

To redeploy, choose **Run workflow** on the [Actions page](https://github.com/Akiko97/a-star-in-seven-hearts/actions/workflows/pages.yml) and select `main`.

[Third-party software notices](web/THIRD_PARTY_NOTICES.txt)
