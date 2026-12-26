// SPDX-License-Identifier: GPL-3.0-or-later

//! DPI scale normalization and pixel rounding shared by the layout helpers.

/// Returns a usable positive finite scale factor, falling back to `1.0`.
pub(crate) fn normalize_scale(scale: f64) -> f64 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

/// Scales a logical pixel value by `scale`, rounding to the nearest pixel and
/// saturating at the `u32` bounds.
pub(crate) fn scaled_px(value: u32, scale: f64) -> u32 {
    let raw = f64::from(value) * normalize_scale(scale);
    if raw <= 0.0 {
        0
    } else if raw >= f64::from(u32::MAX) {
        u32::MAX
    } else {
        // `no_std` has no `f64::round`; adding one half and truncating rounds
        // positive finite values to the nearest pixel (half away from zero).
        (raw + 0.5) as u32
    }
}
