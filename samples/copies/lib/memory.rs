// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/shared_ptr.h

use crate::imports::__get_deleter;
use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::libplatform::libplatform::IdleTaskSupport;
use crate::include::v8_platform::TracingController;
use crate::lib::memory::{
    AllocationGuardDefaultPlatform, SharedPtrEmplaceVtable, __shared_ptr_emplace, __shared_weak_count, allocator,
    allocator_traits, default_delete, unique_ptr,
};
use crate::lib::typeinfo::type_info;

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
impl rt::Destroy for AllocationGuardDefaultPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDefaultPlatform) { AllocationGuardDefaultPlatform::destroy(this) }
}

impl allocator_traits<allocator<DefaultPlatform>> {
    #[inline]
    pub unsafe fn construct_default_platform(p1: allocator<DefaultPlatform>, __p: *mut DefaultPlatform) {
        __construct_at(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at(__location: *mut DefaultPlatform) -> *mut DefaultPlatform {
    rt::new_at(
        __location,
        DefaultPlatform::new(
            0,
            IdleTaskSupport::Disabled,
            unique_ptr::<TracingController, default_delete<TracingController>>::new(),
        ),
    )
}

#[inline]
pub unsafe fn __construct_at(__location: *mut DefaultPlatform) -> *mut DefaultPlatform { construct_at(__location) }

impl __shared_ptr_emplace<DefaultPlatform> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<DefaultPlatform>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_VTABLE);
        allocator_traits::<allocator<DefaultPlatform>>::construct_default_platform(
            allocator::<DefaultPlatform> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_vtable_destroy(p0: *mut __shared_ptr_emplace<DefaultPlatform>) {
    __shared_ptr_emplace::<DefaultPlatform>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable_delete(p0: *mut __shared_ptr_emplace<DefaultPlatform>) {
    __shared_ptr_emplace::<DefaultPlatform>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<DefaultPlatform>) {
    __shared_ptr_emplace::<DefaultPlatform>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<DefaultPlatform>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<DefaultPlatform>) {
    __shared_ptr_emplace::<DefaultPlatform>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<DefaultPlatform>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<DefaultPlatform> {
            destroy: shared_ptr_emplace_vtable_destroy,
            delete: shared_ptr_emplace_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_vtable___on_zero_shared_weak,
        },
    },));
