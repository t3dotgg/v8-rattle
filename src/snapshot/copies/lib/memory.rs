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

use crate::lib::list::{__list_node, __list_node_base};
use crate::lib::memory::{
    AllocationGuardRootIndex, UniquePtrU32ValueType, allocator, construct_at_with_value, default_delete, unique_ptr,
};
use crate::lib::tree::{TreeNodeI32String, __tree_node};
use crate::lib::utility::{PairU32ConstRootIndex, pair};
use crate::opaque::ValueTypeRootIndex;
use crate::src::codegen::code_comments::CodeCommentsIterator;
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;
use crate::src::snapshot::embedded::platform_embedded_file_writer_aix::PlatformEmbeddedFileWriterAIX;
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_generic::PlatformEmbeddedFileWriterGeneric;
use crate::src::snapshot::embedded::platform_embedded_file_writer_mac::PlatformEmbeddedFileWriterMac;
use crate::src::snapshot::embedded::platform_embedded_file_writer_win::PlatformEmbeddedFileWriterWin;
use crate::src::snapshot::embedded::platform_embedded_file_writer_zos::PlatformEmbeddedFileWriterZOS;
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
impl rt::Destroy for AllocationGuardRootIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardRootIndex) { AllocationGuardRootIndex::destroy(&*this) }
}

// construct_at

#[inline]
pub unsafe fn construct_at_string(
    __location: Ptr<TreeNodeI32String>,
    __na: allocator<TreeNodeI32String>,
    __args: Ptr<pair<Ptr<i8>, i32>>,
) -> Ptr<TreeNodeI32String> {
    __location.construct_string_value_type_i32_str(__na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_code_comments_iterator(
    __location: Ptr<CodeCommentsIterator>,
    code_comments_start: usize,
    code_comments_size: u32,
) -> Ptr<CodeCommentsIterator> {
    __location.construct(code_comments_start, code_comments_size);
    __location
}

#[inline]
pub unsafe fn __construct_at_root_index(
    __location: Ptr<__list_node<RootIndex>>,
    __args: Ptr<__list_node_base<RootIndex>>,
    __args_2: Ptr<__list_node_base<RootIndex>>,
) -> Ptr<__list_node<RootIndex>> {
    construct_at_with_value(__location, __list_node::<RootIndex>::new_root_index(__args, __args_2))
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: Ptr<TreeNodeI32String>,
    __args: allocator<TreeNodeI32String>,
    __args_2: Ptr<pair<Ptr<i8>, i32>>,
) -> Ptr<TreeNodeI32String> {
    construct_at_string(__location, __args, __args_2)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at(__loc: Ptr<LabelInfo>) { __loc.destroy(); }

impl default_delete<PlatformEmbeddedFileWriterAIX> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PlatformEmbeddedFileWriterAIX>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PlatformEmbeddedFileWriterBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PlatformEmbeddedFileWriterBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PlatformEmbeddedFileWriterGeneric> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PlatformEmbeddedFileWriterGeneric>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PlatformEmbeddedFileWriterMac> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PlatformEmbeddedFileWriterMac>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PlatformEmbeddedFileWriterWin> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PlatformEmbeddedFileWriterWin>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PlatformEmbeddedFileWriterZOS> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PlatformEmbeddedFileWriterZOS>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl rt::Destroy for UniquePtrU32ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueType) { UniquePtrU32ValueType::destroy(&*this) }
}

rt::leads!(UniquePtrU32ValueType => __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>, |this| this.arrow());

impl rt::Destroy for unique_ptr<PlatformEmbeddedFileWriterAIX, default_delete<PlatformEmbeddedFileWriterAIX>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<PlatformEmbeddedFileWriterAIX, default_delete<PlatformEmbeddedFileWriterAIX>>,
    ) {
        unique_ptr::<PlatformEmbeddedFileWriterAIX, default_delete<PlatformEmbeddedFileWriterAIX>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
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
            (),
        >(&*this)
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
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<PlatformEmbeddedFileWriterMac, default_delete<PlatformEmbeddedFileWriterMac>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<PlatformEmbeddedFileWriterMac, default_delete<PlatformEmbeddedFileWriterMac>>,
    ) {
        unique_ptr::<PlatformEmbeddedFileWriterMac, default_delete<PlatformEmbeddedFileWriterMac>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<PlatformEmbeddedFileWriterWin, default_delete<PlatformEmbeddedFileWriterWin>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<PlatformEmbeddedFileWriterWin, default_delete<PlatformEmbeddedFileWriterWin>>,
    ) {
        unique_ptr::<PlatformEmbeddedFileWriterWin, default_delete<PlatformEmbeddedFileWriterWin>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<PlatformEmbeddedFileWriterZOS, default_delete<PlatformEmbeddedFileWriterZOS>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<PlatformEmbeddedFileWriterZOS, default_delete<PlatformEmbeddedFileWriterZOS>>,
    ) {
        unique_ptr::<PlatformEmbeddedFileWriterZOS, default_delete<PlatformEmbeddedFileWriterZOS>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

#[inline]
pub unsafe fn make_unique_platform_embedded_file_writer_aix(
    target_arch: EmbeddedTargetArch,
    target_os: EmbeddedTargetOs,
) -> unique_ptr<PlatformEmbeddedFileWriterAIX, default_delete<PlatformEmbeddedFileWriterAIX>> {
    let p = rt::operator_new(size_of::<PlatformEmbeddedFileWriterAIX>()).cast::<PlatformEmbeddedFileWriterAIX>();
    p.construct(target_arch, target_os);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_platform_embedded_file_writer_mac(
    target_arch: EmbeddedTargetArch,
    target_os: EmbeddedTargetOs,
) -> unique_ptr<PlatformEmbeddedFileWriterMac, default_delete<PlatformEmbeddedFileWriterMac>> {
    let p = rt::operator_new(size_of::<PlatformEmbeddedFileWriterMac>()).cast::<PlatformEmbeddedFileWriterMac>();
    p.construct(target_arch, target_os);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_platform_embedded_file_writer_win(
    target_arch: EmbeddedTargetArch,
    target_os: EmbeddedTargetOs,
) -> unique_ptr<PlatformEmbeddedFileWriterWin, default_delete<PlatformEmbeddedFileWriterWin>> {
    let p = rt::operator_new(size_of::<PlatformEmbeddedFileWriterWin>()).cast::<PlatformEmbeddedFileWriterWin>();
    p.construct(target_arch, target_os);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_platform_embedded_file_writer_zos(
    target_arch: EmbeddedTargetArch,
    target_os: EmbeddedTargetOs,
) -> unique_ptr<PlatformEmbeddedFileWriterZOS, default_delete<PlatformEmbeddedFileWriterZOS>> {
    let p = rt::operator_new(size_of::<PlatformEmbeddedFileWriterZOS>()).cast::<PlatformEmbeddedFileWriterZOS>();
    p.construct(target_arch, target_os);
    unique_ptr::with_ptr(p)
}
