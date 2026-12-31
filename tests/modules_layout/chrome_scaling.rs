// SPDX-License-Identifier: GPL-3.0-or-later

//! DPI scaling behavior and safety for chrome layout.

use corvnox_skins::{ModuleSet, SkinId, chrome_layout};

#[test]
fn chrome_layout_scales_every_field() {
    let double = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, 2.0);
    assert_eq!(double.titlebar_height, 64);
    assert_eq!(double.tab_bar_height, 56);
    assert_eq!(double.menu_bar_height, 48);
    assert_eq!(double.status_bar_height, 44);
    assert_eq!(double.sidebar_width, 400);

    let fractional = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, 1.5);
    assert_eq!(fractional.titlebar_height, 48);
    assert_eq!(fractional.tab_bar_height, 42);
    assert_eq!(fractional.menu_bar_height, 36);
    assert_eq!(fractional.status_bar_height, 33);
    assert_eq!(fractional.sidebar_width, 300);

    let mac_double = chrome_layout(SkinId::MacOsTerminal, ModuleSet::ALL, true, 30, 2.0);
    assert_eq!(mac_double.titlebar_height, 56);
    let shell_double = chrome_layout(SkinId::PowerShell, ModuleSet::ALL, true, 30, 2.0);
    assert_eq!(shell_double.titlebar_height, 64);
}

#[test]
fn chrome_layout_scale_is_dpi_safe() {
    let baseline = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, 1.0);
    for scale in [
        0.0,
        -0.0,
        -1.0,
        -100.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let layout = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, scale);
        assert_eq!(layout, baseline, "scale {scale}");
    }

    let huge = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, 1.0e12);
    assert_eq!(huge.titlebar_height, u32::MAX);
    assert_eq!(huge.tab_bar_height, u32::MAX);
    assert_eq!(huge.menu_bar_height, u32::MAX);
    assert_eq!(huge.status_bar_height, u32::MAX);
    assert_eq!(huge.sidebar_width, u32::MAX);

    let tiny = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, 0.000_001);
    assert_eq!(tiny.titlebar_height, 1);
    assert_eq!(tiny.tab_bar_height, 0);
    assert_eq!(tiny.menu_bar_height, 0);
    assert_eq!(tiny.status_bar_height, 0);
    assert_eq!(tiny.sidebar_width, 0);
}
