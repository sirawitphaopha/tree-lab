# tree-lab

[ไทย](README.md) | **English**

![version](https://img.shields.io/badge/version-0.2.0-2f7d5d)
![Rust](https://img.shields.io/badge/Rust-2024%20edition-b7410e?logo=rust)
![three.js](https://img.shields.io/badge/three.js-0.188-black?logo=threedotjs)
![WebAssembly](https://img.shields.io/badge/WebAssembly-SIMD-654ff0?logo=webassembly&logoColor=white)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

**[Try it in your browser](https://sirawitphaopha.github.io/tree-lab/)**: nothing to install, just give it a moment to load. The panel is in Thai.

[One photograph of an old tree](https://www.pexels.com/photo/green-leafed-tree-38136/) by [vee terzy](https://www.pexels.com/@veeterzy/), rebuilt as a 3D model, with a living forest around it. Turn it in your browser, change the hour, the season and the weather, follow a deer or watch a bird sit on its eggs, then save the tree as a `.glb` file for a game or for Blender.

Nothing in the forest is a downloaded asset. The bark, the leaves, the animals and every sound are made by code: Rust compiled to WebAssembly shapes them, three.js draws them, Web Audio plays them. The 37 butterflies are modelled by scripts in Blender, with every wing pattern drawn from scratch after photographs of the real species.

<p align="center">
  <img src="docs/shots/01-sai.png" width="820" alt="A large mossy tree in a sunlit clearing, with many kinds of trees around it"><br>
  <em>Mid-morning in the clearing.</em>
</p>

## What is in it

- **The tree.** The main limbs follow the photo; the forks are fused into one solid skin instead of tubes pushed into each other. You can lay the photo over the model and compare.
- **Things that grow on it.** Cushions of moss, ferns, small plants, orchids, hanging lichen, bracket fungi, and a woven nest with eggs.
- **The forest.** Grass, weeds, wildflowers, saplings, stones, mushrooms and fallen logs, ringed by nine different kinds of tree.
- **Time.** Dawn to night with sun, moon, stars, light shafts and morning mist.
- **Seasons.** Blossom in spring, green in summer, leaves turning one by one in autumn, bare branches in winter. Bamboo, palms and firs stay green, as they should.
- **Weather.** Clear, cloudy, rain, storm, after the rain, fog and snow. Snow piles up until it buries the grass.
- **Animals.** Deer, rabbits, hedgehogs, squirrels that run along the real branches, and birds. One pair takes turns sitting on the eggs. Butterflies, bees and dragonflies by day, fireflies by night.
- **Sound.** Wind, rain, thunder, birdsong, insects and frogs, all synthesised live and following the hour and the weather.
- **Things in the forest (ของในป่า).** A page that shows 80 pieces one at a time. Turn them, pick a pose, change the light and the background, and save any model as `.glb`.
- **37 butterflies** from 36 real species, with both sides of the wings, that open, fold and fly. For now they live on that page; the forest still has the older, simpler butterflies.

| | |
|---|---|
| ![Snow covering the clearing](docs/shots/07-hima.png) | ![Autumn colours](docs/shots/06-baimai-ruang.png) |
| Snow, deep enough to bury the grass | Autumn |
| ![Night with a moon and fireflies](docs/shots/03-klangkhuen-chan.png) | ![A bird sitting in the nest](docs/shots/09-nok-kok-khai.png) |
| Moonlight and fireflies | One of the pair on the nest |

![Blue morpho: upper side, underside, folded and flying](docs/butterflies/blue.webp)
![Rajah Brooke's birdwing: upper side, underside, folded and flying](docs/butterflies/brooke.webp)

The blue morpho and Rajah Brooke's birdwing. Pictures of all of them are in [docs/butterflies](docs/butterflies/).

## Run it

To play, just open [the page](https://sirawitphaopha.github.io/tree-lab/). To run it on your own computer or change the code, you need:

- [Node.js](https://nodejs.org) (made with version 24)
- [Rust](https://rustup.rs) with the WebAssembly target
- `wasm-bindgen` at exactly the version named in `engine/Cargo.toml`

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked

git clone https://github.com/sirawitphaopha/tree-lab.git
cd tree-lab
npm install
npm run wasm
npm run dev
```

Then open <http://localhost:3910>. The panel and buttons are in Thai. Sound starts after your first click, because browsers do not allow it earlier.

## What's new

**0.2.0**

- The ของในป่า page shows 80 pieces of the forest one at a time: pick a pose, roll another of the same kind, change the light and background, save as `.glb`.
- 37 new butterfly models, each with a full and a light version.
- An FPS counter in the top right corner, which can be turned off under ฉาก.
- A wiki for whoever edits the code (in Thai), and the Rust tests grew to 61.

**0.1.2**

- The page can be played online through GitHub Pages.
- Licensed under MIT or Apache 2.0.
- The README gained a file tree, a version history and a contact section.

**0.1.1**

- Squirrels run around the bark when they change limbs. They used to cut through the wood, and sometimes shot a long way in a single frame.
- The Rust tests grew from 25 to 56 and now look at the work of each file directly.
- The README comes in two languages, Thai first, and credits the photographer.
- The page code was reformatted throughout, with no change in what it does.

**0.1.0**

- First version: the tree from the photo, a forest with four seasons, seven kinds of weather, day and night, animals and sound, and 75 sliders.
- Saving the tree as `.glb`, and a page checker that moves every slider to both ends.

## Using it

- **Drag** to turn, **scroll** to zoom. The top row has ready-made views and buttons that follow an animal; press one again for the next animal of that kind.
- **The panel on the right** holds 75 sliders in groups that fold. Everything can be changed, and anything set to 0% is gone completely.
- **Time, season and weather** can be set by hand or left to run on their own.
- **Slow computer?** Lower the image sharpness slider (ความคมของภาพ) first.
- **ของในป่า** is the button in the top right corner. Choose a piece from the list on the left and drag to turn it; ไปดูในป่า takes you back to the forest to see it in place.
- **Your settings are remembered** in the browser.

### The `.glb` file

Save it from the panel. It holds the tree alone, with its bark, leaves, nest and the plants growing on it. The ground, the season, the snow and the animals are not included. At the default settings it is about 62 MB; lower the polygon detail slider (ความละเอียดโพลีกอน) for a smaller file.

## How it works

1. The limbs were traced from the photo by hand, then given depth.
2. Rust wraps a surface around them. Near a fork it measures the distance to every limb and walks out one continuous skin, so branches grow into each other.
3. Bark and leaf images are painted by code. The bark tiles without a seam and is matte, wet or dry.
4. The heavy work runs in background threads, so the view keeps turning while a tree is rebuilt.
5. Animals are one skin over a set of joints. Rust decides where each one goes and how it stands; the graphics card bends the skin.

## How the code is laid out

```text
tree-lab/
├── engine/                               # the modeller, in Rust
│   ├── src/
│   │   ├── lib.rs                        # what the page calls
│   │   ├── params.rs                     # defaults and ranges for tree and ground
│   │   ├── math.rs mesh.rs               # vectors, dice and 3D meshes
│   │   ├── traced.rs skeleton.rs         # limbs from the photo, given depth
│   │   ├── field.rs nets.rs wood.rs      # forks and the surface of the wood
│   │   ├── twigs.rs leaves.rs cards.rs   # twigs, leaves and vines
│   │   ├── bark.rs                       # bark images
│   │   ├── atlas.rs atlas/               # leaf, flower and wing images
│   │   ├── decor.rs nest.rs              # plants on the tree, and the nest
│   │   ├── terrain.rs floor.rs props.rs  # soil, plants, stones, mushrooms, logs
│   │   ├── woods.rs woods/               # nine kinds of surrounding tree
│   │   ├── life.rs                       # insects, fireflies, distant birds
│   │   ├── fauna/                        # deer, rabbits, hedgehogs, squirrels, birds
│   │   ├── items.rs                      # one piece at a time, for the ของในป่า page
│   │   └── tests.rs tests/               # tests for the tree and the ground
│   └── examples/                         # try the bark, time a build
├── src/                                  # the page
│   ├── App.tsx main.tsx useTree.tsx      # main screen, and remembered settings
│   ├── ui/                               # sliders and buttons
│   ├── scene/                            # light, sky, weather, seasons, snow, camera, animals
│   ├── sound/                            # live synthesised sound
│   ├── engine/                           # talks to the modeller in background threads
│   └── check/                            # the page checker
├── public/reference.jpg                  # the reference photo by vee terzy
├── public/models/                        # the butterfly models the page loads
├── models/butterflies/                   # Blender scripts, how-to and species list
├── mockups/                              # screen designs tried before the real thing
├── scripts/                              # builds the WebAssembly, watches file sizes
├── docs/                                 # wiki, pictures, test reports, work notes
└── CLAUDE.md                             # rules and pitfalls for whoever edits the code
```

| Part | Where | Made with |
|---|---|---|
| Limbs, forks, bark surface | `engine/src/` `traced.rs` `skeleton.rs` `field.rs` `nets.rs` `wood.rs` | Rust |
| Bark, leaf, flower and wing images | `engine/src/bark.rs` `atlas.rs` `atlas/` | Rust |
| Plants on the tree, nest | `engine/src/decor.rs` `nest.rs` | Rust |
| Ground and surrounding forest | `engine/src/terrain.rs` `floor.rs` `props.rs` `woods/` | Rust |
| Animals, their bodies and habits | `engine/src/fauna/` | Rust |
| Insects and fireflies | `engine/src/life.rs` | Rust |
| Butterfly models | `models/butterflies/` | Python in Blender |
| Light, sky, weather, seasons, camera | `src/scene/` | three.js |
| Sound | `src/sound/` | Web Audio |
| Panel, buttons and the ของในป่า page | `src/ui/` | React and Tailwind |
| Page checker | `src/check/` | |

How each part works, and why it was done that way, is in the [wiki](docs/WIKI.md) (in Thai).

Every file in `src/` ends in `.tsx`, even the ones without any interface. Some download managers take `.ts` for a video file and steal it from the browser, which leaves a blank page.

## Commands

| Command | What it does |
|---|---|
| `npm run dev` | Start the page at port 3910 |
| `npm run wasm` | Rebuild the WebAssembly; needed after every change in `engine/` |
| `npm run build` | Check types and build the page into `dist/` |
| `npm run check` | Check types only |
| `npm run check:size` | List files that have grown too long |
| `cargo test --release` in `engine/` | Run the 61 Rust tests |
| `cargo clippy --all-targets` in `engine/` | Lint; there should be no warnings |

## Tests

- **61 Rust tests** look at the shape of the tree, the bark, the ground and how the animals move.
- **A page checker.** Open <http://localhost:3910/?check=1> while the development server is running and leave it for three to five minutes. It tries every slider, button and view by itself.

**Not tried yet:** opening the `.glb` in Blender or a game engine, and running on a real phone.

## Performance

A separate graphics card is recommended. It was made and tried on a GTX 1650, where the view turns smoothly. Storms and deep snow are heavier than usual; if it stutters, lower the image sharpness slider first.

## Built with

Everything here is open source. None of it is copied into this repository; `npm` and `cargo` fetch it when you install.

|  | Version | Used for | License |
|---|---|---|---|
| [Rust](https://www.rust-lang.org) | edition 2024 | Shapes the tree, the forest and the animals | MIT / Apache-2.0 |
| [wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen) | 0.2.130 | Connects Rust to the page | MIT / Apache-2.0 |
| [three.js](https://threejs.org) | 0.188 | Draws the 3D scene and writes the `.glb` | MIT |
| [React](https://react.dev) | 19.3 | The panel and buttons | MIT |
| [Tailwind CSS](https://tailwindcss.com) | 4.3 | Styling | MIT |
| [Blender](https://www.blender.org) | 5.3 | Models the butterflies; not needed to run the page | GPL |
| [Vite](https://vite.dev) | 8.4 | Development server and build | MIT |
| [TypeScript](https://www.typescriptlang.org) | 7.1 | Type checking | Apache-2.0 |
| [Sarabun](https://fonts.google.com/specimen/Sarabun) | 5.3 (Fontsource) | Thai and Latin text | OFL-1.1 |
| [Roboto Mono](https://fonts.google.com/specimen/Roboto+Mono) | 5.3 (Fontsource) | Numbers | OFL-1.1 |

## Thanks

This project began with one picture. Thank you to **[vee terzy](https://www.pexels.com/@veeterzy/)**, who took [Green Leafed Tree](https://www.pexels.com/photo/green-leafed-tree-38136/) and shared it on Pexels for anyone to use. The shape of the tree and the colours of its bark come from that photo.

A copy is kept in `public/reference.jpg` so you can lay it over the model and compare. It is used under the [Pexels license](https://www.pexels.com/license/) and still belongs to its photographer. vee terzy has no part in this project and has not endorsed it.

The species, range and sources for every butterfly are listed in [SPECIES.md](models/butterflies/SPECIES.md). The photographs used as a guide are not in this repository.

## Contact

Questions, bug reports and ideas are welcome: open an issue on [GitHub](https://github.com/sirawitphaopha/tree-lab/issues), or write to

- siravitphoapha9928@gmail.com
- siravitphoapha9928@hotmail.com

If something looks wrong, send a screenshot with the hour, season and weather you had set; it makes the cause much quicker to find.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.

The reference photo, `public/reference.jpg`, is not part of this: it belongs to vee terzy and is used under the [Pexels license](https://www.pexels.com/license/).
