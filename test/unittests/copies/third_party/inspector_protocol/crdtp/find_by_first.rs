// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/find_by_first.h

use crate::lib::iterator::eq_wrap_iter_wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::utility::PairU8SpanTestObject;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::algorithm::lower_bound;
use crate::third_party::inspector_protocol::crdtp::find_by_first_test::TestObject;
use crate::third_party::inspector_protocol::crdtp::span::{span_equals, span_less_than};

/// In this variant, the template parameter |T| is a class or struct that's
/// instantiated in std::unique_ptr, and we return either a T* or a nullptr.
pub unsafe fn find_by_first(
    sorted_by_first: *const vector<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>,
    key: span<u8, *const u8>,
) -> *mut TestObject {
    let it = lower_bound(
        vector::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::begin(sorted_by_first),
        vector::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::end(sorted_by_first),
        &raw const key,
        |left: *const PairU8SpanTestObject, right: span<u8, *const u8>| span_less_than((*left).first, right),
    );
    if !eq_wrap_iter_wrap_iter::<PairU8SpanTestObject>(
        it,
        vector::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::end(sorted_by_first),
    ) && span_equals((*it.arrow()).first, key)
    {
        (*it.arrow()).second.get()
    } else {
        std::ptr::null_mut::<TestObject>()
    }
}
