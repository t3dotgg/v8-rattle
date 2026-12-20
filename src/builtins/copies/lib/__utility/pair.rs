//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{__get_pair_0, __get_pair_1, pair_usize_usize};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::builtins::copies::lib::__hash_table::__hash_iterator_97db;
use crate::src::builtins::copies::lib::__tree::{__tree_iterator_8f1b, __tree_iterator_988f};
use crate::src::builtins::copies::lib::map::{__map_iterator_6dd2, __map_iterator_c531};
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_AtomRegExpData, TNode_BigInt, TNode_ExternalOneByteString, TNode_ExternalTwoByteString,
    TNode_FixedDoubleArray, TNode_IrRegExpData, TNode_JSArrayBuffer, TNode_JSDate, TNode_JSRegExp, TNode_Microtask,
    TNode_NativeContext, TNode_OrderedHashMap, TNode_OrderedHashSet, TNode_SharedFunctionInfo,
};
use crate::src::builtins::copies::src::compiler::code_assembler::CodeAssembler_CheckedNode_Object_1;
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    TNode_BoolT, TNode_Boolean, TNode_Context, TNode_ExternalReference, TNode_FixedArray, TNode_FixedArrayBase,
    TNode_HeapObject, TNode_Int32T, TNode_IntPtrT, TNode_JSArray, TNode_JSFunction, TNode_JSTypedArray, TNode_Map,
    TNode_Object, TNode_RawPtrT, TNode_Smi, TNode_String_, TNode_Uint32T, TNode_UintPtrT,
};
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
use crate::src::copies::lib::__utility::pair::{
    pair_InstanceType_2abb, pair_MachineType_0b8e, pair_MachineType_Node_ptr, pair_MachineType_TNode_RawPtrT,
    pair_const_i8_ptr_i32, pair_const_pair_usize_usize_bool,
};
use crate::src::copies::lib::tuple::__Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51;
use crate::src::objects::instance_type::InstanceType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5f5e {
    pub first: *const pair_const_i8_ptr_i32,
    pub second: *const pair_const_i8_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_757d {
    pub first: string,
    pub second: ProfileDataFromFileInternal,
}

impl pair_const_string_757d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ProfileDataFromFileInternal::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9709 {
    pub first: __hash_iterator_97db,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0a8f {
    pub first: __map_iterator_6dd2,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a98b {
    pub first: __map_iterator_c531,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b9e3 {
    pub first: __tree_iterator_8f1b,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fbf1 {
    pub first: __tree_iterator_988f,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_pair_usize_usize_bool {
    pub first: pair_usize_usize,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_AtomRegExpData {
    pub first: MachineType,
    pub second: TNode_AtomRegExpData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_BigInt {
    pub first: MachineType,
    pub second: TNode_BigInt,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_Context {
    pub first: MachineType,
    pub second: TNode_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_4e50 {
    pub first: MachineType,
    pub second: TNode_ExternalOneByteString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_a7e2 {
    pub first: MachineType,
    pub second: TNode_ExternalTwoByteString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_FixedArray {
    pub first: MachineType,
    pub second: TNode_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_aafa {
    pub first: MachineType,
    pub second: TNode_FixedDoubleArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_HeapObject {
    pub first: MachineType,
    pub second: TNode_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_Int32T {
    pub first: MachineType,
    pub second: TNode_Int32T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_IntPtrT {
    pub first: MachineType,
    pub second: TNode_IntPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_IrRegExpData {
    pub first: MachineType,
    pub second: TNode_IrRegExpData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_JSArray {
    pub first: MachineType,
    pub second: TNode_JSArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_JSArrayBuffer {
    pub first: MachineType,
    pub second: TNode_JSArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_JSDate {
    pub first: MachineType,
    pub second: TNode_JSDate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_JSRegExp {
    pub first: MachineType,
    pub second: TNode_JSRegExp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_JSTypedArray {
    pub first: MachineType,
    pub second: TNode_JSTypedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_Map {
    pub first: MachineType,
    pub second: TNode_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_Microtask {
    pub first: MachineType,
    pub second: TNode_Microtask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_NativeContext {
    pub first: MachineType,
    pub second: TNode_NativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_Object {
    pub first: MachineType,
    pub second: TNode_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_1d17 {
    pub first: MachineType,
    pub second: TNode_SharedFunctionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_Smi {
    pub first: MachineType,
    pub second: TNode_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_String_ {
    pub first: MachineType,
    pub second: TNode_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_Uint32T {
    pub first: MachineType,
    pub second: TNode_Uint32T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineType_TNode_UintPtrT {
    pub first: MachineType,
    pub second: TNode_UintPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_TNode_JSArray_1f9d {
    pub first: TNode_JSArray,
    pub second: TNode_FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_TNode_JSFunction_3615 {
    pub first: TNode_JSFunction,
    pub second: TNode_JSFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_TNode_Object_const_i8_ptr {
    pub first: TNode_Object,
    pub second: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_TNode_Object_TNode_Boolean {
    pub first: TNode_Object,
    pub second: TNode_Boolean,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_TNode_Object_TNode_Object {
    pub first: TNode_Object,
    pub second: TNode_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_TNode_Object_50ef {
    pub first: TNode_Object,
    pub second: CodeAssembler_CheckedNode_Object_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2c20 {
    pub first: TNode_OrderedHashMap,
    pub second: TNode_IntPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a0c8 {
    pub first: TNode_OrderedHashSet,
    pub second: TNode_IntPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_TNode_RawPtrT_TNode_BoolT {
    pub first: TNode_RawPtrT,
    pub second: TNode_BoolT,
}

impl pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn new_i8_ptr_ref_i32_0(__u1: *const i8, __u2: i32) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn new_const_i8_ptr_usize_0(__u1: *const i8, __u2: usize) -> Self {
        Self { first: __u1, second: __u2 as i32 }
    }
}

impl pair_5f5e {
    #[inline]
    pub unsafe fn new_bc87(__u1: *const pair_const_i8_ptr_i32, __u2: *const pair_const_i8_ptr_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9709 {
    #[inline]
    pub unsafe fn new_990b(__u1: __hash_iterator_97db, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_b9e3 {
    #[inline]
    pub unsafe fn new_d976(__u1: __tree_iterator_8f1b, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_fbf1 {
    #[inline]
    pub unsafe fn new_64f0(__u1: __tree_iterator_988f, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_pair_usize_usize_bool {
    #[inline]
    pub unsafe fn new_pair_usize_usize_bool_0(__u1: pair_usize_usize, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_InstanceType_2abb {
    #[inline]
    pub unsafe fn new_InstanceType_0394(__u1: InstanceType, __u2: *mut CodeAssemblerLabel) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_AtomRegExpData {
    #[inline]
    pub unsafe fn new_MachineType_0187(__u1: MachineType, __u2: TNode_AtomRegExpData) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_BigInt {
    #[inline]
    pub unsafe fn new_MachineType_TNode_BigInt_ref_0(__u1: MachineType, __u2: TNode_BigInt) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_Context {
    #[inline]
    pub unsafe fn new_MachineType_TNode_Context_ref_0(__u1: MachineType, __u2: TNode_Context) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_4e50 {
    #[inline]
    pub unsafe fn new_MachineType_ed66(__u1: MachineType, __u2: TNode_ExternalOneByteString) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_0b8e {
    #[inline]
    pub unsafe fn new_MachineType_ref_3d47(__u1: MachineType, __u2: TNode_ExternalReference) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_ref_6e60(__u1: MachineType, __u2: TNode_ExternalReference) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_ref_5af8(__u1: MachineType, __u2: TNode_ExternalReference) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_8cd4(__u1: MachineType, __u2: TNode_ExternalReference) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_7304(__u1: MachineType, __u2: TNode_ExternalReference) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_a7e2 {
    #[inline]
    pub unsafe fn new_MachineType_7c91(__u1: MachineType, __u2: TNode_ExternalTwoByteString) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_FixedArray {
    #[inline]
    pub unsafe fn new_MachineType_f998(__u1: MachineType, __u2: TNode_FixedArray) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_aafa {
    #[inline]
    pub unsafe fn new_MachineType_dc52(__u1: MachineType, __u2: TNode_FixedDoubleArray) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_HeapObject {
    #[inline]
    pub unsafe fn new_MachineType_ref_8d28(__u1: MachineType, __u2: TNode_HeapObject) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_Int32T {
    #[inline]
    pub unsafe fn new_MachineType_ref_3ad8(__u1: MachineType, __u2: TNode_Int32T) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_ref_TNode_Int32T_0(__u1: MachineType, __u2: TNode_Int32T) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_Int32T_ref_0(__u1: MachineType, __u2: TNode_Int32T) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_Int32T_0(__u1: MachineType, __u2: TNode_Int32T) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_IntPtrT {
    #[inline]
    pub unsafe fn new_MachineType_ref_2fbd(__u1: MachineType, __u2: TNode_IntPtrT) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_ref_ba8a(__u1: MachineType, __u2: TNode_IntPtrT) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_MachineType_TNode_IntPtrT_ref_0_MachineType_ref_TNode_IntPtrT_ref_155_c3bd2(
        __u1: MachineType,
        __u2: TNode_IntPtrT,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_MachineType_TNode_IntPtrT_ref_0_MachineType_ref_TNode_IntPtrT_ref_155_31ff5(
        __u1: MachineType,
        __u2: TNode_IntPtrT,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_IntPtrT_0(__u1: MachineType, __u2: TNode_IntPtrT) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_IrRegExpData {
    #[inline]
    pub unsafe fn new_MachineType_ref_f24d(__u1: MachineType, __u2: TNode_IrRegExpData) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_JSArray {
    #[inline]
    pub unsafe fn new_MachineType_TNode_JSArray_ref_0(__u1: MachineType, __u2: TNode_JSArray) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_JSArray_0(__u1: MachineType, __u2: TNode_JSArray) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_JSArrayBuffer {
    #[inline]
    pub unsafe fn new_MachineType_3689(__u1: MachineType, __u2: TNode_JSArrayBuffer) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_JSDate {
    #[inline]
    pub unsafe fn new_MachineType_TNode_JSDate_ref_0(__u1: MachineType, __u2: TNode_JSDate) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_JSRegExp {
    #[inline]
    pub unsafe fn new_MachineType_TNode_JSRegExp_ref_0(__u1: MachineType, __u2: TNode_JSRegExp) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_JSTypedArray {
    #[inline]
    pub unsafe fn new_MachineType_072c(__u1: MachineType, __u2: TNode_JSTypedArray) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_Map {
    #[inline]
    pub unsafe fn new_MachineType_TNode_Map_ref_0(__u1: MachineType, __u2: TNode_Map) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_Microtask {
    #[inline]
    pub unsafe fn new_MachineType_d7d9(__u1: MachineType, __u2: TNode_Microtask) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_NativeContext {
    #[inline]
    pub unsafe fn new_MachineType_ref_8f58(__u1: MachineType, __u2: TNode_NativeContext) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_Object {
    #[inline]
    pub unsafe fn new_MachineType_ref_5362(__u1: MachineType, __u2: TNode_Object) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_Object_ref_0(__u1: MachineType, __u2: TNode_Object) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_Object_0(__u1: MachineType, __u2: TNode_Object) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_RawPtrT {
    #[inline]
    pub unsafe fn new_MachineType_ref_41cd(__u1: MachineType, __u2: TNode_RawPtrT) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_ref_797e(__u1: MachineType, __u2: TNode_RawPtrT) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_MachineType_TNode_RawPtrT_ref_0_MachineType_ref_TNode_RawPtrT_ref_155_49b37(
        __u1: MachineType,
        __u2: TNode_RawPtrT,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_MachineType_TNode_RawPtrT_ref_0_MachineType_ref_TNode_RawPtrT_ref_155_67a64(
        __u1: MachineType,
        __u2: TNode_RawPtrT,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_1d17 {
    #[inline]
    pub unsafe fn new_MachineType_bdd2(__u1: MachineType, __u2: TNode_SharedFunctionInfo) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_Smi {
    #[inline]
    pub unsafe fn new_MachineType_TNode_Smi_ref_0(__u1: MachineType, __u2: TNode_Smi) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_String_ {
    #[inline]
    pub unsafe fn new_MachineType_ref_91be(__u1: MachineType, __u2: TNode_String_) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_ref_a150(__u1: MachineType, __u2: TNode_String_) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_String__ref_0(__u1: MachineType, __u2: TNode_String_) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_Uint32T {
    #[inline]
    pub unsafe fn new_MachineType_TNode_Uint32T_ref_0(__u1: MachineType, __u2: TNode_Uint32T) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_UintPtrT {
    #[inline]
    pub unsafe fn __Cr_new_MachineType_TNode_UintPtrT_ref_0_MachineType_ref_TNode_UintPtrT_ref_155_3d420(
        __u1: MachineType,
        __u2: TNode_UintPtrT,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_MachineType_TNode_UintPtrT_ref_0_MachineType_ref_TNode_UintPtrT_ref_155_9fde8(
        __u1: MachineType,
        __u2: TNode_UintPtrT,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_TNode_JSArray_1f9d {
    #[inline]
    pub unsafe fn new_TNode_JSArray_26e2(__u1: TNode_JSArray, __u2: TNode_FixedArray) -> Self {
        Self { first: __u1, second: TNode_FixedArrayBase::new_FixedArray(__u2) }
    }

    #[inline]
    pub unsafe fn new_TNode_JSArray_021d(__u1: TNode_JSArray, __u2: TNode_FixedArrayBase) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_TNode_JSFunction_3615 {
    #[inline]
    pub unsafe fn new_2bac(__u1: TNode_JSFunction, __u2: TNode_JSFunction) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TNode_JSFunction_fcfb(__u1: TNode_JSFunction, __u2: TNode_JSFunction) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_TNode_Object_TNode_Object {
    #[inline]
    pub unsafe fn new_TNode_Object_TNode_Object_0(__u1: TNode_Object, __u2: TNode_Object) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_TNode_Object_50ef {
    #[inline]
    pub unsafe fn new_TNode_Object_af07(__u1: TNode_Object, __u2: CodeAssembler_CheckedNode_Object_1) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_2c20 {
    #[inline]
    pub unsafe fn new_6a82(__u1: TNode_OrderedHashMap, __u2: TNode_IntPtrT) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a0c8 {
    #[inline]
    pub unsafe fn new_87ae(__u1: TNode_OrderedHashSet, __u2: TNode_IntPtrT) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_TNode_RawPtrT_TNode_BoolT {
    #[inline]
    pub unsafe fn new_TNode_RawPtrT_TNode_BoolT_0(__u1: TNode_RawPtrT, __u2: TNode_BoolT) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_Node_ptr {
    #[inline]
    pub unsafe fn new_MachineType_98d3(__p: pair_MachineType_TNode_AtomRegExpData) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_BigInt_0(__p: pair_MachineType_TNode_BigInt) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_Context_0(__p: pair_MachineType_TNode_Context) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_0e3a(__p: pair_MachineType_4e50) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_eff9(__p: pair_MachineType_a7e2) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_FixedArray_0(__p: pair_MachineType_TNode_FixedArray) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_c395(__p: pair_MachineType_aafa) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_HeapObject_0(__p: pair_MachineType_TNode_HeapObject) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_Int32T_0(__p: pair_MachineType_TNode_Int32T) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_IntPtrT_0(__p: pair_MachineType_TNode_IntPtrT) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_IrRegExpData_0(__p: pair_MachineType_TNode_IrRegExpData) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_JSArray_0(__p: pair_MachineType_TNode_JSArray) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_55c3(__p: pair_MachineType_TNode_JSArrayBuffer) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_JSDate_0(__p: pair_MachineType_TNode_JSDate) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_JSRegExp_0(__p: pair_MachineType_TNode_JSRegExp) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_JSTypedArray_0(__p: pair_MachineType_TNode_JSTypedArray) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_Map_0(__p: pair_MachineType_TNode_Map) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_Microtask_0(__p: pair_MachineType_TNode_Microtask) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_2fe2(__p: pair_MachineType_TNode_NativeContext) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_Object_0(__p: pair_MachineType_TNode_Object) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_884f(__p: pair_MachineType_1d17) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_Smi_0(__p: pair_MachineType_TNode_Smi) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_String__0(__p: pair_MachineType_TNode_String_) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_Uint32T_0(__p: pair_MachineType_TNode_Uint32T) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }

    #[inline]
    pub unsafe fn new_MachineType_TNode_UintPtrT_0(__p: pair_MachineType_TNode_UintPtrT) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }
}

impl pair_const_pair_usize_usize_bool {
    #[inline]
    pub unsafe fn new_pair_usize_usize_bool_0(__p: *mut pair_pair_usize_usize_bool) -> Self {
        Self { first: (*__p).first, second: (*__p).second }
    }
}

impl pair_0a8f {
    #[inline]
    pub unsafe fn new_ba28(__p: pair_b9e3) -> Self {
        Self { first: __map_iterator_6dd2::new(__p.first), second: __p.second }
    }
}

impl pair_a98b {
    #[inline]
    pub unsafe fn new_fe4a(__p: pair_fbf1) -> Self {
        Self { first: __map_iterator_c531::new(__p.first), second: __p.second }
    }
}

impl pair_TNode_Object_TNode_Boolean {
    #[inline]
    pub unsafe fn new_TNode_Object_af3d(__p: *mut pair_TNode_Object_50ef) -> Self {
        Self {
            first: (*__p).first,
            second: CodeAssembler_CheckedNode_Object_1::to_TNode_Boolean_Boolean(&raw mut (*__p).second),
        }
    }
}

impl pair_const_string_757d {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__first_args),
        );
        (*this).second = rt::zeroed!(ProfileDataFromFileInternal);
        ProfileDataFromFileInternal::ctor(&raw mut (*this).second);
    }
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_b5e1(
    __t1: MachineType,
    __t2: TNode_ExternalReference,
) -> pair_MachineType_0b8e {
    pair_MachineType_0b8e::new_MachineType_ref_3d47(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_1573(__t1: MachineType, __t2: TNode_IntPtrT) -> pair_MachineType_TNode_IntPtrT {
    pair_MachineType_TNode_IntPtrT::new_MachineType_ref_2fbd(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_pair_usize_usize_bool(__t1: pair_usize_usize, __t2: bool) -> pair_pair_usize_usize_bool {
    pair_pair_usize_usize_bool::new_pair_usize_usize_bool_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_a461(
    __t1: MachineType,
    __t2: TNode_ExternalReference,
) -> pair_MachineType_0b8e {
    pair_MachineType_0b8e::new_MachineType_ref_6e60(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_f00f(
    __t1: MachineType,
    __t2: TNode_HeapObject,
) -> pair_MachineType_TNode_HeapObject {
    pair_MachineType_TNode_HeapObject::new_MachineType_ref_8d28(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_8f42(__t1: MachineType, __t2: TNode_IntPtrT) -> pair_MachineType_TNode_IntPtrT {
    pair_MachineType_TNode_IntPtrT::new_MachineType_ref_ba8a(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_8939(__t1: MachineType, __t2: TNode_RawPtrT) -> pair_MachineType_TNode_RawPtrT {
    pair_MachineType_TNode_RawPtrT::new_MachineType_ref_41cd(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_a443(__t1: MachineType, __t2: TNode_String_) -> pair_MachineType_TNode_String_ {
    pair_MachineType_TNode_String_::new_MachineType_ref_91be(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_1188(
    __t1: MachineType,
    __t2: TNode_ExternalReference,
) -> pair_MachineType_0b8e {
    pair_MachineType_0b8e::new_MachineType_ref_5af8(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_TNode_Int32T_ref(
    __t1: MachineType,
    __t2: TNode_Int32T,
) -> pair_MachineType_TNode_Int32T {
    pair_MachineType_TNode_Int32T::new_MachineType_ref_3ad8(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_TNode_Int32T(
    __t1: MachineType,
    __t2: TNode_Int32T,
) -> pair_MachineType_TNode_Int32T {
    pair_MachineType_TNode_Int32T::new_MachineType_ref_TNode_Int32T_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_5a08(
    __t1: MachineType,
    __t2: TNode_IrRegExpData,
) -> pair_MachineType_TNode_IrRegExpData {
    pair_MachineType_TNode_IrRegExpData::new_MachineType_ref_f24d(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_af12(
    __t1: MachineType,
    __t2: TNode_NativeContext,
) -> pair_MachineType_TNode_NativeContext {
    pair_MachineType_TNode_NativeContext::new_MachineType_ref_8f58(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_TNode_Object_ref(
    __t1: MachineType,
    __t2: TNode_Object,
) -> pair_MachineType_TNode_Object {
    pair_MachineType_TNode_Object::new_MachineType_ref_5362(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_205f(__t1: MachineType, __t2: TNode_RawPtrT) -> pair_MachineType_TNode_RawPtrT {
    pair_MachineType_TNode_RawPtrT::new_MachineType_ref_797e(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_c751(__t1: MachineType, __t2: TNode_String_) -> pair_MachineType_TNode_String_ {
    pair_MachineType_TNode_String_::new_MachineType_ref_a150(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_ef2e(__t1: MachineType, __t2: TNode_ExternalReference) -> pair_MachineType_0b8e {
    pair_MachineType_0b8e::new_MachineType_8cd4(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_e2ba4(
    __t1: MachineType,
    __t2: TNode_IntPtrT,
) -> pair_MachineType_TNode_IntPtrT {
    pair_MachineType_TNode_IntPtrT::__Cr_new_MachineType_TNode_IntPtrT_ref_0_MachineType_ref_TNode_IntPtrT_ref_155_c3bd2(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_cd026(
    __t1: MachineType,
    __t2: TNode_RawPtrT,
) -> pair_MachineType_TNode_RawPtrT {
    pair_MachineType_TNode_RawPtrT::__Cr_new_MachineType_TNode_RawPtrT_ref_0_MachineType_ref_TNode_RawPtrT_ref_155_49b37(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_407df(
    __t1: MachineType,
    __t2: TNode_UintPtrT,
) -> pair_MachineType_TNode_UintPtrT {
    pair_MachineType_TNode_UintPtrT::__Cr_new_MachineType_TNode_UintPtrT_ref_0_MachineType_ref_TNode_UintPtrT_ref_155_3d420(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_984c(
    __t1: MachineType,
    __t2: TNode_AtomRegExpData,
) -> pair_MachineType_TNode_AtomRegExpData {
    pair_MachineType_TNode_AtomRegExpData::new_MachineType_0187(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_BigInt_ref(
    __t1: MachineType,
    __t2: TNode_BigInt,
) -> pair_MachineType_TNode_BigInt {
    pair_MachineType_TNode_BigInt::new_MachineType_TNode_BigInt_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_Context_ref(
    __t1: MachineType,
    __t2: TNode_Context,
) -> pair_MachineType_TNode_Context {
    pair_MachineType_TNode_Context::new_MachineType_TNode_Context_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_8212(
    __t1: MachineType,
    __t2: TNode_ExternalOneByteString,
) -> pair_MachineType_4e50 {
    pair_MachineType_4e50::new_MachineType_ed66(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_0d3f(__t1: MachineType, __t2: TNode_ExternalReference) -> pair_MachineType_0b8e {
    pair_MachineType_0b8e::new_MachineType_7304(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_718b(
    __t1: MachineType,
    __t2: TNode_ExternalTwoByteString,
) -> pair_MachineType_a7e2 {
    pair_MachineType_a7e2::new_MachineType_7c91(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_FixedArray_ref(
    __t1: MachineType,
    __t2: TNode_FixedArray,
) -> pair_MachineType_TNode_FixedArray {
    pair_MachineType_TNode_FixedArray::new_MachineType_f998(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_b79b(__t1: MachineType, __t2: TNode_FixedDoubleArray) -> pair_MachineType_aafa {
    pair_MachineType_aafa::new_MachineType_dc52(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_Int32T_ref(
    __t1: MachineType,
    __t2: TNode_Int32T,
) -> pair_MachineType_TNode_Int32T {
    pair_MachineType_TNode_Int32T::new_MachineType_TNode_Int32T_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_Int32T(
    __t1: MachineType,
    __t2: TNode_Int32T,
) -> pair_MachineType_TNode_Int32T {
    pair_MachineType_TNode_Int32T::new_MachineType_TNode_Int32T_0(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519(
    __t1: MachineType,
    __t2: TNode_IntPtrT,
) -> pair_MachineType_TNode_IntPtrT {
    pair_MachineType_TNode_IntPtrT::__Cr_new_MachineType_TNode_IntPtrT_ref_0_MachineType_ref_TNode_IntPtrT_ref_155_31ff5(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_IntPtrT(
    __t1: MachineType,
    __t2: TNode_IntPtrT,
) -> pair_MachineType_TNode_IntPtrT {
    pair_MachineType_TNode_IntPtrT::new_MachineType_TNode_IntPtrT_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_JSArray_ref(
    __t1: MachineType,
    __t2: TNode_JSArray,
) -> pair_MachineType_TNode_JSArray {
    pair_MachineType_TNode_JSArray::new_MachineType_TNode_JSArray_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_JSArray(
    __t1: MachineType,
    __t2: TNode_JSArray,
) -> pair_MachineType_TNode_JSArray {
    pair_MachineType_TNode_JSArray::new_MachineType_TNode_JSArray_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_0c86(
    __t1: MachineType,
    __t2: TNode_JSArrayBuffer,
) -> pair_MachineType_TNode_JSArrayBuffer {
    pair_MachineType_TNode_JSArrayBuffer::new_MachineType_3689(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_JSDate_ref(
    __t1: MachineType,
    __t2: TNode_JSDate,
) -> pair_MachineType_TNode_JSDate {
    pair_MachineType_TNode_JSDate::new_MachineType_TNode_JSDate_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_JSRegExp_ref(
    __t1: MachineType,
    __t2: TNode_JSRegExp,
) -> pair_MachineType_TNode_JSRegExp {
    pair_MachineType_TNode_JSRegExp::new_MachineType_TNode_JSRegExp_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_32c0(
    __t1: MachineType,
    __t2: TNode_JSTypedArray,
) -> pair_MachineType_TNode_JSTypedArray {
    pair_MachineType_TNode_JSTypedArray::new_MachineType_072c(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_Map_ref(__t1: MachineType, __t2: TNode_Map) -> pair_MachineType_TNode_Map {
    pair_MachineType_TNode_Map::new_MachineType_TNode_Map_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_Microtask_ref(
    __t1: MachineType,
    __t2: TNode_Microtask,
) -> pair_MachineType_TNode_Microtask {
    pair_MachineType_TNode_Microtask::new_MachineType_d7d9(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_Object_ref(
    __t1: MachineType,
    __t2: TNode_Object,
) -> pair_MachineType_TNode_Object {
    pair_MachineType_TNode_Object::new_MachineType_TNode_Object_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_Object(
    __t1: MachineType,
    __t2: TNode_Object,
) -> pair_MachineType_TNode_Object {
    pair_MachineType_TNode_Object::new_MachineType_TNode_Object_0(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
    __t1: MachineType,
    __t2: TNode_RawPtrT,
) -> pair_MachineType_TNode_RawPtrT {
    pair_MachineType_TNode_RawPtrT::__Cr_new_MachineType_TNode_RawPtrT_ref_0_MachineType_ref_TNode_RawPtrT_ref_155_67a64(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn make_pair_MachineType_399d(__t1: MachineType, __t2: TNode_SharedFunctionInfo) -> pair_MachineType_1d17 {
    pair_MachineType_1d17::new_MachineType_bdd2(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_Smi_ref(__t1: MachineType, __t2: TNode_Smi) -> pair_MachineType_TNode_Smi {
    pair_MachineType_TNode_Smi::new_MachineType_TNode_Smi_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_String__ref(
    __t1: MachineType,
    __t2: TNode_String_,
) -> pair_MachineType_TNode_String_ {
    pair_MachineType_TNode_String_::new_MachineType_TNode_String__ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_Uint32T_ref(
    __t1: MachineType,
    __t2: TNode_Uint32T,
) -> pair_MachineType_TNode_Uint32T {
    pair_MachineType_TNode_Uint32T::new_MachineType_TNode_Uint32T_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2(
    __t1: MachineType,
    __t2: TNode_UintPtrT,
) -> pair_MachineType_TNode_UintPtrT {
    pair_MachineType_TNode_UintPtrT::__Cr_new_MachineType_TNode_UintPtrT_ref_0_MachineType_ref_TNode_UintPtrT_ref_155_9fde8(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_443d(__t1: TNode_JSFunction, __t2: TNode_JSFunction) -> pair_TNode_JSFunction_3615 {
    pair_TNode_JSFunction_3615::new_2bac(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_TNode_JSFunction_557e(
    __t1: TNode_JSFunction,
    __t2: TNode_JSFunction,
) -> pair_TNode_JSFunction_3615 {
    pair_TNode_JSFunction_3615::new_TNode_JSFunction_fcfb(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_TNode_Object_TNode_Object(
    __t1: TNode_Object,
    __t2: TNode_Object,
) -> pair_TNode_Object_TNode_Object {
    pair_TNode_Object_TNode_Object::new_TNode_Object_TNode_Object_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_TNode_Object_af4d(
    __t1: TNode_Object,
    __t2: CodeAssembler_CheckedNode_Object_1,
) -> pair_TNode_Object_50ef {
    pair_TNode_Object_50ef::new_TNode_Object_af07(__t1, __t2)
}

impl __get_pair_0 {
    #[inline]
    pub unsafe fn get_const_i8_ptr_i32(__p: *const pair_const_i8_ptr_i32) -> *const *const i8 {
        &raw const (*__p).first
    }
}

impl __get_pair_1 {
    #[inline]
    pub unsafe fn get_const_i8_ptr_i32(__p: *const pair_const_i8_ptr_i32) -> *const i32 { &raw const (*__p).second }
}

#[inline]
pub unsafe fn get_0_const_i8_ptr_i32(__p: *const pair_const_i8_ptr_i32) -> *const *const i8 {
    __get_pair_0::get_const_i8_ptr_i32(__p)
}

#[inline]
pub unsafe fn get_1_const_i8_ptr_i32(__p: *const pair_const_i8_ptr_i32) -> *const i32 {
    __get_pair_1::get_const_i8_ptr_i32(__p)
}
