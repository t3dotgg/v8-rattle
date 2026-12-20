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
use crate::lib::memory;
use crate::lib::memory::{
    AllocationGuardAsyncFuzzerResolver, AllocationGuardTestResolver_4, SharedPtrEmplaceVtable,
    SharedPtrEmplaceVtable_2, __shared_weak_count, allocator, allocator_traits,
};
use crate::lib::typeinfo::type_info;
use crate::lib::variant::VariantString;
use crate::src::execution::isolate::Isolate;
use crate::test_::fuzzer::wasm::async_::{AsyncFuzzerResolver, AsyncFuzzerResolverVtable};
use crate::test_::fuzzer::wasm::streaming::{TestResolver, TestResolverVtable};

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

impl allocator_traits<allocator<VariantString>> {
    #[inline]
    pub unsafe fn construct_i32_variant_str(p1: allocator<VariantString>, __p: *mut VariantString, __args: *const i8) {
        __construct_at_str(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_i32_variant_i32(p1: allocator<VariantString>, __p: *mut VariantString, __args: i32) {
        __construct_at_i32(__p, __args);
    }
}

impl allocator_traits<allocator<AsyncFuzzerResolver>> {
    #[inline]
    pub unsafe fn destroy_async_fuzzer_resolver(p1: allocator<AsyncFuzzerResolver>, __p: *mut AsyncFuzzerResolver) {
        __destroy_at_async_fuzzer_resolver(__p);
    }
}

impl allocator_traits<allocator<TestResolver>> {
    #[inline]
    pub unsafe fn destroy_test_resolver(p1: allocator<TestResolver>, __p: *mut TestResolver) {
        __destroy_at_test_resolver(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at(__location: *mut VariantString, __arg: *const i8) -> *mut VariantString {
    VariantString::construct(__location, __arg);
    __location
}

#[inline]
pub unsafe fn __construct_at_str(__location: *mut VariantString, __args: *const i8) -> *mut VariantString {
    construct_at(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i32(__location: *mut VariantString, __args: i32) -> *mut VariantString {
    memory::construct_at::<VariantString>(__location, VariantString::from_arg::<*mut i32>(__args))
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_async_fuzzer_resolver(__loc: *mut AsyncFuzzerResolver) {
    ((**(__loc as *const *const AsyncFuzzerResolverVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_test_resolver(__loc: *mut TestResolver) {
    ((**(__loc as *const *const TestResolverVtable)).destroy)(__loc);
}

impl SharedPtrEmplaceVtable<AsyncFuzzerResolver> {
    #[inline]
    pub unsafe fn construct_bool_ptr(
        this: *mut Self,
        __a: allocator<AsyncFuzzerResolver>,
        __args: *mut Isolate,
        __args_3: *mut bool,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_ASYNC_FUZZER_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<AsyncFuzzerResolver>>::construct_ptr_ref::<
            allocator<AsyncFuzzerResolver>,
            AsyncFuzzerResolver,
            *mut Isolate,
            *mut bool,
        >(
            allocator::<AsyncFuzzerResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_async_fuzzer_resolver(this: *mut Self) {
        allocator_traits::<allocator<AsyncFuzzerResolver>>::destroy_async_fuzzer_resolver(
            allocator::<AsyncFuzzerResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<TestResolver> {
    #[inline]
    pub unsafe fn construct_test_resolver(this: *mut Self, __a: allocator<TestResolver>, __args: *mut Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_TEST_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<TestResolver>>::construct_allocator_ref_12::<Isolate>(
            allocator::<TestResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_test_resolver(this: *mut Self) {
        allocator_traits::<allocator<TestResolver>>::destroy_test_resolver(
            allocator::<TestResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_async_fuzzer_resolver_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<AsyncFuzzerResolver>,
) {
    SharedPtrEmplaceVtable::<AsyncFuzzerResolver>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_fuzzer_resolver_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<AsyncFuzzerResolver>,
) {
    SharedPtrEmplaceVtable::<AsyncFuzzerResolver>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_async_fuzzer_resolver_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<AsyncFuzzerResolver>,
) {
    SharedPtrEmplaceVtable::<AsyncFuzzerResolver>::__on_zero_shared_async_fuzzer_resolver(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_fuzzer_resolver_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<AsyncFuzzerResolver>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_async_fuzzer_resolver_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<AsyncFuzzerResolver>,
) {
    SharedPtrEmplaceVtable::<AsyncFuzzerResolver>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_ASYNC_FUZZER_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<AsyncFuzzerResolver>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<AsyncFuzzerResolver> {
        destroy: shared_ptr_emplace_async_fuzzer_resolver_vtable_destroy,
        delete: shared_ptr_emplace_async_fuzzer_resolver_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_async_fuzzer_resolver_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_async_fuzzer_resolver_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_async_fuzzer_resolver_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_test_resolver_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<TestResolver>) {
    SharedPtrEmplaceVtable::<TestResolver>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_test_resolver_vtable_delete(p0: *mut SharedPtrEmplaceVtable<TestResolver>) {
    SharedPtrEmplaceVtable::<TestResolver>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_test_resolver_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<TestResolver>,
) {
    SharedPtrEmplaceVtable::<TestResolver>::__on_zero_shared_test_resolver(p0)
}
unsafe extern "C" fn shared_ptr_emplace_test_resolver_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<TestResolver>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_test_resolver_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<TestResolver>,
) {
    SharedPtrEmplaceVtable::<TestResolver>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_TEST_RESOLVER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<TestResolver>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<TestResolver> {
            destroy: shared_ptr_emplace_test_resolver_vtable_destroy,
            delete: shared_ptr_emplace_test_resolver_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_test_resolver_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_test_resolver_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_test_resolver_vtable___on_zero_shared_weak,
        },
    },));
