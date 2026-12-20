// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/scoped-modification.h

/// Set `*ptr` to `new_value` while the scope is active, reset to the previous
/// value upon destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedModification<T> {
    pub ptr_: *mut T,
    pub old_value_: T,
}

impl<T: Copy> rt::Destroy for ScopedModification<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedModification<T>) { ScopedModification::<T>::dtor(this) }
}

impl<T: Copy> ScopedModification<T> {
    #[inline]
    pub unsafe fn new(ptr: *mut T, new_value: T) -> Self {
        let this = Self { ptr_: ptr, old_value_: *ptr };
        *ptr = new_value;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).ptr_ = (*this).old_value_; }
}
