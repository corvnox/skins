// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin identifiers and their visual/behavioural profiles.

use core::fmt;
use core::str::FromStr;

/// Identifier of one of the built-in terminal UI skins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SkinId {
    /// macOS Terminal inspired skin: traffic lights on the left, rounded tabs.
    MacOsTerminal,
    /// iTerm2 inspired skin: flat tabs with separators and a left control cluster.
    Iterm2,
    /// kitty inspired skin: compact tabs with gaps and right-aligned glyph controls.
    #[default]
    Kitty,
    /// Windows Terminal / PowerShell inspired skin: slanted tabs, right controls.
    PowerShell,
}

impl SkinId {
    /// Every built-in skin in cycling order.
    pub const ALL: [SkinId; 4] = [
        SkinId::MacOsTerminal,
        SkinId::Iterm2,
        SkinId::Kitty,
        SkinId::PowerShell,
    ];

    /// Stable machine identifier used in configuration files.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            SkinId::MacOsTerminal => "macos-terminal",
            SkinId::Iterm2 => "iterm2",
            SkinId::Kitty => "kitty",
            SkinId::PowerShell => "powershell",
        }
    }

    /// Human readable skin name for menus and settings.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            SkinId::MacOsTerminal => "macOS Terminal",
            SkinId::Iterm2 => "iTerm2",
            SkinId::Kitty => "kitty",
            SkinId::PowerShell => "PowerShell",
        }
    }

    /// Next skin in [`SkinId::ALL`] order, wrapping around.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            SkinId::MacOsTerminal => SkinId::Iterm2,
            SkinId::Iterm2 => SkinId::Kitty,
            SkinId::Kitty => SkinId::PowerShell,
            SkinId::PowerShell => SkinId::MacOsTerminal,
        }
    }

    /// Previous skin in [`SkinId::ALL`] order, wrapping around.
    #[must_use]
    pub const fn previous(self) -> Self {
        match self {
            SkinId::MacOsTerminal => SkinId::PowerShell,
            SkinId::Iterm2 => SkinId::MacOsTerminal,
            SkinId::Kitty => SkinId::Iterm2,
            SkinId::PowerShell => SkinId::Kitty,
        }
    }
}

impl fmt::Display for SkinId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Error returned when parsing an unknown skin name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ParseSkinError;

impl fmt::Display for ParseSkinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown skin id (expected macos-terminal, iterm2, kitty or powershell)")
    }
}

impl core::error::Error for ParseSkinError {}

impl FromStr for SkinId {
    type Err = ParseSkinError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let name = input.trim();
        if name.eq_ignore_ascii_case("macos-terminal")
            || name.eq_ignore_ascii_case("macos")
            || name.eq_ignore_ascii_case("mac")
            || name.eq_ignore_ascii_case("terminal")
        {
            Ok(Self::MacOsTerminal)
        } else if name.eq_ignore_ascii_case("iterm") || name.eq_ignore_ascii_case("iterm2") {
            Ok(Self::Iterm2)
        } else if name.eq_ignore_ascii_case("kitty") {
            Ok(Self::Kitty)
        } else if name.eq_ignore_ascii_case("powershell")
            || name.eq_ignore_ascii_case("windows-terminal")
            || name.eq_ignore_ascii_case("wt")
        {
            Ok(Self::PowerShell)
        } else {
            Err(ParseSkinError)
        }
    }
}

/// Side of the titlebar that holds the window control buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ControlSide {
    /// Controls are anchored to the left edge.
    Left,
    /// Controls are anchored to the right edge.
    Right,
}

/// Visual style used to draw the window controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ControlStyle {
    /// Circle "traffic light" buttons.
    TrafficLights,
    /// Glyph buttons such as `_`, `[]` and `X`.
    Glyphs,
    /// Small filled dots.
    Dots,
}

/// Geometry and presentation of the titlebar window controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ControlsSpec {
    /// Anchored edge of the control cluster.
    pub side: ControlSide,
    /// Visual style of each control.
    pub style: ControlStyle,
    /// Logical control diameter in pixels.
    pub size: u32,
    /// Logical gap between adjacent controls in pixels.
    pub spacing: u32,
    /// Logical inset from the anchored window edge in pixels.
    pub margin: u32,
    /// Whether the titlebar shows a window title.
    pub show_title: bool,
    /// Whether the title is centred in the titlebar when space allows.
    pub title_centered: bool,
}

/// Shape and decoration style of tab slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TabStyle {
    /// Rounded macOS-style tabs.
    MacRounded,
    /// Flat iTerm2-style tabs with separators.
    ItermFlat,
    /// Compact kitty-style tabs separated by gaps.
    KittyCompact,
    /// Slanted Windows Terminal style tabs.
    WindowsSlanted,
}

