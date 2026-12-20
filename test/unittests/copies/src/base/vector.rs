// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::lib::array::array;
use crate::lib::span::{span, span_2};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_debug::EntryValue;
use crate::test_::unittests::copies::lib::algorithm::equal_entry_value;
use crate::test_::unittests::wasm::run_wasm_f16_unittest::FMOperation;

impl Vector<i32> {
    #[inline]
    pub unsafe fn from_span_i32(span: span_2<i32, 3>) -> Self {
        Self { span: <span<i32>>::from_span_3(span), _of: std::marker::PhantomData }
    }
}

impl ConstVector<i32> {
    #[inline]
    pub unsafe fn from_i32(arr: *const array<i32, 3>) -> Self {
        Self { span: span::<i32, *const i32>::from_array_arr::<3>(arr) }
    }

    #[inline]
    pub unsafe fn first(self, count: usize) -> Self { Self::from_span(self.span.first(count)) }

    #[inline]
    pub unsafe fn last(self, count: usize) -> Self { Self::from_span(self.span.last(count)) }
}

impl ConstVector<i8> {
    #[inline]
    pub unsafe fn truncate(this: *mut Self, length: usize) { (*this).span = (*this).span.first(length); }
}

impl Vector<Float32> {
    /// Implicit conversion from Vector<T> to Vector<const U> if
    /// - T* is convertible to const U*, and
    /// - U and T have the same size.
    /// Note that this conversion is only safe for `*const* U`; writes would
    /// violate covariance.
    #[inline]
    pub unsafe fn to_float32_vector(self) -> ConstVector<Float32> {
        ConstVector::<Float32>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<Simd128> {
    #[inline]
    pub unsafe fn to_simd128_vector(self) -> ConstVector<Simd128> {
        ConstVector::<Simd128>::with_data(self.span.data(), self.span.size())
    }
}

impl Vector<FMOperation> {
    #[inline]
    pub unsafe fn to_fm_operation_vector(self) -> ConstVector<FMOperation> {
        ConstVector::<FMOperation>::with_data(self.span.data(), self.span.size())
    }
}

impl ConstVector<EntryValue> {
    #[inline]
    pub unsafe fn eq_entry_value(self, other: Self) -> bool {
        equal_entry_value(self.begin(), self.end(), other.begin(), other.end())
    }
}
