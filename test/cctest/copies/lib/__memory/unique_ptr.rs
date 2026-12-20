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

use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_platform::Platform;
use crate::include::v8_profiler::EmbedderGraph_Node;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmStreaming;
use crate::lib::__memory::allocator::{allocator, allocator_ba38};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_MockPlatform_759ea, __Cr_unique_ptr_MockPlatform_d8028,
    __Cr_unique_ptr_MockTaskRunner_4a30b, __Cr_unique_ptr_MockTaskRunner_b73b9, __Cr_unique_ptr_Platform_41566,
    __Cr_unique_ptr_PrintExtension_e2e10, unique_ptr_07b3, unique_ptr_204b, unique_ptr_8c68, unique_ptr_9bdb,
    unique_ptr_9ce7, unique_ptr_ApiTestFuzzer, unique_ptr_CpuProfiler, unique_ptr_DelayedEvent_WasmModuleDecoded,
    unique_ptr_DiscardedSamplesDelegateImpl, unique_ptr_FunctionExtension, unique_ptr_Group,
    unique_ptr_InitializedHandleScopeImpl, unique_ptr_KangarooThread, unique_ptr_LineTick_array,
    unique_ptr_MockTraceObject, unique_ptr_MockTracingPlatform, unique_ptr_NativeFunctionExtension, unique_ptr_Node,
    unique_ptr_ProfilerEventsProcessor, unique_ptr_ProfilerExtension, unique_ptr_RegularNode, unique_ptr_RootNode,
    unique_ptr_TestPlatform, unique_ptr_WasmStreaming, unique_ptr_WeakData, unique_ptr_aa5e, unique_ptr_usize_array,
};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_node_5fd7, __tree_node_destructor};
use crate::lib::__utility::pair::pair_const_string_SymbolInfo;
use crate::lib::string::basic_string;
use crate::opaque::__value_type_string_SymbolInfo;
use crate::test_::cctest::cctest::{
    ApiTestFuzzer, ApiTestFuzzer_vtable, InitializedHandleScopeImpl, TestPlatform, TestPlatform_vtable,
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
    EmbedderGraphBuilder_Group_vtable,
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

impl __Cr_default_delete_b7b17<EmbedderGraphBuilder_Group> {
    #[inline]
    pub unsafe fn call_Group_ptr(self, __ptr: *mut EmbedderGraphBuilder_Group) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmbedderGraphBuilder_Group_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode> {
    #[inline]
    pub unsafe fn call_RegularNode_ptr(self, __ptr: *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode_vtable)).delete)(
                __ptr,
            );
        }
    }
}

