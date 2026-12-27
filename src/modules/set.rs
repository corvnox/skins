// SPDX-License-Identifier: GPL-3.0-or-later

//! Compact bitset of attached modules.

use crate::modules::ModuleId;

/// A compact set of attached UI modules.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ModuleSet(u8);

impl ModuleSet {
    /// No modules attached.
    pub const EMPTY: Self = Self(0);

    /// Every module attached.
    pub const ALL: Self = Self(0b1_1111);

    /// Whether `module` is attached.
    #[must_use]
    pub const fn contains(self, module: ModuleId) -> bool {
        self.0 & module.mask() != 0
    }

    /// Attaches `module`; returns `true` when the set changed.
    pub fn attach(&mut self, module: ModuleId) -> bool {
        let previous = self.0;
        self.0 |= module.mask();
        self.0 != previous
    }

    /// Detaches `module`; returns `true` when the set changed.
    pub fn detach(&mut self, module: ModuleId) -> bool {
        let previous = self.0;
        self.0 &= !module.mask();
        self.0 != previous
    }

    /// Flips `module`; returns `true` when the set changed.
    pub fn toggle(&mut self, module: ModuleId) -> bool {
        let previous = self.0;
        self.0 ^= module.mask();
        self.0 != previous
    }

    /// Returns a copy of the set with `module` attached.
    #[must_use]
    pub fn with(mut self, module: ModuleId) -> Self {
        self.attach(module);
        self
    }

    /// Iterates over attached modules in [`ModuleId::ALL`] order.
    pub fn iter(self) -> impl Iterator<Item = ModuleId> {
        self.into_iter()
    }

    /// Number of attached modules.
    #[must_use]
    pub fn count(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Whether no module is attached.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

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
