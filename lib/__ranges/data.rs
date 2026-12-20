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

use crate::include::v8_local_handle::{LocalVector_Context, LocalVector_Value, Local_Context, Local_Value};
use crate::lib::__vector::vector::vector_usize;
use crate::src::base::unique_array::UniqueArray_const_u8;
use crate::src::base::vector::{
    Vector_DirectHandle_Map, Vector_ValueType, Vector_const_OpIndex, Vector_const_i32, Vector_const_i8,
    Vector_const_u8, Vector_i8, base_Vector_Value_747de, base_Vector_Value_b8867,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_u8};
use crate::src::copies::lib::initializer_list::initializer_list_FieldStyle;
use crate::src::handles::handles::{DirectHandleVector_Map, DirectHandle_Map, MapHandles};
use crate::src::objects::js_duration_format::JSDurationFormat_FieldStyle;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface_Value;
use crate::src::wasm::turboshaft_graph_interface::Value;
use crate::src::wasm::value_type::ValueType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    #[inline]
    pub unsafe fn call_initializer_list_FieldStyle_ref(
        self,
        __t: initializer_list_FieldStyle,
    ) -> *const JSDurationFormat_FieldStyle {
        __t.data()
    }

    #[inline]
    pub unsafe fn __data_call_vector_u8_ref_vector_u8_ref_const_54_25126(self, __t: *const vector_u8) -> *const u8 {
        vector_u8::data_const(__t)
    }

    #[inline]
    pub unsafe fn __data_call_Vector_i8_ref_Vector_i8_ref_const_54_714ac(self, __t: Vector_i8) -> *mut i8 { __t.data() }

    #[inline]
    pub unsafe fn call_Vector_ValueType_ref(self, __t: Vector_ValueType) -> *mut ValueType { __t.data() }

    #[inline]
    pub unsafe fn __data_call_vector_u8_ref_vector_u8_ref_const_54_23ca9(self, __t: *mut vector_u8) -> *mut u8 {
        vector_u8::data(__t)
    }

    #[inline]
    pub unsafe fn call_vector_usize_ref(self, __t: *mut vector_usize) -> *mut usize { vector_usize::data(__t) }

    #[inline]
    pub unsafe fn call_vector_u16_ref(self, __t: *mut __Cr_vector_u16_afb8d) -> *mut u16 {
        __Cr_vector_u16_afb8d::data(__t)
    }

    #[inline]
    pub unsafe fn call_LocalVector_Context_ref(self, __t: *mut LocalVector_Context) -> *mut Local_Context {
        LocalVector_Context::data(__t)
    }

    #[inline]
    pub unsafe fn call_LocalVector_Value_ref(self, __t: *mut LocalVector_Value) -> *mut Local_Value {
        LocalVector_Value::data(__t)
    }

    #[inline]
    pub unsafe fn call_UniqueArray_const_u8_ref(self, __t: *mut UniqueArray_const_u8) -> *const u8 {
        UniqueArray_const_u8::data(__t)
    }

    #[inline]
    pub unsafe fn __data_call_Vector_i8_ref_Vector_i8_ref_const_54_16a30(self, __t: Vector_i8) -> *mut i8 { __t.data() }

    #[inline]
    pub unsafe fn call_Vector_const_i8_ref(self, __t: Vector_const_i8) -> *const i8 { __t.data() }

    #[inline]
    pub unsafe fn call_Vector_const_i32_ref(self, __t: Vector_const_i32) -> *const i32 { __t.data() }

    #[inline]
    pub unsafe fn __data_call_Vector_const_u8_ref_Vector_const_u8_ref_const_54_cd29d(
        self,
        __t: Vector_const_u8,
    ) -> *const u8 {
        __t.data()
    }

    #[inline]
    pub unsafe fn call_Vector_const_OpIndex_ref(self, __t: Vector_const_OpIndex) -> *const OpIndex { __t.data() }

    #[inline]
    pub unsafe fn call_Vector_DirectHandle_Map_ref(self, __t: Vector_DirectHandle_Map) -> *mut DirectHandle_Map {
        __t.data()
    }

    #[inline]
    pub unsafe fn __data_call_Vector_Value_ref_Vector_Value_ref_const_54_761d2(
        self,
        __t: base_Vector_Value_747de,
    ) -> *mut Value {
        __t.data()
    }

    #[inline]
    pub unsafe fn __data_call_Vector_Value_ref_Vector_Value_ref_const_54_54884(
        self,
        __t: base_Vector_Value_b8867,
    ) -> *mut ConstantExpressionInterface_Value {
        __t.data()
    }

    #[inline]
    pub unsafe fn call_MapHandles_ref(self, __t: *mut MapHandles) -> *mut DirectHandle_Map { MapHandles::data(__t) }

    #[inline]
    pub unsafe fn call_DirectHandleVector_Map_ref(self, __t: *mut DirectHandleVector_Map) -> *mut DirectHandle_Map {
        DirectHandleVector_Map::data(__t)
    }
}

pub const data: __fn = __fn { _empty: 0 };
