// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::include::v8_local_handle::LocalUnchecked_Object;
use crate::include::v8_metrics::Recorder_ContextId;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::lib::__memory::uninitialized_algorithms::__Cr___uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_pt_ab5ea;
use crate::lib::__type_traits::integral_constant::false_type;
use crate::lib::__utility::swap::swap_usize;
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_Node_ptr_ptr_5c006;
use crate::src::copies::lib::__memory::allocator::{__Cr_allocator_Node_ptr_1afdd, allocator_LocalUnchecked_Object};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_Node_ptr_39c0b, allocator_traits_allocator_LocalUnchecked_Object,
};
use crate::src::copies::lib::__memory::pointer_traits::__Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b;
use crate::src::copies::lib::__split_buffer::{__split_buffer_Node_ptr_9a6d, __split_buffer_size_layout_c29b};
use crate::test_::cctest::cctest::RegisterThreadedTest;
use crate::test_::cctest::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_022e, __allocate_at_least_23bb, __allocate_at_least_28fe, __allocate_at_least_7473,
    __allocate_at_least_8bcd, __allocate_at_least_99c4, __allocate_at_least_ad8a, __allocate_at_least_b298,
    __allocate_at_least_ca5b, __allocate_at_least_fe28,
};
use crate::test_::cctest::copies::lib::__memory::allocator::{
    allocator_ContextId, allocator_DirectHandleUnchecked_FixedArray, allocator_DynamicScriptCompiledEvent,
    allocator_JoinableThread_ptr, allocator_PersistentScriptData, allocator_SymbolVectorElem,
    allocator_const_RegisterThreadedTest_ptr, allocator_unique_ptr_ApiTestFuzzer, allocator_unique_ptr_MockTraceObject,
};
use crate::test_::cctest::copies::lib::__memory::allocator_traits::{
    allocator_traits_0258, allocator_traits_0d32, allocator_traits_6866, allocator_traits_79f1, allocator_traits_97ac,
    allocator_traits_allocator_ContextId, allocator_traits_allocator_JoinableThread_ptr,
    allocator_traits_allocator_PersistentScriptData, allocator_traits_allocator_SymbolVectorElem,
};
use crate::test_::cctest::copies::lib::__memory::pointer_traits::{
    __to_address_ContextId, __to_address_DirectHandleUnchecked_FixedArray, __to_address_DynamicScriptCompiledEvent,
    __to_address_JoinableThread_ptr, __to_address_LocalUnchecked_Object, __to_address_PersistentScriptData,
    __to_address_SymbolVectorElem, __to_address_const_RegisterThreadedTest_ptr, __to_address_unique_ptr_ApiTestFuzzer,
    __to_address_unique_ptr_MockTraceObject,
};
use crate::test_::cctest::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_1c5f, __uninitialized_allocator_relocate_318b,
    __uninitialized_allocator_relocate_6b0c, __uninitialized_allocator_relocate_8191,
    __uninitialized_allocator_relocate_8496, __uninitialized_allocator_relocate_9030,
    __uninitialized_allocator_relocate_a130, __uninitialized_allocator_relocate_c296,
    __uninitialized_allocator_relocate_c3f0, __uninitialized_allocator_relocate_eb41,
};
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::test_::cctest::copies::lib::__utility::swap::{
    swap_ContextId_ptr, swap_DynamicScriptCompiledEvent_ptr, swap_JoinableThread_ptr_ptr,
    swap_LocalUnchecked_Object_ptr, swap_PersistentScriptData_ptr, swap_RegisterThreadedTest_ptr_ptr,
    swap_SymbolVectorElem_ptr, swap_a679, swap_unique_ptr_ApiTestFuzzer_ptr, swap_unique_ptr_MockTraceObject_ptr,
};
use crate::test_::cctest::copies::src::handles::handles::DirectHandleUnchecked_FixedArray;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_71aa {
    pub __front_cap_: *mut DynamicScriptCompiledEvent,
    pub __begin_: *mut DynamicScriptCompiledEvent,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_ccc5 {
    pub __front_cap_: *mut PersistentScriptData,
    pub __begin_: *mut PersistentScriptData,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_8108 {
    pub __front_cap_: *mut *const RegisterThreadedTest,
    pub __begin_: *mut *const RegisterThreadedTest,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_04b5 {
    pub __front_cap_: *mut unique_ptr_MockTraceObject,
    pub __begin_: *mut unique_ptr_MockTraceObject,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_c3e0 {
    pub __front_cap_: *mut unique_ptr_ApiTestFuzzer,
    pub __begin_: *mut unique_ptr_ApiTestFuzzer,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_0711 {
    pub __front_cap_: *mut DirectHandleUnchecked_FixedArray,
    pub __begin_: *mut DirectHandleUnchecked_FixedArray,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_aca2 {
    pub __front_cap_: *mut LocalUnchecked_Object,
    pub __begin_: *mut LocalUnchecked_Object,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_9ff2 {
    pub __front_cap_: *mut RegexParser_SymbolVectorElem,
    pub __begin_: *mut RegexParser_SymbolVectorElem,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_0c3b {
    pub __front_cap_: *mut *mut JoinableThread,
    pub __begin_: *mut *mut JoinableThread,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_4536 {
    pub __front_cap_: *mut Recorder_ContextId,
    pub __begin_: *mut Recorder_ContextId,
    pub __size_: usize,
    pub __cap_: usize,
}

impl __split_buffer_size_layout_71aa {
    #[inline]
    pub unsafe fn new(__alloc: allocator_DynamicScriptCompiledEvent) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<DynamicScriptCompiledEvent>(),
            __begin_: std::ptr::null_mut::<DynamicScriptCompiledEvent>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_PersistentScriptData) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<PersistentScriptData>(),
            __begin_: std::ptr::null_mut::<PersistentScriptData>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_8108 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_RegisterThreadedTest_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const RegisterThreadedTest>(),
            __begin_: std::ptr::null_mut::<*const RegisterThreadedTest>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_04b5 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_MockTraceObject) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_MockTraceObject>(),
            __begin_: std::ptr::null_mut::<unique_ptr_MockTraceObject>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_c3e0 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_ApiTestFuzzer) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_ApiTestFuzzer>(),
            __begin_: std::ptr::null_mut::<unique_ptr_ApiTestFuzzer>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_0711 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_DirectHandleUnchecked_FixedArray) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<DirectHandleUnchecked_FixedArray>(),
            __begin_: std::ptr::null_mut::<DirectHandleUnchecked_FixedArray>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_aca2 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_LocalUnchecked_Object) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<LocalUnchecked_Object>(),
            __begin_: std::ptr::null_mut::<LocalUnchecked_Object>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_SymbolVectorElem) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<RegexParser_SymbolVectorElem>(),
            __begin_: std::ptr::null_mut::<RegexParser_SymbolVectorElem>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_0c3b {
    #[inline]
    pub unsafe fn new(__alloc: allocator_JoinableThread_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut JoinableThread>(),
            __begin_: std::ptr::null_mut::<*mut JoinableThread>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_4536 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ContextId) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Recorder_ContextId>(),
            __begin_: std::ptr::null_mut::<Recorder_ContextId>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_71aa {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut DynamicScriptCompiledEvent { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut PersistentScriptData { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_8108 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const RegisterThreadedTest { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_04b5 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_MockTraceObject { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_c3e0 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_ApiTestFuzzer { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_0711 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut DirectHandleUnchecked_FixedArray { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_aca2 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut LocalUnchecked_Object { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut RegexParser_SymbolVectorElem { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_0c3b {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut JoinableThread { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_4536 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Recorder_ContextId { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_71aa {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DynamicScriptCompiledEvent { (*this).__begin_ }
}

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut PersistentScriptData { (*this).__begin_ }
}

impl __split_buffer_size_layout_8108 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const RegisterThreadedTest { (*this).__begin_ }
}

impl __split_buffer_size_layout_04b5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_MockTraceObject { (*this).__begin_ }
}

impl __split_buffer_size_layout_c3e0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_ApiTestFuzzer { (*this).__begin_ }
}

impl __split_buffer_size_layout_0711 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DirectHandleUnchecked_FixedArray { (*this).__begin_ }
}

impl __split_buffer_size_layout_aca2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut LocalUnchecked_Object { (*this).__begin_ }
}

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut RegexParser_SymbolVectorElem { (*this).__begin_ }
}

impl __split_buffer_size_layout_0c3b {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut JoinableThread { (*this).__begin_ }
}

impl __split_buffer_size_layout_4536 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Recorder_ContextId { (*this).__begin_ }
}

impl __split_buffer_size_layout_71aa {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut DynamicScriptCompiledEvent { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut PersistentScriptData { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_8108 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const RegisterThreadedTest { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_04b5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_MockTraceObject { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_c3e0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_ApiTestFuzzer { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_0711 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut DirectHandleUnchecked_FixedArray {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __split_buffer_size_layout_aca2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut LocalUnchecked_Object { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut RegexParser_SymbolVectorElem { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_0c3b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut JoinableThread { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_4536 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Recorder_ContextId { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_71aa {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_8108 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_04b5 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_c3e0 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_0711 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_aca2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_0c3b {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_4536 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_71aa {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_DynamicScriptCompiledEvent {
        this as *mut allocator_DynamicScriptCompiledEvent
    }
}

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_PersistentScriptData {
        this as *mut allocator_PersistentScriptData
    }
}

impl __split_buffer_size_layout_8108 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_RegisterThreadedTest_ptr {
        this as *mut allocator_const_RegisterThreadedTest_ptr
    }
}

impl __split_buffer_size_layout_04b5 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_MockTraceObject {
        this as *mut allocator_unique_ptr_MockTraceObject
    }
}

impl __split_buffer_size_layout_c3e0 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_ApiTestFuzzer {
        this as *mut allocator_unique_ptr_ApiTestFuzzer
    }
}

impl __split_buffer_size_layout_0711 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_DirectHandleUnchecked_FixedArray {
        this as *mut allocator_DirectHandleUnchecked_FixedArray
    }
}

impl __split_buffer_size_layout_aca2 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_LocalUnchecked_Object {
        this as *mut allocator_LocalUnchecked_Object
    }
}

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_SymbolVectorElem {
        this as *mut allocator_SymbolVectorElem
    }
}

impl __split_buffer_size_layout_0c3b {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_JoinableThread_ptr {
        this as *mut allocator_JoinableThread_ptr
    }
}

impl __split_buffer_size_layout_4536 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ContextId { this as *mut allocator_ContextId }
}

impl __split_buffer_size_layout_71aa {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut DynamicScriptCompiledEvent) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut PersistentScriptData) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_8108 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const RegisterThreadedTest) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_04b5 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_MockTraceObject) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_c3e0 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_ApiTestFuzzer) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_0711 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut DirectHandleUnchecked_FixedArray) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_aca2 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut LocalUnchecked_Object) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut RegexParser_SymbolVectorElem) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_0c3b {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut JoinableThread) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_4536 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Recorder_ContextId) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_71aa {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut DynamicScriptCompiledEvent,
        __new_end: *mut DynamicScriptCompiledEvent,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut PersistentScriptData,
        __new_end: *mut PersistentScriptData,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_8108 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const RegisterThreadedTest,
        __new_end: *mut *const RegisterThreadedTest,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_04b5 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_MockTraceObject,
        __new_end: *mut unique_ptr_MockTraceObject,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_c3e0 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_ApiTestFuzzer,
        __new_end: *mut unique_ptr_ApiTestFuzzer,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_0711 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut DirectHandleUnchecked_FixedArray,
        __new_end: *mut DirectHandleUnchecked_FixedArray,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_aca2 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut LocalUnchecked_Object,
        __new_end: *mut LocalUnchecked_Object,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut RegexParser_SymbolVectorElem,
        __new_end: *mut RegexParser_SymbolVectorElem,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_0c3b {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut JoinableThread,
        __new_end: *mut *mut JoinableThread,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_4536 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut Recorder_ContextId,
        __new_end: *mut Recorder_ContextId,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_71aa {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut DynamicScriptCompiledEvent) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut PersistentScriptData) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_8108 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const RegisterThreadedTest) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_04b5 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_MockTraceObject) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_c3e0 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_ApiTestFuzzer) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_0711 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut DirectHandleUnchecked_FixedArray) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_aca2 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut LocalUnchecked_Object) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut RegexParser_SymbolVectorElem) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_0c3b {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut JoinableThread) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_4536 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Recorder_ContextId) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_71aa {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_8108 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_04b5 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_c3e0 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_0711 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_aca2 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_0c3b {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_4536 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_71aa {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut DynamicScriptCompiledEvent,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_DynamicScriptCompiledEvent_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut PersistentScriptData,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_PersistentScriptData_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_8108 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const RegisterThreadedTest,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_RegisterThreadedTest_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_04b5 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_MockTraceObject,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_MockTraceObject_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_c3e0 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_ApiTestFuzzer,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_ApiTestFuzzer_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_0711 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut DirectHandleUnchecked_FixedArray,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_a679(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_aca2 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut LocalUnchecked_Object,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_LocalUnchecked_Object_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut RegexParser_SymbolVectorElem,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_SymbolVectorElem_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_0c3b {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut JoinableThread,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_JoinableThread_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_4536 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Recorder_ContextId,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ContextId_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_71aa {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut DynamicScriptCompiledEvent,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut DynamicScriptCompiledEvent = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut DynamicScriptCompiledEvent = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c296(
            this as *mut allocator_DynamicScriptCompiledEvent,
            __to_address_DynamicScriptCompiledEvent(*__first),
            __to_address_DynamicScriptCompiledEvent(last),
            __to_address_DynamicScriptCompiledEvent(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ccc5 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut PersistentScriptData,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut PersistentScriptData = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut PersistentScriptData = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c3f0(
            this as *mut allocator_PersistentScriptData,
            __to_address_PersistentScriptData(*__first),
            __to_address_PersistentScriptData(last),
            __to_address_PersistentScriptData(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8108 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const RegisterThreadedTest,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const RegisterThreadedTest = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const RegisterThreadedTest = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8496(
            this as *mut allocator_const_RegisterThreadedTest_ptr,
            __to_address_const_RegisterThreadedTest_ptr(*__first),
            __to_address_const_RegisterThreadedTest_ptr(last),
            __to_address_const_RegisterThreadedTest_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_04b5 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_MockTraceObject,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_MockTraceObject = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_MockTraceObject = (*__first).add(*__n);
        __uninitialized_allocator_relocate_eb41(
            this as *mut allocator_unique_ptr_MockTraceObject,
            __to_address_unique_ptr_MockTraceObject(*__first),
            __to_address_unique_ptr_MockTraceObject(last),
            __to_address_unique_ptr_MockTraceObject(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_c3e0 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_ApiTestFuzzer,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_ApiTestFuzzer = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_ApiTestFuzzer = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8191(
            this as *mut allocator_unique_ptr_ApiTestFuzzer,
            __to_address_unique_ptr_ApiTestFuzzer(*__first),
            __to_address_unique_ptr_ApiTestFuzzer(last),
            __to_address_unique_ptr_ApiTestFuzzer(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0711 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut DirectHandleUnchecked_FixedArray,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut DirectHandleUnchecked_FixedArray = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut DirectHandleUnchecked_FixedArray = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a130(
            this as *mut allocator_DirectHandleUnchecked_FixedArray,
            __to_address_DirectHandleUnchecked_FixedArray(*__first),
            __to_address_DirectHandleUnchecked_FixedArray(last),
            __to_address_DirectHandleUnchecked_FixedArray(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_aca2 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut LocalUnchecked_Object,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut LocalUnchecked_Object = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut LocalUnchecked_Object = (*__first).add(*__n);
        __uninitialized_allocator_relocate_1c5f(
            this as *mut allocator_LocalUnchecked_Object,
            __to_address_LocalUnchecked_Object(*__first),
            __to_address_LocalUnchecked_Object(last),
            __to_address_LocalUnchecked_Object(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9ff2 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut RegexParser_SymbolVectorElem,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut RegexParser_SymbolVectorElem = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut RegexParser_SymbolVectorElem = (*__first).add(*__n);
        __uninitialized_allocator_relocate_318b(
            this as *mut allocator_SymbolVectorElem,
            __to_address_SymbolVectorElem(*__first),
            __to_address_SymbolVectorElem(last),
            __to_address_SymbolVectorElem(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0c3b {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut JoinableThread,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut JoinableThread = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut JoinableThread = (*__first).add(*__n);
        __uninitialized_allocator_relocate_9030(
            this as *mut allocator_JoinableThread_ptr,
            __to_address_JoinableThread_ptr(*__first),
            __to_address_JoinableThread_ptr(last),
            __to_address_JoinableThread_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4536 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Recorder_ContextId,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Recorder_ContextId = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Recorder_ContextId = (*__first).add(*__n);
        __uninitialized_allocator_relocate_6b0c(
            this as *mut allocator_ContextId,
            __to_address_ContextId(*__first),
            __to_address_ContextId(last),
            __to_address_ContextId(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_c29b {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut *mut AllocationProfile_Node,
        __first: *mut *mut *mut AllocationProfile_Node,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut *mut AllocationProfile_Node {
        let result = (*this).__begin_;
        let last: *mut *mut AllocationProfile_Node = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __Cr___uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_pt_ab5ea(this as *mut __Cr_allocator_Node_ptr_1afdd, __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(__pivot), __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(last), __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(Self::end(this)));
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut *mut AllocationProfile_Node = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __Cr___uninitialized_allocator_relocate_allocator_Node_ptr_Node_ptr_ptr_allocator_Node_ptr_ref_Node_ptr_ptr_Node_ptr_pt_ab5ea(this as *mut __Cr_allocator_Node_ptr_1afdd, __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(*__first), __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(__pivot), __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(new_begin));
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
// relocating its contents until it runs out of room. This characteristic sets it apart from
// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
// for implementing both `std::vector` and `std::deque`.
//
// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
// uninitialized memory and `x` denotes a valid object):
//
//     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
//      ^                  ^                                    ^                       ^
//  __front_cap_        __begin_                              __end_               __back_cap_
//
// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
//
// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
// `_Layout` allows the above pointers to be stored as different representations, such as integer
// offsets. A layout class template must provide the following interface:
//
//    template<class _Tp, class _Allocator, class _Layout>
//    class __layout {
//    protected:
//      using value_type                     = _Tp;
//      using allocator_type                 = _Allocator;
//      using __alloc_traits                 = allocator_traits<allocator_type>;
//      using reference                      = value_type&;
//      using const_reference                = const value_type&;
//      using size_type                      = typename __alloc_traits::size_type;
//      using difference_type                = typename __alloc_traits::difference_type;
//      using pointer                        = typename __alloc_traits::pointer;
//      using const_pointer                  = typename __alloc_traits::const_pointer;
//      using iterator                       = pointer;
//      using const_iterator                 = const_pointer;
//      using __sentinel_type                = /* type that represents the layout's sentinel */;
//
//    public:
//      __layout() = default;
//      explicit __layout(const allocator_type&);
//
//      pointer __front_cap();
//      const_pointer __front_cap() const;
//
//      pointer begin();
//      const_pointer begin() const;
//
//      pointer end();
//      pointer end() const;
//
//      size_type size() const;
//      bool empty() const;
//      size_type capacity() const;
//
//      allocator_type& __get_allocator();
//      allocator_type const& __get_allocator() const;
//
//      __sentinel_type __raw_sentinel() const;
//      __sentinel_type __raw_capacity() const;
//
//      void __set_data(pointer);
//      void __set_valid_range(pointer __begin, pointer __end);
//      void __set_valid_range(pointer __begin, size_type __size);
//      void __set_sentinel(pointer __end);
//      void __set_sentinel(size_type __size);
//
//      void __set_capacity(size_type __capacity);
//      void __set_capacity(pointer __capacity);
//
//      size_type __front_spare() const;
//      size_type __back_spare() const;
//
//      reference back();
//      const_reference back() const;
//
//      template<class _OtherLayout>
//      void __swap_without_allocator(_OtherLayout&);
//      void swap(__layout&);
//
//      void __reset();
//      void __copy_without_alloc(__layout const&);
//    };
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_2169 {
    pub base: __split_buffer_size_layout_71aa,
}

impl rt::Destroy for __split_buffer_2169 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_2169) { __split_buffer_2169::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_1e7e {
    pub base: __split_buffer_size_layout_ccc5,
}

impl rt::Destroy for __split_buffer_1e7e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_1e7e) { __split_buffer_1e7e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_b938 {
    pub base: __split_buffer_size_layout_8108,
}

impl rt::Destroy for __split_buffer_b938 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_b938) { __split_buffer_b938::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_6716 {
    pub base: __split_buffer_size_layout_04b5,
}

impl rt::Destroy for __split_buffer_6716 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_6716) { __split_buffer_6716::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_d084 {
    pub base: __split_buffer_size_layout_c3e0,
}

impl rt::Destroy for __split_buffer_d084 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_d084) { __split_buffer_d084::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_4450 {
    pub base: __split_buffer_size_layout_0711,
}

impl rt::Destroy for __split_buffer_4450 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_4450) { __split_buffer_4450::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_fa51 {
    pub base: __split_buffer_size_layout_aca2,
}

impl rt::Destroy for __split_buffer_fa51 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_fa51) { __split_buffer_fa51::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_SymbolVectorElem_bf79 {
    pub base: __split_buffer_size_layout_9ff2,
}

impl rt::Destroy for __split_buffer_SymbolVectorElem_bf79 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SymbolVectorElem_bf79) {
        __split_buffer_SymbolVectorElem_bf79::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_fd9b {
    pub base: __split_buffer_size_layout_0c3b,
}

impl rt::Destroy for __split_buffer_fd9b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_fd9b) { __split_buffer_fd9b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_ContextId_9cb7 {
    pub base: __split_buffer_size_layout_4536,
}

impl rt::Destroy for __split_buffer_ContextId_9cb7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ContextId_9cb7) { __split_buffer_ContextId_9cb7::dtor(this) }
}

impl __split_buffer_2169 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_71aa::begin(this as *mut __split_buffer_size_layout_71aa),
        );
    }
}

impl __split_buffer_1e7e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_ccc5::begin(this as *mut __split_buffer_size_layout_ccc5),
        );
    }
}

impl __split_buffer_b938 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_8108::begin(this as *mut __split_buffer_size_layout_8108),
        );
    }
}

impl __split_buffer_6716 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_04b5::begin(this as *mut __split_buffer_size_layout_04b5),
        );
    }
}

impl __split_buffer_d084 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_c3e0::begin(this as *mut __split_buffer_size_layout_c3e0),
        );
    }
}

impl __split_buffer_4450 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_0711::begin(this as *mut __split_buffer_size_layout_0711),
        );
    }
}

impl __split_buffer_fa51 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_aca2::begin(this as *mut __split_buffer_size_layout_aca2),
        );
    }
}

impl __split_buffer_SymbolVectorElem_bf79 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_9ff2::begin(this as *mut __split_buffer_size_layout_9ff2),
        );
    }
}

impl __split_buffer_fd9b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_0c3b::begin(this as *mut __split_buffer_size_layout_0c3b),
        );
    }
}

