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
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, BackingStore};
use crate::include::v8_extension::Extension;
use crate::include::v8_metrics::{Recorder_ContextId, WasmModuleDecoded};
use crate::include::v8_platform::Platform;
use crate::include::v8_profiler::{
    AllocationProfile, CpuProfileNode_LineTick, DiscardedSamplesDelegate, EmbedderGraph_Node,
};
use crate::include::v8_wasm::WasmStreaming;
use crate::lib::__memory::unique_ptr::__unique_ptr_array_bounds_stateless;
use crate::lib::__utility::private_constructor_tag::__private_constructor_tag;
use crate::lib::string::string;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_LineTick;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_BackingStore_0847e, __Cr_unique_ptr_Platform_41566, default_delete_DelayedEventBase,
    default_delete_DiscardedSamplesDelegate, default_delete_Extension, default_delete_Node,
    unique_ptr_AllocationProfile, unique_ptr_Allocator, unique_ptr_CpuProfiler, unique_ptr_DelayedEventBase,
    unique_ptr_DiscardedSamplesDelegate, unique_ptr_Extension, unique_ptr_Node, unique_ptr_ProfilerEventsProcessor,
    unique_ptr_Sampler, unique_ptr_SourcePositionTable, unique_ptr_WasmStreaming,
};
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::metrics::Recorder_DelayedEventBase;
use crate::src::profiler::cpu_profiler::{CpuProfiler, ProfilerEventsProcessor};
use crate::src::profiler::profile_generator::SourcePositionTable;
use crate::test_::cctest::cctest::{
    ApiTestFuzzer, ApiTestFuzzer_vtable, InitializedHandleScopeImpl, TestPlatform, TestPlatform_vtable,
};
use crate::test_::cctest::copies::lib::__hash_table::{
    __bucket_list_deallocator_1b41, __bucket_list_deallocator_85a1, __hash_node_base___hash_node_isize_void_ptr_ptr,
    __hash_node_base_fbd4, __hash_node_destructor_2ef3, __hash_node_isize_void_ptr,
};
use crate::test_::cctest::copies::lib::__memory::pointer_traits::__to_address_3da3;
use crate::test_::cctest::copies::lib::__tree::{
    __tree_node_0b6a, __tree_node_5fd7, __tree_node_98ed, __tree_node___value_type_i32_usize_void_ptr,
    __tree_node_destructor_1114, __tree_node_destructor_378b, __tree_node_destructor_b7f3, __tree_node_destructor_ed2d,
};
use crate::test_::cctest::copies::src::logging::metrics::{
    Recorder_DelayedEvent_WasmModuleDecoded, Recorder_DelayedEvent_WasmModuleDecoded_vtable,
};
use crate::test_::cctest::heap::heap_utils::{MockTaskRunner, MockTaskRunner_vtable};
use crate::test_::cctest::print_extension::{PrintExtension, PrintExtension_vtable};
use crate::test_::cctest::profiler_extension::{ProfilerExtension, ProfilerExtension_vtable};
use crate::test_::cctest::test_api::{
    FunctionExtension, FunctionExtension_vtable, MockPlatform, MockPlatform_vtable, NativeFunctionExtension,
    NativeFunctionExtension_vtable,
};
use crate::test_::cctest::test_heap_profiler::{
    EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode,
    EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode_vtable,
    EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode,
    EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode_vtable, EmbedderGraphBuilder_Group,
    EmbedderGraphBuilder_Group_vtable, TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData,
};
use crate::test_::cctest::test_lockers::{
    KangarooThread, KangarooThread_vtable, LockIsolateAndCalculateFibSharedContextThread,
    LockIsolateAndCalculateFibSharedContextThread_vtable,
};
use crate::test_::cctest::test_profile_generator::{
    DiscardedSamplesDelegateImpl, DiscardedSamplesDelegateImpl_vtable, MockPlatform_MockTaskRunner,
    MockPlatform_MockTaskRunner_vtable,
};
use crate::test_::cctest::test_trace_event::{MockTraceObject, MockTracingPlatform, MockTracingPlatform_vtable};
use crate::test_::common::streaming_helper::TestSourceStream;
use crate::test_::shared::copies::lib::__memory::unique_ptr::{default_delete_BackingStore, unique_ptr_TestSourceStream};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Group {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_RegularNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_RootNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_default_delete_MockPlatform_78c07 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_MockTraceObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_MockTracingPlatform {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ApiTestFuzzer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_FunctionExtension {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_InitializedHandleScopeImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_NativeFunctionExtension {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TestPlatform {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_WeakData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_WasmStreaming {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_PrintExtension {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ProfilerExtension {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_default_delete_MockTaskRunner_98a9b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DelayedEvent_WasmModuleDecoded {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_KangarooThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_bc87 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DiscardedSamplesDelegateImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_default_delete_MockTaskRunner_541c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_default_delete_MockPlatform_c8b0c {
    pub _empty: u8,
}

impl default_delete_TestPlatform {
    #[inline]
    pub unsafe fn __Cr_new_MockPlatform_0_default_delete_MockPlatform_ref_71_6ca50(
        p1: __Cr_default_delete_MockPlatform_78c07,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_MockTracingPlatform_0(p1: default_delete_MockTracingPlatform) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn __Cr_new_MockPlatform_0_default_delete_MockPlatform_ref_71_01ab7(
        p1: __Cr_default_delete_MockPlatform_c8b0c,
    ) -> Self {
        Self { _empty: 0 }
    }
}

impl default_delete_DiscardedSamplesDelegate {
    #[inline]
    pub unsafe fn new_DiscardedSamplesDelegateImpl_0(p1: default_delete_DiscardedSamplesDelegateImpl) -> Self {
        Self { _empty: 0 }
    }
}

impl default_delete_Node {
    #[inline]
    pub unsafe fn new_Group_0(p1: default_delete_Group) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_RegularNode_0(p1: default_delete_RegularNode) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_RootNode_0(p1: default_delete_RootNode) -> Self { Self { _empty: 0 } }
}

impl default_delete_Extension {
    #[inline]
    pub unsafe fn new_FunctionExtension_0(p1: default_delete_FunctionExtension) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_NativeFunctionExtension_0(p1: default_delete_NativeFunctionExtension) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn __Cr_new_PrintExtension_0_default_delete_PrintExtension_ref_71_7e76c(
        p1: default_delete_PrintExtension,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_ProfilerExtension_0(p1: default_delete_ProfilerExtension) -> Self { Self { _empty: 0 } }
}

impl default_delete_DelayedEventBase {
    #[inline]
    pub unsafe fn new_DelayedEvent_WasmModuleDecoded_0(p1: default_delete_DelayedEvent_WasmModuleDecoded) -> Self {
        Self { _empty: 0 }
    }
}

impl default_delete_Group {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut EmbedderGraphBuilder_Group) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmbedderGraphBuilder_Group_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_RegularNode {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode_vtable)).delete)(
                __ptr,
            );
        }
    }
}

impl default_delete_RootNode {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_MockPlatform_78c07 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut MockPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MockPlatform_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_MockTraceObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut MockTraceObject) {
        if !__ptr.is_null() {
            MockTraceObject::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_MockTracingPlatform {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut MockTracingPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MockTracingPlatform_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ApiTestFuzzer {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ApiTestFuzzer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ApiTestFuzzer_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_FunctionExtension {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FunctionExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionExtension_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_InitializedHandleScopeImpl {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut InitializedHandleScopeImpl) {
        if !__ptr.is_null() {
            InitializedHandleScopeImpl::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_NativeFunctionExtension {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut NativeFunctionExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NativeFunctionExtension_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TestPlatform {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestPlatform_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_WeakData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData) {
        if !__ptr.is_null() {
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_WasmStreaming {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut WasmStreaming) {
        if !__ptr.is_null() {
            WasmStreaming::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_PrintExtension {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut PrintExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PrintExtension_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ProfilerExtension {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ProfilerExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfilerExtension_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_MockTaskRunner_98a9b {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut MockTaskRunner) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MockTaskRunner_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_DelayedEvent_WasmModuleDecoded {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Recorder_DelayedEvent_WasmModuleDecoded) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Recorder_DelayedEvent_WasmModuleDecoded_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_KangarooThread {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut KangarooThread) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const KangarooThread_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_bc87 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut LockIsolateAndCalculateFibSharedContextThread) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LockIsolateAndCalculateFibSharedContextThread_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_DiscardedSamplesDelegateImpl {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut DiscardedSamplesDelegateImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DiscardedSamplesDelegateImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_MockTaskRunner_541c0 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut MockPlatform_MockTaskRunner) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MockPlatform_MockTaskRunner_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_MockPlatform_c8b0c {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut crate::test_::cctest::test_profile_generator::MockPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::test_::cctest::test_profile_generator::MockPlatform_vtable)).delete)(
                __ptr,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_usize_array {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_LineTick_array {
    pub _empty: u8,
}

impl default_delete_usize_array {
    #[inline]
    pub unsafe fn call_usize_0(self, __ptr: *mut usize) {
        if !__ptr.is_null() {
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_LineTick_array {
    #[inline]
    pub unsafe fn call_LineTick_0(self, __ptr: *mut CpuProfileNode_LineTick) {
        if !__ptr.is_null() {
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Group {
    pub __ptr_: *mut EmbedderGraphBuilder_Group,
}

impl rt::Destroy for unique_ptr_Group {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Group) { unique_ptr_Group::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_RegularNode {
    pub __ptr_: *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode,
}

impl rt::Destroy for unique_ptr_RegularNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RegularNode) { unique_ptr_RegularNode::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_RootNode {
    pub __ptr_: *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode,
}

impl rt::Destroy for unique_ptr_RootNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RootNode) { unique_ptr_RootNode::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unique_ptr_MockPlatform_759ea {
    pub __ptr_: *mut MockPlatform,
}

impl rt::Destroy for __Cr_unique_ptr_MockPlatform_759ea {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_MockPlatform_759ea) { __Cr_unique_ptr_MockPlatform_759ea::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_MockTraceObject {
    pub __ptr_: *mut MockTraceObject,
}

impl rt::Destroy for unique_ptr_MockTraceObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MockTraceObject) { unique_ptr_MockTraceObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_MockTracingPlatform {
    pub __ptr_: *mut MockTracingPlatform,
}

impl rt::Destroy for unique_ptr_MockTracingPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MockTracingPlatform) { unique_ptr_MockTracingPlatform::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ApiTestFuzzer {
    pub __ptr_: *mut ApiTestFuzzer,
}

impl rt::Destroy for unique_ptr_ApiTestFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ApiTestFuzzer) { unique_ptr_ApiTestFuzzer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_FunctionExtension {
    pub __ptr_: *mut FunctionExtension,
}

impl rt::Destroy for unique_ptr_FunctionExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FunctionExtension) { unique_ptr_FunctionExtension::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_InitializedHandleScopeImpl {
    pub __ptr_: *mut InitializedHandleScopeImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_NativeFunctionExtension {
    pub __ptr_: *mut NativeFunctionExtension,
}

impl rt::Destroy for unique_ptr_NativeFunctionExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NativeFunctionExtension) { unique_ptr_NativeFunctionExtension::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TestPlatform {
    pub __ptr_: *mut TestPlatform,
}

impl rt::Destroy for unique_ptr_TestPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TestPlatform) { unique_ptr_TestPlatform::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_WeakData {
    pub __ptr_: *mut TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData,
}

impl rt::Destroy for unique_ptr_WeakData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WeakData) { unique_ptr_WeakData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_07b3 {
    pub __ptr_: *mut __hash_node_isize_void_ptr,
    pub __deleter_: __hash_node_destructor_2ef3,
}

impl rt::Destroy for unique_ptr_07b3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_07b3) { unique_ptr_07b3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_aa5e {
    pub __ptr_: *mut __tree_node_5fd7,
    pub __deleter_: __tree_node_destructor_b7f3,
}

impl rt::Destroy for unique_ptr_aa5e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_aa5e) { unique_ptr_aa5e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_9bdb {
    pub __ptr_: *mut __tree_node___value_type_i32_usize_void_ptr,
    pub __deleter_: __tree_node_destructor_ed2d,
}

impl rt::Destroy for unique_ptr_9bdb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9bdb) { unique_ptr_9bdb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_204b {
    pub __ptr_: *mut __tree_node_0b6a,
    pub __deleter_: __tree_node_destructor_378b,
}

impl rt::Destroy for unique_ptr_204b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_204b) { unique_ptr_204b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_9ce7 {
    pub __ptr_: *mut __tree_node_98ed,
    pub __deleter_: __tree_node_destructor_1114,
}

impl rt::Destroy for unique_ptr_9ce7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9ce7) { unique_ptr_9ce7::dtor(this) }
}

impl rt::Destroy for unique_ptr_WasmStreaming {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmStreaming) { unique_ptr_WasmStreaming::dtor(this) }
}

impl rt::Destroy for unique_ptr_CpuProfiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CpuProfiler) { unique_ptr_CpuProfiler::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_PrintExtension {
    pub __ptr_: *mut PrintExtension,
}

impl rt::Destroy for unique_ptr_PrintExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PrintExtension) { unique_ptr_PrintExtension::dtor(this) }
}

impl rt::Destroy for unique_ptr_ProfilerEventsProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ProfilerEventsProcessor) { unique_ptr_ProfilerEventsProcessor::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ProfilerExtension {
    pub __ptr_: *mut ProfilerExtension,
}

impl rt::Destroy for unique_ptr_ProfilerExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ProfilerExtension) { unique_ptr_ProfilerExtension::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unique_ptr_MockTaskRunner_4a30b {
    pub __ptr_: *mut MockTaskRunner,
}

impl rt::Destroy for __Cr_unique_ptr_MockTaskRunner_4a30b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_MockTaskRunner_4a30b) {
        __Cr_unique_ptr_MockTaskRunner_4a30b::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DelayedEvent_WasmModuleDecoded {
    pub __ptr_: *mut Recorder_DelayedEvent_WasmModuleDecoded,
}

impl rt::Destroy for unique_ptr_DelayedEvent_WasmModuleDecoded {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DelayedEvent_WasmModuleDecoded) {
        unique_ptr_DelayedEvent_WasmModuleDecoded::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_KangarooThread {
    pub __ptr_: *mut KangarooThread,
}

impl rt::Destroy for unique_ptr_KangarooThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_KangarooThread) { unique_ptr_KangarooThread::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8c68 {
    pub __ptr_: *mut LockIsolateAndCalculateFibSharedContextThread,
}

impl rt::Destroy for unique_ptr_8c68 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8c68) { unique_ptr_8c68::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DiscardedSamplesDelegateImpl {
    pub __ptr_: *mut DiscardedSamplesDelegateImpl,
}

impl rt::Destroy for unique_ptr_DiscardedSamplesDelegateImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DiscardedSamplesDelegateImpl) {
        unique_ptr_DiscardedSamplesDelegateImpl::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unique_ptr_MockPlatform_d8028 {
    pub __ptr_: *mut crate::test_::cctest::test_profile_generator::MockPlatform,
}

impl rt::Destroy for __Cr_unique_ptr_MockPlatform_d8028 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_MockPlatform_d8028) { __Cr_unique_ptr_MockPlatform_d8028::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unique_ptr_MockTaskRunner_b73b9 {
    pub __ptr_: *mut MockPlatform_MockTaskRunner,
}

impl rt::Destroy for __Cr_unique_ptr_MockTaskRunner_b73b9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_MockTaskRunner_b73b9) {
        __Cr_unique_ptr_MockTaskRunner_b73b9::dtor(this)
    }
}

impl unique_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn new_default_delete_WasmStreaming_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<WasmStreaming>() }
    }
}

impl unique_ptr_KangarooThread {
    #[inline]
    pub unsafe fn new_default_delete_KangarooThread_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<KangarooThread>() }
    }
}

impl unique_ptr_8c68 {
    #[inline]
    pub unsafe fn new_71dc() -> Self {
        Self { __ptr_: std::ptr::null_mut::<LockIsolateAndCalculateFibSharedContextThread>() }
    }
}

impl unique_ptr_Group {
    #[inline]
    pub unsafe fn new_default_delete_Group_0(__p: *mut EmbedderGraphBuilder_Group) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_RegularNode {
    #[inline]
    pub unsafe fn new_default_delete_RegularNode_0(
        __p: *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_RootNode {
    #[inline]
    pub unsafe fn new_default_delete_RootNode_0(
        __p: *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __Cr_unique_ptr_MockPlatform_759ea {
    #[inline]
    pub unsafe fn new_default_delete_MockPlatform_0(__p: *mut MockPlatform) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn new_default_delete_MockTraceObject_0(__p: *mut MockTraceObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_MockTracingPlatform {
    #[inline]
    pub unsafe fn new_67ee(__p: *mut MockTracingPlatform) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn new_default_delete_ApiTestFuzzer_0(__p: *mut ApiTestFuzzer) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_FunctionExtension {
    #[inline]
    pub unsafe fn new_3307(__p: *mut FunctionExtension) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_InitializedHandleScopeImpl {
    #[inline]
    pub unsafe fn new_6fe6(__p: *mut InitializedHandleScopeImpl) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_NativeFunctionExtension {
    #[inline]
    pub unsafe fn new_d683(__p: *mut NativeFunctionExtension) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_WeakData {
    #[inline]
    pub unsafe fn new_default_delete_WeakData_0(__p: *mut TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_CpuProfiler {
    #[inline]
    pub unsafe fn new_default_delete_CpuProfiler_0_CpuProfiler_ptr(__p: *mut CpuProfiler) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_PrintExtension {
    #[inline]
    pub unsafe fn new_default_delete_PrintExtension_0(__p: *mut PrintExtension) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ProfilerExtension {
    #[inline]
    pub unsafe fn new_e5e8(__p: *mut ProfilerExtension) -> Self { Self { __ptr_: __p } }
}

impl __Cr_unique_ptr_MockTaskRunner_4a30b {
    #[inline]
    pub unsafe fn new_default_delete_MockTaskRunner_0(__p: *mut MockTaskRunner) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_DelayedEvent_WasmModuleDecoded {
    #[inline]
    pub unsafe fn new_92a7(__p: *mut Recorder_DelayedEvent_WasmModuleDecoded) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_DiscardedSamplesDelegateImpl {
    #[inline]
    pub unsafe fn new_2196(__p: *mut DiscardedSamplesDelegateImpl) -> Self { Self { __ptr_: __p } }
}

impl __Cr_unique_ptr_MockPlatform_d8028 {
    #[inline]
    pub unsafe fn new_default_delete_MockPlatform_0(
        __p: *mut crate::test_::cctest::test_profile_generator::MockPlatform,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __Cr_unique_ptr_MockTaskRunner_b73b9 {
    #[inline]
    pub unsafe fn new_default_delete_MockTaskRunner_0(__p: *mut MockPlatform_MockTaskRunner) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_07b3 {
    #[inline]
    pub unsafe fn new_8b03(__p: *mut __hash_node_isize_void_ptr, __d: __hash_node_destructor_2ef3) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_aa5e {
    #[inline]
    pub unsafe fn new_69a7(__p: *mut __tree_node_5fd7, __d: __tree_node_destructor_b7f3) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_9bdb {
    #[inline]
    pub unsafe fn new_9138(
        __p: *mut __tree_node___value_type_i32_usize_void_ptr,
        __d: __tree_node_destructor_ed2d,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_204b {
    #[inline]
    pub unsafe fn new_da02(__p: *mut __tree_node_0b6a, __d: __tree_node_destructor_378b) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_9ce7 {
    #[inline]
    pub unsafe fn new_8183(__p: *mut __tree_node_98ed, __d: __tree_node_destructor_1114) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_TestPlatform {
    #[inline]
    pub unsafe fn new_MockPlatform_94b0(__u: *mut __Cr_unique_ptr_MockPlatform_759ea) -> Self {
        let this = Self { __ptr_: __Cr_unique_ptr_MockPlatform_759ea::release(__u) as *mut TestPlatform };
        _ = default_delete_TestPlatform::__Cr_new_MockPlatform_0_default_delete_MockPlatform_ref_71_6ca50(
            *__Cr_unique_ptr_MockPlatform_759ea::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_aa93(__u: *mut unique_ptr_MockTracingPlatform) -> Self {
        let this = Self { __ptr_: unique_ptr_MockTracingPlatform::release(__u) as *mut TestPlatform };
        _ = default_delete_TestPlatform::new_MockTracingPlatform_0(*unique_ptr_MockTracingPlatform::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_MockPlatform_4e03(__u: *mut __Cr_unique_ptr_MockPlatform_d8028) -> Self {
        let this = Self { __ptr_: __Cr_unique_ptr_MockPlatform_d8028::release(__u) as *mut TestPlatform };
        _ = default_delete_TestPlatform::__Cr_new_MockPlatform_0_default_delete_MockPlatform_ref_71_01ab7(
            *__Cr_unique_ptr_MockPlatform_d8028::get_deleter(__u),
        );
        this
    }
}

impl unique_ptr_DiscardedSamplesDelegate {
    #[inline]
    pub unsafe fn new_e335(__u: *mut unique_ptr_DiscardedSamplesDelegateImpl) -> Self {
        let this =
            Self { __ptr_: unique_ptr_DiscardedSamplesDelegateImpl::release(__u) as *mut DiscardedSamplesDelegate };
        _ = default_delete_DiscardedSamplesDelegate::new_DiscardedSamplesDelegateImpl_0(
            *unique_ptr_DiscardedSamplesDelegateImpl::get_deleter(__u),
        );
        this
    }
}

impl unique_ptr_Node {
    #[inline]
    pub unsafe fn new_Group_f6f0(__u: *mut unique_ptr_Group) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_Group::release(__u)).base.base };
        _ = default_delete_Node::new_Group_0(*unique_ptr_Group::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_RegularNode_cfff(__u: *mut unique_ptr_RegularNode) -> Self {
        let this = Self { __ptr_: unique_ptr_RegularNode::release(__u) as *mut EmbedderGraph_Node };
        _ = default_delete_Node::new_RegularNode_0(*unique_ptr_RegularNode::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_RootNode_fdd3(__u: *mut unique_ptr_RootNode) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_RootNode::release(__u)).base.base };
        _ = default_delete_Node::new_RootNode_0(*unique_ptr_RootNode::get_deleter(__u));
        this
    }
}

impl unique_ptr_Extension {
    #[inline]
    pub unsafe fn new_8ce5(__u: *mut unique_ptr_FunctionExtension) -> Self {
        let this = Self { __ptr_: unique_ptr_FunctionExtension::release(__u) as *mut Extension };
        _ = default_delete_Extension::new_FunctionExtension_0(*unique_ptr_FunctionExtension::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_2d03(__u: *mut unique_ptr_NativeFunctionExtension) -> Self {
        let this = Self { __ptr_: unique_ptr_NativeFunctionExtension::release(__u) as *mut Extension };
        _ = default_delete_Extension::new_NativeFunctionExtension_0(*unique_ptr_NativeFunctionExtension::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_PrintExtension_43bc(__u: *mut unique_ptr_PrintExtension) -> Self {
        let this = Self { __ptr_: unique_ptr_PrintExtension::release(__u) as *mut Extension };
        _ = default_delete_Extension::__Cr_new_PrintExtension_0_default_delete_PrintExtension_ref_71_7e76c(
            *unique_ptr_PrintExtension::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_15d6(__u: *mut unique_ptr_ProfilerExtension) -> Self {
        let this = Self { __ptr_: unique_ptr_ProfilerExtension::release(__u) as *mut Extension };
        _ = default_delete_Extension::new_ProfilerExtension_0(*unique_ptr_ProfilerExtension::get_deleter(__u));
        this
    }
}

impl unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn new_8602(__u: *mut unique_ptr_DelayedEvent_WasmModuleDecoded) -> Self {
        let this =
            Self { __ptr_: unique_ptr_DelayedEvent_WasmModuleDecoded::release(__u) as *mut Recorder_DelayedEventBase };
        _ = default_delete_DelayedEventBase::new_DelayedEvent_WasmModuleDecoded_0(
            *unique_ptr_DelayedEvent_WasmModuleDecoded::get_deleter(__u),
        );
        this
    }
}

impl unique_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl __Cr_unique_ptr_Platform_41566 {
    #[inline]
    pub unsafe fn op_assign_TestPlatform_4b58(this: *mut Self, __u: *mut unique_ptr_TestPlatform) -> *mut Self {
        Self::reset(this, unique_ptr_TestPlatform::release(__u) as *mut Platform);
        this
    }
}

impl unique_ptr_Group {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<EmbedderGraphBuilder_Group>()); }
}

impl unique_ptr_RegularNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode>());
    }
}

impl unique_ptr_RootNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode>());
    }
}

impl __Cr_unique_ptr_MockPlatform_759ea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<MockPlatform>()); }
}

impl unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<MockTraceObject>()); }
}

impl unique_ptr_MockTracingPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<MockTracingPlatform>()); }
}

impl unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ApiTestFuzzer>()); }
}

impl unique_ptr_FunctionExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<FunctionExtension>()); }
}

impl unique_ptr_InitializedHandleScopeImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<InitializedHandleScopeImpl>()); }
}

impl unique_ptr_NativeFunctionExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<NativeFunctionExtension>()); }
}

impl unique_ptr_TestPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestPlatform>()); }
}

impl unique_ptr_WeakData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData>());
    }
}

impl unique_ptr_07b3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_isize_void_ptr>()); }
}

impl unique_ptr_aa5e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_5fd7>()); }
}

impl unique_ptr_9bdb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__tree_node___value_type_i32_usize_void_ptr>());
    }
}

impl unique_ptr_204b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_0b6a>()); }
}

impl unique_ptr_9ce7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_98ed>()); }
}

