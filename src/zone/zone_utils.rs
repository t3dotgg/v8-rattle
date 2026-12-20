// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-utils.h

use crate::src::base::vector::{Vector_PreparseDataBuilder_ptr, Vector_const_PreparseDataBuilder_ptr};
use crate::src::parsing::preparse_data::PreparseDataBuilder;
use crate::src::utils::memcopy::MemCopy;
use crate::src::zone::zone::Zone;

pub unsafe fn CloneVector_PreparseDataBuilder_ptr(
    zone: *mut Zone,
    other: Vector_const_PreparseDataBuilder_ptr,
) -> Vector_PreparseDataBuilder_ptr {
    let length: i32 = other.length();
    if length == 0 {
        return Vector_PreparseDataBuilder_ptr::new();
    }
    let data = Zone::AllocateArray_bb88(zone, length as usize);
    MemCopy(
        data as *mut rt::c_void,
        other.data() as *const rt::c_void,
        (length as usize).wrapping_mul(size_of::<*mut PreparseDataBuilder>()),
    );
    Vector_PreparseDataBuilder_ptr::new_PreparseDataBuilder_ptr_ptr(data, length as usize)
}