impl __split_buffer_ContextId_9cb7 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_4536::begin(this as *mut __split_buffer_size_layout_4536),
        );
    }
}

impl __split_buffer_2169 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut DynamicScriptCompiledEvent) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_1e7e {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut PersistentScriptData) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_b938 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const RegisterThreadedTest) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_6716 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_MockTraceObject) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_d084 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_ApiTestFuzzer) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_4450 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut DirectHandleUnchecked_FixedArray) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_fa51 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut LocalUnchecked_Object) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_SymbolVectorElem_bf79 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut RegexParser_SymbolVectorElem) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_fd9b {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut JoinableThread) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_ContextId_9cb7 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Recorder_ContextId) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Node_ptr_9a6d__ConstructTransaction {
    pub __pos_: *mut *mut AllocationProfile_Node,
    pub __end_: *mut *mut AllocationProfile_Node,
    pub __parent_: *mut __split_buffer_Node_ptr_9a6d,
}

impl rt::Destroy for __split_buffer_Node_ptr_9a6d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Node_ptr_9a6d__ConstructTransaction) {
        __split_buffer_Node_ptr_9a6d__ConstructTransaction::dtor(this)
    }
}

impl __split_buffer_Node_ptr_9a6d__ConstructTransaction {
    #[inline]
    pub unsafe fn new(
        __parent: *mut __split_buffer_Node_ptr_9a6d,
        __p: *mut *mut AllocationProfile_Node,
        __n: usize,
    ) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_c29b::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_c29b,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Node_ptr_9a6d {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_Node_ptr_ptr(
        this: *mut Self,
        mut __first: __Cr___wrap_iter_Node_ptr_ptr_5c006,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Node_ptr_9a6d__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_c29b::end(this as *mut __split_buffer_size_layout_c29b),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            __Cr_allocator_traits_allocator_Node_ptr_39c0b::construct_Node_ptr_Node_ptr_ref_0(
                *__split_buffer_size_layout_c29b::__get_allocator(this as *mut __split_buffer_size_layout_c29b),
                __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(tx.__pos_),
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __Cr___wrap_iter_Node_ptr_ptr_5c006::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_2169 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut DynamicScriptCompiledEvent,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_71aa::end(this as *mut __split_buffer_size_layout_71aa);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_6866::destroy_DynamicScriptCompiledEvent_0(
                *__split_buffer_size_layout_71aa::__get_allocator(this as *mut __split_buffer_size_layout_71aa),
                __to_address_DynamicScriptCompiledEvent(end),
            );
        }
        __split_buffer_size_layout_71aa::__set_sentinel(this as *mut __split_buffer_size_layout_71aa, end);
    }
}

impl __split_buffer_1e7e {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut PersistentScriptData, p2: false_type) {
        let mut end = __split_buffer_size_layout_ccc5::end(this as *mut __split_buffer_size_layout_ccc5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_PersistentScriptData::destroy_PersistentScriptData_0(
                *__split_buffer_size_layout_ccc5::__get_allocator(this as *mut __split_buffer_size_layout_ccc5),
                __to_address_PersistentScriptData(end),
            );
        }
        __split_buffer_size_layout_ccc5::__set_sentinel(this as *mut __split_buffer_size_layout_ccc5, end);
    }
}