impl unique_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<WasmStreaming>()); }
}

impl unique_ptr_PrintExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<PrintExtension>()); }
}

impl unique_ptr_ProfilerExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ProfilerExtension>()); }
}

impl __Cr_unique_ptr_MockTaskRunner_4a30b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<MockTaskRunner>()); }
}

impl unique_ptr_DelayedEvent_WasmModuleDecoded {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<Recorder_DelayedEvent_WasmModuleDecoded>());
    }
}

impl unique_ptr_KangarooThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<KangarooThread>()); }
}

impl unique_ptr_8c68 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<LockIsolateAndCalculateFibSharedContextThread>());
    }
}

impl unique_ptr_DiscardedSamplesDelegateImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<DiscardedSamplesDelegateImpl>()); }
}

impl __Cr_unique_ptr_MockPlatform_d8028 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<crate::test_::cctest::test_profile_generator::MockPlatform>());
    }
}

impl __Cr_unique_ptr_MockTaskRunner_b73b9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<MockPlatform_MockTaskRunner>()); }
}

impl unique_ptr_07b3 {
    #[inline]
    pub unsafe fn op_deref___hash_node_isize_void_ptr_ptr_0(this: *const Self) -> *mut __hash_node_isize_void_ptr {
        (*this).__ptr_
    }
}

