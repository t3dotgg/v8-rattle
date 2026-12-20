// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator.h

use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
use crate::include::v8_local_handle::LocalUnchecked_Object;
use crate::include::v8_metrics::Recorder_ContextId;
use crate::lib::__memory::allocator::allocator_usize;
use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::src::copies::lib::__memory::allocator::allocator_LocalUnchecked_Object;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_LocalUnchecked_Object;
use crate::src::copies::lib::__utility::pair::pair_u32_i32;
use crate::test_::cctest::cctest::RegisterThreadedTest;
use crate::test_::cctest::copies::lib::__hash_table::{
    __hash_node_base___hash_node_isize_void_ptr_ptr, __hash_node_isize_void_ptr,
};
use crate::test_::cctest::copies::lib::__memory::allocator_traits::{
    allocator_traits_0258, allocator_traits_0d32, allocator_traits_2295, allocator_traits_2de4, allocator_traits_33f8,
    allocator_traits_47e2, allocator_traits_5254, allocator_traits_5296, allocator_traits_5f22, allocator_traits_6125,
    allocator_traits_6389, allocator_traits_6866, allocator_traits_79f1, allocator_traits_97ac,
    allocator_traits_allocator_ContextId, allocator_traits_allocator_JoinableThread_ptr,
    allocator_traits_allocator_PersistentScriptData, allocator_traits_allocator_ScriptData,
    allocator_traits_allocator_ScriptIdAndContext, allocator_traits_allocator_SymbolVectorElem,
    allocator_traits_allocator_pair_u32_i32, allocator_traits_b0ba, allocator_traits_d444, allocator_traits_f14f,
    allocator_traits_fffc,
};
use crate::test_::cctest::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_DummyAllocator_319b, __shared_ptr_emplace_MetricsRecorder_fc58,
    __shared_ptr_emplace_NullptrAllocator_99a0, __shared_ptr_emplace_Resolver_allocator_Resolver,
    __shared_ptr_emplace_e341, __shared_ptr_emplace_usize_allocator_usize, __shared_ptr_pointer_20c1,
    __shared_ptr_pointer_BackingStore_ptr_55d8, __shared_ptr_pointer_e4e3,
};
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::test_::cctest::copies::lib::__new::allocate::{
    __libcpp_allocate_007c, __libcpp_allocate_1e84, __libcpp_allocate_258d, __libcpp_allocate_2780,
    __libcpp_allocate_2ff9, __libcpp_allocate_4995, __libcpp_allocate_591a, __libcpp_allocate_6c35,
    __libcpp_allocate_7f69, __libcpp_allocate_815a, __libcpp_allocate_9cb8, __libcpp_allocate_ContextId,
    __libcpp_allocate_DirectHandleUnchecked_FixedArray, __libcpp_allocate_DynamicScriptCompiledEvent,
    __libcpp_allocate_JoinableThread_ptr, __libcpp_allocate_LocalUnchecked_Object,
    __libcpp_allocate_PersistentScriptData, __libcpp_allocate_ScriptData, __libcpp_allocate_ScriptIdAndContext,
    __libcpp_allocate_SymbolVectorElem, __libcpp_allocate___hash_node_isize_void_ptr,
    __libcpp_allocate_const_RegisterThreadedTest_ptr, __libcpp_allocate_e8ee, __libcpp_allocate_pair_u32_i32,
    __libcpp_allocate_unique_ptr_ApiTestFuzzer, __libcpp_allocate_unique_ptr_MockTraceObject, __libcpp_deallocate_0c55,
    __libcpp_deallocate_0f19, __libcpp_deallocate_4183, __libcpp_deallocate_552e, __libcpp_deallocate_795c,
    __libcpp_deallocate_96e1, __libcpp_deallocate_ContextId, __libcpp_deallocate_DirectHandleUnchecked_FixedArray,
    __libcpp_deallocate_DynamicScriptCompiledEvent, __libcpp_deallocate_JoinableThread_ptr,
    __libcpp_deallocate_PersistentScriptData, __libcpp_deallocate_ScriptData, __libcpp_deallocate_ScriptIdAndContext,
    __libcpp_deallocate_SymbolVectorElem, __libcpp_deallocate___hash_node_isize_void_ptr, __libcpp_deallocate_ae53,
    __libcpp_deallocate_bab7, __libcpp_deallocate_cb1c, __libcpp_deallocate_cec7,
    __libcpp_deallocate_const_RegisterThreadedTest_ptr, __libcpp_deallocate_d2e5, __libcpp_deallocate_d9fe,
    __libcpp_deallocate_da97, __libcpp_deallocate_e14f, __libcpp_deallocate_f70a, __libcpp_deallocate_pair_u32_i32,
    __libcpp_deallocate_unique_ptr_ApiTestFuzzer, __libcpp_deallocate_unique_ptr_MockTraceObject,
};
use crate::test_::cctest::copies::lib::__tree::{
    __tree_node_0b6a, __tree_node_5fd7, __tree_node_98ed, __tree_node___value_type_i32_usize_void_ptr,
};
use crate::test_::cctest::copies::src::handles::handles::DirectHandleUnchecked_FixedArray;
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_def3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MetricsRecorder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CustomInSandboxAllocator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DummyAllocator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DynamicScriptCompiledEvent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NullptrAllocator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PersistentScriptData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Resolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_RegisterThreadedTest_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_isize_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_843a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7ea1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b803 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cd3f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3a3d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_62a5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_db56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1217 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9cf5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_52c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9af6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9c56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0ea3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ba38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_u32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_MockTraceObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_ApiTestFuzzer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BackingStore {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ScriptData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ScriptIdAndContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SymbolVectorElem {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_MockTaskRunner_d9ddb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_JoinableThread_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_MockTaskRunner_7db93 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ContextId {
    pub _empty: u8,
}

impl allocator_7ea1 {
    #[inline]
    pub unsafe fn new_MetricsRecorder(p1: allocator_MetricsRecorder) -> Self { Self { _empty: 0 } }
}

impl allocator_b803 {
    #[inline]
    pub unsafe fn new_CustomInSandboxAllocator(p1: allocator_CustomInSandboxAllocator) -> Self { Self { _empty: 0 } }
}

impl allocator_cd3f {
    #[inline]
    pub unsafe fn new_DummyAllocator(p1: allocator_DummyAllocator) -> Self { Self { _empty: 0 } }
}

impl allocator_3a3d {
    #[inline]
    pub unsafe fn new_NullptrAllocator(p1: allocator_NullptrAllocator) -> Self { Self { _empty: 0 } }
}

impl allocator_62a5 {
    #[inline]
    pub unsafe fn new_Resolver(p1: allocator_Resolver) -> Self { Self { _empty: 0 } }
}

impl allocator_db56 {
    #[inline]
    pub unsafe fn new_usize(p1: allocator_usize) -> Self { Self { _empty: 0 } }
}

impl allocator_1217 {
    #[inline]
    pub unsafe fn new_BackingStore(p1: allocator_BackingStore) -> Self { Self { _empty: 0 } }
}

impl allocator_9cf5 {
    #[inline]
    pub unsafe fn new_MockTaskRunner(p1: __Cr_allocator_MockTaskRunner_d9ddb) -> Self { Self { _empty: 0 } }
}

impl allocator_52c1 {
    #[inline]
    pub unsafe fn new_MockTaskRunner(p1: __Cr_allocator_MockTaskRunner_7db93) -> Self { Self { _empty: 0 } }
}

impl allocator_def3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DefineNamedOwnICInterceptorConfig {
        if __n > allocator_traits_b0ba::max_size_de5c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e8ee(__n, align_of::<DefineNamedOwnICInterceptorConfig>())
    }
}

impl allocator_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DynamicScriptCompiledEvent {
        if __n > allocator_traits_6866::max_size_ea0b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DynamicScriptCompiledEvent(__n, align_of::<DynamicScriptCompiledEvent>())
    }
}

