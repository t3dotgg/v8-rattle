// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/unique_ptr.h

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{__get_deleter, construct_copy_locale};
use crate::include::v8_array_buffer::BackingStore;
use crate::include::v8_extension::Extension;
use crate::lib::locale_dir::locale;
use crate::lib::memory::{
    AllocationGuardTestPlatform, SharedPtrEmplaceVtable, __shared_ptr_emplace, __shared_weak_count, allocator,
    allocator_traits, default_delete, unique_ptr,
};
use crate::lib::typeinfo::type_info;
use crate::src::compiler::code_assembler_compilation_job::CodeAssemblerCompilationJob;
use crate::test_::common::streaming_helper::TestSourceStream;
use crate::test_::common::wasm::wasm_run_utils::WasmFunctionCompiler;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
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
impl rt::Destroy for AllocationGuardTestPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardTestPlatform) { AllocationGuardTestPlatform::destroy(&*this) }
}

// construct_at

#[inline]
pub unsafe fn construct_at_test_platform(__location: Ptr<TestPlatform>) -> Ptr<TestPlatform> {
    __location.construct(unique_ptr::from_ptrrtcvoid(Ptr::null()));
    __location
}

#[inline]
pub unsafe fn construct_at_locale(__location: Ptr<locale>, __args: Ptr<locale>) -> Ptr<locale> {
    construct_copy_locale(__location.raw(), __args.raw());
    __location
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at(__loc: Ptr<TestPlatform>) { __loc.dyn_destroy(); }

impl __shared_ptr_emplace<TestPlatform> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<TestPlatform>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_VTABLE));
        allocator_traits::construct_allocator_ref(
            allocator::<TestPlatform> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_vtable_destroy(p0: *mut __shared_ptr_emplace<TestPlatform>) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_emplace_vtable_delete(p0: *mut __shared_ptr_emplace<TestPlatform>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<TestPlatform>) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<TestPlatform>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<TestPlatform>) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<TestPlatform>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<TestPlatform> {
            destroy: shared_ptr_emplace_vtable_destroy,
            delete: shared_ptr_emplace_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_vtable___on_zero_shared_weak,
        },
    },));

impl default_delete<BackingStore> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BackingStore>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            BackingStore::operator_delete(__ptr.cast());
        }
    }
}

impl default_delete<TestSourceStream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TestSourceStream>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CodeAssemblerCompilationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CodeAssemblerCompilationJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WasmFunctionCompiler> {
    #[inline]
    pub unsafe fn call_wasm_function_compiler(self, __ptr: Ptr<WasmFunctionCompiler>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl rt::Destroy for unique_ptr<BackingStore, default_delete<BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackingStore, default_delete<BackingStore>>) {
        unique_ptr::<BackingStore, default_delete<BackingStore>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TestSourceStream, default_delete<TestSourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TestSourceStream, default_delete<TestSourceStream>>) {
        unique_ptr::<TestSourceStream, default_delete<TestSourceStream>>::destroy::<(), (), (), ()>(&*this)
    }
}

#[inline]
pub unsafe fn make_unique(
    name: Ptr<i8>,
    source: Ptr<i8>,
    dep_count: i32,
    deps: Ptr<Ptr<i8>>,
    source_length: i32,
) -> unique_ptr<Extension, default_delete<Extension>> {
    let p = rt::operator_new(size_of::<Extension>()).cast::<Extension>();
    p.construct(name, source, dep_count, deps, source_length);
    unique_ptr::with_ptr(p)
}