impl unique_ptr_aa5e {
    #[inline]
    pub unsafe fn op_deref_728d(this: *const Self) -> *mut __tree_node_5fd7 { (*this).__ptr_ }
}

impl unique_ptr_9bdb {
    #[inline]
    pub unsafe fn op_deref_a963(this: *const Self) -> *mut __tree_node___value_type_i32_usize_void_ptr {
        (*this).__ptr_
    }
}

impl unique_ptr_204b {
    #[inline]
    pub unsafe fn op_deref_b77a(this: *const Self) -> *mut __tree_node_0b6a { (*this).__ptr_ }
}

impl unique_ptr_9ce7 {
    #[inline]
    pub unsafe fn op_deref_ae59(this: *const Self) -> *mut __tree_node_98ed { (*this).__ptr_ }
}

impl unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ApiTestFuzzer { self.__ptr_ }
}

impl unique_ptr_WeakData {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData { self.__ptr_ }
}

impl unique_ptr_07b3 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_isize_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_Allocator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ArrayBuffer_Allocator { self.__ptr_ }
}

impl unique_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmStreaming { self.__ptr_ }
}

impl unique_ptr_KangarooThread {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut KangarooThread { self.__ptr_ }
}

impl unique_ptr_8c68 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut LockIsolateAndCalculateFibSharedContextThread { self.__ptr_ }
}