impl __split_buffer_b938 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut *const RegisterThreadedTest,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_8108::end(this as *mut __split_buffer_size_layout_8108);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_8108::__set_sentinel(this as *mut __split_buffer_size_layout_8108, end);
    }
}

impl __split_buffer_6716 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_MockTraceObject,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_04b5::end(this as *mut __split_buffer_size_layout_04b5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_0d32::destroy_unique_ptr_MockTraceObject_0(
                *__split_buffer_size_layout_04b5::__get_allocator(this as *mut __split_buffer_size_layout_04b5),
                __to_address_unique_ptr_MockTraceObject(end),
            );
        }
        __split_buffer_size_layout_04b5::__set_sentinel(this as *mut __split_buffer_size_layout_04b5, end);
    }
}

impl __split_buffer_d084 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_ApiTestFuzzer,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_c3e0::end(this as *mut __split_buffer_size_layout_c3e0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_0258::destroy_unique_ptr_ApiTestFuzzer_0(
                *__split_buffer_size_layout_c3e0::__get_allocator(this as *mut __split_buffer_size_layout_c3e0),
                __to_address_unique_ptr_ApiTestFuzzer(end),
            );
        }
        __split_buffer_size_layout_c3e0::__set_sentinel(this as *mut __split_buffer_size_layout_c3e0, end);
    }
}

