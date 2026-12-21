// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/unique_ptr.h

use crate::gen_::torque_generated::csa_types::TorqueStructArguments;
use crate::lib::hash_table::{HashNodeProfileDataFromFileInternal, __hash_node_destructor};
use crate::lib::memory::{
    AllocationGuardCodeAssemblerLabel, allocator, construct_at_with_value, default_delete, unique_ptr, unique_ptr_2,
};
use crate::lib::tree::{TreeNodeBoolUsizePair, TreeNodeI32String, __tree_node_destructor};
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
use crate::src::builtins::torque_runtime::{Block, Function, Handler};
use crate::src::codegen::code_stub_assembler::CodeStubArguments;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType};
use rt::{Place as _, Ptr, Text as _};

/// Helper class to allocate memory using an Allocator in an exception safe
/// manner.
///
/// The intended usage of this class is as follows:
///
/// 0
/// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
/// 2     do_some_initialization_that_may_throw(guard.__get());
/// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
/// 4
///
/// If line (2) throws an exception during initialization of the memory, the
/// guard's destructor will be called, and the memory will be released using
/// Allocator deallocation. Otherwise, we release the memory from the guard on
/// line (3) in an operation that can't throw -- after that, the guard is not
/// responsible for the memory anymore.
///
/// This is similar to a unique_ptr, except it's easier to use with a
/// custom allocator.
impl rt::Destroy for AllocationGuardCodeAssemblerLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardCodeAssemblerLabel) {
        AllocationGuardCodeAssemblerLabel::destroy(&*this)
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at(
    __location: Ptr<CodeAssemblerLabel>,
    assembler: Ptr<CodeAssembler>,
    type_: CodeAssemblerLabelType,
) -> Ptr<CodeAssemblerLabel> {
    __location.construct(assembler, type_);
    __location
}

#[inline]
pub unsafe fn __construct_at_code_stub_arguments(
    __location: Ptr<CodeStubArguments>,
    __args: Ptr<Function>,
    __args_2: Ptr<TorqueStructArguments>,
) -> Ptr<CodeStubArguments> {
    construct_at_with_value(__location, CodeStubArguments::new(__args.cast(), *__args_2))
}

#[inline]
pub unsafe fn __construct_at_code_assembler_label(
    __location: Ptr<CodeAssemblerLabel>,
    __args: Ptr<ArrayBuiltinsAssembler>,
) -> Ptr<CodeAssemblerLabel> {
    construct_at(__location, __args.cast(), CodeAssemblerLabelType::NonDeferred)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at(__loc: Ptr<CodeAssemblerLabel>) { __loc.destroy(); }

impl default_delete<CodeAssemblerLabel> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CodeAssemblerLabel>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl rt::Destroy
    for unique_ptr_2<
        HashNodeProfileDataFromFileInternal,
        __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            HashNodeProfileDataFromFileInternal,
            __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
        >,
    ) {
        <unique_ptr_2<
            HashNodeProfileDataFromFileInternal,
            __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
        >>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeProfileDataFromFileInternal, __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>> => HashNodeProfileDataFromFileInternal, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>>,
    ) {
        <unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>>>::destroy_3(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>> => TreeNodeBoolUsizePair, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>,
    ) {
        <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>> => TreeNodeI32String, |this| this.arrow());

impl rt::Destroy for unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>>) {
        unique_ptr::<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Block, default_delete<Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Block, default_delete<Block>>) {
        unique_ptr::<Block, default_delete<Block>>::destroy_4(&*this)
    }
}

impl rt::Destroy for unique_ptr<Handler, default_delete<Handler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Handler, default_delete<Handler>>) {
        unique_ptr::<Handler, default_delete<Handler>>::destroy_4(&*this)
    }
}

#[inline]
pub unsafe fn make_unique_code_assembler_label(
    assembler: Ptr<CodeAssembler>,
    type_: CodeAssemblerLabelType,
) -> unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>> {
    let p = rt::operator_new(size_of::<CodeAssemblerLabel>()).cast::<CodeAssemblerLabel>();
    p.construct(assembler, type_);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_block(
    p1: *mut CodeAssembler,
    p2: usize,
    p3: CodeAssemblerLabelType,
) -> unique_ptr<Block, default_delete<Block>> {
    let p = rt::operator_new(size_of::<Block>()).cast::<Block>();
    Block::ctor(p.raw(), p1, p2, p3);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_handler(
    p1: *mut CodeAssembler,
    p2: CodeAssemblerLabelType,
) -> unique_ptr<Handler, default_delete<Handler>> {
    let p = rt::operator_new(size_of::<Handler>()).cast::<Handler>();
    Handler::ctor(p.raw(), p1, p2);
    unique_ptr::with_ptr(p)
}
