// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::lib::__algorithm::equal::__Cr_equal_T_T_T_T_315_9379d;
use crate::lib::array::{__Cr_array_389e5, __Cr_array_b7f31};
use crate::lib::span::{__Cr_span_a3ba1, __Cr_span_af3c9};
use crate::src::base::vector::{base_VectorOf_T_usize_249_a1b3f, base_Vector_02473, base_Vector_d161b};
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::__algorithm::equal::{
    equal_const_Value_ptr_const_Value_ptr, equal_i32_ptr_const_i32_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::data::data_array_NonTrivial_i32_0;
use crate::test_::unittests::copies::lib::__iterator::size::size_array_NonTrivial_i32_0;
use crate::test_::unittests::wasm::run_wasm_f16_unittest::FMOperation;

impl base_Vector_02473<i32> {
    #[inline]
    pub unsafe fn new_i32_3(span: __Cr_span_a3ba1<i32, 3>) -> Self {
        Self { span_: <__Cr_span_af3c9<i32>>::__Cr_new_T_468_d3d23(span), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn op_eq_i32(self, other: base_Vector_d161b<i32>) -> bool {
        equal_i32_ptr_const_i32_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl base_Vector_d161b<i32> {
    #[inline]
    pub unsafe fn new_i32_3(arr: *const __Cr_array_b7f31<i32, 3>) -> Self {
        Self { span_: __Cr_span_af3c9::<i32, *const i32>::new_T_461::<3>(arr) }
    }

    #[inline]
    pub unsafe fn first(self, count: usize) -> Self {
        Self::base_new_T_59_857cb(self.span_.__Cr_first_usize_const_df221(count))
    }

    #[inline]
    pub unsafe fn last(self, count: usize) -> Self {
        Self::base_new_T_59_857cb(self.span_.__Cr_last_usize_const_4ad58(count))
    }

    #[inline]
    pub unsafe fn op_eq_Vector_const_i32_ref(self, other: Self) -> bool {
        __Cr_equal_T_T_T_T_315_9379d::<i32>(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl base_Vector_d161b<i8> {
    #[inline]
    pub unsafe fn Truncate(this: *mut Self, length: usize) {
        (*this).span_ = (*this).span_.__Cr_first_usize_const_df221(length);
    }
}

impl base_Vector_02473<Float32> {
    /// Implicit conversion from Vector<T> to Vector<const U> if
    /// - T* is convertible to const U*, and
    /// - U and T have the same size.
    /// Note that this conversion is only safe for `*const* U`; writes would
    /// violate covariance.
    #[inline]
    pub unsafe fn to_Vector_const_Float32_Float32(self) -> base_Vector_d161b<Float32> {
        base_Vector_d161b::<Float32>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<Simd128> {
    #[inline]
    pub unsafe fn to_Vector_const_Simd128_Simd128(self) -> base_Vector_d161b<Simd128> {
        base_Vector_d161b::<Simd128>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_02473<FMOperation> {
    #[inline]
    pub unsafe fn to_Vector_const_FMOperation_FMOperation(self) -> base_Vector_d161b<FMOperation> {
        base_Vector_d161b::<FMOperation>::new_T_usize(self.span_.data(), self.span_.size())
    }
}

impl base_Vector_d161b<DebugSideTable_Entry_Value> {
    #[inline]
    pub unsafe fn op_eq_Vector_const_Value_ref(self, other: Self) -> bool {
        equal_const_Value_ptr_const_Value_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

/// Construct a Vector from anything compatible with std::data and std::size (ie,
/// an array, or a container providing a {data()} and {size()} accessor).
#[inline]
pub unsafe fn VectorOf_array_NonTrivial_i32_0_ref(
    c: *mut __Cr_array_389e5<NonTrivial_i32, 8>,
) -> base_Vector_02473<NonTrivial_i32> {
    base_VectorOf_T_usize_249_a1b3f::<NonTrivial_i32>(data_array_NonTrivial_i32_0(c), size_array_NonTrivial_i32_0(*c))
}
