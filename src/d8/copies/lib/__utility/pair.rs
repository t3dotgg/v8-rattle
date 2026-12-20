//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Context, Local_Function};
use crate::include::v8_persistent_handle::{Global_Context, Global_Function, Global_Module, Global_Object, Global_String_};
use crate::include::v8_platform::TaskRunner;
use crate::include::v8_script::ScriptType;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, strong_ordering,
};
use crate::lib::__compare::synth_three_way::{Lambda, __synth_three_way_};
use crate::lib::__hash_table::__hash_iterator_0c20;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_e6e27;
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{__get_pair_0, __get_pair_1, pair_9d8a};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::{string, swap_i8_char_traits_i8_allocator_i8};
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, get_0_string_ref, tuple};
use crate::src::base::platform::time::TimeTicks;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_CachedData;
use crate::src::copies::lib::tuple::{
    __Cr_get_0_Isolate_ptr_ref_tuple_Isolate_ptr_ref_ref_1086_93ef9,
    __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51, __Cr_tuple_Isolate_ptr_ref_5cd55, get_0_void_ptr_ref,
    tuple_void_ptr_ref,
};
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__hash_table::{
    __hash_const_iterator_07e7, __hash_const_iterator_9eb6, __hash_iterator_0107, __hash_iterator_0baf,
    __hash_iterator_69f7, __hash_iterator_77ff, __hash_iterator_79e9, __hash_iterator_9f7a, __hash_iterator_d1f7,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::{shared_ptr_Worker, weak_ptr_DelayedTaskRunner};
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__tree::{
    __tree_const_iterator_33fb, __tree_iterator_3784, __tree_iterator_538c, __tree_iterator_8861, __tree_iterator_9024,
    __tree_iterator_a414, __tree_iterator_a665, __tree_iterator_c53f,
};
use crate::src::d8::copies::lib::__utility::swap::swap_Counter_ptr;
use crate::src::d8::copies::lib::map::{__map_iterator_2950, __map_iterator_6360, __map_iterator_db7e, __map_iterator_fbf0};
use crate::src::d8::copies::lib::tuple::{
    get_0_TaskRunner_ptr_ref, get_0_TimeTicks_ref, get_0_pair_string_ScriptType_ref, tuple_Global_Promise_67ea,
    tuple_TaskRunner_ptr_ref, tuple_TimeTicks_ref, tuple_pair_string_ScriptType_ref,
};
use crate::src::d8::copies::lib::unordered_map::{
    __hash_map_iterator_a77a, __hash_map_iterator_cef4, __hash_map_iterator_fedd,
};
use crate::src::d8::d8::{Counter, ModuleType};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9589 {
    pub first: pair_string_ModuleType,
    pub second: Global_Module,
}

impl pair_9589 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Module::dtor(&raw mut (*this).second);
        pair_string_ModuleType::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4c43 {
    pub first: pair_string_ModuleType,
    pub second: Global_Object,
}

impl pair_4c43 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Object::dtor(&raw mut (*this).second);
        pair_string_ModuleType::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f574 {
    pub first: pair_string_ScriptType,
    pub second: unique_ptr_CachedData,
}

impl pair_f574 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_CachedData::dtor(&raw mut (*this).second);
        pair_string_ScriptType::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_933f {
    pub first: *const __Cr_shared_ptr_BackingStore_e6e27,
    pub second: *const __Cr_shared_ptr_BackingStore_e6e27,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ef31 {
    pub first: shared_ptr_Worker,
    pub second: pair_Global_Context_Global_Function,
}

impl pair_ef31 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        pair_Global_Context_Global_Function::dtor(&raw mut (*this).second);
        shared_ptr_Worker::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_f64 {
    pub first: string,
    pub second: f64,
}

impl pair_const_string_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_Counter_ptr {
    pub first: string,
    pub second: *mut Counter,
}

impl pair_const_string_Counter_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_TimeTicks {
    pub first: string,
    pub second: TimeTicks,
}

impl pair_const_string_TimeTicks {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Global_Module_string {
    pub first: Global_Module,
    pub second: string,
}

impl pair_const_Global_Module_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).second);
        Global_Module::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8543 {
    pub first: __hash_const_iterator_9eb6,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_40f7 {
    pub first: __hash_const_iterator_07e7,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_020e {
    pub first: __hash_iterator_77ff,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5e2c {
    pub first: __hash_iterator_9f7a,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6029 {
    pub first: __hash_iterator_d1f7,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5809 {
    pub first: __hash_iterator_79e9,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9cfd {
    pub first: __hash_iterator_0baf,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4070 {
    pub first: __hash_iterator_69f7,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1a03 {
    pub first: __hash_iterator_0107,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ebad {
    pub first: __hash_map_iterator_cef4,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e0f2 {
    pub first: __hash_map_iterator_a77a,
    pub second: __hash_map_iterator_a77a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d90b {
    pub first: __hash_map_iterator_fedd,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1397 {
    pub first: __map_iterator_fbf0,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0f4c {
    pub first: __map_iterator_db7e,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c261 {
    pub first: __map_iterator_6360,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f087 {
    pub first: __map_iterator_2950,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_78cd {
    pub first: __tree_const_iterator_33fb,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3d0d {
    pub first: __tree_iterator_c53f,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1e21 {
    pub first: __tree_iterator_3784,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a57d {
    pub first: __tree_iterator_9024,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c3ae {
    pub first: __tree_iterator_a665,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_84e5 {
    pub first: __tree_iterator_a414,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f6dd {
    pub first: __tree_iterator_538c,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4d86 {
    pub first: __tree_iterator_8861,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_pair_string_Counter_ptr_ptr_bool {
    pub first: *mut pair_string_Counter_ptr,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_cfc1 {
    pub first: pair_string_ModuleType,
    pub second: Global_Module,
}

impl rt::Destroy for pair_cfc1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_cfc1) { pair_cfc1::dtor(this) }
}

impl pair_cfc1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Module::dtor(&raw mut (*this).second);
        pair_string_ModuleType::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b632 {
    pub first: pair_string_ModuleType,
    pub second: Global_Object,
}

impl rt::Destroy for pair_b632 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_b632) { pair_b632::dtor(this) }
}

impl pair_b632 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Object::dtor(&raw mut (*this).second);
        pair_string_ModuleType::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_Counter_ptr {
    pub first: string,
    pub second: *mut Counter,
}

impl rt::Destroy for pair_string_Counter_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_Counter_ptr) { pair_string_Counter_ptr::dtor(this) }
}

impl pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_ModuleType {
    pub first: string,
    pub second: ModuleType,
}

impl rt::Destroy for pair_string_ModuleType {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_ModuleType) { pair_string_ModuleType::dtor(this) }
}

impl pair_string_ModuleType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_ScriptType {
    pub first: string,
    pub second: ScriptType,
}

impl rt::Destroy for pair_string_ScriptType {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_ScriptType) { pair_string_ScriptType::dtor(this) }
}

impl pair_string_ScriptType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1308 {
    pub first: *mut tuple_Global_Promise_67ea,
    pub second: *mut tuple_Global_Promise_67ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_935a {
    pub first: *mut unique_ptr_SerializationData,
    pub second: *mut unique_ptr_SerializationData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0609 {
    pub first: *mut *mut AsyncContext,
    pub second: *mut *mut AsyncContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Global_Context_Global_Function {
    pub first: Global_Context,
    pub second: Global_Function,
}

impl rt::Destroy for pair_Global_Context_Global_Function {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_Global_Context_Global_Function) {
        pair_Global_Context_Global_Function::dtor(this)
    }
}

impl pair_Global_Context_Global_Function {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Function::dtor(&raw mut (*this).second);
        Global_Context::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Global_Function_Global_Context {
    pub first: Global_Function,
    pub second: Global_Context,
}

impl rt::Destroy for pair_Global_Function_Global_Context {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_Global_Function_Global_Context) {
        pair_Global_Function_Global_Context::dtor(this)
    }
}

impl pair_Global_Function_Global_Context {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Context::dtor(&raw mut (*this).second);
        Global_Function::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Global_Module_string {
    pub first: Global_Module,
    pub second: string,
}

impl rt::Destroy for pair_Global_Module_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_Global_Module_string) { pair_Global_Module_string::dtor(this) }
}

impl pair_Global_Module_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).second);
        Global_Module::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Global_String__Global_Module {
    pub first: Global_String_,
    pub second: Global_Module,
}

impl pair_Global_String__Global_Module {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Module::dtor(&raw mut (*this).second);
        Global_String_::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_54d3 {
    pub first: *mut Isolate,
    pub second: pair_Global_Function_Global_Context,
}

impl pair_54d3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { pair_Global_Function_Global_Context::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Local_Context_Local_Function {
    pub first: Local_Context,
    pub second: Local_Function,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b085 {
    pub first: *mut TaskRunner,
    pub second: weak_ptr_DelayedTaskRunner,
}

impl pair_b085 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { weak_ptr_DelayedTaskRunner::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_void_ptr_void_ptr {
    pub first: *mut rt::c_void,
    pub second: *mut rt::c_void,
}

impl pair_string_ScriptType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_string_ModuleType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_Global_Context_Global_Function {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Global_Context::ctor(&raw mut (*this).first, &raw mut (*p1).first);
        Global_Function::ctor(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_Global_String__Global_Module {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Global_String_::ctor(&raw mut (*this).first, &raw mut (*p1).first);
        Global_Module::ctor(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_Global_Function_Global_Context {
    #[inline]
    pub unsafe fn new_d413() -> Self { Self { first: Global_Function::new(), second: Global_Context::new() } }
}

impl pair_Local_Context_Local_Function {
    #[inline]
    pub unsafe fn new_0cbb() -> Self { Self { first: Local_Context::new(), second: Local_Function::new() } }
}

impl pair_933f {
    #[inline]
    pub unsafe fn new_8af3(
        __u1: *const __Cr_shared_ptr_BackingStore_e6e27,
        __u2: *const __Cr_shared_ptr_BackingStore_e6e27,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ef31 {
    #[inline]
    pub unsafe fn ctor_0727(this: *mut Self, __u1: shared_ptr_Worker, __u2: *mut pair_Global_Context_Global_Function) {
        (*this).first = shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_a6a9a(__u1);
        pair_Global_Context_Global_Function::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_020e {
    #[inline]
    pub unsafe fn new_9773(__u1: __hash_iterator_77ff, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_9d8a {
    #[inline]
    pub unsafe fn new_be12(__u1: __hash_iterator_0c20, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_5e2c {
    #[inline]
    pub unsafe fn new_9ec3(__u1: __hash_iterator_9f7a, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_6029 {
    #[inline]
    pub unsafe fn new_8ab2(__u1: __hash_iterator_d1f7, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_5809 {
    #[inline]
    pub unsafe fn new_607c(__u1: __hash_iterator_79e9, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_9cfd {
    #[inline]
    pub unsafe fn new_aba7(__u1: __hash_iterator_0baf, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_4070 {
    #[inline]
    pub unsafe fn new_0f74(__u1: __hash_iterator_69f7, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_1a03 {
    #[inline]
    pub unsafe fn new_9c36(__u1: __hash_iterator_0107, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_e0f2 {
    #[inline]
    pub unsafe fn new_547f(__u1: __hash_map_iterator_a77a, __u2: __hash_map_iterator_a77a) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_3d0d {
    #[inline]
    pub unsafe fn new_78bc(__u1: __tree_iterator_c53f, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_1e21 {
    #[inline]
    pub unsafe fn new_4ecf(__u1: __tree_iterator_3784, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_a57d {
    #[inline]
    pub unsafe fn new_ab00(__u1: __tree_iterator_9024, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_c3ae {
    #[inline]
    pub unsafe fn new_536f(__u1: __tree_iterator_a665, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_84e5 {
    #[inline]
    pub unsafe fn new_6e4a(__u1: __tree_iterator_a414, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_f6dd {
    #[inline]
    pub unsafe fn new_b1eb(__u1: __tree_iterator_538c, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_4d86 {
    #[inline]
    pub unsafe fn new_b3b0(__u1: __tree_iterator_8861, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_pair_string_Counter_ptr_ptr_bool {
    #[inline]
    pub unsafe fn new_4e45(__u1: *mut pair_string_Counter_ptr, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_cfc1 {
    #[inline]
    pub unsafe fn ctor_86b5(this: *mut Self, __u1: *mut pair_string_ModuleType, __u2: *mut Global_Module) {
        pair_string_ModuleType::ctor(&raw mut (*this).first, __u1);
        Global_Module::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_b632 {
    #[inline]
    pub unsafe fn ctor_72e2(this: *mut Self, __u1: *mut pair_string_ModuleType, __u2: *mut Global_Object) {
        pair_string_ModuleType::ctor(&raw mut (*this).first, __u1);
        Global_Object::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_string_ModuleType {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_ModuleType_ref_0_string_ref_ModuleType_ref_155_e3f37(
        this: *mut Self,
        __u1: *const string,
        __u2: *mut ModuleType,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_ModuleType_ref_0_string_ref_ModuleType_ref_155_f18e8(
        this: *mut Self,
        __u1: *mut string,
        __u2: *mut ModuleType,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn ctor_string_ref_ModuleType_0(this: *mut Self, __u1: *mut string, __u2: *mut ModuleType) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_string_ScriptType {
    #[inline]
    pub unsafe fn ctor_i8_ptr_ScriptType_ref_0(this: *mut Self, __u1: *mut i8, __u2: *mut ScriptType) {
        string::ctor_0(&raw mut (*this).first, __u1, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }
}

impl pair_1308 {
    #[inline]
    pub unsafe fn new_c9bc(__u1: *mut tuple_Global_Promise_67ea, __u2: *mut tuple_Global_Promise_67ea) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_935a {
    #[inline]
    pub unsafe fn new_66b4(__u1: *mut unique_ptr_SerializationData, __u2: *mut unique_ptr_SerializationData) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0609 {
    #[inline]
    pub unsafe fn new_03e6(__u1: *mut *mut AsyncContext, __u2: *mut *mut AsyncContext) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Global_Context_Global_Function {
    #[inline]
    pub unsafe fn ctor_Global_Context_Global_Function_0(
        this: *mut Self,
        __u1: *mut Global_Context,
        __u2: *mut Global_Function,
    ) {
        Global_Context::ctor(&raw mut (*this).first, __u1);
        Global_Function::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_Global_Function_Global_Context {
    #[inline]
    pub unsafe fn ctor_Global_Function_Global_Context_0(
        this: *mut Self,
        __u1: *mut Global_Function,
        __u2: *mut Global_Context,
    ) {
        Global_Function::ctor(&raw mut (*this).first, __u1);
        Global_Context::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_Global_Module_string {
    #[inline]
    pub unsafe fn ctor_Global_Module_string_ref_0(this: *mut Self, __u1: *mut Global_Module, __u2: *const string) {
        Global_Module::ctor(&raw mut (*this).first, __u1);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }
}

impl pair_Global_String__Global_Module {
    #[inline]
    pub unsafe fn ctor_Global_String__Global_Module_0(
        this: *mut Self,
        __u1: *mut Global_String_,
        __u2: *mut Global_Module,
    ) {
        Global_String_::ctor(&raw mut (*this).first, __u1);
        Global_Module::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_Local_Context_Local_Function {
    #[inline]
    pub unsafe fn new_Local_Context_Local_Function_0(__u1: Local_Context, __u2: Local_Function) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn ctor_const_string_Counter_ptr_0(this: *mut Self, __p: *const pair_const_string_Counter_ptr) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*__p).first);
        (*this).second = (*__p).second;
    }
}

impl pair_9589 {
    #[inline]
    pub unsafe fn ctor_16d3(this: *mut Self, __p: *mut pair_cfc1) {
        pair_string_ModuleType::ctor(&raw mut (*this).first, &raw mut (*__p).first);
        Global_Module::ctor(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_4c43 {
    #[inline]
    pub unsafe fn ctor_8303(this: *mut Self, __p: *mut pair_b632) {
        pair_string_ModuleType::ctor(&raw mut (*this).first, &raw mut (*__p).first);
        Global_Object::ctor(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_const_Global_Module_string {
    #[inline]
    pub unsafe fn ctor_Global_Module_string_0(this: *mut Self, __p: *mut pair_Global_Module_string) {
        Global_Module::ctor(&raw mut (*this).first, &raw mut (*__p).first);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_8543 {
    #[inline]
    pub unsafe fn new_39dd(__p: pair_4070) -> Self {
        Self { first: __hash_const_iterator_9eb6::new(__p.first), second: __p.second }
    }
}

impl pair_40f7 {
    #[inline]
    pub unsafe fn new_4663(__p: pair_1a03) -> Self {
        Self { first: __hash_const_iterator_07e7::new(__p.first), second: __p.second }
    }
}

impl pair_ebad {
    #[inline]
    pub unsafe fn new_379e(__p: pair_9d8a) -> Self {
        Self { first: __hash_map_iterator_cef4::new(__p.first), second: __p.second }
    }
}

impl pair_d90b {
    #[inline]
    pub unsafe fn new_ad2b(__p: pair_6029) -> Self {
        Self { first: __hash_map_iterator_fedd::new(__p.first), second: __p.second }
    }
}

impl pair_1397 {
    #[inline]
    pub unsafe fn new_da7b(__p: pair_3d0d) -> Self {
        Self { first: __map_iterator_fbf0::new(__p.first), second: __p.second }
    }
}

impl pair_0f4c {
    #[inline]
    pub unsafe fn new_89e3(__p: pair_1e21) -> Self {
        Self { first: __map_iterator_db7e::new(__p.first), second: __p.second }
    }
}

impl pair_c261 {
    #[inline]
    pub unsafe fn new_98b9(__p: pair_c3ae) -> Self {
        Self { first: __map_iterator_6360::new(__p.first), second: __p.second }
    }
}

impl pair_f087 {
    #[inline]
    pub unsafe fn new_ceb3(__p: pair_84e5) -> Self {
        Self { first: __map_iterator_2950::new(__p.first), second: __p.second }
    }
}

impl pair_78cd {
    #[inline]
    pub unsafe fn new_f587(__p: pair_4d86) -> Self {
        Self { first: __tree_const_iterator_33fb::new(__p.first), second: __p.second }
    }
}

impl pair_f574 {
    #[inline]
    pub unsafe fn ctor_pair_string_ScriptType_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_pair_string_ScriptType_ref,
        __second_args: tuple,
    ) {
        Self::ctor_pair_string_ScriptType_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_f64 {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_7c4f5,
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
}

impl pair_const_string_Counter_ptr {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_7c4f5,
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
}

impl pair_const_string_TimeTicks {
    #[inline]
    pub unsafe fn ctor_string_ref_TimeTicks_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        mut __second_args: tuple_TimeTicks_ref,
    ) {
        Self::ctor_string_ref_TimeTicks_ref_0_0(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        );
    }
}

impl pair_54d3 {
    #[inline]
    pub unsafe fn new_Isolate_ptr_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_Isolate_ptr_ref_5cd55,
        __second_args: tuple,
    ) -> Self {
        Self::new_Isolate_ptr_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_b085 {
    #[inline]
    pub unsafe fn new_TaskRunner_ptr_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_TaskRunner_ptr_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_TaskRunner_ptr_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn new_void_ptr_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_void_ptr_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_void_ptr_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = (*__p).second;
        this
    }
}

impl pair_Global_Function_Global_Context {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        Global_Function::op_assign_Function(&raw mut (*this).first, &raw mut (*__p).first);
        Global_Context::op_assign_Context(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }
}

impl pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __p: *mut Self) {
        swap_i8_char_traits_i8_allocator_i8(&raw mut (*this).first, &raw mut (*__p).first);
        swap_Counter_ptr(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_f574 {
    #[inline]
    pub unsafe fn ctor_pair_string_ScriptType_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_pair_string_ScriptType_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        pair_string_ScriptType::ctor(&raw mut (*this).first, get_0_pair_string_ScriptType_ref(__first_args));
        (*this).second = unique_ptr_CachedData::new_default_delete_CachedData_0();
    }
}

impl pair_const_string_f64 {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, get_0_string_ref(__first_args));
        (*this).second = 0.0;
    }
}

impl pair_const_string_Counter_ptr {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, get_0_string_ref(__first_args));
        (*this).second = std::ptr::null_mut::<Counter>();
    }
}

impl pair_const_string_TimeTicks {
    #[inline]
    pub unsafe fn ctor_string_ref_TimeTicks_ref_0_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: *mut tuple_TimeTicks_ref,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__first_args),
        );
        (*this).second = *get_0_TimeTicks_ref(__second_args);
    }
}

impl pair_54d3 {
    #[inline]
    pub unsafe fn new_Isolate_ptr_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_Isolate_ptr_ref_5cd55,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_Isolate_ptr_ref_tuple_Isolate_ptr_ref_ref_1086_93ef9(__first_args),
            second: pair_Global_Function_Global_Context::new_d413(),
        }
    }
}

impl pair_b085 {
    #[inline]
    pub unsafe fn new_TaskRunner_ptr_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_TaskRunner_ptr_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_TaskRunner_ptr_ref(__first_args), second: weak_ptr_DelayedTaskRunner::new() }
    }
}

impl pair_const_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn new_void_ptr_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_void_ptr_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_void_ptr_ref(__first_args), second: std::ptr::null_mut::<rt::c_void>() }
    }
}

#[inline]
pub unsafe fn op_cmp_string_879d(
    __x: *const pair_string_Counter_ptr,
    __y: *const pair_string_Counter_ptr,
) -> strong_ordering {
    let c = Lambda::call_string_string(__synth_three_way_.p(), &raw const (*__x).first, &raw const (*__y).first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Lambda::call_Counter_ptr_Counter_ptr(__synth_three_way_.p(), (*__x).second, (*__y).second)
}

#[inline]
pub unsafe fn op_cmp_string_a628(
    __x: *const pair_string_ModuleType,
    __y: *const pair_string_ModuleType,
) -> strong_ordering {
    let c = Lambda::call_string_string(__synth_three_way_.p(), &raw const (*__x).first, &raw const (*__y).first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Lambda::call_ModuleType_ModuleType(__synth_three_way_.p(), (*__x).second, (*__y).second)
}

#[inline]
pub unsafe fn op_cmp_string_e251(
    __x: *const pair_string_ScriptType,
    __y: *const pair_string_ScriptType,
) -> strong_ordering {
    let c = Lambda::call_string_string(__synth_three_way_.p(), &raw const (*__x).first, &raw const (*__y).first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Lambda::call_ScriptType_ScriptType(__synth_three_way_.p(), (*__x).second, (*__y).second)
}

#[inline]
pub unsafe fn swap_string_Counter_ptr_0(__x: *mut pair_string_Counter_ptr, __y: *mut pair_string_Counter_ptr) {
    pair_string_Counter_ptr::swap(__x, __y);
}

#[inline]
pub unsafe fn __Cr_make_pair_string_ref_ModuleType_ref_string_ref_ModuleType_ref_525_5b485(
    ret: *mut pair_string_ModuleType,
    __t1: *const string,
    __t2: *mut ModuleType,
) {
    pair_string_ModuleType::__Cr_ctor_string_ref_ModuleType_ref_0_string_ref_ModuleType_ref_155_e3f37(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_5278(__t1: *mut pair_string_Counter_ptr, __t2: bool) -> pair_pair_string_Counter_ptr_ptr_bool {
    pair_pair_string_Counter_ptr_ptr_bool::new_4e45(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_6762(ret: *mut pair_cfc1, __t1: *mut pair_string_ModuleType, __t2: *mut Global_Module) {
    pair_cfc1::ctor_86b5(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_34d3(ret: *mut pair_b632, __t1: *mut pair_string_ModuleType, __t2: *mut Global_Object) {
    pair_b632::ctor_72e2(ret, __t1, __t2);
}

#[inline]
pub unsafe fn __Cr_make_pair_string_ref_ModuleType_ref_string_ref_ModuleType_ref_525_b2657(
    ret: *mut pair_string_ModuleType,
    __t1: *mut string,
    __t2: *mut ModuleType,
) {
    pair_string_ModuleType::__Cr_ctor_string_ref_ModuleType_ref_0_string_ref_ModuleType_ref_155_f18e8(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string_ref_ModuleType(
    ret: *mut pair_string_ModuleType,
    __t1: *mut string,
    __t2: *mut ModuleType,
) {
    pair_string_ModuleType::ctor_string_ref_ModuleType_0(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_Global_Context_Global_Function(
    ret: *mut pair_Global_Context_Global_Function,
    __t1: *mut Global_Context,
    __t2: *mut Global_Function,
) {
    pair_Global_Context_Global_Function::ctor_Global_Context_Global_Function_0(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_Global_Function_Global_Context(
    ret: *mut pair_Global_Function_Global_Context,
    __t1: *mut Global_Function,
    __t2: *mut Global_Context,
) {
    pair_Global_Function_Global_Context::ctor_Global_Function_Global_Context_0(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_Global_Module_string_ref(
    ret: *mut pair_Global_Module_string,
    __t1: *mut Global_Module,
    __t2: *const string,
) {
    pair_Global_Module_string::ctor_Global_Module_string_ref_0(ret, __t1, __t2);
}

impl __get_pair_0 {
    #[inline]
    pub unsafe fn get_Global_String__Global_Module(
        __p: *const pair_Global_String__Global_Module,
    ) -> *const Global_String_ {
        &raw const (*__p).first
    }
}

impl __get_pair_1 {
    #[inline]
    pub unsafe fn get_Global_String__Global_Module(
        __p: *const pair_Global_String__Global_Module,
    ) -> *const Global_Module {
        &raw const (*__p).second
    }
}

#[inline]
pub unsafe fn get_0_Global_String__Global_Module(
    __p: *const pair_Global_String__Global_Module,
) -> *const Global_String_ {
    __get_pair_0::get_Global_String__Global_Module(__p)
}

#[inline]
pub unsafe fn get_1_Global_String__Global_Module(
    __p: *const pair_Global_String__Global_Module,
) -> *const Global_Module {
    __get_pair_1::get_Global_String__Global_Module(__p)
}