impl __Cr_default_delete_b7b17<EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode> {
    #[inline]
    pub unsafe fn call_RootNode_ptr(self, __ptr: *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MockPlatform> {
    #[inline]
    pub unsafe fn __Cr_call_MockPlatform_ptr_const_f2808(self, __ptr: *mut MockPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MockPlatform_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MockTraceObject> {
    #[inline]
    pub unsafe fn call_MockTraceObject_ptr(self, __ptr: *mut MockTraceObject) {
        if !__ptr.is_null() {
            MockTraceObject::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<MockTracingPlatform> {
    #[inline]
    pub unsafe fn call_MockTracingPlatform_ptr(self, __ptr: *mut MockTracingPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MockTracingPlatform_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ApiTestFuzzer> {
    #[inline]
    pub unsafe fn call_ApiTestFuzzer_ptr(self, __ptr: *mut ApiTestFuzzer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ApiTestFuzzer_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FunctionExtension> {
    #[inline]
    pub unsafe fn call_FunctionExtension_ptr(self, __ptr: *mut FunctionExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionExtension_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<InitializedHandleScopeImpl> {
    #[inline]
    pub unsafe fn call_InitializedHandleScopeImpl_ptr(self, __ptr: *mut InitializedHandleScopeImpl) {
        if !__ptr.is_null() {
            InitializedHandleScopeImpl::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<NativeFunctionExtension> {
    #[inline]
    pub unsafe fn call_NativeFunctionExtension_ptr(self, __ptr: *mut NativeFunctionExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NativeFunctionExtension_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TestPlatform> {
    #[inline]
    pub unsafe fn call_TestPlatform_ptr(self, __ptr: *mut TestPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestPlatform_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmStreaming> {
    #[inline]
    pub unsafe fn call_WasmStreaming_ptr(self, __ptr: *mut WasmStreaming) {
        if !__ptr.is_null() {
            WasmStreaming::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<PrintExtension> {
    #[inline]
    pub unsafe fn __Cr_call_PrintExtension_ptr_const_e1cb1(self, __ptr: *mut PrintExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PrintExtension_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ProfilerExtension> {
    #[inline]
    pub unsafe fn call_ProfilerExtension_ptr(self, __ptr: *mut ProfilerExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfilerExtension_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MockTaskRunner> {
    #[inline]
    pub unsafe fn __Cr_call_MockTaskRunner_ptr_const_41b01(self, __ptr: *mut MockTaskRunner) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MockTaskRunner_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<KangarooThread> {
    #[inline]
    pub unsafe fn call_KangarooThread_ptr(self, __ptr: *mut KangarooThread) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const KangarooThread_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<LockIsolateAndCalculateFibSharedContextThread> {
    #[inline]
    pub unsafe fn call_LockIsolateAndCalculateFibSharedContextThread_ptr(
        self,
        __ptr: *mut LockIsolateAndCalculateFibSharedContextThread,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LockIsolateAndCalculateFibSharedContextThread_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DiscardedSamplesDelegateImpl> {
    #[inline]
    pub unsafe fn call_DiscardedSamplesDelegateImpl_ptr(self, __ptr: *mut DiscardedSamplesDelegateImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DiscardedSamplesDelegateImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MockPlatform_MockTaskRunner> {
    #[inline]
    pub unsafe fn __Cr_call_MockTaskRunner_ptr_const_445b8(self, __ptr: *mut MockPlatform_MockTaskRunner) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MockPlatform_MockTaskRunner_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<crate::test_::cctest::test_profile_generator::MockPlatform> {
    #[inline]
    pub unsafe fn __Cr_call_MockPlatform_ptr_const_24cdb(
        self,
        __ptr: *mut crate::test_::cctest::test_profile_generator::MockPlatform,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::test_::cctest::test_profile_generator::MockPlatform_vtable)).delete)(
                __ptr,
            );
        }
    }
}

impl rt::Destroy for unique_ptr_Group {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Group) { unique_ptr_Group::__Cr_dtor_a1b1f(this) }
}

impl rt::Destroy for unique_ptr_RegularNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RegularNode) { unique_ptr_RegularNode::__Cr_dtor_6a1f1(this) }
}

impl rt::Destroy for unique_ptr_RootNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RootNode) { unique_ptr_RootNode::__Cr_dtor_ecfb8(this) }
}

impl rt::Destroy for __Cr_unique_ptr_MockPlatform_759ea {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_MockPlatform_759ea) {
        __Cr_unique_ptr_MockPlatform_759ea::__Cr_dtor_5d02e(this)
    }
}

impl rt::Destroy for unique_ptr_MockTraceObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MockTraceObject) { unique_ptr_MockTraceObject::__Cr_dtor_1a1c5(this) }
}

impl rt::Destroy for unique_ptr_MockTracingPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MockTracingPlatform) {
        unique_ptr_MockTracingPlatform::__Cr_dtor_b1a6b(this)
    }
}

impl rt::Destroy for unique_ptr_ApiTestFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ApiTestFuzzer) { unique_ptr_ApiTestFuzzer::__Cr_dtor_94c67(this) }
}

impl rt::Destroy for unique_ptr_FunctionExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FunctionExtension) { unique_ptr_FunctionExtension::__Cr_dtor_ae3a9(this) }
}

impl rt::Destroy for unique_ptr_NativeFunctionExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NativeFunctionExtension) {
        unique_ptr_NativeFunctionExtension::__Cr_dtor_d8e28(this)
    }
}

impl rt::Destroy for unique_ptr_TestPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TestPlatform) { unique_ptr_TestPlatform::__Cr_dtor_98b38(this) }
}

impl rt::Destroy for unique_ptr_WeakData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WeakData) { unique_ptr_WeakData::__Cr_dtor_e449d(this) }
}

impl rt::Destroy for unique_ptr_07b3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_07b3) { unique_ptr_07b3::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_aa5e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_aa5e) { unique_ptr_aa5e::__Cr_dtor_87c4e(this) }
}

impl rt::Destroy for unique_ptr_9bdb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9bdb) { unique_ptr_9bdb::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_204b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_204b) { unique_ptr_204b::__Cr_dtor_c1fd1(this) }
}

impl rt::Destroy for unique_ptr_9ce7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9ce7) { unique_ptr_9ce7::__Cr_dtor_2aa53(this) }
}

impl rt::Destroy for unique_ptr_WasmStreaming {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmStreaming) { unique_ptr_WasmStreaming::__Cr_dtor_8e4e9(this) }
}

impl rt::Destroy for unique_ptr_CpuProfiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CpuProfiler) { unique_ptr_CpuProfiler::__Cr_dtor_cff89(this) }
}

impl rt::Destroy for __Cr_unique_ptr_PrintExtension_e2e10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_PrintExtension_e2e10) {
        __Cr_unique_ptr_PrintExtension_e2e10::__Cr_dtor_342c5(this)
    }
}

