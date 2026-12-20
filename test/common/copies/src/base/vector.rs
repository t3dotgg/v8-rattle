// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::src::base::vector::{base_VectorOf_T_usize_249_a1b3f, base_Vector_02473, base_Vector_d161b};
use crate::src::copies::lib::__iterator::size::size_ZoneBuffer;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::test_::common::copies::lib::__iterator::data::data_ZoneBuffer;

impl base_Vector_d161b<i8> {
    #[inline]
    pub unsafe fn cbegin(self) -> *const i8 { self.span_.data() }
}

/// Construct a Vector from anything compatible with std::data and std::size (ie,
/// an array, or a container providing a {data()} and {size()} accessor).
#[inline]
pub unsafe fn VectorOf_ZoneBuffer_ref(c: *mut ZoneBuffer) -> base_Vector_02473<u8> {
    base_VectorOf_T_usize_249_a1b3f::<u8>(data_ZoneBuffer(c), size_ZoneBuffer(c))
}
