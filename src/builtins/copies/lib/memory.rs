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
use crate::lib::hash_table::__hash_node;
use crate::lib::list::__list_node;
use crate::lib::memory::{
    AllocationGuardCodeAssemblerLabel, AllocatorStringHashValueTypeHashNodeProfileDataFromFileInternal,
    AllocatorTraitsCodeAssemblerLabel, UniquePtrBlock, UniquePtrCodeAssemblerLabel, UniquePtrHandler,
    UniquePtrStringHashValueTypeHashNodeProfileDataFromFileInternal, UniquePtrStringValueTypeTreeNodeI32,
    UniquePtrUsizePairValueTypeTreeNodeBool, allocator, construct_at,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::utility::{PairStringBasicStringConstProfileDataFromFileInternal, piecewise_construct_t};
use crate::opaque::HashValueTypeProfileDataFromFileInternal;
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
use crate::src::builtins::torque_runtime::Function;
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

impl AllocatorTraitsCodeAssemblerLabel {
    #[inline]
    pub unsafe fn construct_code_assembler_label(
        p1: allocator<__list_node<CodeAssemblerLabel>>,
        __p: *mut CodeAssemblerLabel,
        __args: *mut ArrayBuiltinsAssembler,
    ) {
        __construct_at_code_assembler_label(__p, __args);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_string(
    __location: *mut __hash_node<
        HashValueTypeProfileDataFromFileInternal,
        PairStringBasicStringConstProfileDataFromFileInternal,
    >,
    __hash: usize,
    __na: AllocatorStringHashValueTypeHashNodeProfileDataFromFileInternal,
    __args: piecewise_construct_t,
    __args_2: tuple<*const basic_string<i8>>,
    __args_3: tuple_5,
) -> *mut __hash_node<HashValueTypeProfileDataFromFileInternal, PairStringBasicStringConstProfileDataFromFileInternal> {
    __hash_node::<HashValueTypeProfileDataFromFileInternal, PairStringBasicStringConstProfileDataFromFileInternal>::construct_profile_data_from_file_internal(__location, __hash, __na, __args, __args_2, __args_3);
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
pub unsafe fn __construct_at_string(
    __location: *mut __hash_node<
        HashValueTypeProfileDataFromFileInternal,
        PairStringBasicStringConstProfileDataFromFileInternal,
    >,
    __args: usize,
    __args_3: AllocatorStringHashValueTypeHashNodeProfileDataFromFileInternal,
    __args_4: piecewise_construct_t,
    __args_5: tuple<*const basic_string<i8>>,
    __args_6: tuple_5,
) -> *mut __hash_node<HashValueTypeProfileDataFromFileInternal, PairStringBasicStringConstProfileDataFromFileInternal> {
    construct_at_string(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_code_stub_arguments(
    __location: *mut CodeStubArguments,
    __args: *mut Function,
    __args_3: *mut TorqueStructArguments,
) -> *mut CodeStubArguments {
    construct_at::<CodeStubArguments>(__location, CodeStubArguments::new(__args as *mut CodeStubAssembler, *__args_3))
}

#[inline]
pub unsafe fn __construct_at_code_assembler_label(
    __location: *mut CodeAssemblerLabel,
    __args: *mut ArrayBuiltinsAssembler,
) -> *mut CodeAssemblerLabel {
    construct_at_code_assembler_label(__location, __args as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeProfileDataFromFileInternal {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeProfileDataFromFileInternal) {
        UniquePtrStringHashValueTypeHashNodeProfileDataFromFileInternal::destroy_8(this)
    }
}

impl rt::Destroy for UniquePtrUsizePairValueTypeTreeNodeBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizePairValueTypeTreeNodeBool) {
        UniquePtrUsizePairValueTypeTreeNodeBool::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeI32) {
        UniquePtrStringValueTypeTreeNodeI32::destroy_20(this)
    }
}

impl rt::Destroy for UniquePtrCodeAssemblerLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeAssemblerLabel) { UniquePtrCodeAssemblerLabel::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlock) { UniquePtrBlock::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHandler) { UniquePtrHandler::destroy_2::<()>(this) }
}
