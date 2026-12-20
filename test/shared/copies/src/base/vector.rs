// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::lib::array::__Cr_array_92459;
use crate::src::base::vector::{base_VectorOf_T_usize_249_a1b3f, base_Vector_02473};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects::Object;
use crate::test_::shared::copies::lib::__iterator::data::data_array_DirectHandle_Object_0;
use crate::test_::shared::copies::lib::__iterator::size::size_array_DirectHandle_Object_0;

/// Construct a Vector from anything compatible with std::data and std::size (ie,
/// an array, or a container providing a {data()} and {size()} accessor).
#[inline]
pub unsafe fn VectorOf_array_DirectHandle_Object_0_ref(
    c: *mut __Cr_array_92459<DirectHandle<Object>>,
) -> base_Vector_02473<DirectHandle<Object>> {
    base_VectorOf_T_usize_249_a1b3f::<DirectHandle<Object>>(
        data_array_DirectHandle_Object_0(c),
        size_array_DirectHandle_Object_0(*c),
    )
}
