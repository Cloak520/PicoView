pub mod exif_panel;
pub mod filmstrip;
pub mod toolbar;
pub mod viewer;
pub mod welcome;

pub mod theme {
    use gpui::{rgba, Rgba};

    pub const BG_MASK: Rgba = Rgba {
        r: 14.0 / 255.0,
        g: 14.0 / 255.0,
        b: 18.0 / 255.0,
        a: 0.76,
    };
    pub const VIEWER_BG_MASK: Rgba = Rgba {
        r: 14.0 / 255.0,
        g: 14.0 / 255.0,
        b: 18.0 / 255.0,
        a: 0.66,
    };
    pub const CARD_BG: Rgba = Rgba {
        r: 23.0 / 255.0,
        g: 23.0 / 255.0,
        b: 26.0 / 255.0,
        a: 0.85,
    };
    pub const CARD_BG_STRONG: Rgba = Rgba {
        r: 23.0 / 255.0,
        g: 23.0 / 255.0,
        b: 26.0 / 255.0,
        a: 0.94,
    };
    pub const SURFACE_SUBTLE: Rgba = Rgba {
        r: 38.0 / 255.0,
        g: 38.0 / 255.0,
        b: 42.0 / 255.0,
        a: 0.75,
    };
    pub const SURFACE_HOVER: Rgba = Rgba {
        r: 64.0 / 255.0,
        g: 64.0 / 255.0,
        b: 72.0 / 255.0,
        a: 0.85,
    };
    pub const OVERLAY_BTN_BG: Rgba = Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.45,
    };
    pub const OVERLAY_BTN_HOVER: Rgba = Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.75,
    };
    pub const DRAG_OVERLAY_BG: Rgba = Rgba {
        r: 23.0 / 255.0,
        g: 37.0 / 255.0,
        b: 84.0 / 255.0,
        a: 0.45,
    };
    pub const BORDER_SUBTLE: Rgba = Rgba {
        r: 63.0 / 255.0,
        g: 63.0 / 255.0,
        b: 70.0 / 255.0,
        a: 0.6,
    };
    pub const BORDER_DARK: Rgba = Rgba {
        r: 39.0 / 255.0,
        g: 39.0 / 255.0,
        b: 42.0 / 255.0,
        a: 0.85,
    };
    pub const TEXT_WHITE: Rgba = Rgba {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };
    pub const TEXT_PRIMARY: Rgba = Rgba {
        r: 212.0 / 255.0,
        g: 212.0 / 255.0,
        b: 216.0 / 255.0,
        a: 1.0,
    };
    pub const TEXT_MUTED: Rgba = Rgba {
        r: 161.0 / 255.0,
        g: 161.0 / 255.0,
        b: 170.0 / 255.0,
        a: 1.0,
    };
    pub const TEXT_DIM: Rgba = Rgba {
        r: 113.0 / 255.0,
        g: 113.0 / 255.0,
        b: 122.0 / 255.0,
        a: 1.0,
    };
    pub const ACCENT_BLUE: Rgba = Rgba {
        r: 59.0 / 255.0,
        g: 130.0 / 255.0,
        b: 246.0 / 255.0,
        a: 1.0,
    };
    pub const ACCENT_BLUE_LIGHT: Rgba = Rgba {
        r: 96.0 / 255.0,
        g: 165.0 / 255.0,
        b: 250.0 / 255.0,
        a: 1.0,
    };
    pub const ACCENT_BLUE_SOFT: Rgba = Rgba {
        r: 59.0 / 255.0,
        g: 130.0 / 255.0,
        b: 246.0 / 255.0,
        a: 0.2,
    };
    pub const EMERALD_400: Rgba = Rgba {
        r: 52.0 / 255.0,
        g: 211.0 / 255.0,
        b: 153.0 / 255.0,
        a: 1.0,
    };
    pub const DANGER_BG_HOVER: Rgba = Rgba {
        r: 69.0 / 255.0,
        g: 10.0 / 255.0,
        b: 10.0 / 255.0,
        a: 0.7,
    };
    pub const DANGER_TEXT: Rgba = Rgba {
        r: 248.0 / 255.0,
        g: 113.0 / 255.0,
        b: 113.0 / 255.0,
        a: 1.0,
    };

    pub fn top_bar_gradient_bg() -> gpui::Rgba {
        rgba(0x00000080)
    }
}
