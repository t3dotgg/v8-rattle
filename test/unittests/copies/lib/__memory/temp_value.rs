//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/temp_value.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec, SyntheticModuleKind,
};
use crate::lib::json::value::Value;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_u16_52d2b, allocator_i32, allocator_string_view, allocator_u8,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_u16_78224, allocator_traits_allocator_i32, allocator_traits_allocator_string_view,
    allocator_traits_allocator_u8,
};
use crate::src::copies::lib::__memory::temp_value::{__temp_value_i32_allocator_i32, __temp_value_u8_allocator_u8};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    __Cr_allocator_Value_56af6, allocator_DriverActionSpec, allocator_EdgeSpec, allocator_FieldType,
    allocator_FuzzBinopOp, allocator_Module, allocator_RecursionGroup, allocator_SourceModuleSpec, allocator_StmtSpec,
    allocator_SubType, allocator_SyntheticModuleKind, allocator_ValType,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_Value_3ba48, allocator_traits_allocator_DriverActionSpec,
    allocator_traits_allocator_EdgeSpec, allocator_traits_allocator_FieldType, allocator_traits_allocator_FuzzBinopOp,
    allocator_traits_allocator_Module, allocator_traits_allocator_RecursionGroup,
    allocator_traits_allocator_SourceModuleSpec, allocator_traits_allocator_StmtSpec,
    allocator_traits_allocator_SubType, allocator_traits_allocator_SyntheticModuleKind,
    allocator_traits_allocator_ValType,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_Value_allocator_Value {
    pub __v: Value,
    pub __a: *mut __Cr_allocator_Value_56af6,
}

