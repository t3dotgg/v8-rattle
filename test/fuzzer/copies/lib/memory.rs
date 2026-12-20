// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/shared_ptr.h

use crate::imports::__get_deleter;
use crate::lib::memory::{
    AllocationGuardAsyncFuzzerResolver, AllocationGuardTestResolver_4, SharedPtrEmplaceVtable, __shared_ptr_emplace,
    __shared_weak_count, allocator, allocator_traits,
};
use crate::lib::typeinfo::type_info;
use crate::src::execution::isolate::Isolate;
use crate::test_::fuzzer::wasm::async_::AsyncFuzzerResolver;
use crate::test_::fuzzer::wasm::streaming::TestResolver;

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
impl rt::Destroy for AllocationGuardAsyncFuzzerResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardAsyncFuzzerResolver) {
        AllocationGuardAsyncFuzzerResolver::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardTestResolver_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardTestResolver_4) { AllocationGuardTestResolver_4::destroy(this) }
}

impl __shared_ptr_emplace<AsyncFuzzerResolver> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __a: allocator<AsyncFuzzerResolver>,
        __args: *mut Isolate,
        __args_2: *mut bool,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_ASYNC_FUZZER_RESOLVER_VTABLE);
        allocator_traits::<allocator<AsyncFuzzerResolver>>::construct_ptr_ref::<
            allocator<AsyncFuzzerResolver>,
            AsyncFuzzerResolver,
            *mut Isolate,
            *mut bool,
            *mut *mut Isolate,
            *mut bool,
        >(
            allocator::<AsyncFuzzerResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_2,
        );
    }
}

impl __shared_ptr_emplace<TestResolver> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<TestResolver>, __args: *mut Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_TEST_RESOLVER_VTABLE);
        allocator_traits::<allocator<TestResolver>>::construct::<TestResolver, *mut Isolate, (), false, (), (), false>(
            allocator::<TestResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_async_fuzzer_resolver_vtable_destroy(
    p0: *mut __shared_ptr_emplace<AsyncFuzzerResolver>,
) {
    __shared_ptr_emplace::<AsyncFuzzerResolver>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_fuzzer_resolver_vtable_delete(
    p0: *mut __shared_ptr_emplace<AsyncFuzzerResolver>,
) {
    __shared_ptr_emplace::<AsyncFuzzerResolver>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_async_fuzzer_resolver_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<AsyncFuzzerResolver>,
) {
    __shared_ptr_emplace::<AsyncFuzzerResolver>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_fuzzer_resolver_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<AsyncFuzzerResolver>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_async_fuzzer_resolver_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<AsyncFuzzerResolver>,
) {
    __shared_ptr_emplace::<AsyncFuzzerResolver>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_ASYNC_FUZZER_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<AsyncFuzzerResolver>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<AsyncFuzzerResolver> {
        destroy: shared_ptr_emplace_async_fuzzer_resolver_vtable_destroy,
        delete: shared_ptr_emplace_async_fuzzer_resolver_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_async_fuzzer_resolver_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_async_fuzzer_resolver_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_async_fuzzer_resolver_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_test_resolver_vtable_destroy(p0: *mut __shared_ptr_emplace<TestResolver>) {
    __shared_ptr_emplace::<TestResolver>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_test_resolver_vtable_delete(p0: *mut __shared_ptr_emplace<TestResolver>) {
    __shared_ptr_emplace::<TestResolver>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_test_resolver_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<TestResolver>,
) {
    __shared_ptr_emplace::<TestResolver>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_test_resolver_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<TestResolver>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_test_resolver_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<TestResolver>,
) {
    __shared_ptr_emplace::<TestResolver>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_TEST_RESOLVER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<TestResolver>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<TestResolver> {
            destroy: shared_ptr_emplace_test_resolver_vtable_destroy,
            delete: shared_ptr_emplace_test_resolver_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_test_resolver_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_test_resolver_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_test_resolver_vtable___on_zero_shared_weak,
        },
    },));
