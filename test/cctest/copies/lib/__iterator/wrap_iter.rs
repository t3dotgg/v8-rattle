// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::include::v8_local_handle::LocalUnchecked_Object;
use crate::include::v8_metrics::Recorder_ContextId;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_Node_ptr_ptr_5c006, __Cr___wrap_iter_const_Node_ptr_ptr_e16e5,
    __wrap_iter_LocalUnchecked_Object_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::__Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b;
use crate::src::copies::lib::__utility::pair::pair_u32_i32;
use crate::src::profiler::heap_snapshot_generator::EntrySourceLocation;
use crate::src::profiler::profile_generator::ProfileNode;
use crate::test_::cctest::cctest::RegisterThreadedTest;
use crate::test_::cctest::copies::lib::__memory::pointer_traits::__to_address_SymbolVectorElem;
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::test_::cctest::copies::src::handles::handles::DirectHandleUnchecked_FixedArray;
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_39cc {
    pub __i_: *mut DefineNamedOwnICInterceptorConfig,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DynamicScriptCompiledEvent_ptr {
    pub __i_: *mut DynamicScriptCompiledEvent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_PersistentScriptData_ptr {
    pub __i_: *mut PersistentScriptData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_RegisterThreadedTest_ptr_ptr {
    pub __i_: *mut *const RegisterThreadedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_u32_i32_ptr {
    pub __i_: *const pair_u32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_EntrySourceLocation_ptr {
    pub __i_: *const EntrySourceLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_MockTraceObject_ptr {
    pub __i_: *mut unique_ptr_MockTraceObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_ApiTestFuzzer_ptr {
    pub __i_: *mut unique_ptr_ApiTestFuzzer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_2bec {
    pub __i_: *mut DirectHandleUnchecked_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ProfileNode_ptr_ptr {
    pub __i_: *const *mut ProfileNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SymbolVectorElem_ptr {
    pub __i_: *mut RegexParser_SymbolVectorElem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_JoinableThread_ptr_ptr {
    pub __i_: *mut *mut JoinableThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_JoinableThread_ptr_ptr {
    pub __i_: *const *mut JoinableThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ContextId_ptr {
    pub __i_: *mut Recorder_ContextId,
}

impl __Cr___wrap_iter_const_Node_ptr_ptr_e16e5 {
    #[inline]
    pub unsafe fn new_Node_ptr_ptr_0(__u: __Cr___wrap_iter_Node_ptr_ptr_5c006) -> Self { Self { __i_: __u.__i_ } }
}

impl __Cr___wrap_iter_Node_ptr_ptr_5c006 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut AllocationProfile_Node { self.__i_ }
}

impl __wrap_iter_const_ProfileNode_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut ProfileNode { self.__i_ }
}

impl __wrap_iter_SymbolVectorElem_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut RegexParser_SymbolVectorElem { self.__i_ }
}

impl __Cr___wrap_iter_Node_ptr_ptr_5c006 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut AllocationProfile_Node {
        __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(self.__i_)
    }
}

impl __wrap_iter_SymbolVectorElem_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut RegexParser_SymbolVectorElem { __to_address_SymbolVectorElem(self.__i_) }
}

impl __Cr___wrap_iter_Node_ptr_ptr_5c006 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_ProfileNode_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_SymbolVectorElem_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __Cr___wrap_iter_Node_ptr_ptr_5c006 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_DynamicScriptCompiledEvent_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DynamicScriptCompiledEvent { self.__i_.offset(__n) }
}

impl __wrap_iter_PersistentScriptData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut PersistentScriptData { self.__i_.offset(__n) }
}

impl __wrap_iter_RegisterThreadedTest_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const RegisterThreadedTest { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_MockTraceObject_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_MockTraceObject { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_ApiTestFuzzer_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_ApiTestFuzzer { self.__i_.offset(__n) }
}

impl __wrap_iter_2bec {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DirectHandleUnchecked_FixedArray { self.__i_.offset(__n) }
}

impl __wrap_iter_LocalUnchecked_Object_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut LocalUnchecked_Object { self.__i_.offset(__n) }
}

impl __wrap_iter_const_ProfileNode_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const *mut ProfileNode { self.__i_.offset(__n) }
}

impl __wrap_iter_SymbolVectorElem_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut RegexParser_SymbolVectorElem { self.__i_.offset(__n) }
}

impl __wrap_iter_JoinableThread_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut JoinableThread { self.__i_.offset(__n) }
}

impl __wrap_iter_ContextId_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Recorder_ContextId { self.__i_.offset(__n) }
}

impl __wrap_iter_39cc {
    #[inline]
    pub unsafe fn new(__x: *mut DefineNamedOwnICInterceptorConfig) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DynamicScriptCompiledEvent_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DynamicScriptCompiledEvent) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_PersistentScriptData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PersistentScriptData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_RegisterThreadedTest_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const RegisterThreadedTest) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_u32_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_u32_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_EntrySourceLocation_ptr {
    #[inline]
    pub unsafe fn new(__x: *const EntrySourceLocation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_MockTraceObject_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_MockTraceObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_ApiTestFuzzer_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_ApiTestFuzzer) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_2bec {
    #[inline]
    pub unsafe fn new(__x: *mut DirectHandleUnchecked_FixedArray) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ProfileNode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut ProfileNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SymbolVectorElem_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut RegexParser_SymbolVectorElem) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_JoinableThread_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut JoinableThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_JoinableThread_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut JoinableThread) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ContextId_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Recorder_ContextId) -> Self { Self { __i_: __x } }
}

#[inline]
pub unsafe fn op_eq(p1: __wrap_iter_SymbolVectorElem_ptr, p2: __wrap_iter_SymbolVectorElem_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_ProfileNode_ptr_ptr_ref(
    p1: __wrap_iter_const_ProfileNode_ptr_ptr,
    p2: __wrap_iter_const_ProfileNode_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_sub_Node_ptr_ptr___wrap_iter_const_Node_ptr_ptr_ref(
    __x: __Cr___wrap_iter_const_Node_ptr_ptr_e16e5,
    __y: __Cr___wrap_iter_Node_ptr_ptr_5c006,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Node_ptr_ptr(
    __x: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __y: __Cr___wrap_iter_Node_ptr_ptr_5c006,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}
