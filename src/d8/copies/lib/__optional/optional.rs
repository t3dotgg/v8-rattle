//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_context::Context_Scope;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Context, Local_String_};
use crate::include::v8_primitive::String__Utf8Value;
use crate::include::v8_value_serializer::SharedValueConveyor;
use crate::lib::__optional::common::__Cr___throw_bad_optional_access_57131;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::{__optional_storage_base_i32, optional_i32};
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::string::string;
use crate::src::base::unique_array::UniqueArray_i8;
use crate::src::copies::lib::__optional::optional::{
    __optional_copy_assign_base_string_view_1, __optional_copy_base_string_view_1,
    __optional_destruct_base_string_view_1, __optional_move_assign_base_string_view_1,
    __optional_move_base_string_view_1, __optional_storage_base_string_view, optional_string_view,
};
use crate::src::d8::copies::lib::__memory::construct_at::{
    __construct_at_76d0, __construct_at_Scope_644e, __construct_at_Utf8Value_cb56,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Scope_0 {
    pub __val_: Context_Scope,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Scope_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_SharedValueConveyor_0 {
    pub __val_: SharedValueConveyor,
    pub __engaged_: bool,
}

impl __optional_destruct_base_SharedValueConveyor_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Utf8Value_0 {
    pub __val_: String__Utf8Value,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Utf8Value_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_UniqueArray_i8_0 {
    pub __val_: UniqueArray_i8,
    pub __engaged_: bool,
}

impl __optional_destruct_base_UniqueArray_i8_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_Scope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            Context_Scope::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            SharedValueConveyor::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            String__Utf8Value::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            UniqueArray_i8::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_Scope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(Context_Scope), __engaged_: false } }
}

impl __optional_destruct_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(SharedValueConveyor), __engaged_: false } }
}

impl __optional_destruct_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(String__Utf8Value), __engaged_: false } }
}

