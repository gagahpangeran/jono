use std::{
    env,
    fs::{self},
    path,
    time::Duration,
};

mod css;
mod dom;
mod html;
mod layout;
mod painting;
mod parser;
mod style;

const DEFAULT_WIDTH: u32 = 800;
const DEFAULT_HEIGHT: u32 = 600;

fn main() {
    let mut opts = getopts::Options::new();
    opts.optopt("i", "input", "Input file", "FILENAME");

    let matches = opts.parse(env::args().skip(1)).unwrap();
    let str_arg = |flag: &str, default: &str| -> String {
        matches.opt_str(flag).unwrap_or(default.to_string())
    };

    let input = str_arg("i", "examples/test.html");
    let html = fs::read_to_string(&input).unwrap();
    let base_dir = path::Path::new(&input)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| path::Path::new("."));

    let mut viewport: layout::Dimensions = Default::default();
    viewport.content.width = DEFAULT_WIDTH as f32;
    viewport.content.height = DEFAULT_HEIGHT as f32;

    let document = html::parse(html, base_dir);
    let style_root = document.style_tree();
    let layout_root = layout::layout_tree(&style_root, viewport);

    let display_list = painting::build_display_list(&layout_root);

    let sdl = sdl3::init().unwrap();
    let sdl_video = sdl.video().unwrap();

    let window = sdl_video
        .window("Jono Browser", DEFAULT_WIDTH, DEFAULT_HEIGHT)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas();
    canvas.set_draw_color(sdl3::pixels::Color::WHITE);
    canvas.clear();

    let mut event_pump = sdl.event_pump().unwrap();
    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                sdl3::event::Event::Quit { .. } => break 'running,
                _ => {}
            }
        }

        for item in &display_list {
            match item {
                painting::DisplayCommand::SolidColor(color, rect) => {
                    canvas.set_draw_color(sdl3::pixels::Color::RGBA(
                        color.r, color.g, color.b, color.a,
                    ));
                    canvas
                        .fill_rect(sdl3::render::FRect::new(
                            rect.x,
                            rect.y,
                            rect.width,
                            rect.height,
                        ))
                        .unwrap();
                }
            }
        }

        canvas.present();

        // 60 fps stuffs
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }
}
