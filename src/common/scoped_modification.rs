// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/scoped-modification.h

use rt::{Place as _, Ptr, Text as _};

/// Set `*ptr` to `new_value` while the scope is active, reset to the previous
/// value upon destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedModification<T> {
    pub ptr: Ptr<T>,
    pub old_value: T,
}

impl<T: Copy> ScopedModification<T> {
    #[inline]
    pub unsafe fn new(ptr: Ptr<T>, new_value: T) -> Self {
        let this = Self { ptr, old_value: *ptr };
        *ptr.m() = new_value;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { *self.ptr.m() = self.old_value; }
}

impl<T: Copy> rt::Destroy for ScopedModification<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedModification<T>) { ScopedModification::<T>::destroy(&*this) }
}
