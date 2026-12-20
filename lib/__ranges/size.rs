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

use crate::include::v8_local_handle::{LocalVector_Context, LocalVector_Value};
use crate::lib::__vector::vector::vector_usize;
use crate::src::base::unique_array::UniqueArray_const_u8;
use crate::src::base::vector::{
    Vector_DirectHandle_Map, Vector_ValueType, Vector_const_OpIndex, Vector_const_i32, Vector_const_i8,
    Vector_const_u8, Vector_i8, base_Vector_Value_747de, base_Vector_Value_b8867,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_u8};
use crate::src::copies::lib::initializer_list::initializer_list_FieldStyle;
use crate::src::handles::handles::{DirectHandleVector_Map, MapHandles};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    // `[range.prim.size]`: `auto(t.size())` is a valid expression.
    #[inline]
    pub unsafe fn call_initializer_list_FieldStyle_ref(self, __t: initializer_list_FieldStyle) -> usize { __t.size() }

    #[inline]
    pub unsafe fn __size_call_vector_u8_ref_vector_u8_ref_const_83_4de6f(self, __t: *const vector_u8) -> usize {
        vector_u8::size(__t)
    }

    #[inline]
    pub unsafe fn __size_call_Vector_i8_ref_Vector_i8_ref_const_83_5fd7a(self, __t: Vector_i8) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_Vector_ValueType_ref(self, __t: Vector_ValueType) -> usize { __t.size() }

    #[inline]
    pub unsafe fn __size_call_vector_u8_ref_vector_u8_ref_const_83_3cb5d(self, __t: *mut vector_u8) -> usize {
        vector_u8::size(__t)
    }

    #[inline]
    pub unsafe fn call_vector_usize_ref(self, __t: *mut vector_usize) -> usize {
        vector_usize::__Cr_size_const_9a6d6(__t)
    }

    #[inline]
    pub unsafe fn call_vector_u16_ref(self, __t: *mut __Cr_vector_u16_afb8d) -> usize {
        __Cr_vector_u16_afb8d::size(__t)
    }

    #[inline]
    pub unsafe fn call_LocalVector_Context_ref(self, __t: *mut LocalVector_Context) -> usize {
        LocalVector_Context::size(__t)
    }

    #[inline]
    pub unsafe fn call_LocalVector_Value_ref(self, __t: *mut LocalVector_Value) -> usize {
        LocalVector_Value::size(__t)
    }

    #[inline]
    pub unsafe fn call_UniqueArray_const_u8_ref(self, __t: *mut UniqueArray_const_u8) -> usize {
        UniqueArray_const_u8::size(__t)
    }

    #[inline]
    pub unsafe fn __size_call_Vector_i8_ref_Vector_i8_ref_const_83_41b03(self, __t: Vector_i8) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_Vector_const_i8_ref(self, __t: Vector_const_i8) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_Vector_const_i32_ref(self, __t: Vector_const_i32) -> usize { __t.size() }

    #[inline]
    pub unsafe fn __size_call_Vector_const_u8_ref_Vector_const_u8_ref_const_83_31c5c(
        self,
        __t: Vector_const_u8,
    ) -> usize {
        __t.size()
    }

    #[inline]
    pub unsafe fn call_Vector_const_OpIndex_ref(self, __t: Vector_const_OpIndex) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_Vector_DirectHandle_Map_ref(self, __t: Vector_DirectHandle_Map) -> usize { __t.size() }

    #[inline]
    pub unsafe fn __size_call_Vector_Value_ref_Vector_Value_ref_const_83_12625(
        self,
        __t: base_Vector_Value_747de,
    ) -> usize {
        __t.size()
    }

    #[inline]
    pub unsafe fn __size_call_Vector_Value_ref_Vector_Value_ref_const_83_5c567(
        self,
        __t: base_Vector_Value_b8867,
    ) -> usize {
        __t.size()
    }

    #[inline]
    pub unsafe fn call_MapHandles_ref(self, __t: *mut MapHandles) -> usize { MapHandles::size(__t) }

    #[inline]
    pub unsafe fn call_DirectHandleVector_Map_ref(self, __t: *mut DirectHandleVector_Map) -> usize {
        DirectHandleVector_Map::size(__t)
    }
}

pub const size: __fn = __fn { _empty: 0 };
