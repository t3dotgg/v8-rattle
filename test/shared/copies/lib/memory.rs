// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/unique_ptr.h

use crate::imports::{__get_deleter, construct_copy_locale};
use crate::include::cppgc::platform::Platform;
use crate::include::v8_array_buffer::BackingStore;
use crate::include::v8_extension::Extension;
use crate::include::v8_platform::TracingController;
use crate::lib::locale_dir::locale;
use crate::lib::memory::{
    AllocationGuardTestPlatform, SharedPtrEmplaceVtable, __shared_ptr_emplace, __shared_weak_count, allocator,
    allocator_traits, default_delete, shared_ptr, unique_ptr,
};
use crate::lib::typeinfo::type_info;
use crate::test_::common::streaming_helper::TestSourceStream;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;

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
impl rt::Destroy for AllocationGuardTestPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardTestPlatform) { AllocationGuardTestPlatform::destroy(this) }
}

impl allocator_traits<allocator<TestPlatform>> {
    #[inline]
    pub unsafe fn construct_test_platform_ptr(p1: allocator<TestPlatform>, __p: *mut TestPlatform) {
        __construct_at_test_platform(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_test_platform(__location: *mut TestPlatform) -> *mut TestPlatform {
    TestPlatform::construct(
        __location,
        unique_ptr::<TracingController, default_delete<TracingController>>::from_mutrtcvoid(std::ptr::null_mut::<
            rt::c_void,
        >()),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_locale(__location: *mut locale, __args: *mut locale) -> *mut locale {
    construct_copy_locale(__location, __args);
    __location
}

#[inline]
pub unsafe fn __construct_at_test_platform(__location: *mut TestPlatform) -> *mut TestPlatform {
    construct_at_test_platform(__location)
}

#[inline]
pub unsafe fn __construct_at_locale(__location: *mut locale, __args: *mut locale) -> *mut locale {
    construct_at_locale(__location, __args)
}

impl __shared_ptr_emplace<TestPlatform> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<TestPlatform>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_VTABLE);
        allocator_traits::<allocator<TestPlatform>>::construct_test_platform_ptr(
            allocator::<TestPlatform> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_vtable_destroy(p0: *mut __shared_ptr_emplace<TestPlatform>) {
    __shared_ptr_emplace::<TestPlatform>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable_delete(p0: *mut __shared_ptr_emplace<TestPlatform>) {
    __shared_ptr_emplace::<TestPlatform>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<TestPlatform>) {
    __shared_ptr_emplace::<TestPlatform>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<TestPlatform>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<TestPlatform>) {
    __shared_ptr_emplace::<TestPlatform>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<TestPlatform>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<TestPlatform> {
            destroy: shared_ptr_emplace_vtable_destroy,
            delete: shared_ptr_emplace_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_vtable___on_zero_shared_weak,
        },
    },));

impl shared_ptr<Platform> {
    #[inline]
    pub unsafe fn from_shared_ptr_test_platform(__r: *mut shared_ptr<TestPlatform>) -> Self {
        let this =
            Self { __ptr: &raw mut (*(*__r).__ptr).base.base, __cntrl: (*__r).__cntrl, _of: std::marker::PhantomData };
        (*__r).__ptr = std::ptr::null_mut::<TestPlatform>();
        (*__r).__cntrl = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl rt::Destroy for unique_ptr<BackingStore, default_delete<BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackingStore, default_delete<BackingStore>>) {
        unique_ptr::<BackingStore, default_delete<BackingStore>>::destroy_6::<BackingStore>(this)
    }
}

impl rt::Destroy for unique_ptr<TestSourceStream, default_delete<TestSourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TestSourceStream, default_delete<TestSourceStream>>) {
        unique_ptr::<TestSourceStream, default_delete<TestSourceStream>>::destroy::<(), (), ()>(this)
    }
}

#[inline]
pub unsafe fn make_unique(
    name: *const i8,
    source: *const i8,
    dep_count: i32,
    deps: *mut *const i8,
    source_length: i32,
) -> unique_ptr<Extension, default_delete<Extension>> {
    let p = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::construct(p, name, source, dep_count, deps, source_length);
    unique_ptr::with_p(p)
}