impl __split_buffer_4450 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut DirectHandleUnchecked_FixedArray,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_0711::end(this as *mut __split_buffer_size_layout_0711);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_0711::__set_sentinel(this as *mut __split_buffer_size_layout_0711, end);
    }
}

impl __split_buffer_fa51 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut LocalUnchecked_Object,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_aca2::end(this as *mut __split_buffer_size_layout_aca2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_aca2::__set_sentinel(this as *mut __split_buffer_size_layout_aca2, end);
    }
}

impl __split_buffer_SymbolVectorElem_bf79 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut RegexParser_SymbolVectorElem,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_9ff2::end(this as *mut __split_buffer_size_layout_9ff2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_SymbolVectorElem::destroy_SymbolVectorElem_0(
                *__split_buffer_size_layout_9ff2::__get_allocator(this as *mut __split_buffer_size_layout_9ff2),
                __to_address_SymbolVectorElem(end),
            );
        }
        __split_buffer_size_layout_9ff2::__set_sentinel(this as *mut __split_buffer_size_layout_9ff2, end);
    }
}

impl __split_buffer_fd9b {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut JoinableThread, p2: false_type) {
        let mut end = __split_buffer_size_layout_0c3b::end(this as *mut __split_buffer_size_layout_0c3b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_0c3b::__set_sentinel(this as *mut __split_buffer_size_layout_0c3b, end);
    }
}

