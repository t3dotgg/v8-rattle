// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/algorithm.h

use crate::lib::__iterator::distance::__Cr_distance_T_T_73_8171f;
use crate::src::base::memcopy::MemCopy;

/// Version of `std::copy()` that delegates to `base::MemCopy()` when possible.
/// Unlike `std::copy()` we don't allow any overlaps as our implementation
/// assumes `std::execution::par_unseq` execution policy under the hood.
pub unsafe fn base_Copy__T_T_T_31_09d57<T: Copy>(first: *const T, last: *const T, d_first: *mut T) -> *mut T {
    let count = __Cr_distance_T_T_73_8171f::<T>(first, last);
    let src_ptr = first;
    let dest_ptr = d_first;
    MemCopy(dest_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, count as usize * size_of::<T>());
    d_first.offset(count)
}

pub unsafe fn base_Copy__T_T_T_31_963a7<T: Copy>(first: *const T, last: *const T, d_first: *mut T) -> *mut T {
    let count = __Cr_distance_T_T_73_8171f::<T>(first, last);
    let src_ptr = first;
    let dest_ptr = d_first;
    MemCopy(dest_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, (count as usize).wrapping_mul(size_of::<T>()));
    d_first.offset(count)
}
