// Copyright 2019 The Chromium Authors
// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/span.cc, third_party/inspector_protocol/crdtp/span.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;

/// Less than / equality comparison functions for sorting / searching for byte
/// spans.
pub unsafe fn SpanLessThan_span_const_u8(x: __Cr_span_af3c9<u8, *const u8>, y: __Cr_span_af3c9<u8, *const u8>) -> bool {
    let min_size = x.size().min(y.size());
    let r: i32 = if min_size == 0 {
        0
    } else {
        rt::memcmp(x.data() as *const rt::c_void, y.data() as *const rt::c_void, min_size)
    };
    r < 0 || (r == 0 && x.size() < y.size())
}

pub unsafe fn SpanEquals_span_const_u8(x: __Cr_span_af3c9<u8, *const u8>, y: __Cr_span_af3c9<u8, *const u8>) -> bool {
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
pub unsafe fn SpanLessThan(x: __Cr_span_af3c9<i8, *const i8>, y: __Cr_span_af3c9<i8, *const i8>) -> bool {
    let min_size = x.size().min(y.size());
    let r: i32 = if min_size == 0 {
        0
    } else {
        rt::memcmp(x.data() as *const rt::c_void, y.data() as *const rt::c_void, min_size)
    };
    r < 0 || (r == 0 && x.size() < y.size())
}

pub unsafe fn SpanEquals(x: __Cr_span_af3c9<i8, *const i8>, y: __Cr_span_af3c9<i8, *const i8>) -> bool {
    let len = x.size();
    if len != y.size() {
        return false;
    }
    x.data() == y.data()
        || len == 0
        || rt::memcmp(x.data() as *const rt::c_void, y.data() as *const rt::c_void, len) == 0
}

#[inline]
pub unsafe fn MakeSpan<const N: usize>(str_: *const [i8; N]) -> __Cr_span_af3c9<i8, *const i8> {
    __Cr_span_af3c9::<i8, *const i8>::__Cr_new_T_usize_439_c8865(str_ as *const i8, N - 1)
}

#[inline]
pub unsafe fn SpanFrom(str_: *const i8) -> __Cr_span_af3c9<u8, *const u8> {
    if !str_.is_null() {
        __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(str_ as *const u8, rt::strlen(str_))
    } else {
        __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d()
    }
}

#[inline]
pub unsafe fn SpanFrom_string_ref(v: *const basic_string<i8>) -> __Cr_span_af3c9<u8, *const u8> {
    __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
        <basic_string<i8>>::__Cr_data_const_40dc9(v) as *const u8,
        <basic_string<i8>>::__Cr_size_const_a6eef(v),
    )
}

/// This SpanFrom routine works for std::vector<uint8_t> and
/// std::vector<uint16_t>, but also for base::span<const uint8_t> in Chromium.
#[inline]
pub unsafe fn SpanFrom_T<T: Copy>(v: *const __Cr_vector_a38e9<T, allocator<T>>) -> __Cr_span_af3c9<T, *const T> {
    __Cr_span_af3c9::<T, *const T>::__Cr_new_T_usize_439_c8865(
        __Cr_vector_a38e9::<T, allocator<T>>::data_const(v),
        __Cr_vector_a38e9::<T, allocator<T>>::size(v),
    )
}
