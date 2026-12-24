use std::{path::Path, process::ExitCode};

use clap::Parser;
use umbrella_viewer::{
    app,
    cli::Options,
    render::{Renderer, Text},
    text::{describe, Facts},
};

fn main() -> ExitCode {
    let options = Options::parse();
    let result = match &options.png {
        Some(path) => save_picture(&options, path),
        None => app::run(&options),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn save_picture(options: &Options, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut renderer = Renderer::offscreen()?;
    let scene = options.scene();
    let target = renderer.new_target(options.size);
    let view = target.create_view(&Default::default());
    for _ in 0..options.frames {
        renderer.render(&scene, &view, options.size, &Text::default(), true)?;
        renderer.gpu().wait()?;
    }
    let facts = Facts {
        total: renderer.total(),
        speed: None,
        times: renderer.times(),
        paused: false,
    };
    let mut text = Text::default();
    if !options.no_text {
        text.lines = describe(&scene, &facts);
        text.zoom = 2;
    }
    // Nothing new is counted here, so this is the last frame with its text.
    let picture = renderer.picture(&scene, options.size, &text, false)?;
    picture.save(path)
}
