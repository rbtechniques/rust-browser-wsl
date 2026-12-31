#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoxRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub rail: BoxRect,
    pub toolbar: BoxRect,
    pub content: BoxRect,
    pub menu: BoxRect,
}

pub fn layout(width: u32, height: u32, scale: f64) -> Layout {
    let width = width.max(2);
    let height = height.max(2);
    let rail = ((52.0 * scale).round() as u32).clamp(1, width - 1);
    let toolbar = ((46.0 * scale).round() as u32).clamp(1, height - 1);
    let available_width = width - rail;
    let available_height = height - toolbar;
    let menu_width = ((380.0 * scale).round() as u32).clamp(1, available_width);
    let menu_height = ((740.0 * scale).round() as u32).clamp(1, available_height);
    Layout {
        rail: BoxRect {
            x: 0,
            y: 0,
            width: rail,
            height,
        },
        toolbar: BoxRect {
            x: rail,
            y: 0,
            width: available_width,
            height: toolbar,
        },
        content: BoxRect {
            x: rail,
            y: toolbar,
            width: available_width,
            height: available_height,
        },
        menu: BoxRect {
            x: width - menu_width,
            y: toolbar,
            width: menu_width,
            height: menu_height,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn popup_overlays_content_without_changing_page_bounds() {
        let l = layout(1280, 800, 1.0);
        assert_eq!(
            l.content,
            BoxRect {
                x: 52,
                y: 46,
                width: 1228,
                height: 754
            }
        );
        assert_eq!(
            l.menu,
            BoxRect {
                x: 900,
                y: 46,
                width: 380,
                height: 740
            }
        );
        let small = layout(400, 330, 1.0);
        assert_eq!(small.menu, small.content);
        let scaled = layout(1600, 1000, 1.5);
        assert_eq!(scaled.menu.width, 570);
        assert_eq!(scaled.menu.x + scaled.menu.width, 1600);
        assert_eq!(scaled.content.y, scaled.toolbar.height);
    }
}