impl __split_buffer_ContextId_9cb7 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Recorder_ContextId, p2: false_type) {
        let mut end = __split_buffer_size_layout_4536::end(this as *mut __split_buffer_size_layout_4536);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_4536::__set_sentinel(this as *mut __split_buffer_size_layout_4536, end);
    }
}

impl __split_buffer_2169 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_DynamicScriptCompiledEvent) {
        *(this as *mut __split_buffer_size_layout_71aa) = __split_buffer_size_layout_71aa::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_022e(
                __split_buffer_size_layout_71aa::__get_allocator(this as *mut __split_buffer_size_layout_71aa),
                __cap,
            );
            __split_buffer_size_layout_71aa::__set_data(this as *mut __split_buffer_size_layout_71aa, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut DynamicScriptCompiledEvent =
            __split_buffer_size_layout_71aa::__front_cap(this as *mut __split_buffer_size_layout_71aa).add(__start);
        __split_buffer_size_layout_71aa::__set_valid_range(this as *mut __split_buffer_size_layout_71aa, begin, begin);
        __split_buffer_size_layout_71aa::__set_capacity(this as *mut __split_buffer_size_layout_71aa, __cap);
    }
}

impl __split_buffer_1e7e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_PersistentScriptData) {
        *(this as *mut __split_buffer_size_layout_ccc5) = __split_buffer_size_layout_ccc5::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ad8a(
                __split_buffer_size_layout_ccc5::__get_allocator(this as *mut __split_buffer_size_layout_ccc5),
                __cap,
            );
            __split_buffer_size_layout_ccc5::__set_data(this as *mut __split_buffer_size_layout_ccc5, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut PersistentScriptData =
            __split_buffer_size_layout_ccc5::__front_cap(this as *mut __split_buffer_size_layout_ccc5).add(__start);
        __split_buffer_size_layout_ccc5::__set_valid_range(this as *mut __split_buffer_size_layout_ccc5, begin, begin);
        __split_buffer_size_layout_ccc5::__set_capacity(this as *mut __split_buffer_size_layout_ccc5, __cap);
    }
}

