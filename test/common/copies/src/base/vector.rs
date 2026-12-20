// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::src::base::vector::{VectorOf_const_u8, VectorOf_u8, Vector_const_i8, Vector_const_u8, Vector_u8};
use crate::src::copies::lib::__iterator::size::{size_ZoneBuffer, size_vector_u8};
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::test_::common::copies::lib::__iterator::data::{data_ZoneBuffer, data_u8_28, data_vector_u8};
use crate::test_::common::copies::lib::__iterator::size::size_u8_28;

impl Vector_const_i8 {
    // Access individual vector elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const i8 { self.span_.op_index(index) }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn back(self) -> *const u8 { self.span_.back() }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn cbegin(self) -> *const i8 { self.span_.data() }
}

// Construct a Vector from anything compatible with std::data and std::size (ie,
// an array, or a container providing a {data()} and {size()} accessor).
#[inline]
pub unsafe fn VectorOf_vector_u8_ref(c: *const vector_u8) -> Vector_const_u8 {
    VectorOf_const_u8(data_vector_u8(c), size_vector_u8(c))
}

#[inline]
pub unsafe fn VectorOf_u8_array_ref(c: *mut [u8; 28]) -> Vector_u8 { VectorOf_u8(data_u8_28(c), size_u8_28(c)) }

#[inline]
pub unsafe fn VectorOf_ZoneBuffer_ref(c: *mut ZoneBuffer) -> Vector_u8 {
    VectorOf_u8(data_ZoneBuffer(c), size_ZoneBuffer(c))
}
