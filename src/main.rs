use std::{
    env,
    fs::{self, File},
    io::BufWriter,
    path,
};

mod css;
mod dom;
mod html;
mod layout;
mod painting;
mod parser;
mod style;

fn main() {
    let mut opts = getopts::Options::new();
    opts.optopt("i", "input", "Input file", "FILENAME");
    opts.optopt("o", "output", "Output file", "FILENAME");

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

    let filename = str_arg("o", "output/output.png");

    let mut viewport: layout::Dimensions = Default::default();
    viewport.content.width = 800.0;
    viewport.content.height = 600.0;

    let document = html::parse(html, base_dir);
    let style_root = document.style_tree();
    let layout_root = layout::layout_tree(&style_root, viewport);

    save_to_image(&layout_root, &viewport, &filename);
}

fn save_to_image(layout: &layout::LayoutBox, viewport: &layout::Dimensions, filename: &str) {
    let mut file = BufWriter::new(File::create(&filename).unwrap());

    let canvas = painting::paint(&layout, viewport.content);
    let (w, h) = (canvas.width as u32, canvas.height as u32);
    let img = image::ImageBuffer::from_fn(w, h, move |x, y| {
        let color = canvas.pixels[(y * w + x) as usize];
        image::Rgba([color.r, color.g, color.b, color.a])
    });

    let ok = image::DynamicImage::ImageRgba8(img)
        .write_to(&mut file, image::ImageFormat::Png)
        .is_ok();

    if ok {
        println!("Saved output as {}", filename);
    } else {
        println!("Error saving output as {}", filename);
    }
}
