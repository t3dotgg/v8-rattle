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

use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::generators::GeneratorSetCreateDefaultClosure;
use crate::lib::type_traits::InvokeVoidReturnWrapperVoid;
use crate::lib::vector::VectorStatementPtrAllocator;

#[inline]
pub unsafe fn __invoke(
    __args: *mut GeneratorSetCreateDefaultClosure,
    __args_2: *const i8,
    __args_3: *const i8,
    __args_4: f64,
    __args_5: u32,
    __args_6: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut VectorStatementPtrAllocator) -> bool>,
) {
    GeneratorSetCreateDefaultClosure::call(__args, __args_2, __args_3, __args_4, __args_5, __args_6);
}

impl InvokeVoidReturnWrapperVoid {
    #[inline]
    pub unsafe fn __call_str(
        __args: *mut GeneratorSetCreateDefaultClosure,
        __args_2: *const i8,
        __args_3: *const i8,
        __args_4: f64,
        __args_5: u32,
        __args_6: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut VectorStatementPtrAllocator) -> bool>,
    ) {
        __invoke(__args, __args_2, __args_3, __args_4, __args_5, __args_6);
    }
}

#[inline]
pub unsafe fn __invoke_r(
    __args: *mut GeneratorSetCreateDefaultClosure,
    __args_2: *const i8,
    __args_3: *const i8,
    __args_4: f64,
    __args_5: u32,
    __args_6: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut VectorStatementPtrAllocator) -> bool>,
) {
    InvokeVoidReturnWrapperVoid::__call_str(__args, __args_2, __args_3, __args_4, __args_5, __args_6);
}
