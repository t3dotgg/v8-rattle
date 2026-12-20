// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/contextual.h
// What libv8.so has in another form than src/base/contextual.rs, or alone.

use super::*;
use crate::lib::memory::DestroyAt;

impl<Derived: Copy, T: Copy> ContextualVariableScope<Derived, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        ContextualVariable<Derived, vector<T, allocator<T>>>: Top<Derived, vector<T, allocator<T>>>,
        *mut T: DestroyAt<(), 0>,
    {
        // Ensure stack discipline.
        *<ContextualVariable<Derived, vector<T, allocator<T>>> as Top<Derived, vector<T, allocator<T>>>>::top() =
            (*this).previous;
        vector::<T, allocator<T>>::destroy_4(&raw mut (*this).value);
    }
}