impl __split_buffer_b938 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_const_RegisterThreadedTest_ptr,
    ) {
        *(this as *mut __split_buffer_size_layout_8108) = __split_buffer_size_layout_8108::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b298(
                __split_buffer_size_layout_8108::__get_allocator(this as *mut __split_buffer_size_layout_8108),
                __cap,
            );
            __split_buffer_size_layout_8108::__set_data(this as *mut __split_buffer_size_layout_8108, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const RegisterThreadedTest =
            __split_buffer_size_layout_8108::__front_cap(this as *mut __split_buffer_size_layout_8108).add(__start);
        __split_buffer_size_layout_8108::__set_valid_range(this as *mut __split_buffer_size_layout_8108, begin, begin);
        __split_buffer_size_layout_8108::__set_capacity(this as *mut __split_buffer_size_layout_8108, __cap);
    }
}

impl __split_buffer_6716 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_MockTraceObject) {
        *(this as *mut __split_buffer_size_layout_04b5) = __split_buffer_size_layout_04b5::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_7473(
                __split_buffer_size_layout_04b5::__get_allocator(this as *mut __split_buffer_size_layout_04b5),
                __cap,
            );
            __split_buffer_size_layout_04b5::__set_data(this as *mut __split_buffer_size_layout_04b5, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_MockTraceObject =
            __split_buffer_size_layout_04b5::__front_cap(this as *mut __split_buffer_size_layout_04b5).add(__start);
        __split_buffer_size_layout_04b5::__set_valid_range(this as *mut __split_buffer_size_layout_04b5, begin, begin);
        __split_buffer_size_layout_04b5::__set_capacity(this as *mut __split_buffer_size_layout_04b5, __cap);
    }
}

