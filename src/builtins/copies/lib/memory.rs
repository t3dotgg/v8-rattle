// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/unique_ptr.h

use crate::gen_::torque_generated::csa_types::TorqueStructArguments;
use crate::lib::hash_table::{HashNodeProfileDataFromFileInternal, __hash_node_destructor};
use crate::lib::list::__list_node;
use crate::lib::memory::{
    AllocationGuardCodeAssemblerLabel, allocator, allocator_traits, construct_at, default_delete, unique_ptr,
    unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeBoolUsizePair, TreeNodeI32String, __tree_node_destructor};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::piecewise_construct_t;
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
use crate::src::builtins::torque_runtime::{Block, Function, Handler};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType};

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
    unsafe fn destroy(this: *mut AllocationGuardCodeAssemblerLabel) { AllocationGuardCodeAssemblerLabel::destroy(this) }
}

impl allocator_traits<allocator<__list_node<CodeAssemblerLabel>>> {
    #[inline]
    pub unsafe fn construct_code_assembler_label(
        p1: allocator<__list_node<CodeAssemblerLabel>>,
        __p: *mut CodeAssemblerLabel,
        __args: *mut ArrayBuiltinsAssembler,
    ) {
        __construct_at_array_builtins_assembler(__p, __args);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_string(
    __location: *mut HashNodeProfileDataFromFileInternal,
    __hash: usize,
    __na: allocator<HashNodeProfileDataFromFileInternal>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const string>,
    __args_3: tuple_0,
) -> *mut HashNodeProfileDataFromFileInternal {
    HashNodeProfileDataFromFileInternal::construct_profile_data_from_file_internal(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_code_assembler_label(
    __location: *mut CodeAssemblerLabel,
    assembler: *mut CodeAssembler,
    type_: CodeAssemblerLabelType,
) -> *mut CodeAssemblerLabel {
    CodeAssemblerLabel::construct(__location, assembler, type_);
    __location
}

#[inline]
pub unsafe fn __construct_at_i32(
    __location: *mut HashNodeProfileDataFromFileInternal,
    __args: i32,
    __args_2: allocator<HashNodeProfileDataFromFileInternal>,
    __args_3: piecewise_construct_t,
    __args_4: tuple_1<*const string>,
    __args_5: tuple_0,
) -> *mut HashNodeProfileDataFromFileInternal {
    construct_at_string(__location, __args as usize, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_usize(
    __location: *mut HashNodeProfileDataFromFileInternal,
    __args: usize,
    __args_2: allocator<HashNodeProfileDataFromFileInternal>,
    __args_3: piecewise_construct_t,
    __args_4: tuple_1<*const string>,
    __args_5: tuple_0,
) -> *mut HashNodeProfileDataFromFileInternal {
    construct_at_string(__location, __args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_function(
    __location: *mut CodeStubArguments,
    __args: *mut Function,
    __args_2: *mut TorqueStructArguments,
) -> *mut CodeStubArguments {
    construct_at::<CodeStubArguments>(__location, CodeStubArguments::new(__args as *mut CodeStubAssembler, *__args_2))
}

#[inline]
pub unsafe fn __construct_at_array_builtins_assembler(
    __location: *mut CodeAssemblerLabel,
    __args: *mut ArrayBuiltinsAssembler,
) -> *mut CodeAssemblerLabel {
    construct_at_code_assembler_label(__location, __args as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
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
        >>::destroy_6(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>>,
    ) {
        <unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>,
    ) {
        <unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>>) {
        unique_ptr::<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<Block, default_delete<Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Block, default_delete<Block>>) {
        unique_ptr::<Block, default_delete<Block>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<Handler, default_delete<Handler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Handler, default_delete<Handler>>) {
        unique_ptr::<Handler, default_delete<Handler>>::destroy_2::<()>(this)
    }
}
