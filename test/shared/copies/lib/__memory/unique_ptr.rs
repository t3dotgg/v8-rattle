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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::cppgc::heap::Heap;
use crate::include::v8_array_buffer::BackingStore;
use crate::include::v8_extension::Extension;
use crate::include::v8_platform::TracingController;
use crate::include::v8_script::ScriptCompiler_ExternalSourceStream;
use crate::lib::__memory::unique_ptr::__unique_ptr_array_bounds_stateless;
use crate::src::compiler::code_assembler_compilation_job::{
    CodeAssemblerCompilationJob, CodeAssemblerCompilationJob_vtable,
};
use crate::src::copies::lib::__memory::pointer_traits::__Cr___to_address_u16_u16_ptr_141_82f08;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_BackingStore_0847e, __Cr_unique_ptr_Heap_f7447, __Cr_unique_ptr_Task_abff1,
    __Cr_unique_ptr_TracingController_f7ec3, __Cr_unique_ptr_u16_array_96984,
    default_delete_CodeAssemblerCompilationJob, default_delete_ExternalSourceStream,
    unique_ptr_CodeAssemblerCompilationJob, unique_ptr_Extension, unique_ptr_ExternalSourceStream,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::common::streaming_helper::{TestSourceStream, TestSourceStream_vtable};
use crate::test_::common::wasm::wasm_run_utils::WasmFunctionCompiler;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_BackingStore {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TestSourceStream {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_WasmFunctionCompiler {
    pub _empty: u8,
}

impl default_delete_ExternalSourceStream {
    #[inline]
    pub unsafe fn new_TestSourceStream_0(p1: default_delete_TestSourceStream) -> Self { Self { _empty: 0 } }
}

impl default_delete_BackingStore {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut BackingStore) {
        if !__ptr.is_null() {
            BackingStore::dtor(__ptr);
            BackingStore::op_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_TestSourceStream {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestSourceStream_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_CodeAssemblerCompilationJob {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut CodeAssemblerCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeAssemblerCompilationJob_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut WasmFunctionCompiler) {
        if !__ptr.is_null() {
            WasmFunctionCompiler::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl rt::Destroy for __Cr_unique_ptr_BackingStore_0847e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_BackingStore_0847e) { __Cr_unique_ptr_BackingStore_0847e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TestSourceStream {
    pub __ptr_: *mut TestSourceStream,
}

impl rt::Destroy for unique_ptr_TestSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TestSourceStream) { unique_ptr_TestSourceStream::dtor(this) }
}

impl __Cr_unique_ptr_Heap_f7447 {
    #[inline]
    pub unsafe fn new_default_delete_Heap_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Heap>() } }
}

impl __Cr_unique_ptr_TracingController_f7ec3 {
    #[inline]
    pub unsafe fn new_e5bb(p1: *mut rt::c_void) -> Self { Self { __ptr_: std::ptr::null_mut::<TracingController>() } }
}

impl unique_ptr_Extension {
    #[inline]
    pub unsafe fn new_default_delete_Extension_0(__p: *mut Extension) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TestSourceStream {
    #[inline]
    pub unsafe fn new_c5d6(__p: *mut TestSourceStream) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn new_3054(__p: *mut WasmFunctionCompiler) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExternalSourceStream {
    #[inline]
    pub unsafe fn new_TestSourceStream_d783(__u: *mut unique_ptr_TestSourceStream) -> Self {
        let this =
            Self { __ptr_: unique_ptr_TestSourceStream::release(__u) as *mut ScriptCompiler_ExternalSourceStream };
        _ = default_delete_ExternalSourceStream::new_TestSourceStream_0(*unique_ptr_TestSourceStream::get_deleter(__u));
        this
    }
}

impl __Cr_unique_ptr_Heap_f7447 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl __Cr_unique_ptr_BackingStore_0847e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<BackingStore>()); }
}

impl unique_ptr_TestSourceStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestSourceStream>()); }
}

impl unique_ptr_CodeAssemblerCompilationJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<CodeAssemblerCompilationJob>()); }
}

impl unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<WasmFunctionCompiler>()); }

    #[inline]
    pub unsafe fn op_deref_WasmFunctionCompiler_ptr_0(self) -> *mut WasmFunctionCompiler { self.__ptr_ }
}

impl __Cr_unique_ptr_BackingStore_0847e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut BackingStore { self.__ptr_ }
}

impl unique_ptr_Extension {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Extension { self.__ptr_ }
}

impl unique_ptr_CodeAssemblerCompilationJob {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut CodeAssemblerCompilationJob { self.__ptr_ }
}

impl unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmFunctionCompiler { self.__ptr_ }
}

impl __Cr_unique_ptr_Heap_f7447 {
    #[inline]
    pub unsafe fn get(self) -> *mut Heap { self.__ptr_ }
}

impl unique_ptr_TestSourceStream {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TestSourceStream {
        this as *mut default_delete_TestSourceStream
    }
}

impl __Cr_unique_ptr_Heap_f7447 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Heap {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Heap>();
        t
    }
}

impl unique_ptr_TestSourceStream {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestSourceStream {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestSourceStream>();
        t
    }
}

impl __Cr_unique_ptr_BackingStore_0847e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut BackingStore) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_BackingStore)).call(tmp);
        }
    }
}

impl unique_ptr_TestSourceStream {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestSourceStream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TestSourceStream)).call(tmp);
        }
    }
}

impl unique_ptr_CodeAssemblerCompilationJob {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut CodeAssemblerCompilationJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_CodeAssemblerCompilationJob)).call(tmp);
        }
    }
}

impl unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut WasmFunctionCompiler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_WasmFunctionCompiler)).call(tmp);
        }
    }
}

impl __unique_ptr_array_bounds_stateless {
    #[inline]
    pub unsafe fn __Cr___in_bounds_default_delete_u16_array_u16_0_u16_ptr_usize_const_340_03dc5(
        self,
        p1: *mut u16,
        p2: usize,
    ) -> bool {
        true
    }
}

impl __Cr_unique_ptr_u16_array_96984 {
    #[inline]
    pub unsafe fn op_index(mut self, __i: usize) -> *mut u16 {
        rt::check!((*(&raw mut self as *const __unique_ptr_array_bounds_stateless)).__Cr___in_bounds_default_delete_u16_array_u16_0_u16_ptr_usize_const_340_03dc5(__Cr___to_address_u16_u16_ptr_141_82f08(self.__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        self.__ptr_.add(__i)
    }
}

#[inline]
pub unsafe fn op_eq_Task_default_delete_Task(__x: __Cr_unique_ptr_Task_abff1, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}

#[inline]
pub unsafe fn make_unique_Extension_453e(__args: *const [i8; 11], __args_2: *const i8) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args as *const i8, __args_2, 0, std::ptr::null_mut::<*const i8>(), -1);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_TestSourceStream_518f(__args: *mut [*const i8; 2]) -> unique_ptr_TestSourceStream {
    unique_ptr_TestSourceStream::new_c5d6(rt::new_at(
        rt::operator_new(size_of::<TestSourceStream>()) as *mut TestSourceStream,
        TestSourceStream::new(__args as *mut *const i8),
    ))
}
