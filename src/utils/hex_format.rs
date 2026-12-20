// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/hex-format.cc

use crate::src::base::logging::{check, v8_fatal};
use crate::src::copies::base::logging::cmp_lt_impl_usize;

/// Takes a byte array in `val` and formats into a hex-based character array
/// contained within `formatted`. `formatted` should be a valid buffer which is
/// at least 2x the size of `size_of_val`. Additionally, `size_of_val` should be
/// less than 0x20000000. If either of these invariants is violated, a CHECK will
/// occur.
pub unsafe fn format_bytes_to_hex(formatted: *mut i8, size_of_formatted: usize, val: *const u8, size_of_val_: usize) {
    // Prevent overflow by ensuring that the value can't exceed
    // 0x20000000 in length, which would be 0x40000000 when formatted
    let _cmp = cmp_lt_impl_usize(size_of_val_, 0x20000000);
    rt::check!(_cmp, v8_fatal, c"size_of_val < 0x20000000");
    check!(size_of_formatted >= size_of_val_.wrapping_mul(2), c"size_of_formatted >= (size_of_val * 2)");
    for index in 0..size_of_val_ {
        let dest_index = index << 1;
        rt::snprintf(
            formatted.add(dest_index),
            size_of_formatted.wrapping_sub(dest_index),
            c"%02x".as_ptr(),
            rt::va!(*val.add(index) as i32),
        );
    }
}
