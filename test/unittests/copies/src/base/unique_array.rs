// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::lib::algorithm::fill_n;
use crate::lib::span::span;
use crate::src::base::algorithm::copy;
use crate::src::base::unique_array::UniqueArray;
use rt::{Place as _, Ptr, Text as _};

impl UniqueArray<i32> {
    /// Allocates a new array of the specified size via the default allocator and
    /// initializes all elements by assigning from `init`.
    #[inline]
    pub unsafe fn make_with_init_i32(ret: Ptr<Self>, size: usize, init: i32) {
        if size == 0 {
            *ret.m() = Self::new();
            return;
        }
        rt::object!(mut arr = UniqueArray::<i32>::new_for_overwrite(size));
        fill_n(arr.begin(), size, init.p());
        ret.construct_2(arr.p());
    }

    /// Allocates a new array containing the specified collection of values.
    #[inline]
    pub unsafe fn copied_from_data_i32(ret: Ptr<Self>, data: Ptr<i32>, size: usize) {
        rt::object!(mut result = UniqueArray::<i32>::new_for_overwrite(size));
        copy(data, data.add(size), result.begin());
        ret.construct_2(result.p());
    }

    #[inline]
    pub unsafe fn copied_from_i32(ret: Ptr<Self>, that: span<i32>) {
        Self::copied_from_data_i32(ret, that.data(), that.size());
    }

    #[inline]
    pub unsafe fn first(&self, count: usize) -> span<i32> { self.as_span().first(count) }

    #[inline]
    pub unsafe fn last(&self, count: usize) -> span<i32> { self.as_span().last(count) }
}
