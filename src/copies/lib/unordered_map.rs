// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use std::marker::PhantomData;
use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::lib::hash_table::{
    HashNodeConstant, HashNodeContext, HashNodeCpuProfiler, HashNodeI32I32Pair, HashNodeI32String,
    HashNodeModuleTypeIndex, HashNodeNativeContextTagInfo, HashNodeObjectString, HashNodeOpIndexNodeBase,
    HashNodeOpIndexSnapshotTableKey, HashNodeScriptData, HashNodeU32JSDispatchHandle, HashNodeU32U32, HashNodeUsizePtr,
    HashNodeV8DebuggerBarrier, HashNodeV8DebuggerId, HashNodeVariableTrackerState, HashNodeVirtualObject,
    HashNodeVoidUsize, HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, HashTableCpuProfiler,
    __hash_const_iterator, __hash_iterator,
};
use crate::lib::map::MapV8InspectorSessionImpl;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr, weak_ptr};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::string;
use crate::lib::tuple::{
    forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_4_args, forward_as_tuple_with_arg, tuple_1, tuple_2,
    tuple_3,
};
use crate::lib::unordered_map::{
    BranchHintInfo, CallProbabilities, UnorderedMapBuiltin, UnorderedMapCharacterRange, UnorderedMapCodeToLogPerModule,
    UnorderedMapContext, UnorderedMapDebugSideTable, UnorderedMapEqualCodeToLogPerModule,
    UnorderedMapEqualHeapObjectHandle, UnorderedMapEqualModuleHandle, UnorderedMapEqualProcessedFeedback,
    UnorderedMapEqualProfileNode, UnorderedMapEqualPropertyAccessInfo, UnorderedMapEqualStackFrame,
    UnorderedMapEqualString, UnorderedMapHasherCodeToLogPerModule, UnorderedMapHasherEphemeronHashTable,
    UnorderedMapHasherFunctionSig, UnorderedMapHasherGapJumpRecordRecord, UnorderedMapHasherHeapObjectHandle,
    UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo, UnorderedMapHasherHeapObjectUnorderedSet,
    UnorderedMapHasherI32Pair, UnorderedMapHasherI32ValueNode, UnorderedMapHasherMap, UnorderedMapHasherModuleHandle,
    UnorderedMapHasherOpIndexSnapshotTableKey, UnorderedMapHasherPerIsolateThreadData,
    UnorderedMapHasherProcessedFeedback, UnorderedMapHasherProfileNode, UnorderedMapHasherPropertyAccessInfo,
    UnorderedMapHasherStackFrame, UnorderedMapHasherString, UnorderedMapHasherU32ContextHash,
    UnorderedMapHasherU32JSDispatchHandle, UnorderedMapHasherUsizePair,
    UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, UnorderedMapI32I32Pair, UnorderedMapI32Map,
    UnorderedMapI32Pair, UnorderedMapI32Scope, UnorderedMapI32String, UnorderedMapI32UnorderedSet,
    UnorderedMapI32VectorI32, UnorderedMapInlinedAllocation, UnorderedMapModuleTypeIndex,
    UnorderedMapNativeContextTagInfo, UnorderedMapNodeI32, UnorderedMapNodeIsizePair, UnorderedMapNodeValueNode,
    UnorderedMapObjectI32, UnorderedMapObjectString, UnorderedMapOpIndexNodeBase, UnorderedMapOpIndexSnapshotTableKey,
    UnorderedMapPackNode, UnorderedMapPairZoneAllocator, UnorderedMapProfileStackTrace, UnorderedMapPropertyPreview,
    UnorderedMapScopeInfoHandle, UnorderedMapScopeInfoTagged, UnorderedMapScriptData, UnorderedMapU32Builtin,
    UnorderedMapU32ContextHash, UnorderedMapU32JSDispatchHandle, UnorderedMapU32U32, UnorderedMapUsizeI32,
    UnorderedMapUsizePtr, UnorderedMapV8DebuggerBarrier, UnorderedMapV8DebuggerId, UnorderedMapV8DebuggerScript,
    UnorderedMapVoidUsize, UnorderedMapWasmCode, UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    __hash_map_const_iterator, __hash_map_iterator, eq, eq_hash_const_iterator, unordered_map,
};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairBasePageConst, PairIsolateHashMapIteratorIsolate,
    PairWasmCodeHashValueTypeHashMapIterator, pair, piecewise_construct_t, swap_mut_equal_to,
};
use crate::lib::vector::VectorUsizePairUsize;
use crate::src::base::hashing::hash;
use crate::src::base::strong_alias::{HashStrongAlias, JSDispatchHandle};
use crate::src::base::thread_id::ThreadId;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::compiler::node;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::{Constant, RpoNumber};
use crate::src::compiler::backend::jump_threading::{GapJumpRecordRecord, RpoNumberHash};
use crate::src::compiler::escape_analysis::{VariableTrackerState, VirtualObject};
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSourceEqual, FeedbackSourceHash};
use crate::src::compiler::js_heap_broker::{PropertyAccessTarget, PropertyAccessTargetEqual, PropertyAccessTargetHash};
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableKeyOpIndex_2;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::lib::utility::swap_mut_native_module;
use crate::src::execution::isolate;
use crate::src::execution::isolate::{PerIsolateThreadData, ThreadDataTableHasher};
use crate::src::handles::handles::{DirectHandle, Handle, HandleEqualTo, HandleHash, Handle_2};
use crate::src::heap::base_page::{BasePage, HashBasePage};
use crate::src::heap::marking_worklist::ContextHash;
use crate::src::heap::memory_chunk::{HashMemoryChunk_2, MemoryChunk};
use crate::src::heap::object_stats::JSObjectFieldStats;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger::{CachedStackFrameKey, CachedStackFrameKeyEqual, CachedStackFrameKeyHash};
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_stack_trace_impl::StackFrame;
use crate::src::maglev::maglev_ir::{InlinedAllocation, Node, NodeBase, ValueNode};
use crate::src::objects::cell::Cell;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::module::{Module, ModuleHandleEqual, ModuleHandleHash};
use crate::src::objects::objects::{KeyEqualSafe, Object, ObjectHasher};
use crate::src::objects::script::Script;
use crate::src::objects::source_text_module::{StringHandleEqual, StringHandleHash, UnorderedStringSet};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::JSPrototype;
use crate::src::profiler::allocation_tracker::AllocationTracker;
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::profiler::heap_snapshot_generator::NativeContextTagInfo;
use crate::src::profiler::profile_generator::{CodeEntryAndPosition, ProfileNode, ProfileNodeEquals, ProfileNodeHasher};
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_debug::DebugSideTable;
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, ImportWrapperCacheKeyHash};
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{ZoneUnorderedSetInlinedAllocation, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetI32Allocator;
use rt::{Place as _, Ptr, Text as _};

impl UnorderedMapHasherI32ValueNode {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> { self.p() }
}

impl UnorderedMapHasherI32Pair {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> { self.p() }
}

impl UnorderedMapHasherU32ContextHash {
    #[inline]
    pub unsafe fn call(self, __x: pair<usize, u32>) -> usize { ContextHash { _empty: 0 }.call(__x.first) }

    #[inline]
    pub unsafe fn call_value(self, __x: usize) -> usize { ContextHash { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherU32JSDispatchHandle {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<JSDispatchHandle, u32>>) -> usize {
        HashStrongAlias { _empty: 0 }.call(__x.first.p())
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<JSDispatchHandle>) -> usize { HashStrongAlias { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherPerIsolateThreadData {
    #[inline]
    pub unsafe fn call(self, __x: pair<ThreadId, Ptr<PerIsolateThreadData>>) -> usize {
        ThreadDataTableHasher { _empty: 0 }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: ThreadId) -> usize { ThreadDataTableHasher { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherHeapObjectUnorderedSet {
    #[inline]
    pub unsafe fn call(self, __x: PairBasePageConst) -> usize { HashBasePage { _empty: 0 }.call(__x.first) }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<BasePage>) -> usize { HashBasePage { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherProfileNode {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<CodeEntryAndPosition, Ptr<ProfileNode>>>) -> usize {
        ProfileNodeHasher { _empty: 0 }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: CodeEntryAndPosition) -> usize { ProfileNodeHasher { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherHeapObjectHandle {
    #[inline]
    pub unsafe fn call(self, __x: pair<Handle_2<HeapObject>, usize>) -> usize {
        HandleHash::<HeapObject> { _empty: 0, _of: PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Handle_2<HeapObject>) -> usize {
        HandleHash::<HeapObject> { _empty: 0, _of: PhantomData }.call(__x)
    }
}

impl UnorderedMapHasherModuleHandle {
    #[inline]
    pub unsafe fn call(self, __x: pair<Handle_2<Module>, Ptr<UnorderedStringSet>>) -> usize {
        ModuleHandleHash { _empty: 0 }.call(DirectHandle::from_handle(__x.first))
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Handle_2<Module>) -> usize {
        ModuleHandleHash { _empty: 0 }.call(DirectHandle::from_handle(__x))
    }
}

impl UnorderedMapHasherString {
    #[inline]
    pub unsafe fn call(self, __x: pair<Handle_2<String>, Handle<Object>>) -> usize {
        StringHandleHash { _empty: 0 }.call(DirectHandle::from_handle(__x.first))
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Handle_2<String>) -> usize {
        StringHandleHash { _empty: 0 }.call(DirectHandle::from_handle(__x))
    }
}

impl UnorderedMapHasherUsizePair {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<Ptr<MemoryChunk>, VectorUsizePairUsize>>) -> usize {
        HashMemoryChunk_2 { _empty: 0 }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<MemoryChunk>) -> usize { HashMemoryChunk_2 { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherFunctionSig {
    #[inline]
    pub unsafe fn call_function_sig(self, __x: Ptr<pair<FunctionSig, ModuleTypeIndex>>) -> usize {
        hash::<FunctionSig> { _empty: 0, _of: PhantomData }.call_2(__x.first.p())
    }
}

impl UnorderedMapHasherEphemeronHashTable {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>>) -> usize {
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(__x.first.base.base))
    }
}

impl UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo {
    #[inline]
    pub unsafe fn call_heap_object(self, __x: Ptr<pair<TaggedHeapObject, NativeContextTagInfo>>) -> usize {
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(__x.first.base))
    }
}

impl UnorderedMapHasherMap {
    #[inline]
    pub unsafe fn call(self, __x: pair<Tagged<Map>, JSObjectFieldStats>) -> usize {
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(__x.first.base.base))
    }
}

impl UnorderedMapHasherProcessedFeedback {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<FeedbackSource, Ptr<ProcessedFeedback>>>) -> usize {
        FeedbackSourceHash { _empty: 0 }.call(__x.first.p())
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<FeedbackSource>) -> usize { FeedbackSourceHash { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherPropertyAccessInfo {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<PropertyAccessTarget, PropertyAccessInfo>>) -> usize {
        PropertyAccessTargetHash { _empty: 0 }.call(__x.first.p())
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<PropertyAccessTarget>) -> usize {
        PropertyAccessTargetHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherGapJumpRecordRecord {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>>) -> usize {
        RpoNumberHash { _empty: 0 }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: RpoNumber) -> usize { RpoNumberHash { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherOpIndexSnapshotTableKey {
    #[inline]
    pub unsafe fn call_wasm_memory_address(
        self,
        __x: Ptr<pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>>,
    ) -> usize {
        hash::<WasmMemoryAddress> { _empty: 0, _of: PhantomData }.call_3(__x.first.p())
    }
}

impl UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>>) -> usize {
        ImportWrapperCacheKeyHash { _empty: 0 }.call(__x.first.p())
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<ImportWrapperCacheKey>) -> usize {
        ImportWrapperCacheKeyHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>>) -> usize {
        StackEntryWrapperCacheKeyHash { _empty: 0 }.call(__x.first.p())
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<StackEntryWrapperCacheKey>) -> usize {
        StackEntryWrapperCacheKeyHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherStackFrame {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<CachedStackFrameKey, weak_ptr<StackFrame>>>) -> usize {
        CachedStackFrameKeyHash { _empty: 0 }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: CachedStackFrameKey) -> usize {
        CachedStackFrameKeyHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherCodeToLogPerModule {
    #[inline]
    pub unsafe fn swap(&self, __y: Ptr<Self>) { swap_mut_native_module(self.p().cast(), __y.cast()); }
}

#[inline]
pub unsafe fn swap(__x: Ptr<UnorderedMapHasherCodeToLogPerModule>, __y: Ptr<UnorderedMapHasherCodeToLogPerModule>) {
    __x.swap(__y);
}

impl UnorderedMapEqualProfileNode {
    #[inline]
    pub unsafe fn call(
        self,
        __x: Ptr<pair<CodeEntryAndPosition, Ptr<ProfileNode>>>,
        __y: Ptr<pair<CodeEntryAndPosition, Ptr<ProfileNode>>>,
    ) -> bool {
        ProfileNodeEquals { _empty: 0 }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_value(
        self,
        __x: Ptr<pair<CodeEntryAndPosition, Ptr<ProfileNode>>>,
        __y: CodeEntryAndPosition,
    ) -> bool {
        ProfileNodeEquals { _empty: 0 }.call(__x.first, __y)
    }
}

impl UnorderedMapEqualHeapObjectHandle {
    #[inline]
    pub unsafe fn call(self, __x: pair<Handle_2<HeapObject>, usize>, __y: pair<Handle_2<HeapObject>, usize>) -> bool {
        HandleEqualTo::<HeapObject> { _empty: 0, _of: PhantomData }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: pair<Handle_2<HeapObject>, usize>, __y: Handle_2<HeapObject>) -> bool {
        HandleEqualTo::<HeapObject> { _empty: 0, _of: PhantomData }.call(__x.first, __y)
    }
}

impl UnorderedMapEqualModuleHandle {
    #[inline]
    pub unsafe fn call(
        self,
        __x: pair<Handle_2<Module>, Ptr<UnorderedStringSet>>,
        __y: pair<Handle_2<Module>, Ptr<UnorderedStringSet>>,
    ) -> bool {
        ModuleHandleEqual { _empty: 0 }.call(DirectHandle::from_handle(__x.first), DirectHandle::from_handle(__y.first))
    }

    #[inline]
    pub unsafe fn call_value(
        self,
        __x: pair<Handle_2<Module>, Ptr<UnorderedStringSet>>,
        __y: Handle_2<Module>,
    ) -> bool {
        ModuleHandleEqual { _empty: 0 }.call(DirectHandle::from_handle(__x.first), DirectHandle::from_handle(__y))
    }
}

impl UnorderedMapEqualString {
    #[inline]
    pub unsafe fn call(
        self,
        __x: pair<Handle_2<String>, Handle<Object>>,
        __y: pair<Handle_2<String>, Handle<Object>>,
    ) -> bool {
        StringHandleEqual { _empty: 0 }.call(DirectHandle::from_handle(__x.first), DirectHandle::from_handle(__y.first))
    }

    #[inline]
    pub unsafe fn call_value(self, __x: pair<Handle_2<String>, Handle<Object>>, __y: Handle_2<String>) -> bool {
        StringHandleEqual { _empty: 0 }.call(DirectHandle::from_handle(__x.first), DirectHandle::from_handle(__y))
    }
}

impl UnorderedMapEqualProcessedFeedback {
    #[inline]
    pub unsafe fn call(
        self,
        __x: Ptr<pair<FeedbackSource, Ptr<ProcessedFeedback>>>,
        __y: Ptr<pair<FeedbackSource, Ptr<ProcessedFeedback>>>,
    ) -> bool {
        FeedbackSourceEqual { _empty: 0 }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_value(
        self,
        __x: Ptr<pair<FeedbackSource, Ptr<ProcessedFeedback>>>,
        __y: FeedbackSource,
    ) -> bool {
        FeedbackSourceEqual { _empty: 0 }.call(__x.first, __y)
    }
}

impl UnorderedMapEqualPropertyAccessInfo {
    #[inline]
    pub unsafe fn call(
        self,
        __x: Ptr<pair<PropertyAccessTarget, PropertyAccessInfo>>,
        __y: Ptr<pair<PropertyAccessTarget, PropertyAccessInfo>>,
    ) -> bool {
        PropertyAccessTargetEqual { _empty: 0 }.call(__x.first.p(), __y.first.p())
    }

    #[inline]
    pub unsafe fn call_value(
        self,
        __x: Ptr<pair<PropertyAccessTarget, PropertyAccessInfo>>,
        __y: Ptr<PropertyAccessTarget>,
    ) -> bool {
        PropertyAccessTargetEqual { _empty: 0 }.call(__x.first.p(), __y)
    }
}

impl UnorderedMapEqualStackFrame {
    #[inline]
    pub unsafe fn call(
        self,
        __x: Ptr<pair<CachedStackFrameKey, weak_ptr<StackFrame>>>,
        __y: Ptr<pair<CachedStackFrameKey, weak_ptr<StackFrame>>>,
    ) -> bool {
        CachedStackFrameKeyEqual { _empty: 0 }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_value(
        self,
        __x: Ptr<pair<CachedStackFrameKey, weak_ptr<StackFrame>>>,
        __y: CachedStackFrameKey,
    ) -> bool {
        CachedStackFrameKeyEqual { _empty: 0 }.call(__x.first, __y)
    }
}

impl UnorderedMapEqualCodeToLogPerModule {
    #[inline]
    pub unsafe fn swap(&self, __y: Ptr<Self>) { swap_mut_equal_to::<Ptr<NativeModule>>(self.p().cast(), __y.cast()); }
}

#[inline]
pub unsafe fn swap_unordered_map_equal(
    __x: Ptr<UnorderedMapEqualCodeToLogPerModule>,
    __y: Ptr<UnorderedMapEqualCodeToLogPerModule>,
) {
    __x.swap(__y);
}

impl __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeI32I32Pair>>> {
    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let t = *self;
        self.inc();
        t
    }
}

impl UnorderedMapNodeValueNode {
    #[inline]
    pub unsafe fn construct_copy(&self, __u: Ptr<Self>) { self.__table.construct_copy(__u.__table.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __u: Ptr<Self>) { self.__table.construct_move(__u.__table.p()); }

    #[inline]
    pub unsafe fn assign(&self, __u: Ptr<Self>) -> Ptr<Self> {
        self.__table.assign(__u.__table.p());
        self.p()
    }

    pub unsafe fn index_copy_value_node(&self, __k: Ptr<tuple_3<Ptr<ValueNode>>>) -> Ptr<Ptr<Node>> {
        self.__table
            .__emplace_unique_tuple_2::<Ptr<ValueNode>, i32>(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

impl UnorderedMapPackNode {
    #[inline]
    pub unsafe fn get_allocator(&self) -> ZoneAllocator<pair<OpIndex, Ptr<PackNode>>> {
        ZoneAllocator::from_other(*self.__table.__node_alloc())
    }

    #[inline]
    pub unsafe fn merge(&self, __source: Ptr<Self>) {
        rt::check!(__source.get_allocator().eq(self.get_allocator()), __libcpp_verbose_abort(c"%s".as_ptr(), c"unordered_map:1184: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr() as *mut i8));
        self.__table.__node_handle_merge_unique(__source.__table.p());
    }
}

impl UnorderedMapV8DebuggerBarrier {
    #[inline]
    pub unsafe fn insert_hash_value_type(
        &self,
        p1: __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeV8DebuggerBarrier>>>,
        __x: Ptr<pair<i32, weak_ptr<V8DebuggerBarrier>>>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<HashNodeV8DebuggerBarrier>>> {
        __hash_map_iterator::from___hash_value_type(self.__table.__emplace_unique_pair_2::<false>(__x).first)
    }
}

impl UnorderedMapV8DebuggerId {
    #[inline]
    pub unsafe fn insert_value_v8_debugger_id(
        &self,
        __x: Ptr<pair<i32, V8DebuggerId>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeV8DebuggerId>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeV8DebuggerId>>>, bool>::from_pair(
            self.__table.__emplace_unique_i32_hash_value_type(__x),
        )
    }

    #[inline]
    pub unsafe fn insert_hash_value_type(
        &self,
        p1: __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeV8DebuggerId>>>,
        __x: Ptr<pair<i32, V8DebuggerId>>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<HashNodeV8DebuggerId>>> {
        self.insert_value_v8_debugger_id(__x).first
    }
}

impl UnorderedMapPairZoneAllocator<u32, VariableTrackerState, hash<u32>> {
    #[inline]
    pub unsafe fn insert_pair(
        &self,
        __x: Ptr<pair<u32, VariableTrackerState>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeVariableTrackerState>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeVariableTrackerState>>>, bool>::from_pair(
            self.__table.__emplace_unique_u32(__x),
        )
    }

    #[inline]
    pub unsafe fn insert_u32(
        &self,
        p1: __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeVariableTrackerState>>>,
        __x: Ptr<pair<u32, VariableTrackerState>>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<HashNodeVariableTrackerState>>> {
        self.insert_pair(__x).first
    }
}

impl UnorderedMapPairZoneAllocator<u32, Ptr<VirtualObject>, hash<u32>> {
    #[inline]
    pub unsafe fn insert_pair(
        &self,
        __x: Ptr<pair<u32, Ptr<VirtualObject>>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeVirtualObject>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeVirtualObject>>>, bool>::from_pair(
            self.__table.__emplace_unique_u32(__x),
        )
    }

    #[inline]
    pub unsafe fn insert_u32(
        &self,
        p1: __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeVirtualObject>>>,
        __x: Ptr<pair<u32, Ptr<VirtualObject>>>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<HashNodeVirtualObject>>> {
        self.insert_pair(__x).first
    }
}

impl UnorderedMapObjectString {
    #[inline]
    pub unsafe fn insert_pair(
        &self,
        __x: Ptr<pair<Handle_2<String>, Handle_2<Cell>>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeObjectString>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeObjectString>>>, bool>::from_pair(
            self.__table.__emplace_unique_pair(__x),
        )
    }
}

impl UnorderedMapDebugSideTable {
    #[inline]
    pub unsafe fn emplace_wasm_code(
        &self,
        __args: Ptr<Ptr<WasmCode>>,
        __args_2: Ptr<unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>,
    ) -> PairWasmCodeHashValueTypeHashMapIterator {
        PairWasmCodeHashValueTypeHashMapIterator::from_pair(
            self.__table.__emplace_unique_debug_side_table(__args, __args_2),
        )
    }
}

impl UnorderedMapPairZoneAllocator<i32, Constant, hash<i32>> {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<i32>,
        __args_2: Ptr<Constant>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeConstant>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeConstant>>>, bool>::from_pair(
            self.__table.__emplace_unique_2::<Ptr<Constant>>(__args, __args_2),
        )
    }
}

impl UnorderedMapI32String {
    #[inline]
    pub unsafe fn emplace_string_ref(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<Builtin>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeI32String>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeI32String>>>, bool>::from_pair(
            self.__table.__emplace_unique_2::<Ptr<string>, Ptr<Builtin>, Ptr<string>, Ptr<Builtin>>(__args, __args_2),
        )
    }
}

impl UnorderedMapU32U32 {
    #[inline]
    pub unsafe fn emplace_u32(
        &self,
        __args: Ptr<pair<u32, u32>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeU32U32>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeU32U32>>>, bool>::from_pair(
            self.__table.__emplace_unique_pair_3(__args),
        )
    }
}

impl UnorderedMapUsizePtr {
    #[inline]
    pub unsafe fn emplace_i32(
        &self,
        __args: Ptr<i32>,
        __args_2: Ptr<Ptr<usize>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeUsizePtr>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeUsizePtr>>>, bool>::from_pair(
            self.__table.__emplace_unique_usize(__args, __args_2),
        )
    }
}

impl UnorderedMapContext {
    #[inline]
    pub unsafe fn emplace_piecewise_construct_t(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<usize>>>,
        __args_3: Ptr<tuple_2<Ptr<Ptr<Isolate>>, Ptr<Local<Context>>>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeContext>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeContext>>>, bool>::from_pair(
            self.__table.__emplace_unique_tuple_move_tuple(__args, __args_2, __args_3),
        )
    }
}

impl UnorderedMapVoidUsize {
    #[inline]
    pub unsafe fn emplace_usize(
        &self,
        __args: Ptr<usize>,
        __args_2: Ptr<Ptr<rt::c_void>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeVoidUsize>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeVoidUsize>>>, bool>::from_pair(
            self.__table.__emplace_unique_void(__args, __args_2),
        )
    }
}

impl UnorderedMapModuleTypeIndex {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<FunctionSig>,
        __args_2: Ptr<ModuleTypeIndex>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeModuleTypeIndex>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeModuleTypeIndex>>>, bool>::from_pair(
            self.__table.__emplace_unique_module_type_index(__args, __args_2),
        )
    }
}

impl UnorderedMapNativeContextTagInfo {
    #[inline]
    pub unsafe fn emplace_heap_object_ref(
        &self,
        __args: Ptr<TaggedHeapObject>,
        __args_2: Ptr<NativeContextTagInfo>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeNativeContextTagInfo>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeNativeContextTagInfo>>>, bool>::from_pair(self.__table.__emplace_unique_2::<Ptr<TaggedHeapObject>, NativeContextTagInfo, TaggedHeapObject, NativeContextTagInfo>(__args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_heap_object(
        &self,
        __args: Ptr<TaggedHeapObject>,
        __args_2: Ptr<NativeContextTagInfo>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeNativeContextTagInfo>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeNativeContextTagInfo>>>, bool>::from_pair(
            self.__table
                .__emplace_unique_2::<TaggedHeapObject, NativeContextTagInfo, TaggedHeapObject, NativeContextTagInfo>(
                    __args, __args_2,
                ),
        )
    }

    #[inline]
    pub unsafe fn emplace_js_prototype(
        &self,
        __args: Ptr<TaggedUnion<JSPrototype>>,
        __args_2: Ptr<NativeContextTagInfo>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeNativeContextTagInfo>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeNativeContextTagInfo>>>, bool>::from_pair(
            self.__table.__emplace_unique_native_context_tag_info(__args, __args_2),
        )
    }
}

impl UnorderedMapU32JSDispatchHandle {
    #[inline]
    pub unsafe fn try_emplace(
        &self,
        __k: Ptr<JSDispatchHandle>,
        __args: Ptr<u32>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeU32JSDispatchHandle>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeU32JSDispatchHandle>>>, bool>::from_pair(
            self.__table.__emplace_unique_js_dispatch_handle(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple(__args)),
            ),
        )
    }

    #[inline]
    pub unsafe fn find_mut_js_dispatch_handle(
        &self,
        __k: Ptr<JSDispatchHandle>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<HashNodeU32JSDispatchHandle>>> {
        __hash_map_iterator::from___hash_value_type(self.__table.find_mut_js_dispatch_handle(__k))
    }

    pub unsafe fn index_copy_js_dispatch_handle(&self, __k: Ptr<JSDispatchHandle>) -> Ptr<u32> {
        self.__table
            .__emplace_unique_tuple_tuple_5(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

impl UnorderedMapScriptData {
    #[inline]
    pub unsafe fn try_emplace_move(
        &self,
        __k: Ptr<i32>,
        __args: Ptr<Tagged<Script>>,
        __args_2: Ptr<Ptr<isolate::Isolate>>,
        __args_3: Ptr<Ptr<AllocationTracker>>,
        __args_4: Ptr<DisallowGarbageCollection>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeScriptData>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeScriptData>>>, bool>::from_pair(
            self.__table.__emplace_unique_i32_move(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_with_4_args(__args, __args_2, __args_3, __args_4)),
            ),
        )
    }
}

impl UnorderedMapOpIndexNodeBase {
    #[inline]
    pub unsafe fn insert_or_assign_any(
        &self,
        __k: Ptr<Ptr<NodeBase>>,
        __v: Ptr<V<Any>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeOpIndexNodeBase>>>, bool> {
        let res = pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeOpIndexNodeBase>>>, bool>::from_pair(
            self.__table.__emplace_unique_3::<_, V<Any>>(__k, __v),
        );
        if !res.second {
            res.first.m().second = __v.base;
        }
        res
    }
}

impl UnorderedMapCodeToLogPerModule {
    #[inline]
    pub unsafe fn swap(&self, __u: Ptr<Self>) { self.__table.swap(__u.__table.p()); }
}

impl UnorderedMapOpIndexSnapshotTableKey {
    #[inline]
    pub unsafe fn find_mut_wasm_memory_address(
        &self,
        __k: Ptr<WasmMemoryAddress>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<HashNodeOpIndexSnapshotTableKey>>> {
        __hash_map_iterator::from___hash_value_type(self.__table.find_mut_wasm_memory_address(__k))
    }
}

impl UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn find_mut_stack_entry_wrapper_cache_key(
        &self,
        __k: Ptr<StackEntryWrapperCacheKey>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>> {
        __hash_map_iterator::from___hash_value_type(self.__table.find_mut_stack_entry_wrapper_cache_key(__k))
    }
}

impl UnorderedMapCharacterRange {
    #[inline]
    pub unsafe fn count(&self, __k: Ptr<u32>) -> usize { self.__table.__count_unique_u32(__k) }
}

impl UnorderedMapI32UnorderedSet {
    #[inline]
    pub unsafe fn count_string16(&self, __k: Ptr<String16>) -> usize { self.__table.__count_unique_string16(__k) }
}

impl UnorderedMapInlinedAllocation {
    #[inline]
    pub unsafe fn contains(&self, __k: Ptr<Ptr<InlinedAllocation>>) -> bool {
        !eq_hash_const_iterator(self.find_2(__k), self.end())
    }

    pub unsafe fn at(&self, __k: Ptr<Ptr<InlinedAllocation>>) -> Ptr<Ptr<ZoneUnorderedSetInlinedAllocation>> {
        let i = self.find_mut_2(__k);
        if eq(i, self.end_mut()) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".p());
        }
        i.second.p()
    }
}

impl UnorderedMapU32ContextHash {
    #[inline]
    pub unsafe fn reserve(&self, __n: usize) { self.__table.__reserve_unique(__n); }
}

impl rt::Destroy for UnorderedMapBuiltin {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapBuiltin) { UnorderedMapBuiltin::destroy(&*this) }
}

impl rt::Destroy for UnorderedMapI32VectorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32VectorI32) { UnorderedMapI32VectorI32::destroy(&*this) }
}

impl rt::Destroy for UnorderedMapProfileStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapProfileStackTrace) { UnorderedMapProfileStackTrace::destroy(&*this) }
}

impl rt::Destroy for UnorderedMapUsizeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeI32) { UnorderedMapUsizeI32::destroy_2(&*this) }
}

impl rt::Destroy for UnorderedMapObjectI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapObjectI32) { UnorderedMapObjectI32::destroy_2(&*this) }
}

impl rt::Destroy for UnorderedMapScopeInfoHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapScopeInfoHandle) { UnorderedMapScopeInfoHandle::destroy_2(&*this) }
}

impl rt::Destroy for UnorderedMapScopeInfoTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapScopeInfoTagged) { UnorderedMapScopeInfoTagged::destroy_2(&*this) }
}

impl rt::Destroy for UnorderedMapI32String {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32String) { UnorderedMapI32String::destroy(&*this) }
}

impl rt::Destroy for BranchHintInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchHintInfo) { BranchHintInfo::destroy(&*this) }
}

impl rt::Destroy for UnorderedMapVoidUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapVoidUsize) { UnorderedMapVoidUsize::destroy_2(&*this) }
}

impl rt::Destroy for CallProbabilities {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProbabilities) { CallProbabilities::destroy_2(&*this) }
}

impl rt::Destroy for UnorderedMapI32Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32Scope) { UnorderedMapI32Scope::destroy_2(&*this) }
}

impl rt::Destroy for unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>) {
        unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::destroy_2(&*this)
    }
}

impl rt::Destroy for UnorderedMapWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapWasmCode) { UnorderedMapWasmCode::destroy(&*this) }
}

impl rt::Destroy for UnorderedMapCodeToLogPerModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapCodeToLogPerModule) { UnorderedMapCodeToLogPerModule::destroy(&*this) }
}

impl rt::Destroy for UnorderedMapI32Pair {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32Pair) { UnorderedMapI32Pair::destroy(&*this) }
}

impl rt::Destroy for UnorderedMapPropertyPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapPropertyPreview) { UnorderedMapPropertyPreview::destroy(&*this) }
}

impl UnorderedMapNodeI32 {
    pub unsafe fn index_copy_i32(&self, __k: Ptr<pair<i32, i8>>) -> Ptr<Ptr<node::Node>> {
        self.__table
            .__emplace_unique_i32(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

impl UnorderedMapNodeIsizePair {
    pub unsafe fn index_copy_isize(&self, __k: Ptr<pair<isize, i8>>) -> Ptr<Ptr<node::Node>> {
        self.__table
            .__emplace_unique_tuple_2::<isize, i8>(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

impl UnorderedMapI32Map {
    pub unsafe fn index_i32(&self, __k: Ptr<i32>) -> Ptr<MapV8InspectorSessionImpl> {
        self.__table
            .__emplace_unique_tuple_tuple_4(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

impl UnorderedMapI32I32Pair {
    pub unsafe fn index_i32_pair(&self, __k: Ptr<pair<i32, i32>>) -> Ptr<i32> {
        self.__table
            .__emplace_unique_tuple_tuple_5(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

impl unordered_map<CodeEntryAndPosition, Ptr<ProfileNode>, ProfileNodeHasher, ProfileNodeEquals> {
    pub unsafe fn index(&self, __k: Ptr<CodeEntryAndPosition>) -> Ptr<Ptr<ProfileNode>> {
        self.__table
            .__emplace_unique_code_entry_and_position(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

impl UnorderedMapPropertyPreview {
    pub unsafe fn index_string16(&self, __k: Ptr<String16>) -> Ptr<Ptr<PropertyPreview>> {
        self.__table
            .__emplace_unique_string16(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

impl UnorderedMapU32Builtin {
    pub unsafe fn at_mut_builtin(&self, __k: Ptr<Builtin>) -> Ptr<u32> {
        let i = self.find_mut_2(__k);
        if eq(i, self.end_mut()) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".p());
        }
        i.second.p()
    }
}

impl UnorderedMapV8DebuggerScript {
    pub unsafe fn at_mut(&self, __k: Ptr<String16>) -> Ptr<shared_ptr<V8DebuggerScript>> {
        let i = self.find_mut(__k);
        if eq(i, self.end_mut()) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".p());
        }
        i.second.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_multimap {
    pub __table: HashTableCpuProfiler,
}

impl unordered_multimap {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table: HashTableCpuProfiler::new() } }

    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<isolate::Isolate>,
        __args_2: Ptr<CpuProfiler>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<HashNodeCpuProfiler>>> {
        __hash_map_iterator::from___hash_value_type(self.__table.__emplace_multi(__args, __args_2))
    }

    #[inline]
    pub unsafe fn erase(
        &self,
        __p: __hash_map_iterator<__hash_iterator<Ptr<HashNodeCpuProfiler>>>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<HashNodeCpuProfiler>>> {
        __hash_map_iterator::from___hash_value_type(
            self.__table.erase(__hash_const_iterator::from___hash_node(__p.__i)),
        )
    }

    #[inline]
    pub unsafe fn equal_range(&self, __k: Ptr<Ptr<isolate::Isolate>>) -> PairIsolateHashMapIteratorIsolate {
        PairIsolateHashMapIteratorIsolate::from_pair_4(self.__table.__equal_range_multi(__k))
    }
}
