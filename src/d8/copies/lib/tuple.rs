// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::include::v8_persistent_handle::{Global_Promise, Global_Value};
use crate::include::v8_platform::TaskRunner;
use crate::lib::tuple::__forward_args;
use crate::src::base::platform::time::TimeTicks;
use crate::src::copies::lib::__utility::integer_sequence::__integer_sequence_usize_0_1_2;
use crate::src::copies::lib::tuple::__swallow_i32_i32_i32;
use crate::src::d8::copies::include::v8_persistent_handle::Global_Message;
use crate::src::d8::copies::lib::__type_traits::type_list::__type_list_Global_Promise_2cd9;
use crate::src::d8::copies::lib::__utility::pair::pair_string_ScriptType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_pair_string_ScriptType_ref_0 {
    pub __value_: *const pair_string_ScriptType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_Global_Promise_0 {
    pub __value_: Global_Promise,
}

impl __tuple_leaf_0_Global_Promise_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global_Promise::dtor(&raw mut (*this).__value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_TaskRunner_ptr_ref_0 {
    pub __value_: *mut *mut TaskRunner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_TimeTicks_ref_0 {
    pub __value_: *mut TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_Global_Message_0 {
    pub __value_: Global_Message,
}

impl __tuple_leaf_1_Global_Message_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global_Message::dtor(&raw mut (*this).__value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_2_Global_Value_0 {
    pub __value_: Global_Value,
}

impl __tuple_leaf_2_Global_Value_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global_Value::dtor(&raw mut (*this).__value_); }
}

impl __tuple_leaf_0_pair_string_ScriptType_ref_0 {
    #[inline]
    pub unsafe fn new_pair_string_ScriptType_ref_0(__t: *const pair_string_ScriptType) -> Self {
        Self { __value_: __t }
    }
}

impl __tuple_leaf_0_Global_Promise_0 {
    #[inline]
    pub unsafe fn ctor_Global_Promise_0(this: *mut Self, __t: *mut Global_Promise) {
        Global_Promise::ctor(&raw mut (*this).__value_, __t);
    }
}

impl __tuple_leaf_0_TaskRunner_ptr_ref_0 {
    #[inline]
    pub unsafe fn new_TaskRunner_ptr_0(__t: *mut *mut TaskRunner) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_TimeTicks_ref_0 {
    #[inline]
    pub unsafe fn new_TimeTicks_0(__t: *mut TimeTicks) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_Global_Message_0 {
    #[inline]
    pub unsafe fn ctor_Global_Message_0(this: *mut Self, __t: *mut Global_Message) {
        Global_Message::ctor(&raw mut (*this).__value_, __t);
    }
}

impl __tuple_leaf_2_Global_Value_0 {
    #[inline]
    pub unsafe fn ctor_Global_Value_0(this: *mut Self, __t: *mut Global_Value) {
        Global_Value::ctor(&raw mut (*this).__value_, __t);
    }
}

impl __tuple_leaf_0_Global_Promise_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __t: *mut Self) {
        Global_Promise::ctor(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

impl __tuple_leaf_1_Global_Message_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __t: *mut Self) {
        Global_Message::ctor(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

impl __tuple_leaf_2_Global_Value_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __t: *mut Self) {
        Global_Value::ctor(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

impl __tuple_leaf_0_pair_string_ScriptType_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const pair_string_ScriptType { (*this).__value_ }
}

impl __tuple_leaf_0_Global_Promise_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Global_Promise { &raw mut (*this).__value_ }
}

impl __tuple_leaf_0_TaskRunner_ptr_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut TaskRunner { (*this).__value_ }
}

impl __tuple_leaf_0_TimeTicks_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TimeTicks { (*this).__value_ }
}

impl __tuple_leaf_1_Global_Message_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Global_Message { &raw mut (*this).__value_ }
}

impl __tuple_leaf_2_Global_Value_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Global_Value { &raw mut (*this).__value_ }
}

impl __tuple_leaf_1_Global_Message_0 {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const Global_Message { &raw const (*this).__value_ }
}

impl __tuple_leaf_2_Global_Value_0 {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const Global_Value { &raw const (*this).__value_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_5697 {
    pub base___tuple_leaf_0_Global_Promise_0: __tuple_leaf_0_Global_Promise_0,
    pub base___tuple_leaf_1_Global_Message_0: __tuple_leaf_1_Global_Message_0,
    pub base___tuple_leaf_2_Global_Value_0: __tuple_leaf_2_Global_Value_0,
}

impl __tuple_impl_5697 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __tuple_leaf_2_Global_Value_0::dtor(&raw mut (*this).base___tuple_leaf_2_Global_Value_0);
        __tuple_leaf_1_Global_Message_0::dtor(&raw mut (*this).base___tuple_leaf_1_Global_Message_0);
        __tuple_leaf_0_Global_Promise_0::dtor(this as *mut __tuple_leaf_0_Global_Promise_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_e97a {
    pub base: __tuple_leaf_0_pair_string_ScriptType_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_5f85 {
    pub base: __tuple_leaf_0_TaskRunner_ptr_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_a7d5 {
    pub base: __tuple_leaf_0_TimeTicks_ref_0,
}

impl __tuple_impl_5697 {
    #[inline]
    pub unsafe fn ctor_Global_Promise_c11e(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut Global_Promise,
        __args_3: *mut Global_Message,
        __args_4: *mut Global_Value,
    ) {
        __tuple_leaf_0_Global_Promise_0::ctor_Global_Promise_0(this as *mut __tuple_leaf_0_Global_Promise_0, __args);
        __tuple_leaf_1_Global_Message_0::ctor_Global_Message_0(
            &raw mut (*this).base___tuple_leaf_1_Global_Message_0,
            __args_3,
        );
        __tuple_leaf_2_Global_Value_0::ctor_Global_Value_0(
            &raw mut (*this).base___tuple_leaf_2_Global_Value_0,
            __args_4,
        );
    }
}

impl __tuple_impl_e97a {
    #[inline]
    pub unsafe fn new_pair_string_ScriptType_ref(p1: __forward_args, __args: *const pair_string_ScriptType) -> Self {
        Self { base: __tuple_leaf_0_pair_string_ScriptType_ref_0::new_pair_string_ScriptType_ref_0(__args) }
    }
}

impl __tuple_impl_5f85 {
    #[inline]
    pub unsafe fn new_TaskRunner_ptr(p1: __forward_args, __args: *mut *mut TaskRunner) -> Self {
        Self { base: __tuple_leaf_0_TaskRunner_ptr_ref_0::new_TaskRunner_ptr_0(__args) }
    }
}

impl __tuple_impl_a7d5 {
    #[inline]
    pub unsafe fn new_TimeTicks(p1: __forward_args, __args: *mut TimeTicks) -> Self {
        Self { base: __tuple_leaf_0_TimeTicks_ref_0::new_TimeTicks_0(__args) }
    }
}

impl __tuple_impl_5697 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __tuple_leaf_0_Global_Promise_0::ctor(
            this as *mut __tuple_leaf_0_Global_Promise_0,
            p1 as *mut __tuple_leaf_0_Global_Promise_0,
        );
        __tuple_leaf_1_Global_Message_0::ctor(
            &raw mut (*this).base___tuple_leaf_1_Global_Message_0,
            &raw mut (*p1).base___tuple_leaf_1_Global_Message_0,
        );
        __tuple_leaf_2_Global_Value_0::ctor(
            &raw mut (*this).base___tuple_leaf_2_Global_Value_0,
            &raw mut (*p1).base___tuple_leaf_2_Global_Value_0,
        );
    }
}

#[inline]
pub unsafe fn __memberwise_forward_assign_7d26(
    __dest: *mut tuple_Global_Promise_67ea,
    __source: *mut tuple_Global_Promise_67ea,
    p3: __type_list_Global_Promise_2cd9,
    p4: __integer_sequence_usize_0_1_2,
) {
    Global_Promise::op_assign_Promise(get_0_Global_Promise_0ea1(__dest), get_0_Global_Promise_0ea1(__source));
    __swallow_i32_i32_i32(
        &mut 0,
        &mut {
            Global_Message::op_assign_Message(get_1_Global_Promise_7b01(__dest), get_1_Global_Promise_7b01(__source));
            0
        },
        &mut {
            Global_Value::op_assign_Value(get_2_Global_Promise_ed30(__dest), get_2_Global_Promise_ed30(__source));
            0
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_pair_string_ScriptType_ref {
    pub __base_: __tuple_impl_e97a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_Global_Promise_67ea {
    pub __base_: __tuple_impl_5697,
}

impl tuple_Global_Promise_67ea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tuple_impl_5697::dtor(&raw mut (*this).__base_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_TaskRunner_ptr_ref {
    pub __base_: __tuple_impl_5f85,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_TimeTicks_ref {
    pub __base_: __tuple_impl_a7d5,
}

impl tuple_pair_string_ScriptType_ref {
    // tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new__And_0(__t: *const pair_string_ScriptType) -> Self {
        Self { __base_: __tuple_impl_e97a::new_pair_string_ScriptType_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl tuple_Global_Promise_67ea {
    #[inline]
    pub unsafe fn ctor_Global_Promise_852a(
        this: *mut Self,
        __u: *mut Global_Promise,
        __u_2: *mut Global_Message,
        __u_3: *mut Global_Value,
    ) {
        __tuple_impl_5697::ctor_Global_Promise_c11e(
            &raw mut (*this).__base_,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }
}

impl tuple_TaskRunner_ptr_ref {
    #[inline]
    pub unsafe fn new_TaskRunner_ptr_0(__u: *mut *mut TaskRunner) -> Self {
        Self { __base_: __tuple_impl_5f85::new_TaskRunner_ptr(__forward_args { _empty: 0 }, __u) }
    }
}

impl tuple_TimeTicks_ref {
    #[inline]
    pub unsafe fn new_TimeTicks_0(__u: *mut TimeTicks) -> Self {
        Self { __base_: __tuple_impl_a7d5::new_TimeTicks(__forward_args { _empty: 0 }, __u) }
    }
}

impl tuple_Global_Promise_67ea {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __tuple_impl_5697::ctor(&raw mut (*this).__base_, &raw mut (*p1).__base_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __tuple: *mut Self) -> *mut Self {
        __memberwise_forward_assign_7d26(
            this,
            __tuple,
            rt::zeroed!(__type_list_Global_Promise_2cd9),
            rt::zeroed!(__integer_sequence_usize_0_1_2),
        );
        this
    }
}

#[inline]
pub unsafe fn get_0_pair_string_ScriptType_ref(
    __t: *mut tuple_pair_string_ScriptType_ref,
) -> *const pair_string_ScriptType {
    __tuple_leaf_0_pair_string_ScriptType_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_Global_Promise_0ea1(__t: *mut tuple_Global_Promise_67ea) -> *mut Global_Promise {
    __tuple_leaf_0_Global_Promise_0::get(&raw mut (*__t).__base_.base___tuple_leaf_0_Global_Promise_0)
}

#[inline]
pub unsafe fn get_0_TaskRunner_ptr_ref(__t: *mut tuple_TaskRunner_ptr_ref) -> *mut *mut TaskRunner {
    __tuple_leaf_0_TaskRunner_ptr_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_TimeTicks_ref(__t: *mut tuple_TimeTicks_ref) -> *mut TimeTicks {
    __tuple_leaf_0_TimeTicks_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_1_Global_Promise_7b01(__t: *mut tuple_Global_Promise_67ea) -> *mut Global_Message {
    __tuple_leaf_1_Global_Message_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_Global_Message_0)
}

#[inline]
pub unsafe fn get_2_Global_Promise_ed30(__t: *mut tuple_Global_Promise_67ea) -> *mut Global_Value {
    __tuple_leaf_2_Global_Value_0::get(&raw mut (*__t).__base_.base___tuple_leaf_2_Global_Value_0)
}

#[inline]
pub unsafe fn get_1_Global_Promise_6b76(__t: *const tuple_Global_Promise_67ea) -> *const Global_Message {
    __tuple_leaf_1_Global_Message_0::get_const(&raw const (*__t).__base_.base___tuple_leaf_1_Global_Message_0)
}

#[inline]
pub unsafe fn get_2_Global_Promise_8105(__t: *const tuple_Global_Promise_67ea) -> *const Global_Value {
    __tuple_leaf_2_Global_Value_0::get_const(&raw const (*__t).__base_.base___tuple_leaf_2_Global_Value_0)
}

#[inline]
pub unsafe fn forward_as_tuple_pair_string_ScriptType_ref(
    __t: *const pair_string_ScriptType,
) -> tuple_pair_string_ScriptType_ref {
    tuple_pair_string_ScriptType_ref::new__And_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_TaskRunner_ptr(__t: *mut *mut TaskRunner) -> tuple_TaskRunner_ptr_ref {
    tuple_TaskRunner_ptr_ref::new_TaskRunner_ptr_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_TimeTicks(__t: *mut TimeTicks) -> tuple_TimeTicks_ref {
    tuple_TimeTicks_ref::new_TimeTicks_0(__t)
}
