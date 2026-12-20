// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6};
use crate::lib::__functional::operations::{equal_to_string, equal_to_usize, less, less_i32, less_string};
use crate::lib::string::{
    op_cmp_i8_char_traits_i8_allocator_i8_string_ref, op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::src::torque::ast::Expression;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__utility::pair::{op_eq_usize_Symbol_ptr_3289, pair_usize_Symbol_ptr};
use crate::src::torque::copies::lib::__vector::comparison::op_eq_const_Type_ptr_2185;
use crate::src::torque::copies::lib::__vector::vector::vector_const_Type_ptr;
use crate::src::torque::declarable::{Callable, Declarable, ExternMacro, Macro, Value};
use crate::src::torque::earley_parser::Item;
use crate::src::torque::global_context::{CppInclude, op_lt};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{BuiltinPointerType, ClassType, Field, UnionType};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_ClassType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_Declarable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_Expression_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_Field_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_Macro_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_Value_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_pair_usize_Symbol_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_vector_const_Type_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Block_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_BuiltinPointerType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Callable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Item {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_UnionType {
    pub _empty: u8,
}

impl equal_to_const_ClassType_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const ClassType, __y: *const ClassType) -> bool { __x == __y }
}

impl equal_to_const_Declarable_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const Declarable, __y: *const Declarable) -> bool { __x == __y }
}

impl equal_to_const_Expression_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const Expression, __y: *const Expression) -> bool { __x == __y }
}

impl equal_to_const_Field_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const Field, __y: *const Field) -> bool { __x == __y }
}

impl equal_to_const_Macro_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const Macro, __y: *const Macro) -> bool { __x == __y }
}

impl equal_to_const_Value_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const Value, __y: *const Value) -> bool { __x == __y }
}

impl equal_to_pair_usize_Symbol_ptr {
    #[inline]
    pub unsafe fn call(self, __x: pair_usize_Symbol_ptr, __y: pair_usize_Symbol_ptr) -> bool {
        op_eq_usize_Symbol_ptr_3289(__x, __y)
    }
}

impl equal_to_string {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_42fcf(self, __x: *const string, __y: *const string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(__x, __y)
    }
}

impl equal_to_vector_const_Type_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const vector_const_Type_ptr, __y: *const vector_const_Type_ptr) -> bool {
        op_eq_const_Type_ptr_2185(__x, __y)
    }
}

impl equal_to_usize {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_usize_ref_const_75cf3(self, __x: usize, __y: usize) -> bool { __x == __y }
}

impl equal_to_Block_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut Block, __y: *mut Block) -> bool { __x == __y }
}

impl equal_to_BuiltinPointerType {
    #[inline]
    pub unsafe fn call(self, __x: *const BuiltinPointerType, __y: *const BuiltinPointerType) -> bool {
        BuiltinPointerType::op_eq(__x, __y)
    }
}

impl equal_to_Callable_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut Callable, __y: *mut Callable) -> bool { __x == __y }
}

impl equal_to_Item {
    #[inline]
    pub unsafe fn call(self, __x: *const Item, __y: *const Item) -> bool { Item::op_eq(__x, __y) }
}

impl equal_to_UnionType {
    #[inline]
    pub unsafe fn call(self, __x: *const UnionType, __y: *const UnionType) -> bool { UnionType::op_eq(__x, __y) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_const_ExternMacro_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_const_Item_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_pair_TorqueMacro_ptr_SourceId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_CppInclude {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_DefinitionLocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_SourceId {
    pub _empty: u8,
}

impl less_SourceId {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl less_i32 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_const_97593(self, __x: i32, __y: i32) -> bool { __x < __y }
}

impl less_string {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_50c87(self, __x: *const string, __y: *const string) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(
            op_cmp_i8_char_traits_i8_allocator_i8_string_ref(__x, __y),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl less_SourceId {
    #[inline]
    pub unsafe fn call(self, __x: SourceId, __y: SourceId) -> bool { __x.op_lt(__y) }
}

impl less {
    #[inline]
    pub unsafe fn call_fn_ref_fn_ref(
        self,
        __t: Option<unsafe fn(*mut *const i8) -> bool>,
        __u: Option<unsafe fn(*mut *const i8) -> bool>,
    ) -> bool {
        rt::fn_address(__t) < rt::fn_address(__u)
    }

    #[inline]
    pub unsafe fn call_CppInclude_ref_CppInclude_ref(self, __t: *const CppInclude, __u: *const CppInclude) -> bool {
        op_lt(__t, __u)
    }

    #[inline]
    pub unsafe fn call_4b02(self, __t: *const DefinitionLocation, __u: *const DefinitionLocation) -> bool {
        DefinitionLocation::op_lt(__t, __u)
    }

    #[inline]
    pub unsafe fn call_5ce4(self, __t: *const ExternMacro, __u: *const ExternMacro) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_Item_ptr_ref_Item_ptr_ref(self, __t: *const Item, __u: *const Item) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_SourceId_ref_SourceId_ref(self, __t: SourceId, __u: SourceId) -> bool { __t.op_lt(__u) }
}
