// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use std::marker::PhantomData;
use crate::lib::array::array;
use crate::lib::span::{span, span_2};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::wasm::wasm_debug::EntryValue;
use crate::test_::unittests::copies::lib::algorithm::equal_entry_value;

impl Vector<i32> {
    #[inline]
    pub unsafe fn from_span_i32(span: span_2<i32, 3>) -> Self {
        Self { span: span::from_span_3(span), _of: PhantomData }
    }
}

impl ConstVector<i32> {
    #[inline]
    pub unsafe fn from_i32(arr: *const array<i32, 3>) -> Self { Self { span: span::from_array(arr) } }

    #[inline]
    // DCHECK_LE(count, size());
    pub unsafe fn first(self, count: usize) -> Self { Self::from_span(self.span.first(count)) }

    #[inline]
    // DCHECK_LE(count, size());
    pub unsafe fn last(self, count: usize) -> Self { Self::from_span(self.span.last(count)) }
}

impl ConstVector<i8> {
    #[inline]
    pub unsafe fn truncate(this: *mut Self, length: usize) {
        // DCHECK_LE(length, size());
        (*this).span = (*this).span.first(length);
    }
}

impl ConstVector<EntryValue> {
    #[inline]
    pub unsafe fn eq_entry_value(self, other: Self) -> bool {
        equal_entry_value(self.begin(), self.end(), other.begin(), other.end())
    }
}
