// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/internal-index.h

/// Simple wrapper around an entry (which is notably different from "index" for
/// dictionary backing stores). Most code should treat this as an opaque
/// wrapper: get it via GetEntryForIndex, pass it on to consumers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalIndex {
    pub entry_: usize,
}

impl InternalIndex {
    #[inline]
    pub unsafe fn new(raw: usize) -> Self { Self { entry_: raw } }

    #[inline]
    pub unsafe fn NotFound() -> Self { Self::new(Self::kNotFound) }

    #[inline]
    pub unsafe fn adjust_down(self, subtract: usize) -> Self { Self::new(self.entry_.wrapping_sub(subtract)) }

    #[inline]
    pub unsafe fn adjust_up(self, add: usize) -> Self { Self::new(self.entry_.wrapping_add(add)) }

    #[inline]
    pub unsafe fn is_found(self) -> bool { self.entry_ != Self::kNotFound }

    #[inline]
    pub unsafe fn is_not_found(self) -> bool { self.entry_ == Self::kNotFound }

    #[inline]
    pub unsafe fn raw_value(self) -> usize { self.entry_ }

    #[inline]
    pub unsafe fn as_uint32(self) -> u32 { self.entry_ as u32 }

    #[inline]
    pub unsafe fn as_int(self) -> i32 { self.entry_ as i32 }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }

    /// Iteration support.
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Self { *this }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.entry_ != other.entry_ }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = (*this).entry_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.entry_ < other.entry_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalIndex_Range {
    pub min_: usize,
    pub max_: usize,
}

impl InternalIndex_Range {
    #[inline]
    pub unsafe fn new(max: usize) -> Self { Self { min_: 0, max_: max } }

    #[inline]
    pub unsafe fn new_usize(min: usize, max: usize) -> Self { Self { min_: min, max_: max } }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> InternalIndex { InternalIndex::new((*this).min_) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> InternalIndex { InternalIndex::new((*this).max_) }
}

impl InternalIndex {
    pub const kNotFound: usize = usize::MAX;
}
