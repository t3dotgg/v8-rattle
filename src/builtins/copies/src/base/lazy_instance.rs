// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::src::builtins::copies::lib::unordered_map::unordered_map_string_41e4;

// LeakyObject<T> wraps an object of type T, which is initialized in the
// constructor but never destructed. Thus LeakyObject<T> is trivially
// destructible and can be used in static (lazily initialized) variables.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_5c5f {
    pub storage_: [i8; 40],
}

impl LeakyObject_5c5f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::new_at(&raw mut (*this).storage_ as *mut unordered_map_string_41e4, unordered_map_string_41e4::new());
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut unordered_map_string_41e4 {
        &raw mut (*this).storage_ as *mut unordered_map_string_41e4
    }
}