impl rt::Destroy for unique_ptr_ProfilerEventsProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ProfilerEventsProcessor) {
        unique_ptr_ProfilerEventsProcessor::__Cr_dtor_1a918(this)
    }
}

impl rt::Destroy for unique_ptr_ProfilerExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ProfilerExtension) { unique_ptr_ProfilerExtension::__Cr_dtor_7a576(this) }
}

impl rt::Destroy for __Cr_unique_ptr_MockTaskRunner_4a30b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_MockTaskRunner_4a30b) {
        __Cr_unique_ptr_MockTaskRunner_4a30b::__Cr_dtor_b55a7(this)
    }
}

impl rt::Destroy for unique_ptr_DelayedEvent_WasmModuleDecoded {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DelayedEvent_WasmModuleDecoded) {
        unique_ptr_DelayedEvent_WasmModuleDecoded::__Cr_dtor_899cb(this)
    }
}

impl rt::Destroy for unique_ptr_KangarooThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_KangarooThread) { unique_ptr_KangarooThread::__Cr_dtor_26b34(this) }
}

impl rt::Destroy for unique_ptr_8c68 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8c68) { unique_ptr_8c68::__Cr_dtor_74bba(this) }
}

impl rt::Destroy for unique_ptr_DiscardedSamplesDelegateImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DiscardedSamplesDelegateImpl) {
        unique_ptr_DiscardedSamplesDelegateImpl::__Cr_dtor_0326c(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_MockPlatform_d8028 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_MockPlatform_d8028) {
        __Cr_unique_ptr_MockPlatform_d8028::__Cr_dtor_3fcae(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_MockTaskRunner_b73b9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_MockTaskRunner_b73b9) {
        __Cr_unique_ptr_MockTaskRunner_b73b9::__Cr_dtor_76ce6(this)
    }
}

impl unique_ptr_Node {
    #[inline]
    pub unsafe fn new_Group_f6f0(__u: *mut unique_ptr_Group) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_Group::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<EmbedderGraph_Node>::new::<EmbedderGraphBuilder_Group>(
            *unique_ptr_Group::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_RootNode_fdd3(__u: *mut unique_ptr_RootNode) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_RootNode::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<EmbedderGraph_Node>::new::<
            EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode,
        >(*unique_ptr_RootNode::get_deleter(__u));
        this
    }
}

impl unique_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_WasmStreaming_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_WasmStreaming_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8e4e9(this: *mut Self) {
        Self::reset_WasmStreaming_ptr(this, std::ptr::null_mut::<WasmStreaming>());
    }

    #[inline]
    pub unsafe fn reset_WasmStreaming_ptr(this: *mut Self, __p: *mut WasmStreaming) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmStreaming> { _empty: 0, _of: std::marker::PhantomData }
                .call_WasmStreaming_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Platform_41566 {
    #[inline]
    pub unsafe fn op_assign_TestPlatform_4b58(this: *mut Self, __u: *mut unique_ptr_TestPlatform) -> *mut Self {
        Self::__Cr_reset_Platform_ptr_060ba(this, unique_ptr_TestPlatform::release(__u) as *mut Platform);
        this
    }
}

impl unique_ptr_Group {
    #[inline]
    pub unsafe fn __Cr_dtor_a1b1f(this: *mut Self) {
        Self::reset_Group_ptr(this, std::ptr::null_mut::<EmbedderGraphBuilder_Group>());
    }

