// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/unicode-helpers.cc

use crate::src::strings::unicode::Utf8;
use crate::third_party::utf8_decoder::utf8_decoder::Utf8DfaDecoder;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn ucs2_char_length(c: u32) -> i32 {
    if c == Utf8::INCOMPLETE || c == Utf8::BUFFER_EMPTY {
        0
    } else if c < 0xFFFF {
        1
    } else {
        2
    }
}

pub unsafe fn utf8_length_helper(s: Ptr<i8>) -> i32 {
    let mut buffer = Utf8::BUFFER_EMPTY;
    let mut state = Utf8DfaDecoder::ACCEPT;
    let mut length: i32 = 0;
    let mut c = s.cast::<u8>();
    while *c != 0 {
        let tmp = Utf8::value_of_incremental(c.p(), state.p(), buffer.p());
        length = length.wrapping_add(ucs2_char_length(tmp));
    }
    let tmp = Utf8::value_of_incremental_finish(state.p());
    length = length.wrapping_add(ucs2_char_length(tmp));
    length
}
