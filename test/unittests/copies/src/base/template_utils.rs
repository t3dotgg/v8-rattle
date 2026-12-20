// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-utils.h

use crate::lib::__utility::integer_sequence::{__Cr_integer_sequence_b668b, integer_sequence_usize_0};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::tuple::{tuple_V_Word32, tuple_bool_V_Word32};
use crate::test_::unittests::base::template_utils_unittest::TemplateUtilsTest_MakeArraySimple_Test_TestBody_Lambda;
use crate::test_::unittests::copies::lib::tuple::get_1_bool_V_Word32;

#[inline]
pub unsafe fn make_array_helper_Lambda_0_1_2(
    f: TemplateUtilsTest_MakeArraySimple_Test_TestBody_Lambda,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> __Cr_array_b7f31<i32, 3> {
    __Cr_array_b7f31::<i32, 3> {
        __elems_: [
            TemplateUtilsTest_MakeArraySimple_Test_TestBody_Lambda::call(&raw const f, 0),
            TemplateUtilsTest_MakeArraySimple_Test_TestBody_Lambda::call(&raw const f, 1),
            TemplateUtilsTest_MakeArraySimple_Test_TestBody_Lambda::call(&raw const f, 2),
        ],
    }
}

/// base::make_array: Create an array of fixed length, initialized by a function.
/// The content of the array is created by calling the function with 0 .. Size-1.
/// Example usage to create the array {0, 2, 4}:
///   std::array<int, 3> arr = base::make_array<3>(
///       [](std::size_t i) { return static_cast<int>(2 * i); });
/// The resulting array will be constexpr if the passed function is constexpr.
#[inline]
pub unsafe fn make_array_3_Lambda(
    f: TemplateUtilsTest_MakeArraySimple_Test_TestBody_Lambda,
) -> __Cr_array_b7f31<i32, 3> {
    make_array_helper_Lambda_0_1_2(f, __Cr_integer_sequence_b668b::<usize> { _empty: 0, _of: std::marker::PhantomData })
}

#[inline]
pub unsafe fn tuple_slice_impl_1_tuple_bool_V_Word32_0(
    tpl: *const tuple_bool_V_Word32,
    p2: integer_sequence_usize_0,
) -> tuple_V_Word32 {
    tuple_V_Word32::__Cr_new_T_596_c27a1(*get_1_bool_V_Word32(tpl))
}

/// Drop the first N elements from a tuple.
#[inline]
pub unsafe fn tuple_drop_1_tuple_bool_V_Word32_ref(tpl: *mut tuple_bool_V_Word32) -> tuple_V_Word32 {
    tuple_slice_impl_1_tuple_bool_V_Word32_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}
