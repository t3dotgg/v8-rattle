// Copyright 2019 The Chromium Authors
// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/span.cc, third_party/inspector_protocol/crdtp/span.h

use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::lib::vector::vector;

#[inline]
pub unsafe fn make_span<const N: usize>(str_: *const [i8; N]) -> span<i8, *const i8> {
    span::<i8, *const i8>::with_first(str_ as *const i8, N - 1)
}

#[inline]
pub unsafe fn span_from(str_: *const i8) -> span<u8, *const u8> {
    if !str_.is_null() {
        span::<u8, *const u8>::with_first(str_ as *const u8, rt::strlen(str_))
    } else {
        span::<u8, *const u8>::new()
    }
}

#[inline]
pub unsafe fn span_from_string(v: *const basic_string<i8>) -> span<u8, *const u8> {
    span::<u8, *const u8>::with_first(<basic_string<i8>>::data(v) as *const u8, <basic_string<i8>>::size(v))
}

/// This span_from routine works for std::vector<uint8_t> and
/// std::vector<uint16_t>, but also for base::span<const uint8_t> in Chromium.
#[inline]
pub unsafe fn span_from_vector<T: Copy>(v: *const vector<T, allocator<T>>) -> span<T, *const T> {
    span::<T, *const T>::with_first(vector::<T, allocator<T>>::data_const(v), vector::<T, allocator<T>>::size(v))
}

/// Less than / equality comparison functions for sorting / searching for byte
/// spans.
pub unsafe fn span_less_than(x: span<u8, *const u8>, y: span<u8, *const u8>) -> bool {
    let min_size = x.size().min(y.size());
    let r: i32 = if min_size == 0 {
        0
    } else {
        rt::memcmp(x.data() as *const rt::c_void, y.data() as *const rt::c_void, min_size)
    };
    r < 0 || (r == 0 && x.size() < y.size())
}

pub unsafe fn span_equals(x: span<u8, *const u8>, y: span<u8, *const u8>) -> bool {
    let len = x.size();
    if len != y.size() {
        return false;
    }
    x.data() == y.data()
        || len == 0
        || rt::memcmp(x.data() as *const rt::c_void, y.data() as *const rt::c_void, len) == 0
}

/// Less than / equality comparison functions for sorting / searching for byte
/// spans.
pub unsafe fn span_less_than_i8(x: span<i8, *const i8>, y: span<i8, *const i8>) -> bool {
    let min_size = x.size().min(y.size());
    let r: i32 = if min_size == 0 {
        0
    } else {
        rt::memcmp(x.data() as *const rt::c_void, y.data() as *const rt::c_void, min_size)
    };
    r < 0 || (r == 0 && x.size() < y.size())
}

pub unsafe fn span_equals_i8(x: span<i8, *const i8>, y: span<i8, *const i8>) -> bool {
    let len = x.size();
    if len != y.size() {
        return false;
    }
    x.data() == y.data()
        || len == 0
        || rt::memcmp(x.data() as *const rt::c_void, y.data() as *const rt::c_void, len) == 0
}
