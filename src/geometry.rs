// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure rectangle geometry for the titlebar, window controls and tab strip.

use alloc::vec::Vec;

use crate::modules::{ModuleId, ModuleSet};
use crate::scale::{normalize_scale, scaled_px};
use crate::skin::{ControlSide, ControlsSpec, SkinId, TabSpec, profile};

/// Logical height of the menu bar module in pixels.
pub const MENU_BAR_HEIGHT: u32 = 24;

/// Logical height of the status bar module in pixels.
pub const STATUS_BAR_HEIGHT: u32 = 22;

/// Logical width of the sidebar module in pixels.
pub const SIDEBAR_WIDTH: u32 = 200;

/// Axis-aligned pixel rectangle using half-open bounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rect {
    /// Left edge in pixels.
    pub x: u32,
    /// Top edge in pixels.
    pub y: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl Rect {
    /// Creates a rectangle from its origin and size.
    #[must_use]
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Exclusive right edge, saturating at `u32::MAX`.
    #[must_use]
    pub const fn right(self) -> u32 {
        self.x.saturating_add(self.width)
    }

    /// Exclusive bottom edge, saturating at `u32::MAX`.
    #[must_use]
    pub const fn bottom(self) -> u32 {
        self.y.saturating_add(self.height)
    }

    /// Whether the rectangle has zero area.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// Whether `(x, y)` lies inside the half-open rectangle.
    ///
    /// Non-finite coordinates and empty rectangles always return `false`.
    #[must_use]
    pub fn contains_point(&self, x: f64, y: f64) -> bool {
        if !x.is_finite() || !y.is_finite() || self.width == 0 || self.height == 0 {
            return false;
        }
        let left = f64::from(self.x);
        let top = f64::from(self.y);
        x >= left
            && y >= top
            && x < left + f64::from(self.width)
            && y < top + f64::from(self.height)
    }

    /// Whether two rectangles share at least one pixel of area.
    ///
    /// Empty rectangles never overlap anything.
    #[must_use]
    pub const fn overlaps(self, other: Self) -> bool {
        self.width > 0
            && self.height > 0
            && other.width > 0
            && other.height > 0
            && self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }
}

/// Interactive window control drawn on the custom titlebar.
///
/// Logical order, also used by [`titlebar_buttons`] and [`button_rects`], is
/// `[Minimize, Maximize, Close]`. It is the left-to-right visual order on both
/// sides of the titlebar; right-side controls are anchored to the right edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitlebarButton {
    /// Minimize the window.
    Minimize,
    /// Toggle maximize/restore.
    Maximize,
    /// Close the window.
    Close,
}

impl TitlebarButton {
    /// Buttons in logical and left-to-right visual order.
    pub const ALL: [TitlebarButton; 3] = [
        TitlebarButton::Minimize,
        TitlebarButton::Maximize,
        TitlebarButton::Close,
    ];

    /// Accessible name for the button.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            TitlebarButton::Minimize => "Minimize",
            TitlebarButton::Maximize => "Maximize",
            TitlebarButton::Close => "Close",
        }
    }

    /// ASCII icon used by the built-in bitmap UI font.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            TitlebarButton::Minimize => "_",
            TitlebarButton::Maximize => "[]",
            TitlebarButton::Close => "X",
        }
    }
}

/// Physical-pixel heights of the chrome bars and the sidebar width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ChromeLayout {
    /// Titlebar height in physical pixels (`0` unless custom mode with titlebar).
    pub titlebar_height: u32,
    /// Tab strip height in physical pixels (`0` when the tab bar is detached).
    pub tab_bar_height: u32,
    /// Menu bar height in physical pixels (`0` when detached).
    pub menu_bar_height: u32,
    /// Status bar height in physical pixels (`0` when detached).
    pub status_bar_height: u32,
    /// Sidebar width in physical pixels (`0` when detached).
    pub sidebar_width: u32,
}

/// Computes the physical chrome dimensions for `skin` and the attached modules.
///
/// `scale` is the DPI factor; non-finite or non-positive values fall back to
/// `1.0`. Logical pixel values are scaled and rounded to the nearest pixel and
/// saturate at the `u32` bounds. The titlebar height comes from `skin` and is
/// only present when `titlebar_mode_custom` is true and the titlebar module is
/// attached; when present it is at least one pixel. The tab bar uses
/// `tab_bar_height_config` as its logical height. Menu bar, status bar and
/// sidebar use [`MENU_BAR_HEIGHT`], [`STATUS_BAR_HEIGHT`] and
/// [`SIDEBAR_WIDTH`] respectively when their modules are attached.
#[must_use]
pub fn chrome_layout(
    skin: SkinId,
    modules: ModuleSet,
    titlebar_mode_custom: bool,
    tab_bar_height_config: u32,
    scale: f64,
) -> ChromeLayout {
    let factor = normalize_scale(scale);
    let titlebar_height = if titlebar_mode_custom && modules.contains(ModuleId::Titlebar) {
        scaled_px(profile(skin).titlebar.height, factor).max(1)
    } else {
        0
    };
    let tab_bar_height = if modules.contains(ModuleId::TabBar) {
        scaled_px(tab_bar_height_config, factor)
    } else {
        0
    };
    let menu_bar_height = if modules.contains(ModuleId::MenuBar) {
        scaled_px(MENU_BAR_HEIGHT, factor)
    } else {
        0
    };
    let status_bar_height = if modules.contains(ModuleId::StatusBar) {
        scaled_px(STATUS_BAR_HEIGHT, factor)
    } else {
        0
    };
    let sidebar_width = if modules.contains(ModuleId::Sidebar) {
        scaled_px(SIDEBAR_WIDTH, factor)
    } else {
        0
    };
    ChromeLayout {
        titlebar_height,
        tab_bar_height,
        menu_bar_height,
        status_bar_height,
        sidebar_width,
    }
}

