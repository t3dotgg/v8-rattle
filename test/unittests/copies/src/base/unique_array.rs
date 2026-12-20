// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::lib::algorithm::fill_n;
use crate::lib::span::span;
use crate::src::base::algorithm::copy;
use crate::src::base::unique_array::UniqueArray;

impl UniqueArray<i32, *const i32> {
    /// Allocates a new array of the specified size via the default allocator and
    /// initializes all elements by assigning from `init`.
    #[inline]
    pub unsafe fn make_with_init_i32(ret: *mut Self, size: usize, init: i32) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        let mut arr = rt::room!(UniqueArray<i32>);
        <UniqueArray<i32>>::new_for_overwrite(&raw mut arr, size);
        let _arr = rt::guard(&raw mut arr);
        fill_n::<*mut i32, usize, i32>(<UniqueArray<i32>>::begin(&raw const arr), size, &raw const init);
        Self::construct_2(ret, &raw mut arr);
    }

    /// Allocates a new array containing the specified collection of values.
    #[inline]
    pub unsafe fn copied_from_data_i32(ret: *mut Self, data: *const i32, size: usize) {
        let mut result = rt::room!(UniqueArray<i32>);
        <UniqueArray<i32>>::new_for_overwrite(&raw mut result, size);
        let _result = rt::guard(&raw mut result);
        copy::<i32>(data, data.add(size), <UniqueArray<i32>>::begin(&raw const result));
        Self::construct_2(ret, &raw mut result);
    }
}

impl UniqueArray<i32> {
    #[inline]
    pub unsafe fn first(this: *const Self, count: usize) -> span<i32> { Self::as_span(this).first(count) }

    #[inline]
    pub unsafe fn last(this: *const Self, count: usize) -> span<i32> { Self::as_span(this).last(count) }
}

/// A dynamically allocated `unique_ptr<T[]>` keeping track of the size. This is
/// analogous to std::dynarray or base::HeapArray in Chromium.
impl rt::Destroy for UniqueArray<i8, *const i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<i8, *const i8>) { UniqueArray::<i8, *const i8>::destroy(this) }
}

impl rt::Destroy for UniqueArray<i32, *const i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<i32, *const i32>) { UniqueArray::<i32, *const i32>::destroy(this) }
}