    #[inline]
    pub unsafe fn reset_Group_ptr(this: *mut Self, __p: *mut EmbedderGraphBuilder_Group) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<EmbedderGraphBuilder_Group> { _empty: 0, _of: std::marker::PhantomData }
                .call_Group_ptr(tmp);
        }
    }
}

impl unique_ptr_RegularNode {
    #[inline]
    pub unsafe fn __Cr_dtor_6a1f1(this: *mut Self) {
        Self::reset_RegularNode_ptr(
            this,
            std::ptr::null_mut::<EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode>(),
        );
    }

    #[inline]
    pub unsafe fn reset_RegularNode_ptr(
        this: *mut Self,
        __p: *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<EmbedderGraphBuilderForNativeSnapshotObjectId_RegularNode> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_RegularNode_ptr(tmp);
        }
    }
}

impl unique_ptr_RootNode {
    #[inline]
    pub unsafe fn __Cr_dtor_ecfb8(this: *mut Self) {
        Self::reset_RootNode_ptr(this, std::ptr::null_mut::<EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode>());
    }

    #[inline]
    pub unsafe fn reset_RootNode_ptr(
        this: *mut Self,
        __p: *mut EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<EmbedderGraphBuilderForNativeSnapshotObjectId_RootNode> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_RootNode_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_MockPlatform_759ea {
    #[inline]
    pub unsafe fn __Cr_dtor_5d02e(this: *mut Self) {
        Self::__Cr_reset_MockPlatform_ptr_1a0fb(this, std::ptr::null_mut::<MockPlatform>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_MockPlatform_ptr_1a0fb(this: *mut Self, __p: *mut MockPlatform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MockPlatform> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_MockPlatform_ptr_const_f2808(tmp);
        }
    }
}

impl unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn __Cr_dtor_1a1c5(this: *mut Self) {
        Self::reset_MockTraceObject_ptr(this, std::ptr::null_mut::<MockTraceObject>());
    }

    #[inline]
    pub unsafe fn reset_MockTraceObject_ptr(this: *mut Self, __p: *mut MockTraceObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MockTraceObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_MockTraceObject_ptr(tmp);
        }
    }
}

impl unique_ptr_MockTracingPlatform {
    #[inline]
    pub unsafe fn __Cr_dtor_b1a6b(this: *mut Self) {
        Self::reset_MockTracingPlatform_ptr(this, std::ptr::null_mut::<MockTracingPlatform>());
    }

    #[inline]
    pub unsafe fn reset_MockTracingPlatform_ptr(this: *mut Self, __p: *mut MockTracingPlatform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MockTracingPlatform> { _empty: 0, _of: std::marker::PhantomData }
                .call_MockTracingPlatform_ptr(tmp);
        }
    }
}

impl unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn __Cr_dtor_94c67(this: *mut Self) {
        Self::reset_ApiTestFuzzer_ptr(this, std::ptr::null_mut::<ApiTestFuzzer>());
    }

    #[inline]
    pub unsafe fn reset_ApiTestFuzzer_ptr(this: *mut Self, __p: *mut ApiTestFuzzer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ApiTestFuzzer> { _empty: 0, _of: std::marker::PhantomData }
                .call_ApiTestFuzzer_ptr(tmp);
        }
    }
}

impl unique_ptr_FunctionExtension {
    #[inline]
    pub unsafe fn __Cr_dtor_ae3a9(this: *mut Self) {
        Self::reset_FunctionExtension_ptr(this, std::ptr::null_mut::<FunctionExtension>());
    }

    #[inline]
    pub unsafe fn reset_FunctionExtension_ptr(this: *mut Self, __p: *mut FunctionExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FunctionExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_FunctionExtension_ptr(tmp);
        }
    }
}