impl allocator_PersistentScriptData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut PersistentScriptData {
        if __n > allocator_traits_allocator_PersistentScriptData::max_size_allocator_PersistentScriptData_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_PersistentScriptData(__n, align_of::<PersistentScriptData>())
    }
}

impl allocator_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const RegisterThreadedTest {
        if __n > allocator_traits_79f1::max_size_70f6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_RegisterThreadedTest_ptr(__n, align_of::<*const RegisterThreadedTest>())
    }
}

impl allocator___hash_node_isize_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_isize_void_ptr {
        if __n > allocator_traits_2de4::max_size_0479(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_isize_void_ptr(__n, align_of::<__hash_node_isize_void_ptr>())
    }
}

impl allocator_843a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr {
        if __n > allocator_traits_f14f::max_size_e273(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1e84(__n, align_of::<*mut __hash_node_base___hash_node_isize_void_ptr_ptr>())
    }
}

impl allocator_7ea1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_MetricsRecorder_fc58 {
        if __n > allocator_traits_6125::max_size_7be3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7f69(__n, align_of::<__shared_ptr_emplace_MetricsRecorder_fc58>())
    }
}

impl allocator_b803 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_e341 {
        if __n > allocator_traits_d444::max_size_f9e8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9cb8(__n, align_of::<__shared_ptr_emplace_e341>())
    }
}

impl allocator_cd3f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_DummyAllocator_319b {
        if __n > allocator_traits_6389::max_size_2bca(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_815a(__n, align_of::<__shared_ptr_emplace_DummyAllocator_319b>())
    }
}