impl unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn get(self) -> *mut MockTraceObject { self.__ptr_ }
}

impl unique_ptr_07b3 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_isize_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_aa5e {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_5fd7 { (*this).__ptr_ }
}

impl unique_ptr_9bdb {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node___value_type_i32_usize_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_204b {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_0b6a { (*this).__ptr_ }
}

impl unique_ptr_9ce7 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_98ed { (*this).__ptr_ }
}

impl unique_ptr_AllocationProfile {
    #[inline]
    pub unsafe fn get(self) -> *mut AllocationProfile { self.__ptr_ }
}

impl __Cr_unique_ptr_BackingStore_0847e {
    #[inline]
    pub unsafe fn get(self) -> *mut BackingStore { self.__ptr_ }
}

impl unique_ptr_CpuProfiler {
    #[inline]
    pub unsafe fn get(self) -> *mut CpuProfiler { self.__ptr_ }
}

impl unique_ptr_ProfilerEventsProcessor {
    #[inline]
    pub unsafe fn get(self) -> *mut ProfilerEventsProcessor { self.__ptr_ }
}

impl unique_ptr_SourcePositionTable {
    #[inline]
    pub unsafe fn get(self) -> *mut SourcePositionTable { self.__ptr_ }
}

impl unique_ptr_Sampler {
    #[inline]
    pub unsafe fn get(self) -> *mut Sampler { self.__ptr_ }
}

