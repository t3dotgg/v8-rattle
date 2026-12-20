// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-utils.h

use crate::lib::array::array;
use crate::lib::utility::integer_sequence_2;
use crate::test_::unittests::base::template_utils_unittest::TemplateUtilsTestMakeArraySimpleTestTestBodyClosure;

#[inline]
pub unsafe fn make_array_helper(
    f: TemplateUtilsTestMakeArraySimpleTestTestBodyClosure,
    p2: integer_sequence_2<usize>,
) -> array<i32, 3> {
    array::<i32, 3> {
        __elems: [
            TemplateUtilsTestMakeArraySimpleTestTestBodyClosure::call(&raw const f, 0),
            TemplateUtilsTestMakeArraySimpleTestTestBodyClosure::call(&raw const f, 1),
            TemplateUtilsTestMakeArraySimpleTestTestBodyClosure::call(&raw const f, 2),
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
pub unsafe fn make_array(f: TemplateUtilsTestMakeArraySimpleTestTestBodyClosure) -> array<i32, 3> {
    make_array_helper(f, integer_sequence_2::<usize> { _empty: 0, _of: std::marker::PhantomData })
}