/// Computes the control button rectangles and the effective inter-button gap.
///
/// `window_width` and `bar_height` are physical pixels. `controls.size`,
/// `controls.spacing` and `controls.margin` are logical and scaled by `scale`.
/// Buttons are square, clamped to the bar height, vertically centred, and
/// clamped horizontally so three buttons plus their margins never exceed the
/// window width.
fn button_layout(
    window_width: u32,
    bar_height: u32,
    controls: ControlsSpec,
    scale: f64,
) -> ([Rect; 3], u32) {
    let factor = normalize_scale(scale);
    let margin = scaled_px(controls.margin, factor);
    let requested_gap = scaled_px(controls.spacing, factor);
    let requested_side = scaled_px(controls.size, factor);

    let mut side = requested_side.min(bar_height);
    let mut gap = requested_gap;
    let available = u64::from(window_width.saturating_sub(margin));
    let mut needed = 3 * u64::from(side) + 2 * u64::from(gap);
    if needed > available {
        let buttons_only = 3 * u64::from(side);
        if buttons_only <= available {
            gap = ((available - buttons_only) / 2) as u32;
        } else {
            gap = 0;
            side = (available / 3) as u32;
        }
        needed = 3 * u64::from(side) + 2 * u64::from(gap);
    }
    let total = needed as u32;
    let start = match controls.side {
        ControlSide::Left => margin.min(window_width),
        ControlSide::Right => window_width.saturating_sub(margin).saturating_sub(total),
    };
    let y = bar_height.saturating_sub(side) / 2;
    let stride = side.saturating_add(gap);
    let mut rects = [Rect::new(start, y, side, side); 3];
    for (index, rect) in rects.iter_mut().enumerate() {
        let offset = (index as u32).saturating_mul(stride);
        let x = start.saturating_add(offset);
        *rect = Rect::new(x, y, side, side);
    }
    (rects, gap)
}

/// Computes the three titlebar control rectangles.
///
/// The returned array is ordered `[Minimize, Maximize, Close]`, the same
/// left-to-right order used on screen. `window_width` and `bar_height` are
/// physical pixels; `controls.size`, `controls.spacing` and `controls.margin`
/// are logical and scaled by `scale` (invalid scales fall back to `1.0`).
/// Buttons never overflow a tiny window: they shrink spacing first, then their
/// size, and can collapse to zero-width rectangles at the window edge.
#[must_use]
pub fn titlebar_buttons(
    window_width: u32,
    bar_height: u32,
    controls: ControlsSpec,
    scale: f64,
) -> [Rect; 3] {
    button_layout(window_width, bar_height, controls, scale).0
}

/// Computes the titlebar control rectangles paired with their button identity.
///
/// The array is ordered `[Minimize, Maximize, Close]`; see [`titlebar_buttons`]
/// for the geometry rules.
#[must_use]
pub fn button_rects(
    window_width: u32,
    bar_height: u32,
    controls: ControlsSpec,
    scale: f64,
) -> [(TitlebarButton, Rect); 3] {
    let rects = titlebar_buttons(window_width, bar_height, controls, scale);
    [
        (TitlebarButton::Minimize, rects[0]),
        (TitlebarButton::Maximize, rects[1]),
        (TitlebarButton::Close, rects[2]),
    ]
}