impl unique_ptr_Group {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Group { this as *mut default_delete_Group }
}

impl unique_ptr_RegularNode {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_RegularNode {
        this as *mut default_delete_RegularNode
    }
}

impl unique_ptr_RootNode {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_RootNode { this as *mut default_delete_RootNode }
}

impl __Cr_unique_ptr_MockPlatform_759ea {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __Cr_default_delete_MockPlatform_78c07 {
        this as *mut __Cr_default_delete_MockPlatform_78c07
    }
}

impl unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_MockTraceObject {
        this as *mut default_delete_MockTraceObject
    }
}

impl unique_ptr_MockTracingPlatform {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_MockTracingPlatform {
        this as *mut default_delete_MockTracingPlatform
    }
}

impl unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ApiTestFuzzer {
        this as *mut default_delete_ApiTestFuzzer
    }
}

impl unique_ptr_FunctionExtension {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_FunctionExtension {
        this as *mut default_delete_FunctionExtension
    }
}

impl unique_ptr_NativeFunctionExtension {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_NativeFunctionExtension {
        this as *mut default_delete_NativeFunctionExtension
    }
}

impl unique_ptr_07b3 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_2ef3 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_aa5e {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_b7f3 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_9bdb {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_ed2d { &raw mut (*this).__deleter_ }
}

impl unique_ptr_204b {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_378b { &raw mut (*this).__deleter_ }
}

impl unique_ptr_9ce7 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_1114 { &raw mut (*this).__deleter_ }
}

impl __Cr_unique_ptr_BackingStore_0847e {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_BackingStore {
        this as *mut default_delete_BackingStore
    }
}

impl unique_ptr_PrintExtension {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_PrintExtension {
        this as *mut default_delete_PrintExtension
    }
}

impl unique_ptr_ProfilerExtension {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ProfilerExtension {
        this as *mut default_delete_ProfilerExtension
    }
}

impl unique_ptr_DelayedEvent_WasmModuleDecoded {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_DelayedEvent_WasmModuleDecoded {
        this as *mut default_delete_DelayedEvent_WasmModuleDecoded
    }
}

