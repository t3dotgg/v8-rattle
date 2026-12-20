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
use crate::include::v8_isolate::Isolate;
use crate::include::v8_locker::Locker;
use crate::lib::__optional::common::__Cr___throw_bad_optional_access_57131;
use crate::lib::__optional::optional::{__optional_storage_base_usize, optional_usize};
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::fstream::ofstream;
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::lib::__memory::construct_at::__construct_at_b4c9;
use crate::src::copies::lib::__optional::optional::{
    __optional_copy_assign_base_TimeDelta_1, __optional_copy_base_TimeDelta_1, __optional_destruct_base_TimeDelta_1,
    __optional_move_assign_base_TimeDelta_1, __optional_move_base_TimeDelta_1, __optional_storage_base_TimeDelta,
    __optional_storage_base_f64, optional_TimeDelta, optional_f64,
};
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::test_::common::copies::lib::__memory::construct_at::{
    __construct_at_Locker_Isolate_ptr_Locker_ptr, __construct_at_ofstream_856b,
};
use crate::test_::common::copies::src::handles::handles::DirectHandleVector_JSFunction;
use crate::test_::common::wasm::fuzzer_common::ExecutionResult;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_ofstream_0 {
    pub __val_: ofstream,
    pub __engaged_: bool,
}

impl __optional_destruct_base_ofstream_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Locker_0 {
    pub __val_: Locker,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Locker_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_DirectHandleVector_JSFunction_0 {
    pub __val_: DirectHandleVector_JSFunction,
    pub __engaged_: bool,
}

impl __optional_destruct_base_DirectHandleVector_JSFunction_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_WasmCompilationResult_0 {
    pub __val_: WasmCompilationResult,
    pub __engaged_: bool,
}

impl __optional_destruct_base_WasmCompilationResult_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_ExecutionResult_0 {
    pub __val_: ExecutionResult,
    pub __engaged_: bool,
}

impl __optional_destruct_base_ExecutionResult_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_ofstream_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            ofstream::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_Locker_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            Locker::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            WasmCompilationResult::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_ExecutionResult_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            ExecutionResult::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_ofstream_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(*this).__null_state_() = 0;
        (*this).__engaged_ = false;
    }
}

impl __optional_destruct_base_Locker_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(Locker), __engaged_: false } }
}

impl __optional_destruct_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(*this).__null_state_() = 0;
        (*this).__engaged_ = false;
    }
}

impl __optional_destruct_base_ExecutionResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(ExecutionResult), __engaged_: false } }

    #[inline]
    pub unsafe fn new_ExecutionResult(p1: in_place_t, __args: *mut ExecutionResult) -> Self {
        Self { __val_: ExecutionResult::new(__args), __engaged_: true }
    }
}