impl unique_ptr_InitializedHandleScopeImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_ac3bb(this: *mut Self) {
        Self::reset_InitializedHandleScopeImpl_ptr(this, std::ptr::null_mut::<InitializedHandleScopeImpl>());
    }

    #[inline]
    pub unsafe fn reset_InitializedHandleScopeImpl_ptr(this: *mut Self, __p: *mut InitializedHandleScopeImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InitializedHandleScopeImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_InitializedHandleScopeImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_NativeFunctionExtension {
    #[inline]
    pub unsafe fn __Cr_dtor_d8e28(this: *mut Self) {
        Self::reset_NativeFunctionExtension_ptr(this, std::ptr::null_mut::<NativeFunctionExtension>());
    }

    #[inline]
    pub unsafe fn reset_NativeFunctionExtension_ptr(this: *mut Self, __p: *mut NativeFunctionExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<NativeFunctionExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_NativeFunctionExtension_ptr(tmp);
        }
    }
}

impl unique_ptr_TestPlatform {
    #[inline]
    pub unsafe fn __Cr_dtor_98b38(this: *mut Self) {
        Self::reset_TestPlatform_ptr(this, std::ptr::null_mut::<TestPlatform>());
    }

    #[inline]
    pub unsafe fn reset_TestPlatform_ptr(this: *mut Self, __p: *mut TestPlatform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TestPlatform> { _empty: 0, _of: std::marker::PhantomData }
                .call_TestPlatform_ptr(tmp);
        }
    }
}

impl unique_ptr_aa5e {
    #[inline]
    pub unsafe fn __Cr_dtor_87c4e(this: *mut Self) {
        Self::reset___tree_node_5fd7_ptr(this, std::ptr::null_mut::<__tree_node_5fd7>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_5fd7_ptr(this: *mut Self, __p: *mut __tree_node_5fd7) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_5fd7>>::call___tree_node_5fd7_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_9ce7 {
    #[inline]
    pub unsafe fn __Cr_dtor_2aa53(this: *mut Self) {
        Self::reset___tree_node_98ed_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>>(
            ),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_98ed_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_ba38>::call___tree_node_98ed_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl __Cr_unique_ptr_PrintExtension_e2e10 {
    #[inline]
    pub unsafe fn __Cr_dtor_342c5(this: *mut Self) {
        Self::__Cr_reset_PrintExtension_ptr_09a65(this, std::ptr::null_mut::<PrintExtension>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_PrintExtension_ptr_09a65(this: *mut Self, __p: *mut PrintExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PrintExtension> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_PrintExtension_ptr_const_e1cb1(tmp);
        }
    }
}

impl unique_ptr_ProfilerExtension {
    #[inline]
    pub unsafe fn __Cr_dtor_7a576(this: *mut Self) {
        Self::reset_ProfilerExtension_ptr(this, std::ptr::null_mut::<ProfilerExtension>());
    }

    #[inline]
    pub unsafe fn reset_ProfilerExtension_ptr(this: *mut Self, __p: *mut ProfilerExtension) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ProfilerExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_ProfilerExtension_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_MockTaskRunner_4a30b {
    #[inline]
    pub unsafe fn __Cr_dtor_b55a7(this: *mut Self) {
        Self::__Cr_reset_MockTaskRunner_ptr_f7c84(this, std::ptr::null_mut::<MockTaskRunner>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_MockTaskRunner_ptr_f7c84(this: *mut Self, __p: *mut MockTaskRunner) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_MockTaskRunner_ptr_const_41b01(tmp);
        }
    }
}

impl unique_ptr_KangarooThread {
    #[inline]
    pub unsafe fn __Cr_dtor_26b34(this: *mut Self) {
        Self::reset_KangarooThread_ptr(this, std::ptr::null_mut::<KangarooThread>());
    }

    #[inline]
    pub unsafe fn reset_KangarooThread_ptr(this: *mut Self, __p: *mut KangarooThread) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<KangarooThread> { _empty: 0, _of: std::marker::PhantomData }
                .call_KangarooThread_ptr(tmp);
        }
    }
}

impl unique_ptr_8c68 {
    #[inline]
    pub unsafe fn __Cr_dtor_74bba(this: *mut Self) {
        Self::reset_LockIsolateAndCalculateFibSharedContextThread_ptr(
            this,
            std::ptr::null_mut::<LockIsolateAndCalculateFibSharedContextThread>(),
        );
    }

    #[inline]
    pub unsafe fn reset_LockIsolateAndCalculateFibSharedContextThread_ptr(
        this: *mut Self,
        __p: *mut LockIsolateAndCalculateFibSharedContextThread,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LockIsolateAndCalculateFibSharedContextThread> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_LockIsolateAndCalculateFibSharedContextThread_ptr(tmp);
        }
    }
}

impl unique_ptr_DiscardedSamplesDelegateImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_0326c(this: *mut Self) {
        Self::reset_DiscardedSamplesDelegateImpl_ptr(this, std::ptr::null_mut::<DiscardedSamplesDelegateImpl>());
    }

    #[inline]
    pub unsafe fn reset_DiscardedSamplesDelegateImpl_ptr(this: *mut Self, __p: *mut DiscardedSamplesDelegateImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DiscardedSamplesDelegateImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_DiscardedSamplesDelegateImpl_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_MockPlatform_d8028 {
    #[inline]
    pub unsafe fn __Cr_dtor_3fcae(this: *mut Self) {
        Self::__Cr_reset_MockPlatform_ptr_f2b2e(
            this,
            std::ptr::null_mut::<crate::test_::cctest::test_profile_generator::MockPlatform>(),
        );
    }

    #[inline]
    pub unsafe fn __Cr_reset_MockPlatform_ptr_f2b2e(
        this: *mut Self,
        __p: *mut crate::test_::cctest::test_profile_generator::MockPlatform,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<crate::test_::cctest::test_profile_generator::MockPlatform> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .__Cr_call_MockPlatform_ptr_const_24cdb(tmp);
        }
    }
}

impl __Cr_unique_ptr_MockTaskRunner_b73b9 {
    #[inline]
    pub unsafe fn __Cr_dtor_76ce6(this: *mut Self) {
        Self::__Cr_reset_MockTaskRunner_ptr_4fe76(this, std::ptr::null_mut::<MockPlatform_MockTaskRunner>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_MockTaskRunner_ptr_4fe76(this: *mut Self, __p: *mut MockPlatform_MockTaskRunner) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MockPlatform_MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_MockTaskRunner_ptr_const_445b8(tmp);
        }
    }
}

impl rt::Destroy for unique_ptr_usize_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_usize_array) { unique_ptr_usize_array::__Cr_dtor_1d923(this) }
}

impl rt::Destroy for unique_ptr_LineTick_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LineTick_array) { unique_ptr_LineTick_array::__Cr_dtor_1d923(this) }
}

