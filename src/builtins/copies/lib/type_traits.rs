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

use crate::lib::type_traits::{InvokeVoidReturnWrapperVoid, __invoke_ptr, __invoke_void_return_wrapper};
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
use crate::src::codegen::tnode::{TNode, UintPtrT};
use crate::src::objects::objects::Object;
use crate::src::objects::union::JSAny;

#[inline]
pub unsafe fn __invoke(
    __args: *mut rt::MemberFn,
    __args_2: *mut ArrayBuiltinsAssembler,
    __args_3: TNode<Object>,
    __args_4: TNode<UintPtrT>,
) -> TNode<JSAny> {
    (*__args).get::<unsafe fn(*mut ArrayBuiltinsAssembler, usize, usize) -> TNode<JSAny>, _>(__args_2)(
        (*__args).adjust(__args_2),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
    )
}

impl __invoke_void_return_wrapper<TNode<JSAny>> {
    #[inline]
    pub unsafe fn __call_uint_ptr_t(
        __args: *mut rt::MemberFn,
        __args_2: *mut ArrayBuiltinsAssembler,
        __args_3: TNode<Object>,
        __args_4: TNode<UintPtrT>,
    ) -> TNode<JSAny> {
        __invoke(__args, __args_2, __args_3, __args_4)
    }
}

impl InvokeVoidReturnWrapperVoid {
    #[inline]
    pub unsafe fn __call_array_builtins_assembler(__args: *mut rt::MemberFn, __args_2: *mut ArrayBuiltinsAssembler) {
        __invoke_ptr(__args, __args_2);
    }
}

#[inline]
pub unsafe fn __invoke_r_js_any(
    __args: *mut rt::MemberFn,
    __args_2: *mut ArrayBuiltinsAssembler,
    __args_3: TNode<Object>,
    __args_4: TNode<UintPtrT>,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__call_uint_ptr_t(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_void(__args: *mut rt::MemberFn, __args_2: *mut ArrayBuiltinsAssembler) {
    InvokeVoidReturnWrapperVoid::__call_array_builtins_assembler(__args, __args_2);
}
