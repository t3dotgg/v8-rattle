// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::imports::ctor_locale_ref;
use crate::lib::__locale_dir::locale::locale;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_TracingController_f7ec3;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_Object;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::common::copies::src::handles::handles::{DirectHandleUnchecked_JSFunction, DirectHandleVector_JSFunction};
use crate::test_::common::wasm::wasm_run_utils::WasmFunctionCompiler;
use crate::test_::unittests::heap::cppgc::test_platform::{TestPlatform, TestPlatform_vtable};

#[inline]
pub unsafe fn construct_at_TestPlatform_TestPlatform_ptr(__location: *mut TestPlatform) -> *mut TestPlatform {
    TestPlatform::ctor(
        __location,
        __Cr_unique_ptr_TracingController_f7ec3::new_e5bb(std::ptr::null_mut::<rt::c_void>()),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_locale_locale_locale_ptr(__location: *mut locale, __args: *mut locale) -> *mut locale {
    ctor_locale_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_7476(
    __location: *mut unique_ptr_WasmFunctionCompiler,
    __args: *mut WasmFunctionCompiler,
) -> *mut unique_ptr_WasmFunctionCompiler {
    rt::new_at(__location, unique_ptr_WasmFunctionCompiler::new_3054(__args))
}

#[inline]
pub unsafe fn construct_at_vector_i32_06d1(__location: *mut vector_i32, __args: *mut vector_i32) -> *mut vector_i32 {
    rt::new_at(__location, vector_i32::new_vector_i32_ref(__args))
}

#[inline]
pub unsafe fn construct_at_Chunk_Chunk_Chunk_ptr(
    __location: *mut Collector_i8_Chunk,
    __args: *mut Collector_i8_Chunk,
) -> *mut Collector_i8_Chunk {
    Collector_i8_Chunk::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_f704(
    __location: *mut DirectHandleUnchecked_JSFunction,
) -> *mut DirectHandleUnchecked_JSFunction {
    rt::new_at(__location, DirectHandleUnchecked_JSFunction::new())
}

#[inline]
pub unsafe fn construct_at_7efa(
    __location: *mut DirectHandleVector_JSFunction,
    __args: *mut Isolate,
) -> *mut DirectHandleVector_JSFunction {
    rt::new_at(__location, DirectHandleVector_JSFunction::new_Isolate(__args))
}

#[inline]
pub unsafe fn construct_at_Handle_Object_78b6(
    __location: *mut Handle_Object,
    __args: Handle_Object,
) -> *mut Handle_Object {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_HeapEntry_ptr_dbf9(
    __location: *mut *mut HeapEntry,
    __args: *mut HeapEntry,
) -> *mut *mut HeapEntry {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestPlatform_TestPlatform_ptr(__location: *mut TestPlatform) -> *mut TestPlatform {
    construct_at_TestPlatform_TestPlatform_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_locale_locale_locale_ptr(__location: *mut locale, __args: *mut locale) -> *mut locale {
    construct_at_locale_locale_locale_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_da6e(
    __location: *mut unique_ptr_WasmFunctionCompiler,
    __args: *mut WasmFunctionCompiler,
) -> *mut unique_ptr_WasmFunctionCompiler {
    construct_at_7476(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_i32_96c3(__location: *mut vector_i32, __args: *mut vector_i32) -> *mut vector_i32 {
    construct_at_vector_i32_06d1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Chunk_Chunk_Chunk_ptr(
    __location: *mut Collector_i8_Chunk,
    __args: *mut Collector_i8_Chunk,
) -> *mut Collector_i8_Chunk {
    construct_at_Chunk_Chunk_Chunk_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a3ba(
    __location: *mut DirectHandleUnchecked_JSFunction,
) -> *mut DirectHandleUnchecked_JSFunction {
    construct_at_f704(__location)
}

#[inline]
pub unsafe fn __construct_at_04fd(
    __location: *mut DirectHandleVector_JSFunction,
    __args: *mut Isolate,
) -> *mut DirectHandleVector_JSFunction {
    construct_at_7efa(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Handle_Object_7203(
    __location: *mut Handle_Object,
    __args: Handle_Object,
) -> *mut Handle_Object {
    construct_at_Handle_Object_78b6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_HeapEntry_ptr_aebc(
    __location: *mut *mut HeapEntry,
    __args: *mut HeapEntry,
) -> *mut *mut HeapEntry {
    construct_at_HeapEntry_ptr_dbf9(__location, __args)
}

#[inline]
pub unsafe fn __destroy_at_TestPlatform(__loc: *mut TestPlatform) {
    ((**(__loc as *const *const TestPlatform_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_WasmFunctionCompiler(__loc: *mut unique_ptr_WasmFunctionCompiler) {
    unique_ptr_WasmFunctionCompiler::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector_i32(__loc: *mut vector_i32) { vector_i32::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Chunk(__loc: *mut Collector_i8_Chunk) { Collector_i8_Chunk::dtor(__loc); }
