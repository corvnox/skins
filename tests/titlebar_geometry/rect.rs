// SPDX-License-Identifier: GPL-3.0-or-later

//! Half-open rectangle helper behavior.

use corvnox_skins::Rect;

#[test]
fn rect_helpers_use_half_open_bounds_and_saturate() {
    let rect = Rect::new(10, 20, 30, 40);
    assert_eq!(rect.right(), 40);
    assert_eq!(rect.bottom(), 60);
    assert!(!rect.is_empty());
    assert!(rect.contains_point(10.0, 20.0));
    assert!(rect.contains_point(39.9, 59.9));
    assert!(!rect.contains_point(40.0, 20.0));
    assert!(!rect.contains_point(10.0, 60.0));
    assert!(!rect.contains_point(9.99, 20.0));
    assert!(!rect.contains_point(f64::NAN, 20.0));
    assert!(!rect.contains_point(10.0, f64::INFINITY));
    assert!(!Rect::new(0, 0, 0, 10).contains_point(0.0, 0.0));
    assert!(!Rect::new(0, 0, 10, 0).contains_point(0.0, 0.0));

    let huge = Rect::new(u32::MAX - 1, u32::MAX - 2, 10, 10);
    assert_eq!(huge.right(), u32::MAX);
    assert_eq!(huge.bottom(), u32::MAX);

    let a = Rect::new(0, 0, 10, 10);
    let b = Rect::new(10, 0, 10, 10);
    assert!(!a.overlaps(b), "touching edges do not overlap");
    assert!(!b.overlaps(a));
    assert!(a.overlaps(Rect::new(9, 9, 10, 10)));
    assert!(!a.overlaps(Rect::new(5, 0, 0, 10)));
    assert!(!Rect::new(0, 0, 0, 0).overlaps(a));
}
