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

use crate::lib::type_traits::{InvokeVoidReturnWrapperVoid, __invoke_2, __invoke_ptr, __invoke_void_return_wrapper};
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
use crate::src::builtins::builtins_regexp_gen::RegExpBuiltinsAssemblerAllocateRegExpResultClosure;
use crate::src::codegen::tnode::{TNode, UintPtrT};
use crate::src::compiler::code_assembler::CodeAssemblerCheckedNode;
use crate::src::interpreter::interpreter_generator::GetNamedPropertyAssemblerGenerateImplClosure;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{JSAny, Number};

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

impl __invoke_void_return_wrapper<TNode<Name>> {
    #[inline]
    pub unsafe fn __call_name(__args: *mut GetNamedPropertyAssemblerGenerateImplClosure) -> TNode<Name> {
        <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut __invoke_2::<
            GetNamedPropertyAssemblerGenerateImplClosure,
            CodeAssemblerCheckedNode<Object, true>,
            0,
            (),
            (),
        >(__args))
    }
}

impl __invoke_void_return_wrapper<TNode<Smi>> {
    #[inline]
    pub unsafe fn __call_smi(__args: *mut RegExpBuiltinsAssemblerAllocateRegExpResultClosure) -> TNode<Smi> {
        <CodeAssemblerCheckedNode<Number, true>>::to_smi_t_node(&mut __invoke_2::<
            RegExpBuiltinsAssemblerAllocateRegExpResultClosure,
            CodeAssemblerCheckedNode<Number, true>,
            0,
            (),
            (),
        >(__args))
    }
}

impl __invoke_void_return_wrapper<TNode<JSAny>> {
    #[inline]
    pub unsafe fn __call_array_builtins_assembler(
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
        __invoke_ptr::<ArrayBuiltinsAssembler>(__args, __args_2);
    }
}

#[inline]
pub unsafe fn __invoke_r_name(__args: *mut GetNamedPropertyAssemblerGenerateImplClosure) -> TNode<Name> {
    __invoke_void_return_wrapper::<TNode<Name>>::__call_name(__args)
}

#[inline]
pub unsafe fn __invoke_r_smi(__args: *mut RegExpBuiltinsAssemblerAllocateRegExpResultClosure) -> TNode<Smi> {
    __invoke_void_return_wrapper::<TNode<Smi>>::__call_smi(__args)
}

#[inline]
pub unsafe fn __invoke_r_js_any(
    __args: *mut rt::MemberFn,
    __args_2: *mut ArrayBuiltinsAssembler,
    __args_3: TNode<Object>,
    __args_4: TNode<UintPtrT>,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__call_array_builtins_assembler(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_void(__args: *mut rt::MemberFn, __args_2: *mut ArrayBuiltinsAssembler) {
    InvokeVoidReturnWrapperVoid::__call_array_builtins_assembler(__args, __args_2);
}