impl allocator_3a3d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_NullptrAllocator_99a0 {
        if __n > allocator_traits_5254::max_size_758e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_591a(__n, align_of::<__shared_ptr_emplace_NullptrAllocator_99a0>())
    }
}

impl allocator_62a5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver {
        if __n > allocator_traits_5296::max_size_af79(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4995(__n, align_of::<__shared_ptr_emplace_Resolver_allocator_Resolver>())
    }
}

impl allocator_db56 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_usize_allocator_usize {
        if __n > allocator_traits_47e2::max_size_c5a7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2ff9(__n, align_of::<__shared_ptr_emplace_usize_allocator_usize>())
    }
}

impl allocator_9af6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_5fd7 {
        if __n > allocator_traits_fffc::max_size_bffb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_007c(__n, align_of::<__tree_node_5fd7>())
    }
}

impl allocator_9c56 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_i32_usize_void_ptr {
        if __n > allocator_traits_33f8::max_size_3216(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2780(__n, align_of::<__tree_node___value_type_i32_usize_void_ptr>())
    }
}

impl allocator_0ea3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_0b6a {
        if __n > allocator_traits_5f22::max_size_690f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_258d(__n, align_of::<__tree_node_0b6a>())
    }
}

impl allocator_ba38 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_98ed {
        if __n > allocator_traits_2295::max_size_243a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6c35(__n, align_of::<__tree_node_98ed>())
    }
}

impl allocator_pair_u32_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_u32_i32 {
        if __n > allocator_traits_allocator_pair_u32_i32::max_size_allocator_pair_u32_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_u32_i32(__n, align_of::<pair_u32_i32>())
    }
}

impl allocator_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_MockTraceObject {
        if __n > allocator_traits_0d32::max_size_3dc9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_MockTraceObject(__n, align_of::<unique_ptr_MockTraceObject>())
    }
}

impl allocator_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_ApiTestFuzzer {
        if __n > allocator_traits_0258::max_size_d228(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_ApiTestFuzzer(__n, align_of::<unique_ptr_ApiTestFuzzer>())
    }
}

impl allocator_ScriptData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut StackTrace_ScriptData {
        if __n > allocator_traits_allocator_ScriptData::max_size_allocator_ScriptData_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ScriptData(__n, align_of::<StackTrace_ScriptData>())
    }
}

impl allocator_ScriptIdAndContext {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut StackTrace_ScriptIdAndContext {
        if __n > allocator_traits_allocator_ScriptIdAndContext::max_size_allocator_ScriptIdAndContext_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ScriptIdAndContext(__n, align_of::<StackTrace_ScriptIdAndContext>())
    }
}

impl allocator_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_FixedArray {
        if __n > allocator_traits_97ac::max_size_43e2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_FixedArray(__n, align_of::<DirectHandleUnchecked_FixedArray>())
    }
}

impl allocator_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LocalUnchecked_Object {
        if __n > allocator_traits_allocator_LocalUnchecked_Object::max_size_1eab(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_LocalUnchecked_Object(__n, align_of::<LocalUnchecked_Object>())
    }
}

impl allocator_SymbolVectorElem {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut RegexParser_SymbolVectorElem {
        if __n > allocator_traits_allocator_SymbolVectorElem::max_size_allocator_SymbolVectorElem_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SymbolVectorElem(__n, align_of::<RegexParser_SymbolVectorElem>())
    }
}

impl allocator_JoinableThread_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut JoinableThread {
        if __n > allocator_traits_allocator_JoinableThread_ptr::max_size_allocator_JoinableThread_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_JoinableThread_ptr(__n, align_of::<*mut JoinableThread>())
    }
}

impl allocator_ContextId {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Recorder_ContextId {
        if __n > allocator_traits_allocator_ContextId::max_size_allocator_ContextId_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ContextId(__n, align_of::<Recorder_ContextId>())
    }
}

impl allocator_def3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DefineNamedOwnICInterceptorConfig, __n: usize) {
        __libcpp_deallocate_ae53(__p, __n, align_of::<DefineNamedOwnICInterceptorConfig>());
    }
}

impl allocator_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DynamicScriptCompiledEvent, __n: usize) {
        __libcpp_deallocate_DynamicScriptCompiledEvent(__p, __n, align_of::<DynamicScriptCompiledEvent>());
    }
}

impl allocator_PersistentScriptData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut PersistentScriptData, __n: usize) {
        __libcpp_deallocate_PersistentScriptData(__p, __n, align_of::<PersistentScriptData>());
    }
}

impl allocator_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const RegisterThreadedTest, __n: usize) {
        __libcpp_deallocate_const_RegisterThreadedTest_ptr(__p, __n, align_of::<*const RegisterThreadedTest>());
    }
}

