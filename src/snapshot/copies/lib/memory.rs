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

use crate::lib::list::{__list_node, __list_node_base};
use crate::lib::memory::{
    AllocationGuardRootIndex, UniquePtrU32ValueType, allocator, allocator_traits, construct_at, default_delete,
    unique_ptr,
};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeI32String, __tree_node, __tree_node_destructor};
use crate::lib::utility::{PairU32ConstRootIndex, pair};
use crate::opaque::ValueTypeRootIndex;
use crate::src::codegen::code_comments::CodeCommentsIterator;
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::embedded::platform_embedded_file_writer_aix::PlatformEmbeddedFileWriterAIX;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::PlatformEmbeddedFileWriterBase;
use crate::src::snapshot::embedded::platform_embedded_file_writer_generic::PlatformEmbeddedFileWriterGeneric;
use crate::src::snapshot::embedded::platform_embedded_file_writer_mac::PlatformEmbeddedFileWriterMac;
use crate::src::snapshot::embedded::platform_embedded_file_writer_win::PlatformEmbeddedFileWriterWin;
use crate::src::snapshot::embedded::platform_embedded_file_writer_zos::PlatformEmbeddedFileWriterZOS;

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
impl rt::Destroy for AllocationGuardRootIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardRootIndex) { AllocationGuardRootIndex::destroy(this) }
}

impl allocator_traits<allocator<TreeNodeI32String>> {
    #[inline]
    pub unsafe fn construct_string_value_type_i32(
        p1: allocator<TreeNodeI32String>,
        __p: *mut pair<string, i32>,
        __args: *mut pair<*const i8, i32>,
    ) {
        __construct_at_string_pair(__p, __args);
    }
}

impl allocator_traits<allocator<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>> {
    #[inline]
    pub unsafe fn destroy_u32(
        p1: allocator<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>,
        __p: *mut PairU32ConstRootIndex,
    ) {
        __destroy_at(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_string(
    __location: *mut TreeNodeI32String,
    __na: allocator<TreeNodeI32String>,
    __args: *mut pair<*const i8, i32>,
) -> *mut TreeNodeI32String {
    TreeNodeI32String::construct_string_value_type_i32_str(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_code_comments_iterator(
    __location: *mut CodeCommentsIterator,
    code_comments_start: usize,
    code_comments_size: u32,
) -> *mut CodeCommentsIterator {
    CodeCommentsIterator::construct(__location, code_comments_start, code_comments_size);
    __location
}

#[inline]
pub unsafe fn __construct_at_root_index(
    __location: *mut __list_node<RootIndex>,
    __args: *mut __list_node_base<RootIndex>,
    __args_2: *mut __list_node_base<RootIndex>,
) -> *mut __list_node<RootIndex> {
    construct_at::<__list_node<RootIndex>>(__location, __list_node::<RootIndex>::new_root_index(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_string_value_type(
    __location: *mut TreeNodeI32String,
    __args: allocator<TreeNodeI32String>,
    __args_2: *mut pair<*const i8, i32>,
) -> *mut TreeNodeI32String {
    construct_at_string(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_string_pair(
    __location: *mut pair<string, i32>,
    __args: *mut pair<*const i8, i32>,
) -> *mut pair<string, i32> {
    construct_at::<pair<string, i32>>(__location, pair::<string, i32>::from_pair(__args))
}

#[inline]
pub unsafe fn __construct_at_code_comments_iterator(
    __location: *mut CodeCommentsIterator,
    __args: usize,
    __args_2: u32,
) -> *mut CodeCommentsIterator {
    construct_at_code_comments_iterator(__location, __args, __args_2)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at(__loc: *mut PairU32ConstRootIndex) { PairU32ConstRootIndex::destroy_root_index(__loc); }

impl UniquePtrU32ValueType {
    #[inline]
    pub unsafe fn destroy_root_index(this: *mut Self) {
        Self::reset_u32(this, std::ptr::null_mut::<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>());
    }

    #[inline]
    pub unsafe fn reset_u32(this: *mut Self, __p: *mut __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>>::call(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl rt::Destroy for UniquePtrU32ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueType) { UniquePtrU32ValueType::destroy_root_index(this) }
}

impl rt::Destroy for unique_ptr<PlatformEmbeddedFileWriterAIX, default_delete<PlatformEmbeddedFileWriterAIX>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<PlatformEmbeddedFileWriterAIX, default_delete<PlatformEmbeddedFileWriterAIX>>,
    ) {
        unique_ptr::<PlatformEmbeddedFileWriterAIX, default_delete<PlatformEmbeddedFileWriterAIX>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>,
    ) {
        unique_ptr::<PlatformEmbeddedFileWriterBase, default_delete<PlatformEmbeddedFileWriterBase>>::destroy::<
            (),
            (),
            (),
        >(this)
    }
}

impl rt::Destroy for unique_ptr<PlatformEmbeddedFileWriterGeneric, default_delete<PlatformEmbeddedFileWriterGeneric>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<PlatformEmbeddedFileWriterGeneric, default_delete<PlatformEmbeddedFileWriterGeneric>>,
    ) {
        unique_ptr::<PlatformEmbeddedFileWriterGeneric, default_delete<PlatformEmbeddedFileWriterGeneric>>::destroy::<
            (),
            (),
            (),
        >(this)
    }
}

impl rt::Destroy for unique_ptr<PlatformEmbeddedFileWriterMac, default_delete<PlatformEmbeddedFileWriterMac>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<PlatformEmbeddedFileWriterMac, default_delete<PlatformEmbeddedFileWriterMac>>,
    ) {
        unique_ptr::<PlatformEmbeddedFileWriterMac, default_delete<PlatformEmbeddedFileWriterMac>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<PlatformEmbeddedFileWriterWin, default_delete<PlatformEmbeddedFileWriterWin>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<PlatformEmbeddedFileWriterWin, default_delete<PlatformEmbeddedFileWriterWin>>,
    ) {
        unique_ptr::<PlatformEmbeddedFileWriterWin, default_delete<PlatformEmbeddedFileWriterWin>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<PlatformEmbeddedFileWriterZOS, default_delete<PlatformEmbeddedFileWriterZOS>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<PlatformEmbeddedFileWriterZOS, default_delete<PlatformEmbeddedFileWriterZOS>>,
    ) {
        unique_ptr::<PlatformEmbeddedFileWriterZOS, default_delete<PlatformEmbeddedFileWriterZOS>>::destroy::<(), (), ()>(
            this,
        )
    }
}
