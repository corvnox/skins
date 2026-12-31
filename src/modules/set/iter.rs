// SPDX-License-Identifier: GPL-3.0-or-later

//! Iterator over attached modules in canonical module order.

use crate::modules::ModuleId;

use super::bitset::ModuleSet;

/// Iterator over the attached modules of a [`ModuleSet`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ModuleIter {
    bits: u8,
    index: usize,
}

impl Iterator for ModuleIter {
    type Item = ModuleId;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(&module) = ModuleId::ALL.get(self.index) {
            self.index += 1;
            if self.bits & module.mask() != 0 {
                return Some(module);
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = ModuleId::ALL[self.index..]
            .iter()
            .filter(|module| self.bits & module.mask() != 0)
            .count();
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for ModuleIter {}

impl IntoIterator for ModuleSet {
    type Item = ModuleId;
    type IntoIter = ModuleIter;

    fn into_iter(self) -> Self::IntoIter {
        ModuleIter {
            bits: self.0,
            index: 0,
        }
    }
}
