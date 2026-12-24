# Viewer

A window that shows random points while the graphics card makes them.
The points never go through the CPU.
It is an experiment, and it is not published.

```sh
cargo run --release -p ubiquitous-umbrella-viewer -- --mode live --points 100m
cargo run --release -p ubiquitous-umbrella-viewer -- --help
```

Press H in the window to see the keys.
It shows all 13 shapes of the library, with the sizes and the first view of the web page.
The key S goes to the next shape, and `--shape` picks one.

## Modes

- `stored` makes the points once, and draws the same ones in each frame.
  They must fit in the memory of the graphics card, at 12 bytes per point.
- `live` makes new points for each frame, and forgets the old ones.
- `build-up` adds new points in each frame, until the camera moves.

`live` and `build-up` count each point as soon as it is made.
So they need no memory for points.

No frame repeats the random numbers of another frame.
The random stream is cut in blocks of 16384 points, and each frame takes the next blocks.
A pause keeps the same blocks, so the points stand still.

## Colors

Each pixel counts its points.
The color follows the count in a straight line: blue is the mean of the pixels that are not empty, and white is twice the mean or more.
The key L changes to a logarithm, where white is the pixel with the most points.
The counts of `build-up` have 64 bits, so they do not overflow.

## Ways to draw

- `direct` makes and counts the points in one compute shader.
- `compute` stores the points, then counts them in a compute shader.
- `raster` stores the points, then draws them as normal GPU points.

`auto` takes `compute` for `stored`, and `direct` for the other modes.
`raster` was the slowest in our tests.
It is there to compare.

## Tests and speed

```sh
cargo test --release -p ubiquitous-umbrella-viewer
cargo run --release -p ubiquitous-umbrella-viewer --example speed
```

Without a graphics card, the tests say so and pass.
Set `UMBRELLA_REQUIRE_GPU=1` to make them fail instead.

The speed depends on the zoom: the same points take longer when they cover more pixels.
