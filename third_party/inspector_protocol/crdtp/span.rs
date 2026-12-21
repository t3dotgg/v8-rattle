// Copyright 2019 The Chromium Authors
// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/span.cc, third_party/inspector_protocol/crdtp/span.h

use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn make_span<const N: usize>(str_: Ptr<[i8; N]>) -> span<i8> { span::with_first(str_.cast(), N - 1) }

#[inline]
pub unsafe fn span_from(str_: Ptr<i8>) -> span<u8> {
    if !str_.is_null() { span::<u8>::with_first(str_.cast(), rt::strlen(str_)) } else { span::<u8>::new() }
}

#[inline]
pub unsafe fn span_from_string(v: Ptr<string>) -> span<u8> { span::with_first(v.data().cast(), v.size()) }

/// This span_from routine works for std::vector<uint8_t> and
/// std::vector<uint16_t>, but also for base::span<const uint8_t> in Chromium.
#[inline]
pub unsafe fn span_from_vector<T: Copy>(v: Ptr<vector<T, allocator<T>>>) -> span<T> {
    span::with_first(v.data(), v.size())
}

/// Less than / equality comparison functions for sorting / searching for byte
/// spans.
pub unsafe fn span_less_than(x: span<u8>, y: span<u8>) -> bool {
    let min_size = x.size().min(y.size());
    let r: i32 = if min_size == 0 {
        0
    } else {
        rt::memcmp(x.data().cast::<rt::c_void>(), y.data().cast::<rt::c_void>(), min_size)
    };
    r < 0 || (r == 0 && x.size() < y.size())
}

pub unsafe fn span_equals(x: span<u8>, y: span<u8>) -> bool {
    let len = x.size();
    if len != y.size() {
        return false;
    }
    x.data() == y.data()
        || len == 0
        || rt::memcmp(x.data().cast::<rt::c_void>(), y.data().cast::<rt::c_void>(), len) == 0
}

/// Less than / equality comparison functions for sorting / searching for byte
/// spans.
pub unsafe fn span_less_than_i8(x: span<i8>, y: span<i8>) -> bool {
    let min_size = x.size().min(y.size());
    let r: i32 = if min_size == 0 {
        0
    } else {
        rt::memcmp(x.data().cast::<rt::c_void>(), y.data().cast::<rt::c_void>(), min_size)
    };
    r < 0 || (r == 0 && x.size() < y.size())
}

pub unsafe fn span_equals_i8(x: span<i8>, y: span<i8>) -> bool {
    let len = x.size();
    if len != y.size() {
        return false;
    }
    x.data() == y.data()
        || len == 0
        || rt::memcmp(x.data().cast::<rt::c_void>(), y.data().cast::<rt::c_void>(), len) == 0
}
