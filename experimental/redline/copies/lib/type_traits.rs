// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::experimental::redline::commands::selftest_selection::UngeneratedKind;
use crate::experimental::redline::core_::builder::{KnownKey, Variable};
use crate::experimental::redline::core_::environment::BuiltinFunction;
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::engine::fuzzer::TargetFlagEntry;
use crate::experimental::redline::fast::ast::Statement;
use crate::experimental::redline::fast::scope::Binding;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::generators::CreateDefaultClosure;
use crate::lib::memory::allocator;
use crate::lib::type_traits::InvokeVoidReturnWrapperVoid;
use crate::lib::vector::vector;

#[inline]
pub unsafe fn __invoke_str(__args: impl Fn(*const i8) -> bool + Copy, __args_2: *const i8) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_ungenerated_kind(
    __args: impl Fn(UngeneratedKind) -> bool + Copy,
    __args_2: UngeneratedKind,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_builtin_function(
    __args: impl Fn(*const BuiltinFunction) -> bool + Copy,
    __args_2: *mut BuiltinFunction,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_param_spec(
    __args: impl Fn(*const ParamSpec) -> bool + Copy,
    __args_2: *const ParamSpec,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_target_flag_entry(
    __args: impl Fn(*const TargetFlagEntry, *const TargetFlagEntry) -> bool + Copy,
    __args_2: *mut TargetFlagEntry,
    __args_3: *mut TargetFlagEntry,
) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_binding(__args: impl Fn(*mut Binding) -> bool + Copy, __args_2: *mut Binding) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_variable(__args: impl Fn(*const Variable) -> bool + Copy, __args_2: *mut Variable) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_create_default_closure(
    __args: *mut CreateDefaultClosure,
    __args_2: *const i8,
    __args_3: *const i8,
    __args_4: f64,
    __args_5: u32,
    __args_6: Option<
        unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<*mut Statement, allocator<*mut Statement>>) -> bool,
    >,
) {
    CreateDefaultClosure::call(__args, __args_2, __args_3, __args_4, __args_5, __args_6);
}

#[inline]
pub unsafe fn __invoke_known_key(__args: impl Fn(*const KnownKey) -> bool + Copy, __args_2: *mut KnownKey) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_statement(__args: impl Fn(*mut Statement) -> bool + Copy, __args_2: *mut Statement) -> bool {
    __args(__args_2)
}

impl InvokeVoidReturnWrapperVoid {
    #[inline]
    pub unsafe fn __call_str(
        __args: *mut CreateDefaultClosure,
        __args_2: *const i8,
        __args_3: *const i8,
        __args_4: f64,
        __args_5: u32,
        __args_6: Option<
            unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<*mut Statement, allocator<*mut Statement>>) -> bool,
        >,
    ) {
        __invoke_create_default_closure(__args, __args_2, __args_3, __args_4, __args_5, __args_6);
    }
}

#[inline]
pub unsafe fn __invoke_r(
    __args: *mut CreateDefaultClosure,
    __args_2: *const i8,
    __args_3: *const i8,
    __args_4: f64,
    __args_5: u32,
    __args_6: Option<
        unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<*mut Statement, allocator<*mut Statement>>) -> bool,
    >,
) {
    InvokeVoidReturnWrapperVoid::__call_str(__args, __args_2, __args_3, __args_4, __args_5, __args_6);
}