impl unique_ptr_DiscardedSamplesDelegateImpl {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_DiscardedSamplesDelegateImpl {
        this as *mut default_delete_DiscardedSamplesDelegateImpl
    }
}

impl __Cr_unique_ptr_MockPlatform_d8028 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __Cr_default_delete_MockPlatform_c8b0c {
        this as *mut __Cr_default_delete_MockPlatform_c8b0c
    }
}

impl unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl __Cr_unique_ptr_BackingStore_0847e {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Group {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut EmbedderGraphBuilder_Group {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<EmbedderGraphBuilder_Group>();
        t
    }
}

impl unique_ptr_RegularNode {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode>();
        t
    }
}

impl unique_ptr_RootNode {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode>();
        t
    }
}

impl __Cr_unique_ptr_MockPlatform_759ea {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut MockPlatform {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<MockPlatform>();
        t
    }
}

impl unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut MockTraceObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<MockTraceObject>();
        t
    }
}

impl unique_ptr_MockTracingPlatform {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut MockTracingPlatform {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<MockTracingPlatform>();
        t
    }
}

impl unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ApiTestFuzzer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ApiTestFuzzer>();
        t
    }
}

impl unique_ptr_FunctionExtension {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FunctionExtension {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FunctionExtension>();
        t
    }
}

impl unique_ptr_NativeFunctionExtension {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut NativeFunctionExtension {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<NativeFunctionExtension>();
        t
    }
}

impl unique_ptr_TestPlatform {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestPlatform {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestPlatform>();
        t
    }
}

impl unique_ptr_07b3 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_isize_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_isize_void_ptr>();
        t
    }
}

impl unique_ptr_aa5e {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_5fd7 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_5fd7>();
        t
    }
}

impl unique_ptr_9bdb {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node___value_type_i32_usize_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node___value_type_i32_usize_void_ptr>();
        t
    }
}

impl unique_ptr_204b {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_0b6a {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_0b6a>();
        t
    }
}

impl unique_ptr_9ce7 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_98ed {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_98ed>();
        t
    }
}

impl __Cr_unique_ptr_BackingStore_0847e {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut BackingStore {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<BackingStore>();
        t
    }
}

impl unique_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut WasmStreaming {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<WasmStreaming>();
        t
    }
}

impl unique_ptr_PrintExtension {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut PrintExtension {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<PrintExtension>();
        t
    }
}

impl unique_ptr_ProfilerExtension {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ProfilerExtension {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ProfilerExtension>();
        t
    }
}

impl __Cr_unique_ptr_MockTaskRunner_4a30b {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut MockTaskRunner {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<MockTaskRunner>();
        t
    }
}

impl unique_ptr_DelayedEvent_WasmModuleDecoded {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Recorder_DelayedEvent_WasmModuleDecoded {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Recorder_DelayedEvent_WasmModuleDecoded>();
        t
    }
}

impl unique_ptr_DiscardedSamplesDelegateImpl {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut DiscardedSamplesDelegateImpl {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<DiscardedSamplesDelegateImpl>();
        t
    }
}

impl __Cr_unique_ptr_MockPlatform_d8028 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut crate::test_::cctest::test_profile_generator::MockPlatform {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<crate::test_::cctest::test_profile_generator::MockPlatform>();
        t
    }
}

impl __Cr_unique_ptr_MockTaskRunner_b73b9 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut MockPlatform_MockTaskRunner {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<MockPlatform_MockTaskRunner>();
        t
    }
}

impl unique_ptr_Group {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut EmbedderGraphBuilder_Group) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Group)).call(tmp);
        }
    }
}

impl unique_ptr_RegularNode {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_RegularNode)).call(tmp);
        }
    }
}

impl unique_ptr_RootNode {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_RootNode)).call(tmp);
        }
    }
}

impl __Cr_unique_ptr_MockPlatform_759ea {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut MockPlatform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const __Cr_default_delete_MockPlatform_78c07)).call(tmp);
        }
    }
}

impl unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut MockTraceObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_MockTraceObject)).call(tmp);
        }
    }
}

impl unique_ptr_MockTracingPlatform {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut MockTracingPlatform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_MockTracingPlatform)).call(tmp);
        }
    }
}

impl unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ApiTestFuzzer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ApiTestFuzzer)).call(tmp);
        }
    }
}

impl unique_ptr_FunctionExtension {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FunctionExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_FunctionExtension)).call(tmp);
        }
    }
}

impl unique_ptr_InitializedHandleScopeImpl {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut InitializedHandleScopeImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_InitializedHandleScopeImpl)).call(tmp);
        }
    }
}

impl unique_ptr_NativeFunctionExtension {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut NativeFunctionExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_NativeFunctionExtension)).call(tmp);
        }
    }
}

impl unique_ptr_TestPlatform {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestPlatform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TestPlatform)).call(tmp);
        }
    }
}

impl unique_ptr_WeakData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_WeakData)).call(tmp);
        }
    }
}

impl unique_ptr_07b3 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_isize_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_2ef3::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_aa5e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_5fd7) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_b7f3::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_9bdb {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node___value_type_i32_usize_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_ed2d::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_204b {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_0b6a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_378b::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_9ce7 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_98ed) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_1114::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut WasmStreaming) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_WasmStreaming)).call(tmp);
        }
    }
}

impl unique_ptr_PrintExtension {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut PrintExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_PrintExtension)).call(tmp);
        }
    }
}

impl unique_ptr_ProfilerExtension {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ProfilerExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ProfilerExtension)).call(tmp);
        }
    }
}

impl __Cr_unique_ptr_MockTaskRunner_4a30b {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut MockTaskRunner) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const __Cr_default_delete_MockTaskRunner_98a9b)).call(tmp);
        }
    }
}

impl unique_ptr_DelayedEvent_WasmModuleDecoded {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Recorder_DelayedEvent_WasmModuleDecoded) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DelayedEvent_WasmModuleDecoded)).call(tmp);
        }
    }
}

impl unique_ptr_KangarooThread {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut KangarooThread) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_KangarooThread)).call(tmp);
        }
    }
}

impl unique_ptr_8c68 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut LockIsolateAndCalculateFibSharedContextThread) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_bc87)).call(tmp);
        }
    }
}

impl unique_ptr_DiscardedSamplesDelegateImpl {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut DiscardedSamplesDelegateImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DiscardedSamplesDelegateImpl)).call(tmp);
        }
    }
}

impl __Cr_unique_ptr_MockPlatform_d8028 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut crate::test_::cctest::test_profile_generator::MockPlatform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const __Cr_default_delete_MockPlatform_c8b0c)).call(tmp);
        }
    }
}

