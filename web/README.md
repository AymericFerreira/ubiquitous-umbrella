# The viewer

This folder has two pages.
Both use [three.js](https://threejs.org/).

- **The web page** (`index.html`) shows points in and on every shape.
  It can put a common wrong method next to the right one.
  The points come from the Rust core, built as WebAssembly in `crates/wasm`.
- **The page of `plot`** (`plot.html`) shows the points of the Python function `plot`.

The wrong methods are only in `src/wrong.ts`.
They follow the lessons in `doc/`.

## What you need

- [Node.js](https://nodejs.org/) 24 or newer.
- Rust, with the WebAssembly target: `rustup target add wasm32-unknown-unknown`.
- The `wasm-bindgen` command, in the version that `crates/wasm/Cargo.toml` asks for:
  `cargo install wasm-bindgen-cli --version 0.2.130 --locked`.

You need none of this to install the Python package.

## Commands

Run them in this folder.

| Command | What it does |
| --- | --- |
| `npm ci` | Installs the tools. Run it first. |
| `npm run dev` | Opens a local server that reloads the page after a change. |
| `npm run build` | Builds the page in `dist/`. |
| `npx vite preview` | Shows the built page. |
| `npm run build:plot` | Builds the page of `plot` again. |
| `npm run check` | Builds the WebAssembly file, then checks the types, and that the page of `plot` is up to date. |
| `npm test` | Builds the page and runs all the checks. It needs Chromium. |

`dist/` has only files, with relative addresses.
So it works in any folder of a site, without a special server.

The tests use `/usr/bin/chromium`.
Set `CHROMIUM` to use another one.
By default they draw with the graphics card.
On a computer without one, set `ANGLE=--use-angle=swiftshader`.

## Why a built file is in git

`npm run build:plot` writes `python/ubiquitous_umbrella/_plot.html`.
This file is in git, although it is built.
So `pip install` from source needs no Node.js, and the package works without internet.
After a change in `plot.html`, `src/` or the version of three.js, build it again and commit it.
`npm run check` fails when you forget.

## Many points

- The page asks before it makes more than 5 million points.
- `plot` refuses more than 50 million points.
  On a computer with 46 GB of memory, Chromium opened a file with 120 million points in 3D.
  With 180 million points, one list is larger than 2 GB, and Chromium refused.
- Points smaller than one pixel are paler.
  So you still see where they crowd.