impl __optional_destruct_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(UniqueArray_i8), __engaged_: false } }

    #[inline]
    pub unsafe fn ctor_UniqueArray_i8(this: *mut Self, p1: in_place_t, __args: *mut UniqueArray_i8) {
        UniqueArray_i8::ctor_i8(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __optional_destruct_base_Scope_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            Context_Scope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            SharedValueConveyor::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            String__Utf8Value::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_string_view_1 {
    #[inline]
    pub unsafe fn new_string_ref(p1: in_place_t, __args: *const string) -> Self {
        Self { __val_: string::to_string_view(__args), __engaged_: true }
    }
}

impl __optional_storage_base_string_view {
    #[inline]
    pub unsafe fn new_in_place_t_string_ref(p1: in_place_t, p2: *const string) -> Self {
        Self { base: __optional_destruct_base_string_view_1::new_string_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Scope {
    pub base: __optional_destruct_base_Scope_0,
}

impl __optional_storage_base_Scope {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Scope_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_Scope_0::dtor(this as *mut __optional_destruct_base_Scope_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_SharedValueConveyor {
    pub base: __optional_destruct_base_SharedValueConveyor_0,
}

impl __optional_storage_base_SharedValueConveyor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_SharedValueConveyor_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_SharedValueConveyor_0::dtor(
            this as *mut __optional_destruct_base_SharedValueConveyor_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Utf8Value {
    pub base: __optional_destruct_base_Utf8Value_0,
}

impl __optional_storage_base_Utf8Value {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Utf8Value_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_Utf8Value_0::dtor(this as *mut __optional_destruct_base_Utf8Value_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_UniqueArray_i8 {
    pub base: __optional_destruct_base_UniqueArray_i8_0,
}

impl __optional_storage_base_UniqueArray_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut UniqueArray_i8) {
        __optional_destruct_base_UniqueArray_i8_0::ctor_UniqueArray_i8(
            this as *mut __optional_destruct_base_UniqueArray_i8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_UniqueArray_i8_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_UniqueArray_i8_0::dtor(this as *mut __optional_destruct_base_UniqueArray_i8_0);
    }
}

impl __optional_storage_base_SharedValueConveyor {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_Utf8Value {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_UniqueArray_i8 {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_Scope {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut Context_Scope { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_SharedValueConveyor {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut SharedValueConveyor { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Utf8Value {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut String__Utf8Value { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_UniqueArray_i8 {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut UniqueArray_i8 { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_SharedValueConveyor {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const SharedValueConveyor { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_Utf8Value {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const String__Utf8Value { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_Scope {
    #[inline]
    pub unsafe fn __construct_Local_Context_ref(this: *mut Self, __args: Local_Context) {
        __construct_at_Scope_644e(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_SharedValueConveyor {
    #[inline]
    pub unsafe fn __construct_SharedValueConveyor(this: *mut Self, __args: *mut SharedValueConveyor) {
        __construct_at_76d0(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Utf8Value {
    #[inline]
    pub unsafe fn __construct_Isolate_ptr_ref_9b50(this: *mut Self, __args: *mut Isolate, __args_2: Local_String_) {
        __construct_at_Utf8Value_cb56(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_copy_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_string_ref(p1: in_place_t, p2: *const string) -> Self {
        Self { base: __optional_storage_base_string_view::new_in_place_t_string_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Scope_0 {
    pub base: __optional_storage_base_Scope,
}

impl __optional_copy_base_Scope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_Scope::dtor(this as *mut __optional_storage_base_Scope);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_SharedValueConveyor_0 {
    pub base: __optional_storage_base_SharedValueConveyor,
}

impl __optional_copy_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_SharedValueConveyor::dtor(this as *mut __optional_storage_base_SharedValueConveyor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Utf8Value_0 {
    pub base: __optional_storage_base_Utf8Value,
}

impl __optional_copy_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_Utf8Value::dtor(this as *mut __optional_storage_base_Utf8Value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_UniqueArray_i8_0 {
    pub base: __optional_storage_base_UniqueArray_i8,
}

impl __optional_copy_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut UniqueArray_i8) {
        __optional_storage_base_UniqueArray_i8::ctor(this as *mut __optional_storage_base_UniqueArray_i8, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_UniqueArray_i8::dtor(this as *mut __optional_storage_base_UniqueArray_i8);
    }
}

impl __optional_copy_base_Scope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Scope::new() } }
}

impl __optional_copy_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_SharedValueConveyor::new() } }
}

impl __optional_copy_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Utf8Value::new() } }
}

impl __optional_copy_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_UniqueArray_i8::new() } }
}

impl __optional_move_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_string_ref(p1: in_place_t, p2: *const string) -> Self {
        Self { base: __optional_copy_base_string_view_1::new_in_place_t_string_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Scope_0 {
    pub base: __optional_copy_base_Scope_0,
}

impl __optional_move_base_Scope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_Scope_0::dtor(this as *mut __optional_copy_base_Scope_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_SharedValueConveyor_0 {
    pub base: __optional_copy_base_SharedValueConveyor_0,
}

impl __optional_move_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_SharedValueConveyor_0::dtor(this as *mut __optional_copy_base_SharedValueConveyor_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Utf8Value_0 {
    pub base: __optional_copy_base_Utf8Value_0,
}

impl __optional_move_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_Utf8Value_0::dtor(this as *mut __optional_copy_base_Utf8Value_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_UniqueArray_i8_0 {
    pub base: __optional_copy_base_UniqueArray_i8_0,
}

impl __optional_move_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut UniqueArray_i8) {
        __optional_copy_base_UniqueArray_i8_0::ctor(this as *mut __optional_copy_base_UniqueArray_i8_0, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_UniqueArray_i8_0::dtor(this as *mut __optional_copy_base_UniqueArray_i8_0);
    }
}

impl __optional_move_base_Scope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Scope_0::new() } }
}

impl __optional_move_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_SharedValueConveyor_0::new() } }
}

impl __optional_move_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Utf8Value_0::new() } }
}

impl __optional_move_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_UniqueArray_i8_0::new() } }
}

impl __optional_copy_assign_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_string_ref(p1: in_place_t, p2: *const string) -> Self {
        Self { base: __optional_move_base_string_view_1::new_in_place_t_string_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Scope_0 {
    pub base: __optional_move_base_Scope_0,
}

impl __optional_copy_assign_base_Scope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_Scope_0::dtor(this as *mut __optional_move_base_Scope_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_SharedValueConveyor_0 {
    pub base: __optional_move_base_SharedValueConveyor_0,
}

impl __optional_copy_assign_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_SharedValueConveyor_0::dtor(this as *mut __optional_move_base_SharedValueConveyor_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Utf8Value_0 {
    pub base: __optional_move_base_Utf8Value_0,
}

impl __optional_copy_assign_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_Utf8Value_0::dtor(this as *mut __optional_move_base_Utf8Value_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_UniqueArray_i8_0 {
    pub base: __optional_move_base_UniqueArray_i8_0,
}

impl __optional_copy_assign_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut UniqueArray_i8) {
        __optional_move_base_UniqueArray_i8_0::ctor(this as *mut __optional_move_base_UniqueArray_i8_0, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_UniqueArray_i8_0::dtor(this as *mut __optional_move_base_UniqueArray_i8_0);
    }
}

impl __optional_copy_assign_base_Scope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Scope_0::new() } }
}

impl __optional_copy_assign_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_SharedValueConveyor_0::new() } }
}

impl __optional_copy_assign_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Utf8Value_0::new() } }
}

impl __optional_copy_assign_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_UniqueArray_i8_0::new() } }
}

impl __optional_move_assign_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_string_ref(p1: in_place_t, p2: *const string) -> Self {
        Self { base: __optional_copy_assign_base_string_view_1::new_in_place_t_string_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Scope_0 {
    pub base: __optional_copy_assign_base_Scope_0,
}

impl __optional_move_assign_base_Scope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_Scope_0::dtor(this as *mut __optional_copy_assign_base_Scope_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_SharedValueConveyor_0 {
    pub base: __optional_copy_assign_base_SharedValueConveyor_0,
}

impl __optional_move_assign_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_SharedValueConveyor_0::dtor(
            this as *mut __optional_copy_assign_base_SharedValueConveyor_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Utf8Value_0 {
    pub base: __optional_copy_assign_base_Utf8Value_0,
}

impl __optional_move_assign_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_Utf8Value_0::dtor(this as *mut __optional_copy_assign_base_Utf8Value_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_UniqueArray_i8_0 {
    pub base: __optional_copy_assign_base_UniqueArray_i8_0,
}

impl __optional_move_assign_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut UniqueArray_i8) {
        __optional_copy_assign_base_UniqueArray_i8_0::ctor(
            this as *mut __optional_copy_assign_base_UniqueArray_i8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_UniqueArray_i8_0::dtor(this as *mut __optional_copy_assign_base_UniqueArray_i8_0);
    }
}

impl __optional_move_assign_base_Scope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Scope_0::new() } }
}

impl __optional_move_assign_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_SharedValueConveyor_0::new() } }
}

impl __optional_move_assign_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Utf8Value_0::new() } }
}

impl __optional_move_assign_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_UniqueArray_i8_0::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Scope {
    pub base: __optional_move_assign_base_Scope_0,
}

impl rt::Destroy for optional_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_Scope) { optional_Scope::dtor(this) }
}

impl optional_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_Scope_0::dtor(this as *mut __optional_move_assign_base_Scope_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_SharedValueConveyor {
    pub base: __optional_move_assign_base_SharedValueConveyor_0,
}

impl optional_SharedValueConveyor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_SharedValueConveyor_0::dtor(
            this as *mut __optional_move_assign_base_SharedValueConveyor_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Utf8Value {
    pub base: __optional_move_assign_base_Utf8Value_0,
}

impl optional_Utf8Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_Utf8Value_0::dtor(this as *mut __optional_move_assign_base_Utf8Value_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_UniqueArray_i8 {
    pub base: __optional_move_assign_base_UniqueArray_i8_0,
}

impl rt::Destroy for optional_UniqueArray_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_UniqueArray_i8) { optional_UniqueArray_i8::dtor(this) }
}

impl optional_UniqueArray_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_UniqueArray_i8_0::dtor(this as *mut __optional_move_assign_base_UniqueArray_i8_0);
    }
}

