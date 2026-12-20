// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/find_by_first.h

use crate::src::copies::lib::span::span_const_u8;
use crate::test_::unittests::copies::lib::__algorithm::lower_bound::lower_bound_f81b;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_fb81_ref;
use crate::test_::unittests::copies::lib::__utility::pair::pair_span_const_u8_9d38;
use crate::test_::unittests::copies::lib::__vector::vector::vector_4495;
use crate::third_party::inspector_protocol::crdtp::find_by_first_test::TestObject;
use crate::third_party::inspector_protocol::crdtp::span::{SpanEquals_span_const_u8, SpanLessThan_span_const_u8};

// In this variant, the template parameter |T| is a class or struct that's
// instantiated in std::unique_ptr, and we return either a T* or a nullptr.
pub unsafe fn FindByFirst_TestObject(sorted_by_first: *const vector_4495, key: span_const_u8) -> *mut TestObject {
    let it = lower_bound_f81b(
        vector_4495::begin(sorted_by_first),
        vector_4495::end_const(sorted_by_first),
        &raw const key,
        FindByFirst_TestObject_Lambda { _empty: 0 },
    );
    let a_2 = vector_4495::end_const(sorted_by_first);
    if !op_eq___wrap_iter_fb81_ref(it, a_2) && SpanEquals_span_const_u8((*it.op_arrow()).first, key) {
        (*it.op_arrow()).second.get()
    } else {
        std::ptr::null_mut::<TestObject>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirst_TestObject_Lambda {
    pub _empty: u8,
}

impl FindByFirst_TestObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, left: *const pair_span_const_u8_9d38, right: span_const_u8) -> bool {
        SpanLessThan_span_const_u8((*left).first, right)
    }
}