impl __split_buffer_d084 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_ApiTestFuzzer) {
        *(this as *mut __split_buffer_size_layout_c3e0) = __split_buffer_size_layout_c3e0::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_23bb(
                __split_buffer_size_layout_c3e0::__get_allocator(this as *mut __split_buffer_size_layout_c3e0),
                __cap,
            );
            __split_buffer_size_layout_c3e0::__set_data(this as *mut __split_buffer_size_layout_c3e0, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_ApiTestFuzzer =
            __split_buffer_size_layout_c3e0::__front_cap(this as *mut __split_buffer_size_layout_c3e0).add(__start);
        __split_buffer_size_layout_c3e0::__set_valid_range(this as *mut __split_buffer_size_layout_c3e0, begin, begin);
        __split_buffer_size_layout_c3e0::__set_capacity(this as *mut __split_buffer_size_layout_c3e0, __cap);
    }
}

impl __split_buffer_4450 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_DirectHandleUnchecked_FixedArray,
    ) {
        *(this as *mut __split_buffer_size_layout_0711) = __split_buffer_size_layout_0711::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ca5b(
                __split_buffer_size_layout_0711::__get_allocator(this as *mut __split_buffer_size_layout_0711),
                __cap,
            );
            __split_buffer_size_layout_0711::__set_data(this as *mut __split_buffer_size_layout_0711, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut DirectHandleUnchecked_FixedArray =
            __split_buffer_size_layout_0711::__front_cap(this as *mut __split_buffer_size_layout_0711).add(__start);
        __split_buffer_size_layout_0711::__set_valid_range(this as *mut __split_buffer_size_layout_0711, begin, begin);
        __split_buffer_size_layout_0711::__set_capacity(this as *mut __split_buffer_size_layout_0711, __cap);
    }
}

impl __split_buffer_fa51 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_LocalUnchecked_Object) {
        *(this as *mut __split_buffer_size_layout_aca2) = __split_buffer_size_layout_aca2::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_8bcd(
                __split_buffer_size_layout_aca2::__get_allocator(this as *mut __split_buffer_size_layout_aca2),
                __cap,
            );
            __split_buffer_size_layout_aca2::__set_data(this as *mut __split_buffer_size_layout_aca2, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut LocalUnchecked_Object =
            __split_buffer_size_layout_aca2::__front_cap(this as *mut __split_buffer_size_layout_aca2).add(__start);
        __split_buffer_size_layout_aca2::__set_valid_range(this as *mut __split_buffer_size_layout_aca2, begin, begin);
        __split_buffer_size_layout_aca2::__set_capacity(this as *mut __split_buffer_size_layout_aca2, __cap);
    }
}

impl __split_buffer_SymbolVectorElem_bf79 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_SymbolVectorElem) {
        *(this as *mut __split_buffer_size_layout_9ff2) = __split_buffer_size_layout_9ff2::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_28fe(
                __split_buffer_size_layout_9ff2::__get_allocator(this as *mut __split_buffer_size_layout_9ff2),
                __cap,
            );
            __split_buffer_size_layout_9ff2::__set_data(this as *mut __split_buffer_size_layout_9ff2, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut RegexParser_SymbolVectorElem =
            __split_buffer_size_layout_9ff2::__front_cap(this as *mut __split_buffer_size_layout_9ff2).add(__start);
        __split_buffer_size_layout_9ff2::__set_valid_range(this as *mut __split_buffer_size_layout_9ff2, begin, begin);
        __split_buffer_size_layout_9ff2::__set_capacity(this as *mut __split_buffer_size_layout_9ff2, __cap);
    }
}

impl __split_buffer_fd9b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_JoinableThread_ptr) {
        *(this as *mut __split_buffer_size_layout_0c3b) = __split_buffer_size_layout_0c3b::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_99c4(
                __split_buffer_size_layout_0c3b::__get_allocator(this as *mut __split_buffer_size_layout_0c3b),
                __cap,
            );
            __split_buffer_size_layout_0c3b::__set_data(this as *mut __split_buffer_size_layout_0c3b, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut JoinableThread =
            __split_buffer_size_layout_0c3b::__front_cap(this as *mut __split_buffer_size_layout_0c3b).add(__start);
        __split_buffer_size_layout_0c3b::__set_valid_range(this as *mut __split_buffer_size_layout_0c3b, begin, begin);
        __split_buffer_size_layout_0c3b::__set_capacity(this as *mut __split_buffer_size_layout_0c3b, __cap);
    }
}

impl __split_buffer_ContextId_9cb7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ContextId) {
        *(this as *mut __split_buffer_size_layout_4536) = __split_buffer_size_layout_4536::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_fe28(
                __split_buffer_size_layout_4536::__get_allocator(this as *mut __split_buffer_size_layout_4536),
                __cap,
            );
            __split_buffer_size_layout_4536::__set_data(this as *mut __split_buffer_size_layout_4536, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Recorder_ContextId =
            __split_buffer_size_layout_4536::__front_cap(this as *mut __split_buffer_size_layout_4536).add(__start);
        __split_buffer_size_layout_4536::__set_valid_range(this as *mut __split_buffer_size_layout_4536, begin, begin);
        __split_buffer_size_layout_4536::__set_capacity(this as *mut __split_buffer_size_layout_4536, __cap);
    }
}

