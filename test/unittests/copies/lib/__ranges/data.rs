// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/data.h

use crate::include::v8_local_handle::Local_String_;
use crate::lib::__ranges::data::__fn;
use crate::src::base::vector::{Vector_const_u8, Vector_i32, Vector_u8};
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::__vector::vector::vector_Local_String_;
use crate::test_::unittests::copies::src::base::vector::Vector_NonTrivial_i32;

impl __fn {
    #[inline]
    pub unsafe fn __data_call_Vector_const_u8_ref_Vector_const_u8_ref_const_54_5099e(
        self,
        __t: Vector_const_u8,
    ) -> *const u8 {
        __t.data()
    }

    #[inline]
    pub unsafe fn __data_call_Vector_i32_ref_Vector_i32_ref_const_54_2a9b0(self, __t: Vector_i32) -> *mut i32 {
        __t.data()
    }

    #[inline]
    pub unsafe fn call_vector_i32_ref(self, __t: *mut vector_i32) -> *mut i32 { vector_i32::data(__t) }

    #[inline]
    pub unsafe fn call_vector_Local_String__ref(self, __t: *mut vector_Local_String_) -> *mut Local_String_ {
        vector_Local_String_::data(__t)
    }

    #[inline]
    pub unsafe fn __data_call_Vector_i32_ref_Vector_i32_ref_const_54_f4f20(self, __t: Vector_i32) -> *mut i32 {
        __t.data()
    }

    #[inline]
    pub unsafe fn call_Vector_u8_ref(self, __t: Vector_u8) -> *mut u8 { __t.data() }

    #[inline]
    pub unsafe fn call_Vector_NonTrivial_i32_ref(self, __t: Vector_NonTrivial_i32) -> *mut NonTrivial_i32 { __t.data() }

    #[inline]
    pub unsafe fn call_ZoneBuffer_ref(self, __t: *mut ZoneBuffer) -> *mut u8 { ZoneBuffer::data(__t) }
}
