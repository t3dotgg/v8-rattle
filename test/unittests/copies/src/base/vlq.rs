// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vlq.h

use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::vlq::{vlq_convert_to_unsigned, vlq_encode_unsigned};
use rt::{Place as _, Ptr, Text as _};

/// Encodes value using variable-length encoding and stores it using the passed
/// process_byte function.
#[inline]
pub unsafe fn vlq_encode(process_byte: impl Fn(u8) + Copy, value: i32) {
    let bits = vlq_convert_to_unsigned(value);
    vlq_encode_unsigned(process_byte, bits);
}

/// Wrapper of vlq_encode for std::vector backed storage containers.
#[inline]
pub unsafe fn vlq_encode_u8(data: Ptr<vector<u8, allocator<u8>>>, value: i32) {
    vlq_encode(
        move |value: u8| {
            data.push_back_copy(value);
        },
        value,
    );
}
