// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-utils.h

use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::parsing::preparse_data::PreparseDataBuilder;
use crate::src::utils::memcopy::MemCopy;
use crate::src::zone::zone::Zone;

pub unsafe fn CloneVector_PreparseDataBuilder_ptr(
    zone: *mut Zone,
    other: base_Vector_d161b<*mut PreparseDataBuilder>,
) -> base_Vector_02473<*mut PreparseDataBuilder> {
    let length = other.length();
    if length == 0 {
        return base_Vector_02473::<*mut PreparseDataBuilder>::new();
    }
    let data = Zone::internal_AllocateArray_usize_115_76b27::<*mut PreparseDataBuilder>(zone, length as usize);
    MemCopy(
        data as *mut rt::c_void,
        other.data() as *const rt::c_void,
        (length as usize).wrapping_mul(size_of::<*mut PreparseDataBuilder>()),
    );
    base_Vector_02473::<*mut PreparseDataBuilder>::new_T_usize(data, length as usize)
}
