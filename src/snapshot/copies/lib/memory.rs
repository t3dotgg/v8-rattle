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

use crate::lib::memory;
use crate::lib::list::{ListRootIndex, __list_node, __list_node_base};
use crate::lib::memory::{
    AllocationGuardRootIndex, UniquePtrPlatformEmbeddedFileWriterAIX, UniquePtrPlatformEmbeddedFileWriterBase,
    UniquePtrPlatformEmbeddedFileWriterGeneric, UniquePtrPlatformEmbeddedFileWriterMac,
    UniquePtrPlatformEmbeddedFileWriterWin, UniquePtrPlatformEmbeddedFileWriterZOS,
    UniquePtrU32ValueTypeTreeNodeRootIndex, allocator, allocator_traits, default_delete,
};
use crate::lib::tree::{TreeNodeRootIndex, __tree_node_destructor};
use crate::lib::utility::pair;
use crate::src::codegen::code_comments::CodeCommentsIterator;
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::embedded::platform_embedded_file_writer_aix::{
    PlatformEmbeddedFileWriterAIX, PlatformEmbeddedFileWriterAIXVtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    PlatformEmbeddedFileWriterBase, PlatformEmbeddedFileWriterBaseVtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_generic::{
    PlatformEmbeddedFileWriterGeneric, PlatformEmbeddedFileWriterGenericVtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_mac::{
    PlatformEmbeddedFileWriterMac, PlatformEmbeddedFileWriterMacVtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_win::{
    PlatformEmbeddedFileWriterWin, PlatformEmbeddedFileWriterWinVtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_zos::{
    PlatformEmbeddedFileWriterZOS, PlatformEmbeddedFileWriterZOSVtable,
};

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

impl allocator_traits<allocator<TreeNodeRootIndex>> {
    #[inline]
    pub unsafe fn destroy_u32(p1: allocator<TreeNodeRootIndex>, __p: *mut pair<u32, ListRootIndex>) {
        __destroy_at(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at(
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
    __args_3: *mut __list_node_base<RootIndex>,
) -> *mut __list_node<RootIndex> {
    memory::construct_at::<__list_node<RootIndex>>(
        __location,
        __list_node::<RootIndex>::new_root_index(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_code_comments_iterator(
    __location: *mut CodeCommentsIterator,
    __args: usize,
    __args_3: u32,
) -> *mut CodeCommentsIterator {
    construct_at(__location, __args, __args_3)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at(__loc: *mut pair<u32, ListRootIndex>) {
    pair::<u32, ListRootIndex>::destroy_root_index(__loc);
}

impl default_delete<PlatformEmbeddedFileWriterAIX> {
    #[inline]
    pub unsafe fn call_platform_embedded_file_writer_aix(self, __ptr: *mut PlatformEmbeddedFileWriterAIX) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterAIXVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PlatformEmbeddedFileWriterBase> {
    #[inline]
    pub unsafe fn call_platform_embedded_file_writer_base(self, __ptr: *mut PlatformEmbeddedFileWriterBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PlatformEmbeddedFileWriterGeneric> {
    #[inline]
    pub unsafe fn call_platform_embedded_file_writer_generic(self, __ptr: *mut PlatformEmbeddedFileWriterGeneric) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterGenericVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PlatformEmbeddedFileWriterMac> {
    #[inline]
    pub unsafe fn call_platform_embedded_file_writer_mac(self, __ptr: *mut PlatformEmbeddedFileWriterMac) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterMacVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PlatformEmbeddedFileWriterWin> {
    #[inline]
    pub unsafe fn call_platform_embedded_file_writer_win(self, __ptr: *mut PlatformEmbeddedFileWriterWin) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterWinVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PlatformEmbeddedFileWriterZOS> {
    #[inline]
    pub unsafe fn call_platform_embedded_file_writer_zos(self, __ptr: *mut PlatformEmbeddedFileWriterZOS) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterZOSVtable)).delete)(__ptr);
        }
    }
}

impl UniquePtrU32ValueTypeTreeNodeRootIndex {
    #[inline]
    pub unsafe fn destroy_root_index(this: *mut Self) {
        Self::reset_u32(this, std::ptr::null_mut::<TreeNodeRootIndex>());
    }

    #[inline]
    pub unsafe fn reset_u32(this: *mut Self, __p: *mut TreeNodeRootIndex) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<TreeNodeRootIndex>>::call_u32(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrPlatformEmbeddedFileWriterAIX {
    #[inline]
    pub unsafe fn reset_platform_embedded_file_writer_aix(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterAIX) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PlatformEmbeddedFileWriterAIX> { _empty: 0, _of: std::marker::PhantomData }
                .call_platform_embedded_file_writer_aix(tmp);
        }
    }
}

impl UniquePtrPlatformEmbeddedFileWriterBase {
    #[inline]
    pub unsafe fn reset_platform_embedded_file_writer_base(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PlatformEmbeddedFileWriterBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_platform_embedded_file_writer_base(tmp);
        }
    }
}

impl UniquePtrPlatformEmbeddedFileWriterGeneric {
    #[inline]
    pub unsafe fn reset_platform_embedded_file_writer_generic(
        this: *mut Self,
        __p: *mut PlatformEmbeddedFileWriterGeneric,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PlatformEmbeddedFileWriterGeneric> { _empty: 0, _of: std::marker::PhantomData }
                .call_platform_embedded_file_writer_generic(tmp);
        }
    }
}

impl UniquePtrPlatformEmbeddedFileWriterMac {
    #[inline]
    pub unsafe fn reset_platform_embedded_file_writer_mac(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterMac) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PlatformEmbeddedFileWriterMac> { _empty: 0, _of: std::marker::PhantomData }
                .call_platform_embedded_file_writer_mac(tmp);
        }
    }
}

impl UniquePtrPlatformEmbeddedFileWriterWin {
    #[inline]
    pub unsafe fn reset_platform_embedded_file_writer_win(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterWin) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PlatformEmbeddedFileWriterWin> { _empty: 0, _of: std::marker::PhantomData }
                .call_platform_embedded_file_writer_win(tmp);
        }
    }
}

impl UniquePtrPlatformEmbeddedFileWriterZOS {
    #[inline]
    pub unsafe fn reset_platform_embedded_file_writer_zos(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterZOS) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PlatformEmbeddedFileWriterZOS> { _empty: 0, _of: std::marker::PhantomData }
                .call_platform_embedded_file_writer_zos(tmp);
        }
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeRootIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeRootIndex) {
        UniquePtrU32ValueTypeTreeNodeRootIndex::destroy_root_index(this)
    }
}

impl rt::Destroy for UniquePtrPlatformEmbeddedFileWriterAIX {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPlatformEmbeddedFileWriterAIX) {
        UniquePtrPlatformEmbeddedFileWriterAIX::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrPlatformEmbeddedFileWriterBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPlatformEmbeddedFileWriterBase) {
        UniquePtrPlatformEmbeddedFileWriterBase::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrPlatformEmbeddedFileWriterGeneric {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPlatformEmbeddedFileWriterGeneric) {
        UniquePtrPlatformEmbeddedFileWriterGeneric::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrPlatformEmbeddedFileWriterMac {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPlatformEmbeddedFileWriterMac) {
        UniquePtrPlatformEmbeddedFileWriterMac::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrPlatformEmbeddedFileWriterWin {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPlatformEmbeddedFileWriterWin) {
        UniquePtrPlatformEmbeddedFileWriterWin::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrPlatformEmbeddedFileWriterZOS {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPlatformEmbeddedFileWriterZOS) {
        UniquePtrPlatformEmbeddedFileWriterZOS::destroy::<(), (), ()>(this)
    }
}
