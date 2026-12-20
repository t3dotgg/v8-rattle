// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/internal-index.h

use crate::src::base::flags::Eq;

/// Simple wrapper around an entry (which is notably different from "index" for
/// dictionary backing stores). Most code should treat this as an opaque
/// wrapper: get it via get_entry_for_index, pass it on to consumers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalIndex {
    pub entry: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalIndexRange {
    pub min: usize,
    pub max: usize,
}

impl InternalIndexRange {
    #[inline]
    pub unsafe fn new(max: usize) -> Self { Self { min: 0, max } }

    #[inline]
    pub unsafe fn with_max(min: usize, max: usize) -> Self { Self { min, max } }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> InternalIndex { InternalIndex::new((*this).min) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> InternalIndex { InternalIndex::new((*this).max) }
}

impl InternalIndex {
    #[inline]
    pub unsafe fn new(raw: usize) -> Self { Self { entry: raw } }

    #[inline]
    pub unsafe fn not_found() -> Self { Self::new(Self::NOT_FOUND) }

    #[inline]
    // DCHECK_GE(entry, subtract);
    pub unsafe fn adjust_down(self, subtract: usize) -> Self { Self::new(self.entry.wrapping_sub(subtract)) }

    #[inline]
    // DCHECK_LT(entry, std::numeric_limits<size_t>::max() - add);
    pub unsafe fn adjust_up(self, add: usize) -> Self { Self::new(self.entry.wrapping_add(add)) }

    #[inline]
    pub unsafe fn is_found(self) -> bool { self.entry != Self::NOT_FOUND }

    #[inline]
    pub unsafe fn is_not_found(self) -> bool { self.entry == Self::NOT_FOUND }

    #[inline]
    pub unsafe fn raw_value(self) -> usize { self.entry }

    #[inline]
    // DCHECK_LE(entry, std::numeric_limits<uint32_t>::max());
    pub unsafe fn as_uint32(self) -> u32 { self.entry as u32 }

    #[inline]
    // DCHECK_GE(std::numeric_limits<int>::max(), entry);
    pub unsafe fn as_int(self) -> i32 { self.entry as i32 }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.entry == other.entry }

    /// Iteration support.
    #[inline]
    pub unsafe fn deref(this: *mut Self) -> Self { *this }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.entry != other.entry }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).entry = (*this).entry.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.entry < other.entry }

    pub const NOT_FOUND: usize = usize::MAX;
}

rt::forward!(InternalIndex as Eq<InternalIndex>: eq(this: Self, other: Self) -> bool = Self::eq);
