// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/size.h

use crate::lib::__ranges::size::__fn;
use crate::src::base::vector::{Vector_const_u8, Vector_i32, Vector_u8};
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::copies::lib::span::span_const_u8;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::test_::unittests::copies::lib::__vector::vector::vector_Local_String_;
use crate::test_::unittests::copies::src::base::vector::Vector_NonTrivial_i32;

impl __fn {
    // `[range.prim.size]`: the array case (for lvalues).
    #[inline]
    pub unsafe fn call_const_u8_4(self, p1: *const [u8; 4]) -> usize { 4 }

    // `[range.prim.size]`: `auto(t.size())` is a valid expression.
    #[inline]
    pub unsafe fn __size_call_Vector_const_u8_ref_Vector_const_u8_ref_const_83_5af51(
        self,
        __t: Vector_const_u8,
    ) -> usize {
        __t.size()
    }

    #[inline]
    pub unsafe fn __size_call_Vector_i32_ref_Vector_i32_ref_const_83_ff1c2(self, __t: Vector_i32) -> usize {
        __t.size()
    }

    #[inline]
    pub unsafe fn call_span_const_u8_ref(self, __t: span_const_u8) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_vector_i32_ref(self, __t: *mut vector_i32) -> usize { vector_i32::size(__t) }

    #[inline]
    pub unsafe fn call_vector_Local_String__ref(self, __t: *mut vector_Local_String_) -> usize {
        vector_Local_String_::size(__t)
    }

    #[inline]
    pub unsafe fn __size_call_Vector_i32_ref_Vector_i32_ref_const_83_0a145(self, __t: Vector_i32) -> usize {
        __t.size()
    }

    #[inline]
    pub unsafe fn call_Vector_u8_ref(self, __t: Vector_u8) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_Vector_NonTrivial_i32_ref(self, __t: Vector_NonTrivial_i32) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_ZoneBuffer_ref(self, __t: *mut ZoneBuffer) -> usize { ZoneBuffer::size(__t) }
}