/// Computes the draggable titlebar area and the title text area.
///
/// Both rectangles span the full titlebar height, lie outside the window
/// control buttons, and are disjoint from each other. `window_width` and
/// `bar_height` are physical pixels; control metrics are scaled by `scale`.
///
/// When `controls.show_title` is false the title rectangle has zero width and
/// the whole free area is returned as the drag rectangle. When
/// `controls.title_centered` is true the title is centred on the window when
/// there is room and clamped into the space beside the controls; the drag
/// rectangle is the larger remaining side. Otherwise the title starts at the
/// free edge beside the controls and the drag rectangle fills the rest.
fn title_regions(
    window_width: u32,
    bar_height: u32,
    controls: ControlsSpec,
    scale: f64,
) -> (Rect, Rect) {
    let (rects, gap) = button_layout(window_width, bar_height, controls, scale);
    let (free_start, free_end) = match controls.side {
        ControlSide::Left => {
            let start = rects[2].right().saturating_add(gap).min(window_width);
            (start, window_width)
        }
        ControlSide::Right => {
            let end = rects[0].x.saturating_sub(gap).min(window_width);
            (0, end)
        }
    };
    let free_width = free_end.saturating_sub(free_start);
    if !controls.show_title {
        return (
            Rect::new(free_start, 0, 0, bar_height),
            Rect::new(free_start, 0, free_width, bar_height),
        );
    }

    let title_width = free_width.min(window_width / 2);
    let title_x = if controls.title_centered {
        let desired = (window_width - title_width) / 2;
        desired.clamp(free_start, free_end.saturating_sub(title_width))
    } else {
        free_start
    };
    let title = Rect::new(title_x, 0, title_width, bar_height);
    if title_width == 0 {
        return (title, Rect::new(free_start, 0, free_width, bar_height));
    }

    let title_right = title.right();
    let drag = if controls.title_centered {
        let left_gap = title.x.saturating_sub(free_start);
        let right_gap = free_end.saturating_sub(title_right);
        if left_gap >= right_gap {
            Rect::new(free_start, 0, left_gap, bar_height)
        } else {
            Rect::new(title_right, 0, right_gap, bar_height)
        }
    } else {
        Rect::new(
            title_right,
            0,
            free_end.saturating_sub(title_right),
            bar_height,
        )
    };
    (title, drag)
}

/// Computes the draggable titlebar rectangle.
///
/// `window_width` and `bar_height` are physical pixels; control metrics are
/// scaled by `scale`. The rectangle spans the titlebar height, never overlaps
/// the control buttons or the title rectangle, and may be empty on tiny
/// windows. A host may also treat [`titlebar_title_rect`] as draggable.
#[must_use]
pub fn titlebar_drag_rect(
    window_width: u32,
    bar_height: u32,
    controls: ControlsSpec,
    scale: f64,
) -> Rect {
    title_regions(window_width, bar_height, controls, scale).1
}

/// Computes the title text rectangle.
///
/// `window_width` and `bar_height` are physical pixels; control metrics are
/// scaled by `scale`. The rectangle spans the titlebar height, never overlaps
/// the control buttons or the drag rectangle, and has zero width when
/// `controls.show_title` is false or there is no room left.
#[must_use]
pub fn titlebar_title_rect(
    window_width: u32,
    bar_height: u32,
    controls: ControlsSpec,
    scale: f64,
) -> Rect {
    title_regions(window_width, bar_height, controls, scale).0
}

/// One laid-out tab slot in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabSlot {
    /// Left edge in pixels.
    pub x: u32,
    /// Top edge in pixels.
    pub y: u32,
    /// Slot width in pixels.
    pub width: u32,
    /// Slot height in pixels.
    pub height: u32,
    /// Whether this slot is the active tab.
    pub active: bool,
}

/// Lays out `count` tab slots from the left edge of a tab bar.
///
/// `window_width` and `height` are physical pixels; `spec.min_width`,
/// `spec.max_width` and `spec.tab_gap` are logical and scaled by `scale`
/// (invalid scales fall back to `1.0`). One slot is returned per tab unless
/// `count`, `window_width` or `height` is zero. Each slot gets the usable width
/// per tab clamped to `[min_width, max_width]` and consecutive slots are
/// separated by `tab_gap`. When `active` is out of range no slot is active.
#[must_use]
pub fn layout_tabs(
    window_width: u32,
    count: usize,
    active: usize,
    spec: &TabSpec,
    height: u32,
    scale: f64,
) -> Vec<TabSlot> {
    if count == 0 || window_width == 0 || height == 0 {
        return Vec::new();
    }
    let factor = normalize_scale(scale);
    let max_width = scaled_px(spec.max_width, factor).max(1);
    let min_width = scaled_px(spec.min_width, factor).max(1).min(max_width);
    let gap = scaled_px(spec.tab_gap, factor);

    let slots = u32::try_from(count).unwrap_or(u32::MAX);
    let total_gap = u64::from(slots.saturating_sub(1))
        .saturating_mul(u64::from(gap))
        .min(u64::from(u32::MAX));
    let usable = u64::from(window_width).saturating_sub(total_gap);
    let per_tab = usable / u64::from(slots.max(1));
    let width = per_tab.clamp(u64::from(min_width), u64::from(max_width)) as u32;
    let stride = width.saturating_add(gap);

    let mut tabs = Vec::with_capacity(count);
    for index in 0..count {
        let x = u32::try_from(index)
            .unwrap_or(u32::MAX)
            .saturating_mul(stride);
        tabs.push(TabSlot {
            x,
            y: 0,
            width,
            height,
            active: index == active,
        });
    }
    tabs
}
