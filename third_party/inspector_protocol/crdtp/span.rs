// Copyright 2019 The Chromium Authors
// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/span.cc, third_party/inspector_protocol/crdtp/span.h

use crate::lib::string::string;
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::copies::lib::span::{span_const_i8, span_const_u8};

pub unsafe fn SpanLessThan_span_const_u8(x: span_const_u8, y: span_const_u8) -> bool {
    let min_size: usize = x.size().min(y.size());
    let r: i32 = if min_size == 0 {
        0
    } else {
        rt::memcmp(x.data() as *const rt::c_void, y.data() as *const rt::c_void, min_size)
    };
    r < 0 || (r == 0 && x.size() < y.size())
}

pub unsafe fn SpanEquals_span_const_u8(x: span_const_u8, y: span_const_u8) -> bool {
    let len: usize = x.size();
    if len != y.size() {
        return false;
    }
    x.data() == y.data()
        || len == 0
        || rt::memcmp(x.data() as *const rt::c_void, y.data() as *const rt::c_void, len) == 0
}

pub unsafe fn SpanLessThan(x: span_const_i8, y: span_const_i8) -> bool {
    let min_size: usize = x.size().min(y.size());
    let r: i32 = if min_size == 0 {
        0
    } else {
        rt::memcmp(x.data() as *const rt::c_void, y.data() as *const rt::c_void, min_size)
    };
    r < 0 || (r == 0 && x.size() < y.size())
}

pub unsafe fn SpanEquals(x: span_const_i8, y: span_const_i8) -> bool {
    let len: usize = x.size();
    if len != y.size() {
        return false;
    }
    x.data() == y.data()
        || len == 0
        || rt::memcmp(x.data() as *const rt::c_void, y.data() as *const rt::c_void, len) == 0
}

#[inline]
pub unsafe fn MakeSpan_10(str_: *const [i8; 10]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 10 - 1)
}

#[inline]
pub unsafe fn MakeSpan_11(str_: *const [i8; 11]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 11 - 1)
}

#[inline]
pub unsafe fn MakeSpan_12(str_: *const [i8; 12]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 12 - 1)
}

#[inline]
pub unsafe fn MakeSpan_13(str_: *const [i8; 13]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 13 - 1)
}

#[inline]
pub unsafe fn MakeSpan_14(str_: *const [i8; 14]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 14 - 1)
}

#[inline]
pub unsafe fn MakeSpan_15(str_: *const [i8; 15]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 15 - 1)
}

#[inline]
pub unsafe fn MakeSpan_16(str_: *const [i8; 16]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 16 - 1)
}

#[inline]
pub unsafe fn MakeSpan_17(str_: *const [i8; 17]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 17 - 1)
}

#[inline]
pub unsafe fn MakeSpan_18(str_: *const [i8; 18]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 18 - 1)
}

#[inline]
pub unsafe fn MakeSpan_19(str_: *const [i8; 19]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 19 - 1)
}

#[inline]
pub unsafe fn MakeSpan_20(str_: *const [i8; 20]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 20 - 1)
}

#[inline]
pub unsafe fn MakeSpan_21(str_: *const [i8; 21]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 21 - 1)
}

#[inline]
pub unsafe fn MakeSpan_22(str_: *const [i8; 22]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 22 - 1)
}

#[inline]
pub unsafe fn MakeSpan_24(str_: *const [i8; 24]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 24 - 1)
}

#[inline]
pub unsafe fn MakeSpan_25(str_: *const [i8; 25]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 25 - 1)
}

#[inline]
pub unsafe fn MakeSpan_3(str_: *const [i8; 3]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 3 - 1)
}

#[inline]
pub unsafe fn MakeSpan_4(str_: *const [i8; 4]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 4 - 1)
}

#[inline]
pub unsafe fn MakeSpan_5(str_: *const [i8; 5]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 5 - 1)
}

#[inline]
pub unsafe fn MakeSpan_6(str_: *const [i8; 6]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 6 - 1)
}

#[inline]
pub unsafe fn MakeSpan_7(str_: *const [i8; 7]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 7 - 1)
}

#[inline]
pub unsafe fn MakeSpan_8(str_: *const [i8; 8]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 8 - 1)
}

#[inline]
pub unsafe fn MakeSpan_9(str_: *const [i8; 9]) -> span_const_i8 {
    span_const_i8::new_const_i8_ptr(str_ as *const i8, 9 - 1)
}

#[inline]
pub unsafe fn SpanFrom(str_: *const i8) -> span_const_u8 {
    if !str_.is_null() {
        span_const_u8::new_const_u8_ptr(str_ as *const u8, rt::strlen(str_))
    } else {
        span_const_u8::new()
    }
}

#[inline]
pub unsafe fn SpanFrom_string_ref(v: *const string) -> span_const_u8 {
    span_const_u8::new_const_u8_ptr(string::data_const(v) as *const u8, string::size(v))
}

// This SpanFrom routine works for std::vector<uint8_t> and
// std::vector<uint16_t>, but also for base::span<const uint8_t> in Chromium.
#[inline]
pub unsafe fn SpanFrom_vector_u8_void(v: *const vector_u8) -> span_const_u8 {
    span_const_u8::new_const_u8_ptr(vector_u8::data_const(v), vector_u8::size(v))
}