impl allocator___hash_node_isize_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_isize_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_isize_void_ptr(__p, __n, align_of::<__hash_node_isize_void_ptr>());
    }
}

impl allocator_843a {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate_f70a(__p, __n, align_of::<*mut __hash_node_base___hash_node_isize_void_ptr_ptr>());
    }
}

impl allocator_7ea1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_MetricsRecorder_fc58, __n: usize) {
        __libcpp_deallocate_0f19(__p, __n, align_of::<__shared_ptr_emplace_MetricsRecorder_fc58>());
    }
}

impl allocator_b803 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_e341, __n: usize) {
        __libcpp_deallocate_0c55(__p, __n, align_of::<__shared_ptr_emplace_e341>());
    }
}

impl allocator_cd3f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_DummyAllocator_319b, __n: usize) {
        __libcpp_deallocate_cec7(__p, __n, align_of::<__shared_ptr_emplace_DummyAllocator_319b>());
    }
}

impl allocator_3a3d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_NullptrAllocator_99a0, __n: usize) {
        __libcpp_deallocate_e14f(__p, __n, align_of::<__shared_ptr_emplace_NullptrAllocator_99a0>());
    }
}

impl allocator_62a5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_Resolver_allocator_Resolver, __n: usize) {
        __libcpp_deallocate_d2e5(__p, __n, align_of::<__shared_ptr_emplace_Resolver_allocator_Resolver>());
    }
}

impl allocator_db56 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_usize_allocator_usize, __n: usize) {
        __libcpp_deallocate_cb1c(__p, __n, align_of::<__shared_ptr_emplace_usize_allocator_usize>());
    }
}

impl allocator_1217 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_BackingStore_ptr_55d8, __n: usize) {
        __libcpp_deallocate_4183(__p, __n, align_of::<__shared_ptr_pointer_BackingStore_ptr_55d8>());
    }
}

impl allocator_9cf5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_20c1, __n: usize) {
        __libcpp_deallocate_da97(__p, __n, align_of::<__shared_ptr_pointer_20c1>());
    }
}

impl allocator_52c1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_e4e3, __n: usize) {
        __libcpp_deallocate_795c(__p, __n, align_of::<__shared_ptr_pointer_e4e3>());
    }
}

impl allocator_9af6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_5fd7, __n: usize) {
        __libcpp_deallocate_d9fe(__p, __n, align_of::<__tree_node_5fd7>());
    }
}

impl allocator_9c56 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_i32_usize_void_ptr, __n: usize) {
        __libcpp_deallocate_96e1(__p, __n, align_of::<__tree_node___value_type_i32_usize_void_ptr>());
    }
}

impl allocator_0ea3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_0b6a, __n: usize) {
        __libcpp_deallocate_552e(__p, __n, align_of::<__tree_node_0b6a>());
    }
}

impl allocator_ba38 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_98ed, __n: usize) {
        __libcpp_deallocate_bab7(__p, __n, align_of::<__tree_node_98ed>());
    }
}

impl allocator_pair_u32_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_u32_i32, __n: usize) {
        __libcpp_deallocate_pair_u32_i32(__p, __n, align_of::<pair_u32_i32>());
    }
}

impl allocator_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_MockTraceObject, __n: usize) {
        __libcpp_deallocate_unique_ptr_MockTraceObject(__p, __n, align_of::<unique_ptr_MockTraceObject>());
    }
}

impl allocator_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_ApiTestFuzzer, __n: usize) {
        __libcpp_deallocate_unique_ptr_ApiTestFuzzer(__p, __n, align_of::<unique_ptr_ApiTestFuzzer>());
    }
}

impl allocator_ScriptData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut StackTrace_ScriptData, __n: usize) {
        __libcpp_deallocate_ScriptData(__p, __n, align_of::<StackTrace_ScriptData>());
    }
}

impl allocator_ScriptIdAndContext {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut StackTrace_ScriptIdAndContext, __n: usize) {
        __libcpp_deallocate_ScriptIdAndContext(__p, __n, align_of::<StackTrace_ScriptIdAndContext>());
    }
}

impl allocator_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_FixedArray, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_FixedArray(__p, __n, align_of::<DirectHandleUnchecked_FixedArray>());
    }
}

impl allocator_SymbolVectorElem {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut RegexParser_SymbolVectorElem, __n: usize) {
        __libcpp_deallocate_SymbolVectorElem(__p, __n, align_of::<RegexParser_SymbolVectorElem>());
    }
}

impl allocator_JoinableThread_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut JoinableThread, __n: usize) {
        __libcpp_deallocate_JoinableThread_ptr(__p, __n, align_of::<*mut JoinableThread>());
    }
}

impl allocator_ContextId {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Recorder_ContextId, __n: usize) {
        __libcpp_deallocate_ContextId(__p, __n, align_of::<Recorder_ContextId>());
    }
}