impl rt::Destroy for __temp_value_Value_allocator_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value_Value_allocator_Value) { __temp_value_Value_allocator_Value::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_string_view_45dd {
    pub __v: string_view,
    pub __a: *mut allocator_string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_u16_allocator_u16 {
    pub __v: u16,
    pub __a: *mut __Cr_allocator_u16_52d2b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_DriverActionSpec_7cb0 {
    pub __v: DriverActionSpec,
    pub __a: *mut allocator_DriverActionSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_EdgeSpec_allocator_EdgeSpec {
    pub __v: EdgeSpec,
    pub __a: *mut allocator_EdgeSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_SourceModuleSpec_b7cf {
    pub __v: SourceModuleSpec,
    pub __a: *mut allocator_SourceModuleSpec,
}

impl rt::Destroy for __temp_value_SourceModuleSpec_b7cf {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value_SourceModuleSpec_b7cf) { __temp_value_SourceModuleSpec_b7cf::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_StmtSpec_allocator_StmtSpec {
    pub __v: StmtSpec,
    pub __a: *mut allocator_StmtSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_80b2 {
    pub __v: SyntheticModuleKind,
    pub __a: *mut allocator_SyntheticModuleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_FuzzBinopOp_dd99 {
    pub __v: FuzzBinopOp,
    pub __a: *mut allocator_FuzzBinopOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_FieldType_allocator_FieldType {
    pub __v: FieldType,
    pub __a: *mut allocator_FieldType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_Module_allocator_Module {
    pub __v: Module,
    pub __a: *mut allocator_Module,
}

impl rt::Destroy for __temp_value_Module_allocator_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value_Module_allocator_Module) {
        __temp_value_Module_allocator_Module::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_RecursionGroup_7cdc {
    pub __v: RecursionGroup,
    pub __a: *mut allocator_RecursionGroup,
}

impl rt::Destroy for __temp_value_RecursionGroup_7cdc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value_RecursionGroup_7cdc) { __temp_value_RecursionGroup_7cdc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_SubType_allocator_SubType {
    pub __v: SubType,
    pub __a: *mut allocator_SubType,
}

impl rt::Destroy for __temp_value_SubType_allocator_SubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value_SubType_allocator_SubType) {
        __temp_value_SubType_allocator_SubType::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_ValType_allocator_ValType {
    pub __v: ValType,
    pub __a: *mut allocator_ValType,
}

impl __temp_value_Value_allocator_Value {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut Value { &raw mut (*this).__v }
}

impl __temp_value_string_view_45dd {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut string_view { &raw mut (*this).__v }
}

impl __temp_value_u16_allocator_u16 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut u16 { &raw mut (*this).__v }
}

impl __temp_value_DriverActionSpec_7cb0 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut DriverActionSpec { &raw mut (*this).__v }
}

impl __temp_value_EdgeSpec_allocator_EdgeSpec {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut EdgeSpec { &raw mut (*this).__v }
}

impl __temp_value_SourceModuleSpec_b7cf {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut SourceModuleSpec { &raw mut (*this).__v }
}

impl __temp_value_StmtSpec_allocator_StmtSpec {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut StmtSpec { &raw mut (*this).__v }
}

impl __temp_value_80b2 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut SyntheticModuleKind { &raw mut (*this).__v }
}

impl __temp_value_FuzzBinopOp_dd99 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut FuzzBinopOp { &raw mut (*this).__v }
}

impl __temp_value_FieldType_allocator_FieldType {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut FieldType { &raw mut (*this).__v }
}

impl __temp_value_Module_allocator_Module {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut Module { &raw mut (*this).__v }
}

impl __temp_value_RecursionGroup_7cdc {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut RecursionGroup { &raw mut (*this).__v }
}

impl __temp_value_SubType_allocator_SubType {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut SubType { &raw mut (*this).__v }
}

impl __temp_value_ValType_allocator_ValType {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut ValType { &raw mut (*this).__v }
}

impl __temp_value_Value_allocator_Value {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Value { Self::__addr(this) }
}

impl __temp_value_string_view_45dd {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut string_view { Self::__addr(this) }
}

impl __temp_value_u16_allocator_u16 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut u16 { Self::__addr(this) }
}

impl __temp_value_DriverActionSpec_7cb0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut DriverActionSpec { Self::__addr(this) }
}

impl __temp_value_EdgeSpec_allocator_EdgeSpec {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut EdgeSpec { Self::__addr(this) }
}

impl __temp_value_SourceModuleSpec_b7cf {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut SourceModuleSpec { Self::__addr(this) }
}

impl __temp_value_StmtSpec_allocator_StmtSpec {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut StmtSpec { Self::__addr(this) }
}

impl __temp_value_80b2 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut SyntheticModuleKind { Self::__addr(this) }
}

impl __temp_value_FuzzBinopOp_dd99 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut FuzzBinopOp { Self::__addr(this) }
}

impl __temp_value_FieldType_allocator_FieldType {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut FieldType { Self::__addr(this) }
}

impl __temp_value_Module_allocator_Module {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Module { Self::__addr(this) }
}

impl __temp_value_RecursionGroup_7cdc {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut RecursionGroup { Self::__addr(this) }
}

impl __temp_value_SubType_allocator_SubType {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut SubType { Self::__addr(this) }
}

impl __temp_value_ValType_allocator_ValType {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut ValType { Self::__addr(this) }
}

impl __temp_value_Value_allocator_Value {
    #[inline]
    pub unsafe fn ctor_Value(this: *mut Self, __alloc: *mut __Cr_allocator_Value_56af6, __args: *mut Value) {
        (*this).__a = __alloc;
        __Cr_allocator_traits_allocator_Value_3ba48::construct_Value_Value_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_i32_allocator_i32 {
    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, __alloc: *mut allocator_i32, __args: i32) {
        (*this).__a = __alloc;
        allocator_traits_allocator_i32::construct_i32_i32_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_string_view_45dd {
    #[inline]
    pub unsafe fn ctor_raw_view_ref(
        this: *mut Self,
        __alloc: *mut allocator_string_view,
        __args: Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_string_view::construct_string_view_raw_view_ref_0(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value_u8_allocator_u8 {
    #[inline]
    pub unsafe fn ctor_u8_ref(this: *mut Self, __alloc: *mut allocator_u8, __args: u8) {
        (*this).__a = __alloc;
        allocator_traits_allocator_u8::__Cr_construct_u8_u8_ref_0_allocator_u8_ref_u8_ptr_u8_ref_361_eea32(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_u8(this: *mut Self, __alloc: *mut allocator_u8, __args: u8) {
        (*this).__a = __alloc;
        allocator_traits_allocator_u8::construct_u8_u8_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_u16_allocator_u16 {
    #[inline]
    pub unsafe fn ctor_u16_ref(this: *mut Self, __alloc: *mut __Cr_allocator_u16_52d2b, __args: u16) {
        (*this).__a = __alloc;
        __Cr_allocator_traits_allocator_u16_78224::construct_u16_u16_ref_0(*(*this).__a, Self::__addr(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_u16(this: *mut Self, __alloc: *mut __Cr_allocator_u16_52d2b, __args: u16) {
        (*this).__a = __alloc;
        __Cr_allocator_traits_allocator_u16_78224::construct_u16_u16_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_DriverActionSpec_7cb0 {
    #[inline]
    pub unsafe fn ctor_DriverActionSpec(
        this: *mut Self,
        __alloc: *mut allocator_DriverActionSpec,
        __args: DriverActionSpec,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_DriverActionSpec::construct_DriverActionSpec_c720(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value_EdgeSpec_allocator_EdgeSpec {
    #[inline]
    pub unsafe fn ctor_EdgeSpec(this: *mut Self, __alloc: *mut allocator_EdgeSpec, __args: EdgeSpec) {
        (*this).__a = __alloc;
        allocator_traits_allocator_EdgeSpec::construct_EdgeSpec_EdgeSpec_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_SourceModuleSpec_b7cf {
    #[inline]
    pub unsafe fn ctor_SourceModuleSpec(
        this: *mut Self,
        __alloc: *mut allocator_SourceModuleSpec,
        __args: *mut SourceModuleSpec,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_SourceModuleSpec::construct_SourceModuleSpec_18b3(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value_StmtSpec_allocator_StmtSpec {
    #[inline]
    pub unsafe fn ctor_StmtSpec(this: *mut Self, __alloc: *mut allocator_StmtSpec, __args: StmtSpec) {
        (*this).__a = __alloc;
        allocator_traits_allocator_StmtSpec::construct_StmtSpec_StmtSpec_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_80b2 {
    #[inline]
    pub unsafe fn ctor_SyntheticModuleKind(
        this: *mut Self,
        __alloc: *mut allocator_SyntheticModuleKind,
        __args: SyntheticModuleKind,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_SyntheticModuleKind::construct_3b28(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_FuzzBinopOp_dd99 {
    #[inline]
    pub unsafe fn ctor_FuzzBinopOp(this: *mut Self, __alloc: *mut allocator_FuzzBinopOp, __args: FuzzBinopOp) {
        (*this).__a = __alloc;
        allocator_traits_allocator_FuzzBinopOp::construct_FuzzBinopOp_FuzzBinopOp_0(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value_FieldType_allocator_FieldType {
    #[inline]
    pub unsafe fn ctor_FieldType(this: *mut Self, __alloc: *mut allocator_FieldType, __args: *mut FieldType) {
        (*this).__a = __alloc;
        allocator_traits_allocator_FieldType::construct_FieldType_FieldType_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_Module_allocator_Module {
    #[inline]
    pub unsafe fn ctor_Module(this: *mut Self, __alloc: *mut allocator_Module, __args: *mut Module) {
        (*this).__a = __alloc;
        allocator_traits_allocator_Module::construct_Module_Module_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_RecursionGroup_7cdc {
    #[inline]
    pub unsafe fn ctor_RecursionGroup(
        this: *mut Self,
        __alloc: *mut allocator_RecursionGroup,
        __args: *mut RecursionGroup,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_RecursionGroup::construct_RecursionGroup_RecursionGroup_0(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value_SubType_allocator_SubType {
    #[inline]
    pub unsafe fn ctor_SubType(this: *mut Self, __alloc: *mut allocator_SubType, __args: *mut SubType) {
        (*this).__a = __alloc;
        allocator_traits_allocator_SubType::construct_SubType_SubType_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_ValType_allocator_ValType {
    #[inline]
    pub unsafe fn ctor_ValType(this: *mut Self, __alloc: *mut allocator_ValType, __args: *mut ValType) {
        (*this).__a = __alloc;
        allocator_traits_allocator_ValType::construct_ValType_ValType_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_Value_allocator_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_allocator_traits_allocator_Value_3ba48::destroy_Value_0(*(*this).__a, Self::__addr(this));
    }
}

impl __temp_value_SourceModuleSpec_b7cf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        allocator_traits_allocator_SourceModuleSpec::destroy_SourceModuleSpec_0(*(*this).__a, Self::__addr(this));
    }
}

impl __temp_value_Module_allocator_Module {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        allocator_traits_allocator_Module::destroy_Module_0(*(*this).__a, Self::__addr(this));
    }
}

impl __temp_value_RecursionGroup_7cdc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        allocator_traits_allocator_RecursionGroup::destroy_RecursionGroup_0(*(*this).__a, Self::__addr(this));
    }
}

impl __temp_value_SubType_allocator_SubType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        allocator_traits_allocator_SubType::destroy_SubType_0(*(*this).__a, Self::__addr(this));
    }
}
