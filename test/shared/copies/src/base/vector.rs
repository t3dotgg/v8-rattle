// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::src::base::vector::{
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr, Vector_DirectHandle_Object, Vector_const_u8,
};
use crate::src::copies::lib::initializer_list::initializer_list_const_u8;
use crate::test_::shared::copies::lib::__iterator::data::data_array_DirectHandle_Object_0;
use crate::test_::shared::copies::lib::__iterator::size::size_array_DirectHandle_Object_0;
use crate::test_::shared::copies::lib::array::array_DirectHandle_Object_0;

// Construct a Vector from anything compatible with std::data and std::size (ie,
// an array, or a container providing a {data()} and {size()} accessor).
#[inline]
pub unsafe fn VectorOf_array_DirectHandle_Object_0_ref(
    c: *mut array_DirectHandle_Object_0,
) -> Vector_DirectHandle_Object {
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(
        data_array_DirectHandle_Object_0(c),
        size_array_DirectHandle_Object_0(*c),
    )
}

// Construct a Vector from an initializer list. The vector can obviously only be
// used as long as the initializer list is live. Valid uses include direct use
// in parameter lists: F(VectorOf({1, 2, 3}));
#[inline]
pub unsafe fn VectorOf_const_u8(list: initializer_list_const_u8) -> Vector_const_u8 {
    crate::src::base::vector::VectorOf_const_u8(list.begin(), list.size())
}