impl __split_buffer_2169 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_71aa::__front_cap(this as *mut __split_buffer_size_layout_71aa).is_null() {
            allocator_traits_6866::deallocate(
                __split_buffer_size_layout_71aa::__get_allocator(this as *mut __split_buffer_size_layout_71aa),
                __split_buffer_size_layout_71aa::__front_cap(this as *mut __split_buffer_size_layout_71aa),
                __split_buffer_size_layout_71aa::capacity(this as *const __split_buffer_size_layout_71aa),
            );
        }
    }
}

impl __split_buffer_1e7e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_ccc5::__front_cap(this as *mut __split_buffer_size_layout_ccc5).is_null() {
            allocator_traits_allocator_PersistentScriptData::deallocate(
                __split_buffer_size_layout_ccc5::__get_allocator(this as *mut __split_buffer_size_layout_ccc5),
                __split_buffer_size_layout_ccc5::__front_cap(this as *mut __split_buffer_size_layout_ccc5),
                __split_buffer_size_layout_ccc5::capacity(this as *const __split_buffer_size_layout_ccc5),
            );
        }
    }
}

impl __split_buffer_b938 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_8108::__front_cap(this as *mut __split_buffer_size_layout_8108).is_null() {
            allocator_traits_79f1::deallocate(
                __split_buffer_size_layout_8108::__get_allocator(this as *mut __split_buffer_size_layout_8108),
                __split_buffer_size_layout_8108::__front_cap(this as *mut __split_buffer_size_layout_8108),
                __split_buffer_size_layout_8108::capacity(this as *const __split_buffer_size_layout_8108),
            );
        }
    }
}

impl __split_buffer_6716 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_04b5::__front_cap(this as *mut __split_buffer_size_layout_04b5).is_null() {
            allocator_traits_0d32::deallocate(
                __split_buffer_size_layout_04b5::__get_allocator(this as *mut __split_buffer_size_layout_04b5),
                __split_buffer_size_layout_04b5::__front_cap(this as *mut __split_buffer_size_layout_04b5),
                __split_buffer_size_layout_04b5::capacity(this as *const __split_buffer_size_layout_04b5),
            );
        }
    }
}

impl __split_buffer_d084 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_c3e0::__front_cap(this as *mut __split_buffer_size_layout_c3e0).is_null() {
            allocator_traits_0258::deallocate(
                __split_buffer_size_layout_c3e0::__get_allocator(this as *mut __split_buffer_size_layout_c3e0),
                __split_buffer_size_layout_c3e0::__front_cap(this as *mut __split_buffer_size_layout_c3e0),
                __split_buffer_size_layout_c3e0::capacity(this as *const __split_buffer_size_layout_c3e0),
            );
        }
    }
}

impl __split_buffer_4450 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_0711::__front_cap(this as *mut __split_buffer_size_layout_0711).is_null() {
            allocator_traits_97ac::deallocate(
                __split_buffer_size_layout_0711::__get_allocator(this as *mut __split_buffer_size_layout_0711),
                __split_buffer_size_layout_0711::__front_cap(this as *mut __split_buffer_size_layout_0711),
                __split_buffer_size_layout_0711::capacity(this as *const __split_buffer_size_layout_0711),
            );
        }
    }
}

impl __split_buffer_fa51 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_aca2::__front_cap(this as *mut __split_buffer_size_layout_aca2).is_null() {
            allocator_traits_allocator_LocalUnchecked_Object::deallocate(
                __split_buffer_size_layout_aca2::__get_allocator(this as *mut __split_buffer_size_layout_aca2),
                __split_buffer_size_layout_aca2::__front_cap(this as *mut __split_buffer_size_layout_aca2),
                __split_buffer_size_layout_aca2::capacity(this as *const __split_buffer_size_layout_aca2),
            );
        }
    }
}

impl __split_buffer_SymbolVectorElem_bf79 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_9ff2::__front_cap(this as *mut __split_buffer_size_layout_9ff2).is_null() {
            allocator_traits_allocator_SymbolVectorElem::deallocate(
                __split_buffer_size_layout_9ff2::__get_allocator(this as *mut __split_buffer_size_layout_9ff2),
                __split_buffer_size_layout_9ff2::__front_cap(this as *mut __split_buffer_size_layout_9ff2),
                __split_buffer_size_layout_9ff2::capacity(this as *const __split_buffer_size_layout_9ff2),
            );
        }
    }
}

impl __split_buffer_fd9b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_0c3b::__front_cap(this as *mut __split_buffer_size_layout_0c3b).is_null() {
            allocator_traits_allocator_JoinableThread_ptr::deallocate(
                __split_buffer_size_layout_0c3b::__get_allocator(this as *mut __split_buffer_size_layout_0c3b),
                __split_buffer_size_layout_0c3b::__front_cap(this as *mut __split_buffer_size_layout_0c3b),
                __split_buffer_size_layout_0c3b::capacity(this as *const __split_buffer_size_layout_0c3b),
            );
        }
    }
}

impl __split_buffer_ContextId_9cb7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_4536::__front_cap(this as *mut __split_buffer_size_layout_4536).is_null() {
            allocator_traits_allocator_ContextId::deallocate(
                __split_buffer_size_layout_4536::__get_allocator(this as *mut __split_buffer_size_layout_4536),
                __split_buffer_size_layout_4536::__front_cap(this as *mut __split_buffer_size_layout_4536),
                __split_buffer_size_layout_4536::capacity(this as *const __split_buffer_size_layout_4536),
            );
        }
    }
}
