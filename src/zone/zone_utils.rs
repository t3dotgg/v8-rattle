// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-utils.h

use crate::src::base::vector::{ConstVector, Vector};
use crate::src::parsing::preparse_data::PreparseDataBuilder;
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::zone::Zone;

pub unsafe fn clone_vector(
    zone: *mut Zone,
    other: ConstVector<*mut PreparseDataBuilder>,
) -> Vector<*mut PreparseDataBuilder> {
    let length = other.length();
    if length == 0 {
        return Vector::new();
    }
    let data = Zone::allocate_array::<*mut PreparseDataBuilder>(zone, length as usize);
    mem_copy(
        data as *mut rt::c_void,
        other.data() as *const rt::c_void,
        (length as usize).wrapping_mul(size_of::<*mut PreparseDataBuilder>()),
    );
    Vector::with_data(data, length as usize)
}