impl optional_Scope {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Scope_0::new() } }
}

impl optional_SharedValueConveyor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_SharedValueConveyor_0::new() } }
}

impl optional_Utf8Value {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Utf8Value_0::new() } }
}

impl optional_UniqueArray_i8 {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_UniqueArray_i8_0::new() } }
}

impl optional_string_view {
    #[inline]
    pub unsafe fn new_string_ref_0(__v: *const string) -> Self {
        Self { base: __optional_move_assign_base_string_view_1::new_in_place_t_string_ref(in_place, __v) }
    }
}

impl optional_UniqueArray_i8 {
    #[inline]
    pub unsafe fn ctor_UniqueArray_i8_0(this: *mut Self, __v: *mut UniqueArray_i8) {
        __optional_move_assign_base_UniqueArray_i8_0::ctor(
            this as *mut __optional_move_assign_base_UniqueArray_i8_0,
            in_place,
            __v,
        );
    }
}

impl optional_Scope {
    #[inline]
    pub unsafe fn emplace_Local_Context_ref_0(this: *mut Self, __args: *mut Local_Context) -> *mut Context_Scope {
        __optional_destruct_base_Scope_0::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_Scope::__construct_Local_Context_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_Scope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_SharedValueConveyor {
    #[inline]
    pub unsafe fn emplace_SharedValueConveyor_0(
        this: *mut Self,
        __args: *mut SharedValueConveyor,
    ) -> *mut SharedValueConveyor {
        __optional_destruct_base_SharedValueConveyor_0::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_SharedValueConveyor::__construct_SharedValueConveyor(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base_SharedValueConveyor::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_Utf8Value {
    #[inline]
    pub unsafe fn emplace_Isolate_ptr_ref_d4cd(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_String_,
    ) -> *mut String__Utf8Value {
        __optional_destruct_base_Utf8Value_0::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_Utf8Value::__construct_Isolate_ptr_ref_9b50(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_Utf8Value::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut String__Utf8Value {
        rt::check!(__optional_storage_base_Utf8Value::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Utf8Value::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const String__Utf8Value {
        rt::check!(__optional_storage_base_Utf8Value::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_Utf8Value::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_UniqueArray_i8 {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut UniqueArray_i8 {
        rt::check!(__optional_storage_base_UniqueArray_i8::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_UniqueArray_i8::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_SharedValueConveyor {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const SharedValueConveyor {
        if !__optional_storage_base_SharedValueConveyor::has_value(&raw const (*this).base.base.base.base.base) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_SharedValueConveyor::__get_const(&raw const (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_SharedValueConveyor::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_UniqueArray_i8 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_UniqueArray_i8::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_i32 {
    #[inline]
    pub unsafe fn value_or_i32_ref(this: *mut Self, __v: *const i32) -> i32 {
        if (*this).base.base.base.base.base.__Cr_has_value_const_aec2f() {
            *__optional_storage_base_i32::__Cr___get_d4122(&raw mut (*this).base.base.base.base.base)
        } else {
            *__v
        }
    }
}
