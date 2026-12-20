// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/algorithm.h

use crate::lib::iterator::distance;
use crate::src::base::memcopy::mem_copy;

/// Version of `std::copy()` that delegates to `base::mem_copy()` when possible.
/// Unlike `std::copy()` we don't allow any overlaps as our implementation
/// assumes `std::execution::par_unseq` execution policy under the hood.
pub unsafe fn copy_str<T: Copy>(first: *const T, last: *const T, d_first: *mut T) -> *mut T {
    let count = distance::<*const T>(first, last);
    let src_ptr = first;
    let dest_ptr = d_first;
    mem_copy(dest_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, count as usize * size_of::<T>());
    d_first.offset(count)
}

pub unsafe fn copy<T: Copy>(first: *const T, last: *const T, d_first: *mut T) -> *mut T {
    let count = distance::<*const T>(first, last);
    let src_ptr = first;
    let dest_ptr = d_first;
    mem_copy(dest_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, (count as usize).wrapping_mul(size_of::<T>()));
    d_first.offset(count)
}
