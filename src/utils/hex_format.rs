// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/hex-format.cc

use crate::src::base::logging::V8_Fatal;
use crate::src::copies::base::logging::CmpLTImpl_usize_i32;

pub unsafe fn FormatBytesToHex(formatted: *mut i8, size_of_formatted: usize, val: *const u8, size_of_val_: usize) {
    let _cmp = CmpLTImpl_usize_i32(size_of_val_, 0x20000000);
    rt::check!(_cmp, V8_Fatal, c"size_of_val < 0x20000000");
    rt::check!(size_of_formatted >= size_of_val_.wrapping_mul(2), V8_Fatal, c"size_of_formatted >= (size_of_val * 2)");
    for index in 0..size_of_val_ {
        let dest_index: usize = index << 1;
        rt::snprintf(
            formatted.add(dest_index),
            size_of_formatted.wrapping_sub(dest_index),
            c"%02x".as_ptr(),
            rt::va!(*val.add(index) as i32),
        );
    }
}
