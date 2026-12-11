use crate::{css, layout};

pub type DisplayList = Vec<DisplayCommand>;

#[derive(Debug)]
pub enum DisplayCommand {
    SolidColor(css::Color, layout::Rect),
}

pub fn paint(layout_root: &layout::LayoutBox, canvas: &mut sdl3::render::WindowCanvas) {
    let display_list = build_display_list(layout_root);
    for item in &display_list {
        match item {
            DisplayCommand::SolidColor(color, rect) => {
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
}

pub fn build_display_list(layout_root: &layout::LayoutBox) -> DisplayList {
    let mut list = Vec::new();
    render_layout_box(&mut list, layout_root);
    return list;
}

fn render_layout_box(list: &mut DisplayList, layout_box: &layout::LayoutBox) {
    render_background(list, layout_box);
    render_borders(list, layout_box);
    // TODO: render text

    for child in &layout_box.children {
        render_layout_box(list, child);
    }
}

fn render_background(list: &mut DisplayList, layout_box: &layout::LayoutBox) {
    get_color(layout_box, "background").map(|color| {
        list.push(DisplayCommand::SolidColor(
            color,
            layout_box.dimensions.border_box(),
        ))
    });
}

fn get_color(layout_box: &layout::LayoutBox, name: &str) -> Option<css::Color> {
    match layout_box.box_type {
        layout::BoxType::BlockNode(style) | layout::BoxType::InlineNode(style) => {
            match style.value(name) {
                Some(css::Value::ColorValue(color)) => Some(color),
                _ => None,
            }
        }
        layout::BoxType::AnonymousBlock => None,
    }
}

fn render_borders(list: &mut DisplayList, layout_box: &layout::LayoutBox) {
    let color = match get_color(layout_box, "border-color") {
        Some(color) => color,
        _ => return,
    };

    let d = &layout_box.dimensions;
    let border_box = d.border_box();

    list.push(DisplayCommand::SolidColor(
        color,
        layout::Rect {
            x: border_box.x,
            y: border_box.y,
            width: d.border.left,
            height: border_box.height,
        },
    ));

    list.push(DisplayCommand::SolidColor(
        color,
        layout::Rect {
            x: border_box.x + border_box.width - d.border.right,
            y: border_box.y,
            width: d.border.right,
            height: border_box.height,
        },
    ));

    list.push(DisplayCommand::SolidColor(
        color,
        layout::Rect {
            x: border_box.x,
            y: border_box.y,
            width: border_box.width,
            height: d.border.top,
        },
    ));

    list.push(DisplayCommand::SolidColor(
        color,
        layout::Rect {
            x: border_box.x,
            y: border_box.y + border_box.height - d.border.bottom,
            width: border_box.width,
            height: d.border.bottom,
        },
    ));
}
