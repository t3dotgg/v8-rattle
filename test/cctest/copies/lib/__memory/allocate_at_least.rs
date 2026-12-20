//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
use crate::include::v8_local_handle::LocalUnchecked_Object;
use crate::include::v8_metrics::Recorder_ContextId;
use crate::src::copies::lib::__memory::allocator::allocator_LocalUnchecked_Object;
use crate::src::copies::lib::__utility::pair::pair_u32_i32;
use crate::test_::cctest::cctest::RegisterThreadedTest;
use crate::test_::cctest::copies::lib::__memory::allocator::{
    allocator_ContextId, allocator_DirectHandleUnchecked_FixedArray, allocator_DynamicScriptCompiledEvent,
    allocator_JoinableThread_ptr, allocator_PersistentScriptData, allocator_ScriptData, allocator_ScriptIdAndContext,
    allocator_SymbolVectorElem, allocator_const_RegisterThreadedTest_ptr, allocator_def3, allocator_pair_u32_i32,
    allocator_unique_ptr_ApiTestFuzzer, allocator_unique_ptr_MockTraceObject,
};
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::test_::cctest::copies::src::handles::handles::DirectHandleUnchecked_FixedArray;
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_f107 {
    pub ptr: *mut DefineNamedOwnICInterceptorConfig,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DynamicScriptCompiledEvent_ptr {
    pub ptr: *mut DynamicScriptCompiledEvent,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_PersistentScriptData_ptr {
    pub ptr: *mut PersistentScriptData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_RegisterThreadedTest_ptr_ptr {
    pub ptr: *mut *const RegisterThreadedTest,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_u32_i32_ptr {
    pub ptr: *mut pair_u32_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_MockTraceObject_ptr {
    pub ptr: *mut unique_ptr_MockTraceObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_ApiTestFuzzer_ptr {
    pub ptr: *mut unique_ptr_ApiTestFuzzer,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ScriptData_ptr {
    pub ptr: *mut StackTrace_ScriptData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ScriptIdAndContext_ptr {
    pub ptr: *mut StackTrace_ScriptIdAndContext,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_04d3 {
    pub ptr: *mut DirectHandleUnchecked_FixedArray,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LocalUnchecked_Object_ptr {
    pub ptr: *mut LocalUnchecked_Object,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SymbolVectorElem_ptr {
    pub ptr: *mut RegexParser_SymbolVectorElem,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_JoinableThread_ptr_ptr {
    pub ptr: *mut *mut JoinableThread,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ContextId_ptr {
    pub ptr: *mut Recorder_ContextId,
    pub count: usize,
}

impl __allocation_result_f107 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DefineNamedOwnICInterceptorConfig, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_DynamicScriptCompiledEvent_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DynamicScriptCompiledEvent, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_PersistentScriptData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut PersistentScriptData, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_RegisterThreadedTest_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const RegisterThreadedTest, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_u32_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_u32_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_MockTraceObject_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_MockTraceObject, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_ApiTestFuzzer_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_ApiTestFuzzer, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ScriptData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut StackTrace_ScriptData, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ScriptIdAndContext_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut StackTrace_ScriptIdAndContext, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_04d3 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_FixedArray, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_LocalUnchecked_Object_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LocalUnchecked_Object, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SymbolVectorElem_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut RegexParser_SymbolVectorElem, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_JoinableThread_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut JoinableThread, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ContextId_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Recorder_ContextId, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

#[inline]
pub unsafe fn __allocate_at_least_3ffa(__alloc: *mut allocator_def3, __n: usize) -> __allocation_result_f107 {
    __allocation_result_f107::new(allocator_def3::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_022e(
    __alloc: *mut allocator_DynamicScriptCompiledEvent,
    __n: usize,
) -> __allocation_result_DynamicScriptCompiledEvent_ptr {
    __allocation_result_DynamicScriptCompiledEvent_ptr::new(
        allocator_DynamicScriptCompiledEvent::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ad8a(
    __alloc: *mut allocator_PersistentScriptData,
    __n: usize,
) -> __allocation_result_PersistentScriptData_ptr {
    __allocation_result_PersistentScriptData_ptr::new(allocator_PersistentScriptData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b298(
    __alloc: *mut allocator_const_RegisterThreadedTest_ptr,
    __n: usize,
) -> __allocation_result_RegisterThreadedTest_ptr_ptr {
    __allocation_result_RegisterThreadedTest_ptr_ptr::new(
        allocator_const_RegisterThreadedTest_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_2cf0(
    __alloc: *mut allocator_pair_u32_i32,
    __n: usize,
) -> __allocation_result_pair_u32_i32_ptr {
    __allocation_result_pair_u32_i32_ptr::new(allocator_pair_u32_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7473(
    __alloc: *mut allocator_unique_ptr_MockTraceObject,
    __n: usize,
) -> __allocation_result_unique_ptr_MockTraceObject_ptr {
    __allocation_result_unique_ptr_MockTraceObject_ptr::new(
        allocator_unique_ptr_MockTraceObject::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_23bb(
    __alloc: *mut allocator_unique_ptr_ApiTestFuzzer,
    __n: usize,
) -> __allocation_result_unique_ptr_ApiTestFuzzer_ptr {
    __allocation_result_unique_ptr_ApiTestFuzzer_ptr::new(
        allocator_unique_ptr_ApiTestFuzzer::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_474f(
    __alloc: *mut allocator_ScriptData,
    __n: usize,
) -> __allocation_result_ScriptData_ptr {
    __allocation_result_ScriptData_ptr::new(allocator_ScriptData::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9dd7(
    __alloc: *mut allocator_ScriptIdAndContext,
    __n: usize,
) -> __allocation_result_ScriptIdAndContext_ptr {
    __allocation_result_ScriptIdAndContext_ptr::new(allocator_ScriptIdAndContext::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ca5b(
    __alloc: *mut allocator_DirectHandleUnchecked_FixedArray,
    __n: usize,
) -> __allocation_result_04d3 {
    __allocation_result_04d3::new(allocator_DirectHandleUnchecked_FixedArray::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8bcd(
    __alloc: *mut allocator_LocalUnchecked_Object,
    __n: usize,
) -> __allocation_result_LocalUnchecked_Object_ptr {
    __allocation_result_LocalUnchecked_Object_ptr::new(allocator_LocalUnchecked_Object::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_28fe(
    __alloc: *mut allocator_SymbolVectorElem,
    __n: usize,
) -> __allocation_result_SymbolVectorElem_ptr {
    __allocation_result_SymbolVectorElem_ptr::new(allocator_SymbolVectorElem::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_99c4(
    __alloc: *mut allocator_JoinableThread_ptr,
    __n: usize,
) -> __allocation_result_JoinableThread_ptr_ptr {
    __allocation_result_JoinableThread_ptr_ptr::new(allocator_JoinableThread_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fe28(
    __alloc: *mut allocator_ContextId,
    __n: usize,
) -> __allocation_result_ContextId_ptr {
    __allocation_result_ContextId_ptr::new(allocator_ContextId::allocate(__alloc, __n), __n)
}