impl __optional_destruct_base_ofstream_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            ofstream::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_Locker_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            Locker::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            WasmCompilationResult::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_TimeDelta_1 {
    #[inline]
    pub unsafe fn new_TimeDelta(p1: in_place_t, __args: TimeDelta) -> Self { Self { __val_: __args, __engaged_: true } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_ofstream {
    pub base: __optional_destruct_base_ofstream_0,
}

impl __optional_storage_base_ofstream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_destruct_base_ofstream_0::ctor(this as *mut __optional_destruct_base_ofstream_0);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_ofstream_0::dtor(this as *mut __optional_destruct_base_ofstream_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Locker {
    pub base: __optional_destruct_base_Locker_0,
}

impl __optional_storage_base_Locker {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Locker_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_Locker_0::dtor(this as *mut __optional_destruct_base_Locker_0);
    }
}

impl __optional_storage_base_TimeDelta {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TimeDelta_ref_3e377(p1: in_place_t, p2: TimeDelta) -> Self {
        Self { base: __optional_destruct_base_TimeDelta_1::new_TimeDelta(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_DirectHandleVector_JSFunction {
    pub base: __optional_destruct_base_DirectHandleVector_JSFunction_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_WasmCompilationResult {
    pub base: __optional_destruct_base_WasmCompilationResult_0,
}

impl __optional_storage_base_WasmCompilationResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_destruct_base_WasmCompilationResult_0::ctor(
            this as *mut __optional_destruct_base_WasmCompilationResult_0,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_WasmCompilationResult_0::dtor(
            this as *mut __optional_destruct_base_WasmCompilationResult_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_ExecutionResult {
    pub base: __optional_destruct_base_ExecutionResult_0,
}

impl __optional_storage_base_ExecutionResult {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ExecutionResult) -> Self {
        Self { base: __optional_destruct_base_ExecutionResult_0::new_ExecutionResult(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_ExecutionResult_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_ExecutionResult_0::dtor(this as *mut __optional_destruct_base_ExecutionResult_0);
    }
}

impl __optional_storage_base_ofstream {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_WasmCompilationResult {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_ExecutionResult {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_ofstream {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut ofstream { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Locker {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut Locker { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_WasmCompilationResult {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut WasmCompilationResult { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_ExecutionResult {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut ExecutionResult { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_ofstream {
    #[inline]
    pub unsafe fn __construct_i8_ptr_ref_u32(this: *mut Self, __args: *const i8, __args_2: u32) {
        __construct_at_ofstream_856b(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Locker {
    #[inline]
    pub unsafe fn __construct_Isolate_ptr(this: *mut Self, __args: *mut Isolate) {
        __construct_at_Locker_Isolate_ptr_Locker_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_WasmCompilationResult {
    #[inline]
    pub unsafe fn __construct_WasmCompilationResult(this: *mut Self, __args: *mut WasmCompilationResult) {
        __construct_at_b4c9(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_copy_base_TimeDelta_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TimeDelta_ref_e0792(p1: in_place_t, p2: TimeDelta) -> Self {
        Self { base: __optional_storage_base_TimeDelta::__Cr_new_in_place_t_TimeDelta_ref_3e377(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_ofstream_0 {
    pub base: __optional_storage_base_ofstream,
}

impl __optional_copy_base_ofstream_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_ofstream::dtor(this as *mut __optional_storage_base_ofstream);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Locker_0 {
    pub base: __optional_storage_base_Locker,
}

impl __optional_copy_base_Locker_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_Locker::dtor(this as *mut __optional_storage_base_Locker);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_DirectHandleVector_JSFunction_0 {
    pub base: __optional_storage_base_DirectHandleVector_JSFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_WasmCompilationResult_0 {
    pub base: __optional_storage_base_WasmCompilationResult,
}

impl __optional_copy_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_WasmCompilationResult::dtor(this as *mut __optional_storage_base_WasmCompilationResult);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_ExecutionResult_0 {
    pub base: __optional_storage_base_ExecutionResult,
}

impl __optional_copy_base_ExecutionResult_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ExecutionResult) -> Self {
        Self { base: __optional_storage_base_ExecutionResult::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_ExecutionResult::dtor(this as *mut __optional_storage_base_ExecutionResult);
    }
}

impl __optional_copy_base_ofstream_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_storage_base_ofstream::ctor(this as *mut __optional_storage_base_ofstream);
    }
}

impl __optional_copy_base_Locker_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Locker::new() } }
}

impl __optional_copy_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_storage_base_WasmCompilationResult::ctor(this as *mut __optional_storage_base_WasmCompilationResult);
    }
}

impl __optional_copy_base_ExecutionResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_ExecutionResult::new() } }
}

impl __optional_move_base_TimeDelta_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TimeDelta_ref_5d113(p1: in_place_t, p2: TimeDelta) -> Self {
        Self { base: __optional_copy_base_TimeDelta_1::__Cr_new_in_place_t_TimeDelta_ref_e0792(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_ofstream_0 {
    pub base: __optional_copy_base_ofstream_0,
}

impl __optional_move_base_ofstream_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_ofstream_0::dtor(this as *mut __optional_copy_base_ofstream_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Locker_0 {
    pub base: __optional_copy_base_Locker_0,
}

impl __optional_move_base_Locker_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_Locker_0::dtor(this as *mut __optional_copy_base_Locker_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_DirectHandleVector_JSFunction_0 {
    pub base: __optional_copy_base_DirectHandleVector_JSFunction_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_WasmCompilationResult_0 {
    pub base: __optional_copy_base_WasmCompilationResult_0,
}

impl __optional_move_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_WasmCompilationResult_0::dtor(this as *mut __optional_copy_base_WasmCompilationResult_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_ExecutionResult_0 {
    pub base: __optional_copy_base_ExecutionResult_0,
}

impl __optional_move_base_ExecutionResult_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ExecutionResult) -> Self {
        Self { base: __optional_copy_base_ExecutionResult_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_ExecutionResult_0::dtor(this as *mut __optional_copy_base_ExecutionResult_0);
    }
}

impl __optional_move_base_ofstream_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_copy_base_ofstream_0::ctor(this as *mut __optional_copy_base_ofstream_0);
    }
}

impl __optional_move_base_Locker_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Locker_0::new() } }
}

impl __optional_move_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_copy_base_WasmCompilationResult_0::ctor(this as *mut __optional_copy_base_WasmCompilationResult_0);
    }
}

impl __optional_move_base_ExecutionResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_ExecutionResult_0::new() } }
}

impl __optional_copy_assign_base_TimeDelta_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TimeDelta_ref_c02f6(p1: in_place_t, p2: TimeDelta) -> Self {
        Self { base: __optional_move_base_TimeDelta_1::__Cr_new_in_place_t_TimeDelta_ref_5d113(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_ofstream_0 {
    pub base: __optional_move_base_ofstream_0,
}

impl __optional_copy_assign_base_ofstream_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_ofstream_0::dtor(this as *mut __optional_move_base_ofstream_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Locker_0 {
    pub base: __optional_move_base_Locker_0,
}

impl __optional_copy_assign_base_Locker_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_Locker_0::dtor(this as *mut __optional_move_base_Locker_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_DirectHandleVector_JSFunction_0 {
    pub base: __optional_move_base_DirectHandleVector_JSFunction_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_WasmCompilationResult_0 {
    pub base: __optional_move_base_WasmCompilationResult_0,
}

impl __optional_copy_assign_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_WasmCompilationResult_0::dtor(this as *mut __optional_move_base_WasmCompilationResult_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_ExecutionResult_0 {
    pub base: __optional_move_base_ExecutionResult_0,
}

impl __optional_copy_assign_base_ExecutionResult_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ExecutionResult) -> Self {
        Self { base: __optional_move_base_ExecutionResult_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_ExecutionResult_0::dtor(this as *mut __optional_move_base_ExecutionResult_0);
    }
}

impl __optional_copy_assign_base_ofstream_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_move_base_ofstream_0::ctor(this as *mut __optional_move_base_ofstream_0);
    }
}

impl __optional_copy_assign_base_Locker_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Locker_0::new() } }
}

impl __optional_copy_assign_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_move_base_WasmCompilationResult_0::ctor(this as *mut __optional_move_base_WasmCompilationResult_0);
    }
}

impl __optional_copy_assign_base_ExecutionResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_ExecutionResult_0::new() } }
}

impl __optional_move_assign_base_TimeDelta_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TimeDelta_ref_ba679(p1: in_place_t, p2: TimeDelta) -> Self {
        Self { base: __optional_copy_assign_base_TimeDelta_1::__Cr_new_in_place_t_TimeDelta_ref_c02f6(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_ofstream_0 {
    pub base: __optional_copy_assign_base_ofstream_0,
}

impl __optional_move_assign_base_ofstream_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_ofstream_0::dtor(this as *mut __optional_copy_assign_base_ofstream_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Locker_0 {
    pub base: __optional_copy_assign_base_Locker_0,
}

impl __optional_move_assign_base_Locker_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_Locker_0::dtor(this as *mut __optional_copy_assign_base_Locker_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_DirectHandleVector_JSFunction_0 {
    pub base: __optional_copy_assign_base_DirectHandleVector_JSFunction_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_WasmCompilationResult_0 {
    pub base: __optional_copy_assign_base_WasmCompilationResult_0,
}

impl __optional_move_assign_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_WasmCompilationResult_0::dtor(
            this as *mut __optional_copy_assign_base_WasmCompilationResult_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_ExecutionResult_0 {
    pub base: __optional_copy_assign_base_ExecutionResult_0,
}

impl __optional_move_assign_base_ExecutionResult_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *mut ExecutionResult) -> Self {
        Self { base: __optional_copy_assign_base_ExecutionResult_0::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_ExecutionResult_0::dtor(this as *mut __optional_copy_assign_base_ExecutionResult_0);
    }
}

impl __optional_move_assign_base_ofstream_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_copy_assign_base_ofstream_0::ctor(this as *mut __optional_copy_assign_base_ofstream_0);
    }
}

impl __optional_move_assign_base_Locker_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Locker_0::new() } }
}

impl __optional_move_assign_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_copy_assign_base_WasmCompilationResult_0::ctor(
            this as *mut __optional_copy_assign_base_WasmCompilationResult_0,
        );
    }
}

impl __optional_move_assign_base_ExecutionResult_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_ExecutionResult_0::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_ofstream {
    pub base: __optional_move_assign_base_ofstream_0,
}

impl optional_ofstream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_ofstream_0::dtor(this as *mut __optional_move_assign_base_ofstream_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Locker {
    pub base: __optional_move_assign_base_Locker_0,
}

impl optional_Locker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_Locker_0::dtor(this as *mut __optional_move_assign_base_Locker_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_DirectHandleVector_JSFunction {
    pub base: __optional_move_assign_base_DirectHandleVector_JSFunction_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_WasmCompilationResult {
    pub base: __optional_move_assign_base_WasmCompilationResult_0,
}

impl rt::Destroy for optional_WasmCompilationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_WasmCompilationResult) { optional_WasmCompilationResult::dtor(this) }
}

impl optional_WasmCompilationResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_WasmCompilationResult_0::dtor(
            this as *mut __optional_move_assign_base_WasmCompilationResult_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_ExecutionResult {
    pub base: __optional_move_assign_base_ExecutionResult_0,
}

impl rt::Destroy for optional_ExecutionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_ExecutionResult) { optional_ExecutionResult::dtor(this) }
}

impl optional_ExecutionResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_ExecutionResult_0::dtor(this as *mut __optional_move_assign_base_ExecutionResult_0);
    }
}

impl optional_ofstream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_move_assign_base_ofstream_0::ctor(this as *mut __optional_move_assign_base_ofstream_0);
    }
}

impl optional_Locker {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_Locker_0::new() } }
}

impl optional_WasmCompilationResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_move_assign_base_WasmCompilationResult_0::ctor(
            this as *mut __optional_move_assign_base_WasmCompilationResult_0,
        );
    }
}

impl optional_ExecutionResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_ExecutionResult_0::new() } }
}

impl optional_TimeDelta {
    #[inline]
    pub unsafe fn new_TimeDelta_0(__v: TimeDelta) -> Self {
        Self { base: __optional_move_assign_base_TimeDelta_1::__Cr_new_in_place_t_TimeDelta_ref_ba679(in_place, __v) }
    }
}

impl optional_ExecutionResult {
    #[inline]
    pub unsafe fn new_ExecutionResult_0(__v: *mut ExecutionResult) -> Self {
        Self { base: __optional_move_assign_base_ExecutionResult_0::new_in_place_t(in_place, __v) }
    }
}

impl optional_ofstream {
    #[inline]
    pub unsafe fn emplace_i8_ptr_ref_u32_0(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut u32,
    ) -> *mut ofstream {
        __optional_destruct_base_ofstream_0::reset(this as *mut __optional_destruct_base_ofstream_0);
        __optional_storage_base_ofstream::__construct_i8_ptr_ref_u32(
            this as *mut __optional_storage_base_ofstream,
            *__args,
            *__args_2,
        );
        __optional_storage_base_ofstream::__get(this as *mut __optional_storage_base_ofstream)
    }
}

impl optional_Locker {
    #[inline]
    pub unsafe fn emplace_Isolate_ptr_0(this: *mut Self, __args: *mut *mut Isolate) -> *mut Locker {
        __optional_destruct_base_Locker_0::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_Locker::__construct_Isolate_ptr(&raw mut (*this).base.base.base.base.base, *__args);
        __optional_storage_base_Locker::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_WasmCompilationResult {
    #[inline]
    pub unsafe fn emplace_WasmCompilationResult_0(
        this: *mut Self,
        __args: *mut WasmCompilationResult,
    ) -> *mut WasmCompilationResult {
        __optional_destruct_base_WasmCompilationResult_0::reset(
            this as *mut __optional_destruct_base_WasmCompilationResult_0,
        );
        __optional_storage_base_WasmCompilationResult::__construct_WasmCompilationResult(
            this as *mut __optional_storage_base_WasmCompilationResult,
            __args,
        );
        __optional_storage_base_WasmCompilationResult::__get(this as *mut __optional_storage_base_WasmCompilationResult)
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut WasmCompilationResult {
        rt::check!(__optional_storage_base_WasmCompilationResult::has_value(this as *const __optional_storage_base_WasmCompilationResult), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_WasmCompilationResult::__get(this as *mut __optional_storage_base_WasmCompilationResult)
    }
}

impl optional_ExecutionResult {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut ExecutionResult {
        rt::check!(__optional_storage_base_ExecutionResult::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_ExecutionResult::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_f64 {
    #[inline]
    pub unsafe fn __Cr_op_deref_7bece(this: *mut Self) -> *mut f64 {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_f64::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_ofstream {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut ofstream {
        rt::check!(__optional_storage_base_ofstream::has_value(this as *const __optional_storage_base_ofstream), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_ofstream::__get(this as *mut __optional_storage_base_ofstream)
    }
}

impl optional_WasmCompilationResult {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut WasmCompilationResult {
        rt::check!(__optional_storage_base_WasmCompilationResult::has_value(this as *const __optional_storage_base_WasmCompilationResult), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_WasmCompilationResult::__get(this as *mut __optional_storage_base_WasmCompilationResult)
    }
}

impl optional_ofstream {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut ofstream {
        if !__optional_storage_base_ofstream::has_value(this as *const __optional_storage_base_ofstream) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_ofstream::__get(this as *mut __optional_storage_base_ofstream)
    }
}

impl optional_ExecutionResult {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_ExecutionResult::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_usize {
    #[inline]
    pub unsafe fn value_or_u32_ref(this: *mut Self, __v: *const u32) -> usize {
        if (*this).base.base.base.base.base.__Cr_has_value_const_914d6() {
            *__optional_storage_base_usize::__Cr___get_147df(&raw mut (*this).base.base.base.base.base)
        } else {
            *__v as usize
        }
    }
}