/// Placement of the active-tab accent line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccentPosition {
    /// No accent line.
    None,
    /// Accent drawn along the top edge of the active tab.
    Top,
    /// Accent drawn along the bottom edge of the active tab.
    Bottom,
}

/// Geometry, decoration and colour-mix values for the tab strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabSpec {
    /// Shape style of each tab slot.
    pub style: TabStyle,
    /// Preferred logical tab height in pixels.
    pub height: u32,
    /// Maximum logical width of a tab in pixels.
    pub max_width: u32,
    /// Minimum logical width of a tab in pixels.
    pub min_width: u32,
    /// Whether tabs draw a per-tab close button.
    pub show_close: bool,
    /// Placement of the active-tab accent line.
    pub accent: AccentPosition,
    /// Whether adjacent tabs draw a separator line.
    pub separator: bool,
    /// Fill blend for the active tab, `0..=255`.
    pub active_mix: u8,
    /// Fill blend for inactive tabs, `0..=255`.
    pub inactive_mix: u8,
    /// Accent blend for the active tab, `0..=255`.
    pub active_accent_mix: u8,
    /// Logical gap between adjacent tab slots in pixels.
    pub tab_gap: u32,
}

/// Titlebar dimensions, controls and title presentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TitlebarSpec {
    /// Logical titlebar height in pixels.
    pub height: u32,
    /// Window control geometry and style.
    pub controls: ControlsSpec,
    /// Blend of the titlebar fill over the base background, `0..=255`.
    pub background_mix: u8,
    /// Relative title text scale; `1` is the base UI text scale.
    pub title_scale: u32,
    /// Whether the titlebar renders a title at all.
    pub show_title: bool,
}

/// Pane spacing, border thickness and corner radius.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SpacingSpec {
    /// Logical inner padding around the content area in pixels.
    pub padding: u32,
    /// Logical gap between panes in pixels.
    pub pane_gap: u32,
    /// Logical thickness of inactive pane borders in pixels.
    pub pane_border: u32,
    /// Logical thickness of the focused pane border in pixels.
    pub focus_border: u32,
    /// Logical corner radius in pixels; `0` means square corners.
    pub corner_radius: u32,
}

/// Complete skin description consumed by the window application.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SkinProfile {
    /// Identifier of this profile.
    pub id: SkinId,
    /// Human readable name, matching [`SkinId::label`].
    pub label: &'static str,
    /// Titlebar geometry and controls.
    pub titlebar: TitlebarSpec,
    /// Tab strip geometry and decoration.
    pub tabs: TabSpec,
    /// Pane spacing and border metrics.
    pub spacing: SpacingSpec,
    /// Whether the menu bar module is enabled by default.
    pub menu_enabled: bool,
    /// Whether the status bar module is enabled by default.
    pub status_enabled: bool,
    /// Whether the sidebar module is enabled by default.
    pub sidebar_enabled: bool,
    /// Top-level menu headings shown by the menu bar for this skin.
    pub menu_labels: &'static [&'static str],
}

const MACOS_MENU_LABELS: &[&str] = &[
    "File",
    "Shell",
    "Edit",
    "View",
    "Tabs",
    "Panes",
    "Interface",
    "Modules",
    "Window",
    "Help",
];

const ITERM2_MENU_LABELS: &[&str] = &[
    "iTerm2",
    "File",
    "Shell",
    "Edit",
    "View",
    "Tabs",
    "Panes",
    "Interface",
    "Modules",
    "Window",
    "Help",
];

const KITTY_MENU_LABELS: &[&str] = &[
    "File",
    "Edit",
    "View",
    "Tabs",
    "Layout",
    "Panes",
    "Interface",
    "Modules",
    "Help",
];

const POWERSHELL_MENU_LABELS: &[&str] = &[
    "File",
    "Edit",
    "View",
    "Tabs",
    "Panes",
    "Interface",
    "Modules",
    "Help",
];

