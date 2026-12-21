// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-utils.h

use crate::src::base::vector::Vector;
use crate::src::parsing::preparse_data::PreparseDataBuilder;
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn clone_vector(
    zone: Ptr<Zone>,
    other: Vector<Ptr<PreparseDataBuilder>>,
) -> Vector<Ptr<PreparseDataBuilder>> {
    let length = other.length();
    if length == 0 {
        return Vector::new();
    }
    let data = zone.allocate_array::<Ptr<PreparseDataBuilder>>(length as usize);
    mem_copy(data.cast(), other.data().cast(), (length as usize).wrapping_mul(size_of::<Ptr<PreparseDataBuilder>>()));
    Vector::with_data(data, length as usize)
}