#[inline]
pub unsafe fn make_unique_MockTraceObject_8786(
    __args: i8,
    __args_2: *mut basic_string<i8>,
    __args_3: *mut usize,
    __args_4: *mut usize,
    __args_5: *mut i32,
    __args_6: *mut u32,
    __args_7: *mut isize,
) -> unique_ptr_MockTraceObject {
    rt::temp!(t_2, basic_string<i8>);
    let p_1 = rt::operator_new(size_of::<MockTraceObject>()) as *mut MockTraceObject;
    MockTraceObject::ctor(
        p_1,
        __args,
        {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), __args_2);
            t_2.live()
        },
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6 as i32,
        *__args_7,
    );
    unique_ptr_MockTraceObject::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_FunctionExtension_0() -> unique_ptr_FunctionExtension {
    let p_1 = rt::operator_new(size_of::<FunctionExtension>()) as *mut FunctionExtension;
    FunctionExtension::ctor(p_1);
    unique_ptr_FunctionExtension::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_NativeFunctionExtension_0(
    name: *const i8,
    source: *const i8,
    fun: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) -> unique_ptr_NativeFunctionExtension {
    let p_1 = rt::operator_new(size_of::<NativeFunctionExtension>()) as *mut NativeFunctionExtension;
    NativeFunctionExtension::ctor(p_1, name, source, fun);
    unique_ptr_NativeFunctionExtension::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_PrintExtension_0() -> __Cr_unique_ptr_PrintExtension_e2e10 {
    let p_1 = rt::operator_new(size_of::<PrintExtension>()) as *mut PrintExtension;
    PrintExtension::ctor(p_1);
    __Cr_unique_ptr_PrintExtension_e2e10::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ProfilerExtension_0() -> unique_ptr_ProfilerExtension {
    let p_1 = rt::operator_new(size_of::<ProfilerExtension>()) as *mut ProfilerExtension;
    ProfilerExtension::ctor(p_1);
    unique_ptr_ProfilerExtension::new_165(p_1)
}