const MACOS_TERMINAL_PROFILE: SkinProfile = SkinProfile {
    id: SkinId::MacOsTerminal,
    label: SkinId::MacOsTerminal.label(),
    titlebar: TitlebarSpec {
        height: 28,
        controls: ControlsSpec {
            side: ControlSide::Left,
            style: ControlStyle::TrafficLights,
            size: 12,
            spacing: 8,
            margin: 10,
            show_title: true,
            title_centered: true,
        },
        background_mix: 200,
        title_scale: 1,
        show_title: true,
    },
    tabs: TabSpec {
        style: TabStyle::MacRounded,
        height: 28,
        max_width: 220,
        min_width: 120,
        show_close: false,
        accent: AccentPosition::None,
        separator: false,
        active_mix: 210,
        inactive_mix: 140,
        active_accent_mix: 64,
        tab_gap: 2,
    },
    spacing: SpacingSpec {
        padding: 10,
        pane_gap: 4,
        pane_border: 1,
        focus_border: 2,
        corner_radius: 10,
    },
    menu_enabled: true,
    status_enabled: false,
    sidebar_enabled: false,
    menu_labels: MACOS_MENU_LABELS,
};

const ITERM2_PROFILE: SkinProfile = SkinProfile {
    id: SkinId::Iterm2,
    label: SkinId::Iterm2.label(),
    titlebar: TitlebarSpec {
        height: 30,
        controls: ControlsSpec {
            side: ControlSide::Left,
            style: ControlStyle::Glyphs,
            size: 14,
            spacing: 6,
            margin: 10,
            show_title: true,
            title_centered: false,
        },
        background_mix: 230,
        title_scale: 1,
        show_title: true,
    },
    tabs: TabSpec {
        style: TabStyle::ItermFlat,
        height: 30,
        max_width: 240,
        min_width: 120,
        show_close: true,
        accent: AccentPosition::Top,
        separator: true,
        active_mix: 255,
        inactive_mix: 180,
        active_accent_mix: 180,
        tab_gap: 0,
    },
    spacing: SpacingSpec {
        padding: 6,
        pane_gap: 3,
        pane_border: 1,
        focus_border: 2,
        corner_radius: 4,
    },
    menu_enabled: true,
    status_enabled: true,
    sidebar_enabled: false,
    menu_labels: ITERM2_MENU_LABELS,
};

const KITTY_PROFILE: SkinProfile = SkinProfile {
    id: SkinId::Kitty,
    label: SkinId::Kitty.label(),
    titlebar: TitlebarSpec {
        height: 32,
        controls: ControlsSpec {
            side: ControlSide::Right,
            style: ControlStyle::Glyphs,
            size: 14,
            spacing: 6,
            margin: 8,
            show_title: true,
            title_centered: false,
        },
        background_mix: 190,
        title_scale: 1,
        show_title: true,
    },
    tabs: TabSpec {
        style: TabStyle::KittyCompact,
        height: 30,
        max_width: 180,
        min_width: 90,
        show_close: true,
        accent: AccentPosition::Top,
        separator: false,
        active_mix: 235,
        inactive_mix: 120,
        active_accent_mix: 200,
        tab_gap: 6,
    },
    spacing: SpacingSpec {
        padding: 4,
        pane_gap: 2,
        pane_border: 1,
        focus_border: 2,
        corner_radius: 0,
    },
    menu_enabled: false,
    status_enabled: false,
    sidebar_enabled: false,
    menu_labels: KITTY_MENU_LABELS,
};

const POWERSHELL_PROFILE: SkinProfile = SkinProfile {
    id: SkinId::PowerShell,
    label: SkinId::PowerShell.label(),
    titlebar: TitlebarSpec {
        height: 32,
        controls: ControlsSpec {
            side: ControlSide::Right,
            style: ControlStyle::Glyphs,
            size: 16,
            spacing: 4,
            margin: 6,
            show_title: true,
            title_centered: false,
        },
        background_mix: 240,
        title_scale: 1,
        show_title: true,
    },
    tabs: TabSpec {
        style: TabStyle::WindowsSlanted,
        height: 34,
        max_width: 240,
        min_width: 110,
        show_close: true,
        accent: AccentPosition::Bottom,
        separator: true,
        active_mix: 240,
        inactive_mix: 130,
        active_accent_mix: 220,
        tab_gap: 4,
    },
    spacing: SpacingSpec {
        padding: 8,
        pane_gap: 4,
        pane_border: 1,
        focus_border: 2,
        corner_radius: 2,
    },
    menu_enabled: true,
    status_enabled: true,
    sidebar_enabled: false,
    menu_labels: POWERSHELL_MENU_LABELS,
};

/// Returns the built-in profile for `id`.
#[must_use]
pub const fn profile(id: SkinId) -> SkinProfile {
    match id {
        SkinId::MacOsTerminal => MACOS_TERMINAL_PROFILE,
        SkinId::Iterm2 => ITERM2_PROFILE,
        SkinId::Kitty => KITTY_PROFILE,
        SkinId::PowerShell => POWERSHELL_PROFILE,
    }
}
