// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/unicode-helpers.cc

use crate::src::strings::unicode::Utf8;
use crate::third_party::utf8_decoder::utf8_decoder::{Utf8DfaDecoder, Utf8DfaDecoder_State};

pub unsafe fn Ucs2CharLength(c: u32) -> i32 {
    if c == Utf8::kIncomplete || c == Utf8::kBufferEmpty {
        0
    } else if c < 0xFFFF {
        1
    } else {
        2
    }
}

pub unsafe fn Utf8LengthHelper(s: *const i8) -> i32 {
    let mut buffer: u32 = Utf8::kBufferEmpty;
    let mut state: Utf8DfaDecoder_State = Utf8DfaDecoder::kAccept;
    let mut length: i32 = 0;
    let mut c = s as *const u8;
    while *c != 0 {
        let tmp = Utf8::ValueOfIncremental(&raw mut c, &raw mut state, &raw mut buffer);
        length = length.wrapping_add(Ucs2CharLength(tmp));
    }
    let tmp = Utf8::ValueOfIncrementalFinish(&raw mut state);
    length = length.wrapping_add(Ucs2CharLength(tmp));
    length
}