impl __Cr_unique_ptr_MockTaskRunner_b73b9 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut MockPlatform_MockTaskRunner) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const __Cr_default_delete_MockTaskRunner_541c0)).call(tmp);
        }
    }
}

impl __unique_ptr_array_bounds_stateless {
    #[inline]
    pub unsafe fn __in_bounds_fc92(
        self,
        p1: *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr,
        p2: usize,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn __in_bounds_a7cb(self, p1: *mut CpuProfileNode_LineTick, p2: usize) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_eea1 {
    pub __ptr_: *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr,
    pub __deleter_: __bucket_list_deallocator_85a1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6245 {
    pub __ptr_: *mut *mut __hash_node_base_fbd4,
    pub __deleter_: __bucket_list_deallocator_1b41,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_usize_array {
    pub __ptr_: *mut usize,
}

impl rt::Destroy for unique_ptr_usize_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_usize_array) { unique_ptr_usize_array::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_LineTick_array {
    pub __ptr_: *mut CpuProfileNode_LineTick,
}

impl rt::Destroy for unique_ptr_LineTick_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LineTick_array) { unique_ptr_LineTick_array::dtor(this) }
}

impl unique_ptr_eea1 {
    #[inline]
    pub unsafe fn new_efa1() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base___hash_node_isize_void_ptr_ptr>(),
            __deleter_: __bucket_list_deallocator_85a1::new(),
        }
    }
}

impl unique_ptr_6245 {
    #[inline]
    pub unsafe fn new_8bad() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_fbd4>(),
            __deleter_: __bucket_list_deallocator_1b41::new(),
        }
    }
}

impl unique_ptr_LineTick_array {
    #[inline]
    pub unsafe fn new_default_delete_LineTick_array_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<CpuProfileNode_LineTick>() }
    }
}

