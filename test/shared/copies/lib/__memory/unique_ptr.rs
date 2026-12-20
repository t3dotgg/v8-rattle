// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_ptr.h

use crate::include::v8_array_buffer::BackingStore;
use crate::include::v8_extension::Extension;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_BackingStore_0847e, __Cr_unique_ptr_Heap_f7447,
    unique_ptr_CodeAssemblerCompilationJob, unique_ptr_Extension, unique_ptr_TestSourceStream,
    unique_ptr_WasmFunctionCompiler,
};
use crate::src::compiler::code_assembler_compilation_job::{
    CodeAssemblerCompilationJob, CodeAssemblerCompilationJob_vtable,
};
use crate::test_::common::streaming_helper::{TestSourceStream, TestSourceStream_vtable};
use crate::test_::common::wasm::wasm_run_utils::WasmFunctionCompiler;

impl __Cr_default_delete_b7b17<BackingStore> {
    #[inline]
    pub unsafe fn __Cr_call_BackingStore_ptr_const_35d0f(self, __ptr: *mut BackingStore) {
        if !__ptr.is_null() {
            BackingStore::dtor(__ptr);
            BackingStore::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<TestSourceStream> {
    #[inline]
    pub unsafe fn call_TestSourceStream_ptr(self, __ptr: *mut TestSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestSourceStream_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CodeAssemblerCompilationJob> {
    #[inline]
    pub unsafe fn call_CodeAssemblerCompilationJob_ptr(self, __ptr: *mut CodeAssemblerCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeAssemblerCompilationJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmFunctionCompiler> {
    #[inline]
    pub unsafe fn call_WasmFunctionCompiler_ptr(self, __ptr: *mut WasmFunctionCompiler) {
        if !__ptr.is_null() {
            WasmFunctionCompiler::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl rt::Destroy for __Cr_unique_ptr_BackingStore_0847e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_BackingStore_0847e) {
        __Cr_unique_ptr_BackingStore_0847e::__Cr_dtor_a749e(this)
    }
}

impl rt::Destroy for unique_ptr_TestSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TestSourceStream) { unique_ptr_TestSourceStream::__Cr_dtor_2aa02(this) }
}

impl __Cr_unique_ptr_Heap_f7447 {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Heap_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_Heap_ptr_b79c7(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }
}

impl __Cr_unique_ptr_BackingStore_0847e {
    #[inline]
    pub unsafe fn __Cr_dtor_a749e(this: *mut Self) {
        Self::__Cr_reset_BackingStore_ptr_1ada4(this, std::ptr::null_mut::<BackingStore>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_BackingStore_ptr_1ada4(this: *mut Self, __p: *mut BackingStore) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BackingStore> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_BackingStore_ptr_const_35d0f(tmp);
        }
    }
}

impl unique_ptr_TestSourceStream {
    #[inline]
    pub unsafe fn __Cr_dtor_2aa02(this: *mut Self) {
        Self::reset_TestSourceStream_ptr(this, std::ptr::null_mut::<TestSourceStream>());
    }

    #[inline]
    pub unsafe fn reset_TestSourceStream_ptr(this: *mut Self, __p: *mut TestSourceStream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TestSourceStream> { _empty: 0, _of: std::marker::PhantomData }
                .call_TestSourceStream_ptr(tmp);
        }
    }
}

impl unique_ptr_CodeAssemblerCompilationJob {
    #[inline]
    pub unsafe fn __Cr_dtor_7c9bd(this: *mut Self) {
        Self::reset_CodeAssemblerCompilationJob_ptr(this, std::ptr::null_mut::<CodeAssemblerCompilationJob>());
    }

    #[inline]
    pub unsafe fn reset_CodeAssemblerCompilationJob_ptr(this: *mut Self, __p: *mut CodeAssemblerCompilationJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CodeAssemblerCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_CodeAssemblerCompilationJob_ptr(tmp);
        }
    }
}

impl unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn __Cr_dtor_96087(this: *mut Self) {
        Self::reset_WasmFunctionCompiler_ptr(this, std::ptr::null_mut::<WasmFunctionCompiler>());
    }

    #[inline]
    pub unsafe fn reset_WasmFunctionCompiler_ptr(this: *mut Self, __p: *mut WasmFunctionCompiler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmFunctionCompiler> { _empty: 0, _of: std::marker::PhantomData }
                .call_WasmFunctionCompiler_ptr(tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_Extension_0(
    name: *const i8,
    source: *const i8,
    dep_count: i32,
    deps: *mut *const i8,
    source_length: i32,
) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, name, source, dep_count, deps, source_length);
    unique_ptr_Extension::new_165(p_1)
}
