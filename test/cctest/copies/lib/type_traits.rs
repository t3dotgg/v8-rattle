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

use crate::lib::type_traits::__invoke_void_return_wrapper;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::objects::dictionary::NameDictionary;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::union::JSAny;
use crate::test_::cctest::copies::test_code_stub_assembler::CallFunctionWithStackPointerChecksClosure;
use crate::test_::cctest::test_api::{
    TestFastApiCallsStringClosure, TestFastApiCallsStringClosure_2, TestFastApiCallsStringClosure_3,
    TestFastApiCallsStringClosure_4, TestFastApiCallsStringClosure_5, TestFastApiCallsStringClosure_6,
    TestFastApiCallsStringClosure_7,
};
use crate::test_::cctest::test_code_stub_assembler::{
    TestAllocateNameDictionaryClosure, TestAllocateOrderedHashMapClosure, TestAllocateOrderedHashSetClosure,
    TestAllocateOrderedNameDictionaryClosure, TestArgumentsForEachClosure,
};
use crate::test_::cctest::test_disasm_regex_helper::{ProcessSymbolClosure, SymbolVectorElem};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __invoke_test_fast_api_calls_string_closure(__args: Ptr<TestFastApiCallsStringClosure>) -> i32 {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_test_fast_api_calls_string_closure_2(__args: Ptr<TestFastApiCallsStringClosure_2>) -> i32 {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_test_fast_api_calls_string_closure_3(__args: Ptr<TestFastApiCallsStringClosure_3>) -> i32 {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_test_fast_api_calls_string_closure_4(__args: Ptr<TestFastApiCallsStringClosure_4>) -> i32 {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_test_fast_api_calls_string_closure_5(__args: Ptr<TestFastApiCallsStringClosure_5>) -> i32 {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_test_fast_api_calls_string_closure_6(__args: Ptr<TestFastApiCallsStringClosure_6>) -> i32 {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_test_fast_api_calls_string_closure_7(__args: Ptr<TestFastApiCallsStringClosure_7>) -> i32 {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_test_allocate_name_dictionary_closure(
    __args: Ptr<TestAllocateNameDictionaryClosure>,
    __args_2: Ptr<CodeStubAssembler>,
    __args_3: TNode<IntPtrT>,
) -> TNode<NameDictionary> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_allocate_ordered_name_dictionary_closure(
    __args: Ptr<TestAllocateOrderedNameDictionaryClosure>,
    __args_2: Ptr<CodeStubAssembler>,
    __args_3: TNode<IntPtrT>,
) -> TNode<OrderedNameDictionary> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_allocate_ordered_hash_set_closure(
    __args: Ptr<TestAllocateOrderedHashSetClosure>,
    __args_2: Ptr<CodeStubAssembler>,
    __args_3: TNode<IntPtrT>,
) -> TNode<OrderedHashSet> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_test_allocate_ordered_hash_map_closure(
    __args: Ptr<TestAllocateOrderedHashMapClosure>,
    __args_2: Ptr<CodeStubAssembler>,
    __args_3: TNode<IntPtrT>,
) -> TNode<OrderedHashMap> {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_call_function_with_stack_pointer_checks_closure(
    __args: Ptr<CallFunctionWithStackPointerChecksClosure>,
    __args_2: TNode<IntPtrT>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_test_arguments_for_each_closure(
    __args: Ptr<TestArgumentsForEachClosure>,
    __args_2: TNode<JSAny>,
) {
    __args.call(TNode::from_t_node_js_any(__args_2));
}

#[inline]
pub unsafe fn __invoke_process_symbol_closure(
    __args: Ptr<ProcessSymbolClosure>,
    __args_2: Ptr<SymbolVectorElem>,
) -> bool {
    __args.call(__args_2)
}

impl __invoke_void_return_wrapper<f64> {
    #[inline]
    pub unsafe fn __call(__args: Ptr<TestFastApiCallsStringClosure_3>) -> f64 {
        __invoke_test_fast_api_calls_string_closure_3(__args) as f64
    }
}

impl __invoke_void_return_wrapper<f32> {
    #[inline]
    pub unsafe fn __call(__args: Ptr<TestFastApiCallsStringClosure_2>) -> f32 {
        __invoke_test_fast_api_calls_string_closure_2(__args) as f32
    }
}

impl __invoke_void_return_wrapper<u32> {
    #[inline]
    pub unsafe fn __call(__args: Ptr<TestFastApiCallsStringClosure>) -> u32 {
        __invoke_test_fast_api_calls_string_closure(__args) as u32
    }
}