impl unique_ptr_usize_array {
    #[inline]
    pub unsafe fn new_usize_ptr_89ed(__ptr: *mut usize) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_LineTick_array {
    // Private constructor used by make_unique & friends to pass the size that was allocated
    #[inline]
    pub unsafe fn new_d3c2(p1: __private_constructor_tag, __ptr: *mut CpuProfileNode_LineTick, __size: usize) -> Self {
        let this = Self { __ptr_: __ptr };
        _ = __unique_ptr_array_bounds_stateless::new(__size);
        this
    }

    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_eea1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_usize_array {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_LineTick_array {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_eea1 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_fc92(__to_address_3da3((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_LineTick_array {
    #[inline]
    pub unsafe fn op_index(mut self, __i: usize) -> *mut CpuProfileNode_LineTick {
        rt::check!((*(&raw mut self as *const __unique_ptr_array_bounds_stateless)).__in_bounds_a7cb(__to_address_LineTick(self.__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        self.__ptr_.add(__i)
    }
}

impl unique_ptr_usize_array {
    #[inline]
    pub unsafe fn get(self) -> *mut usize { self.__ptr_ }
}

impl unique_ptr_eea1 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_85a1 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_LineTick_array {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_LineTick_array {
        this as *mut default_delete_LineTick_array
    }
}

impl unique_ptr_eea1 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_85a1 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_LineTick_array {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut CpuProfileNode_LineTick {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<CpuProfileNode_LineTick>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_eea1 {
    #[inline]
    pub unsafe fn reset_c6e9(this: *mut Self, __ptr: *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_85a1::call(&raw mut (*this).__deleter_, tmp);
        }
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base___hash_node_isize_void_ptr_ptr>();
        if !tmp.is_null() {
            __bucket_list_deallocator_85a1::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_usize_array {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<usize>();
        if !tmp.is_null() {
            (*(this as *const default_delete_usize_array)).call_usize_0(tmp);
        }
    }
}

impl unique_ptr_LineTick_array {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<CpuProfileNode_LineTick>();
        if !tmp.is_null() {
            (*(this as *const default_delete_LineTick_array)).call_LineTick_0(tmp);
        }
    }
}

#[inline]
pub unsafe fn __Cr_make_unique_MockPlatform_0_712_f825b() -> __Cr_unique_ptr_MockPlatform_759ea {
    __Cr_unique_ptr_MockPlatform_759ea::new_default_delete_MockPlatform_0(rt::new_at(
        rt::operator_new(size_of::<MockPlatform>()) as *mut MockPlatform,
        MockPlatform::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_MockTraceObject_8786(
    __args: i8,
    __args_2: *mut string,
    __args_3: *mut usize,
    __args_4: *mut usize,
    __args_5: *mut i32,
    __args_6: *mut u32,
    __args_7: *mut isize,
) -> unique_ptr_MockTraceObject {
    rt::temp!(t_2, string);
    let p_1 = rt::operator_new(size_of::<MockTraceObject>()) as *mut MockTraceObject;
    MockTraceObject::ctor(
        p_1,
        __args,
        {
            string::__Cr_ctor_string_ref_c350e(t_2.p(), __args_2);
            t_2.live()
        },
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6 as i32,
        *__args_7,
    );
    unique_ptr_MockTraceObject::new_default_delete_MockTraceObject_0(p_1)
}

#[inline]
pub unsafe fn make_unique_MockTracingPlatform_0() -> unique_ptr_MockTracingPlatform {
    unique_ptr_MockTracingPlatform::new_67ee(rt::new_at(
        rt::operator_new(size_of::<MockTracingPlatform>()) as *mut MockTracingPlatform,
        MockTracingPlatform::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_FunctionExtension_0() -> unique_ptr_FunctionExtension {
    let p_1 = rt::operator_new(size_of::<FunctionExtension>()) as *mut FunctionExtension;
    FunctionExtension::ctor(p_1);
    unique_ptr_FunctionExtension::new_3307(p_1)
}

#[inline]
pub unsafe fn make_unique_151a(__args: *const i8, __args_2: *const [i8; 23]) -> unique_ptr_NativeFunctionExtension {
    let p_1 = rt::operator_new(size_of::<NativeFunctionExtension>()) as *mut NativeFunctionExtension;
    NativeFunctionExtension::ctor(p_1, __args, __args_2 as *const i8, Some(NativeFunctionExtension::Echo));
    unique_ptr_NativeFunctionExtension::new_d683(p_1)
}

#[inline]
pub unsafe fn make_unique_638b(__args: *const i8, __args_2: *const [i8; 28]) -> unique_ptr_NativeFunctionExtension {
    let p_1 = rt::operator_new(size_of::<NativeFunctionExtension>()) as *mut NativeFunctionExtension;
    NativeFunctionExtension::ctor(p_1, __args, __args_2 as *const i8, Some(NativeFunctionExtension::Echo));
    unique_ptr_NativeFunctionExtension::new_d683(p_1)
}

#[inline]
pub unsafe fn make_unique_Extension_i8_ptr_2142(
    __args: *mut i8,
    __args_2: *const i8,
    __args_3: i32,
    __args_4: *mut *mut rt::c_void,
    __args_5: i32,
) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args, __args_2, __args_3, std::ptr::null_mut::<*const i8>(), __args_5);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_Extension_a0de(__args: *const [i8; 10], __args_2: *const i8) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args as *const i8, __args_2, 0, std::ptr::null_mut::<*const i8>(), -1);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_Extension_56a1(__args: *const [i8; 12], __args_2: *const i8) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args as *const i8, __args_2, 0, std::ptr::null_mut::<*const i8>(), -1);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_Extension_24be(__args: *const [i8; 15], __args_2: *const i8) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args as *const i8, __args_2, 0, std::ptr::null_mut::<*const i8>(), -1);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_Extension_5155(__args: *const [i8; 16], __args_2: *const i8) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args as *const i8, __args_2, 0, std::ptr::null_mut::<*const i8>(), -1);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_Extension_291a(
    __args: *const [i8; 2],
    __args_2: *const [i8; 1],
    __args_3: i32,
    __args_4: *mut [*const i8; 1],
) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args as *const i8, __args_2 as *const i8, __args_3, __args_4 as *mut *const i8, -1);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_Extension_23d4(__args: *const [i8; 2], __args_2: *const [i8; 20]) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args as *const i8, __args_2 as *const i8, 0, std::ptr::null_mut::<*const i8>(), -1);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_Extension_49ad(
    __args: *const [i8; 2],
    __args_2: *const [i8; 20],
    __args_3: i32,
    __args_4: *mut [*const i8; 1],
) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args as *const i8, __args_2 as *const i8, __args_3, __args_4 as *mut *const i8, -1);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_Extension_b08d(
    __args: *const [i8; 2],
    __args_2: *const [i8; 20],
    __args_3: i32,
    __args_4: *mut [*const i8; 2],
) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args as *const i8, __args_2 as *const i8, __args_3, __args_4 as *mut *const i8, -1);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_Extension_bd33(__args: *const [i8; 9], __args_2: *const i8) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args as *const i8, __args_2, 0, std::ptr::null_mut::<*const i8>(), -1);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_Extension_201f(
    __args: *const [i8; 9],
    __args_2: *mut *mut rt::c_void,
) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args as *const i8, std::ptr::null::<i8>(), 0, std::ptr::null_mut::<*const i8>(), -1);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_Extension_641a(__args: *const i8, __args_2: *const i8) -> unique_ptr_Extension {
    let p_1 = rt::operator_new(size_of::<Extension>()) as *mut Extension;
    Extension::ctor(p_1, __args, __args_2, 0, std::ptr::null_mut::<*const i8>(), -1);
    unique_ptr_Extension::new_default_delete_Extension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_PrintExtension_0() -> unique_ptr_PrintExtension {
    let p_1 = rt::operator_new(size_of::<PrintExtension>()) as *mut PrintExtension;
    PrintExtension::ctor(p_1);
    unique_ptr_PrintExtension::new_default_delete_PrintExtension_0(p_1)
}

#[inline]
pub unsafe fn make_unique_ProfilerExtension_0() -> unique_ptr_ProfilerExtension {
    let p_1 = rt::operator_new(size_of::<ProfilerExtension>()) as *mut ProfilerExtension;
    ProfilerExtension::ctor(p_1);
    unique_ptr_ProfilerExtension::new_e5e8(p_1)
}

#[inline]
pub unsafe fn make_unique_TestSourceStream_289d(__args: *mut [*const i8; 7]) -> unique_ptr_TestSourceStream {
    unique_ptr_TestSourceStream::new_c5d6(rt::new_at(
        rt::operator_new(size_of::<TestSourceStream>()) as *mut TestSourceStream,
        TestSourceStream::new(__args as *mut *const i8),
    ))
}

#[inline]
pub unsafe fn make_unique_TestSourceStream_c91f(__args: *mut *const i8) -> unique_ptr_TestSourceStream {
    unique_ptr_TestSourceStream::new_c5d6(rt::new_at(
        rt::operator_new(size_of::<TestSourceStream>()) as *mut TestSourceStream,
        TestSourceStream::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_0d18(
    __args: *const WasmModuleDecoded,
    __args_2: Recorder_ContextId,
) -> unique_ptr_DelayedEvent_WasmModuleDecoded {
    unique_ptr_DelayedEvent_WasmModuleDecoded::new_92a7(rt::new_at(
        rt::operator_new(size_of::<Recorder_DelayedEvent_WasmModuleDecoded>())
            as *mut Recorder_DelayedEvent_WasmModuleDecoded,
        Recorder_DelayedEvent_WasmModuleDecoded::new(__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_68c4(__args: *mut DiscardedSamplesDelegateImpl) -> unique_ptr_DiscardedSamplesDelegateImpl {
    unique_ptr_DiscardedSamplesDelegateImpl::new_2196(rt::new_at(
        rt::operator_new(size_of::<DiscardedSamplesDelegateImpl>()) as *mut DiscardedSamplesDelegateImpl,
        DiscardedSamplesDelegateImpl::new_DiscardedSamplesDelegateImpl_ref(__args),
    ))
}

#[inline]
pub unsafe fn __Cr_make_unique_MockPlatform_0_712_644a8() -> __Cr_unique_ptr_MockPlatform_d8028 {
    __Cr_unique_ptr_MockPlatform_d8028::new_default_delete_MockPlatform_0(rt::new_at(
        rt::operator_new(size_of::<crate::test_::cctest::test_profile_generator::MockPlatform>())
            as *mut crate::test_::cctest::test_profile_generator::MockPlatform,
        crate::test_::cctest::test_profile_generator::MockPlatform::new(),
    ))
}

pub unsafe fn make_unique_for_overwrite_LineTick_array_0(__n: usize) -> unique_ptr_LineTick_array {
    unique_ptr_LineTick_array::new_d3c2(
        rt::zeroed!(__private_constructor_tag),
        rt::operator_new(rt::array_size::<CpuProfileNode_LineTick>(__n, 0)) as *mut CpuProfileNode_LineTick,
        __n,
    )
}
