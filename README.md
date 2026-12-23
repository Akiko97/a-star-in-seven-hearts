# A Star in Seven Hearts

[**Open the interactive artwork**](https://www.gabzhong.dev/a-star-in-seven-hearts/)

A blue star turns in a field of light. Its points fold into a gem, then open again. This is an unofficial fan artwork inspired by the Third Descender in [Genshin Impact](https://genshin.hoyoverse.com/en/).

[![Three moments from the animation. A blue crystal star, a ring of silver fragments, and a red star suspended between crystal chains.](preview.jpg)](https://www.gabzhong.dev/a-star-in-seven-hearts/)

## How to watch

**Click or tap anywhere** to set the fragments in motion. They form an octahedron, scatter into a ring, and gather around a red star. Left alone, the star keeps turning.

**Tap again once the red star is spinning** to draw the crystal chains inward and bring back the blue star. The intervals between star and gem vary each time. Taps during a transformation have no effect.

## The title and its sources

In the story, the remains of the [Third Descender](https://wiki.hoyolab.com/m/genshin/entry/11793?lang=zh-cn) became the seven Gnoses. The Chinese term for a Gnosis translates literally as "Heart of God." The title imagines a single star shining through all seven hearts.

The geometry follows [Buyi Yuzhe's four-dimensional interpretation on Bilibili](https://www.bilibili.com/video/BV1k4U7ztExm/). The star comes from two interlocking 24-cells that rotate in four dimensions. As they turn, the projection changes how far each point appears to reach.

[Gameplay footage shared on Reddit](https://www.reddit.com/r/TopCharacterDesigns/comments/1yn7ogt/the_third_descender_genshin_impact/) informed the timing and movement of the fragments. The starfield, the return to the blue star, and the transitions are artistic interpretations. The browser renders the scene in real time without using game files or embedded video.

Genshin Impact and its characters belong to their respective owners. This independent project has no affiliation with or endorsement from HoYoverse.

## Running the web build

This repository contains the finished web build. The renderer uses Rust, wgpu, and WebAssembly. It tries WebGPU first and falls back to WebGL 2 on compatible devices. Use a browser with hardware acceleration enabled.

To preview the site locally, run this command from the repository root and open [localhost](http://localhost:8000/).

```sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory docs
```

## Publishing

Every push to `main` runs the [GitHub Pages workflow](.github/workflows/pages.yml). It checks the JavaScript and WebAssembly, packages only `docs/`, and deploys that directory to GitHub Pages. To publish the same build again, select **Run workflow** on the [Actions page](https://github.com/Akiko97/a-star-in-seven-hearts/actions/workflows/pages.yml) and choose `main`.

When updating the artwork, commit the JavaScript bindings and WebAssembly binary from the same build together.

[Third-party software notices](docs/THIRD_PARTY_NOTICES.txt)
