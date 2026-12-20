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

use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::functional::{HashPtr, equal_to};
use crate::lib::hash_table::{
    HashNodeBasicBlockBasicBlock, HashNodeContext, HashNodeCpuProfiler, HashNodeI32I32Pair, HashNodeI32String,
    HashNodeModuleTypeIndex, HashNodeNativeContextTagInfo, HashNodeObjectString, HashNodeOpIndexNodeBase,
    HashNodeOpIndexSnapshotTableKey, HashNodeProcessedFeedback, HashNodeScriptData, HashNodeU32JSDispatchHandle,
    HashNodeU32U32, HashNodeUsizePtr, HashNodeV8DebuggerBarrier, HashNodeV8DebuggerId, HashNodeVariableTrackerState,
    HashNodeVirtualObjectU32, HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    HashTableBasicBlockBasicBlockHashValueType, HashTableBuiltin, HashTableCallProbabilities, HashTableCharacterRange,
    HashTableCodeToLogPerModule, HashTableContext, HashTableCpuProfiler, HashTableI32FlatHashSet, HashTableI32I32Pair,
    HashTableI32Map, HashTableI32SmallVector, HashTableI32String, HashTableI32UnorderedSet, HashTableModuleTypeIndex,
    HashTableNativeContextTagInfo, HashTableNodeI32Pair, HashTableNodeValueNode, HashTableObjectString,
    HashTableOpIndexNodeBase, HashTableOpIndexSnapshotTableKey, HashTablePackNode, HashTablePackNodeZoneVector,
    HashTableProcessedFeedback, HashTablePropertyPreview, HashTableScopeInfoHandle, HashTableScriptData,
    HashTableU32ContextHash, HashTableU32JSDispatchHandle, HashTableU32U32, HashTableUsizePtr,
    HashTableV8DebuggerBarrier, HashTableV8DebuggerId, HashTableVariableTrackerState, HashTableVirtualObjectU32,
    HashTableWasmGCForegroundTask, HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, __hash_const_iterator,
    __hash_iterator, __hash_table,
};
use crate::lib::map::MapV8InspectorSessionImpl;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr, weak_ptr};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::string;
use crate::lib::tuple::{
    forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_4_args, forward_as_tuple_with_arg, tuple_0, tuple_1,
    tuple_1_2,
};
use crate::lib::unordered_map::{
    BranchHintInfo, CallProbabilities, UnorderedMapBasicBlockBasicBlock, UnorderedMapBuiltin,
    UnorderedMapCallProbabilities, UnorderedMapCharacterRange, UnorderedMapCodeToLogPerModule, UnorderedMapContext,
    UnorderedMapDebugSideTable, UnorderedMapEqualCodeToLogPerModule, UnorderedMapEqualDebugSideTable,
    UnorderedMapEqualHeapObjectHandle, UnorderedMapEqualModuleHandle, UnorderedMapEqualProcessedFeedback,
    UnorderedMapEqualProfileNode, UnorderedMapEqualPropertyAccessInfo, UnorderedMapEqualStackFrame,
    UnorderedMapEqualString, UnorderedMapEqualWeakScriptHandle, UnorderedMapHasherCodeToLogPerModule,
    UnorderedMapHasherDebugSideTable, UnorderedMapHasherEphemeronHashTable, UnorderedMapHasherFunctionSig,
    UnorderedMapHasherGapJumpRecordRecord, UnorderedMapHasherHeapObjectHandle,
    UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo, UnorderedMapHasherHeapObjectUnorderedSet,
    UnorderedMapHasherI32Pair, UnorderedMapHasherI32ValueNode, UnorderedMapHasherMap, UnorderedMapHasherModuleHandle,
    UnorderedMapHasherPerIsolateThreadData, UnorderedMapHasherProcessedFeedback, UnorderedMapHasherProfileNode,
    UnorderedMapHasherPropertyAccessInfo, UnorderedMapHasherStackFrame, UnorderedMapHasherString,
    UnorderedMapHasherU32ContextHash, UnorderedMapHasherU32JSDispatchHandle, UnorderedMapHasherUsizePair,
    UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, UnorderedMapHasherWeakScriptHandle,
    UnorderedMapI32FlatHashSet, UnorderedMapI32I32Pair, UnorderedMapI32Map, UnorderedMapI32Pair, UnorderedMapI32Scope,
    UnorderedMapI32SmallVector, UnorderedMapI32String, UnorderedMapI32UnorderedSet, UnorderedMapI32VectorI32,
    UnorderedMapInlinedAllocation, UnorderedMapModuleTypeIndex, UnorderedMapNativeContextTagInfo, UnorderedMapNodeI32,
    UnorderedMapObjectI32, UnorderedMapObjectString, UnorderedMapOpIndexNodeBase, UnorderedMapOpIndexSnapshotTableKey,
    UnorderedMapPackNode, UnorderedMapPackNodeZoneVector, UnorderedMapPairZoneAllocator, UnorderedMapProfileStackTrace,
    UnorderedMapPropertyPreview, UnorderedMapScopeInfoHandle, UnorderedMapScopeInfoTagged, UnorderedMapScriptData,
    UnorderedMapU32ContextHash, UnorderedMapU32JSDispatchHandle, UnorderedMapU32U32, UnorderedMapUsizeI32,
    UnorderedMapUsizePtr, UnorderedMapV8DebuggerBarrier, UnorderedMapV8DebuggerId, UnorderedMapV8DebuggerScript,
    UnorderedMapVirtualObject, UnorderedMapVoidUsize, UnorderedMapWasmCode, UnorderedMapWasmGCForegroundTask,
    UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, UnorderedMapWeakScriptHandle,
    __hash_map_const_iterator, __hash_map_iterator, eq, eq_hash_const_iterator, unordered_map,
};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairBasePageConst, PairIsolateHashMapIteratorIsolate,
    PairNativeModuleConstWeakScriptHandle, PairWasmCodeConst, PairWasmCodeHashValueTypeHashMapIterator, pair,
    piecewise_construct_t, swap_mut_5,
};
use crate::lib::vector::VectorUsizePairUsize;
use crate::opaque::{HashValueTypeDebugSideTable, HashValueTypeWeakScriptHandle};
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{HashStrongAlias, JSDispatchHandle};
use crate::src::base::thread_id::ThreadId;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::compiler::node;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::backend::jump_threading::{GapJumpRecordRecord, RpoNumberHash};
use crate::src::compiler::escape_analysis::{VariableTrackerState, VirtualObject};
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSourceEqual, FeedbackSourceHash};
use crate::src::compiler::js_heap_broker::{PropertyAccessTarget, PropertyAccessTargetEqual, PropertyAccessTargetHash};
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::lib::tuple::TupleValueNode;
use crate::src::execution::isolate::{PerIsolateThreadData, ThreadDataTableHasher};
use crate::src::handles::handles::{DirectHandle, Handle, HandleEqualTo, HandleHash};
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
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{InlinedAllocation, Node, NodeBase};
use crate::src::objects::cell::Cell;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::module::{Module, ModuleHandleEqual, ModuleHandleHash};
use crate::src::objects::objects::{KeyEqualSafe, Object, ObjectHasher};
use crate::src::objects::scope_info::ScopeInfo;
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
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::Context;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::Isolate;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::Local;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::tuple_2;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::isolate;

impl UnorderedMapHasherI32ValueNode {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self { this }
}

impl UnorderedMapHasherI32Pair {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self { this }
}

impl UnorderedMapHasherU32ContextHash {
    #[inline]
    pub unsafe fn call(self, __x: pair<usize, u32>) -> usize { ContextHash { _empty: 0 }.call(__x.first) }

    #[inline]
    pub unsafe fn call_value(self, __x: usize) -> usize { ContextHash { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherU32JSDispatchHandle {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<JSDispatchHandle, u32>) -> usize {
        HashStrongAlias { _empty: 0 }.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: *const JSDispatchHandle) -> usize { HashStrongAlias { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherPerIsolateThreadData {
    #[inline]
    pub unsafe fn call(self, __x: pair<ThreadId, *mut PerIsolateThreadData>) -> usize {
        ThreadDataTableHasher { _empty: 0 }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: ThreadId) -> usize { ThreadDataTableHasher { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherHeapObjectUnorderedSet {
    #[inline]
    pub unsafe fn call(self, __x: PairBasePageConst) -> usize { HashBasePage { _empty: 0 }.call(__x.first) }

    #[inline]
    pub unsafe fn call_value(self, __x: *mut BasePage) -> usize { HashBasePage { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherProfileNode {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<CodeEntryAndPosition, *mut ProfileNode>) -> usize {
        ProfileNodeHasher { _empty: 0 }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: CodeEntryAndPosition) -> usize { ProfileNodeHasher { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherHeapObjectHandle {
    #[inline]
    pub unsafe fn call(self, __x: pair<Handle<HeapObject>, usize>) -> usize {
        HandleHash::<HeapObject> { _empty: 0, _of: PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Handle<HeapObject>) -> usize {
        HandleHash::<HeapObject> { _empty: 0, _of: PhantomData }.call(__x)
    }
}

impl UnorderedMapHasherModuleHandle {
    #[inline]
    pub unsafe fn call(self, __x: pair<Handle<Module>, *mut UnorderedStringSet>) -> usize {
        ModuleHandleHash { _empty: 0 }.call(DirectHandle::from_handle(__x.first))
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Handle<Module>) -> usize {
        ModuleHandleHash { _empty: 0 }.call(DirectHandle::from_handle(__x))
    }
}

impl UnorderedMapHasherString {
    #[inline]
    pub unsafe fn call(self, __x: pair<Handle<String>, Handle<Object>>) -> usize {
        StringHandleHash { _empty: 0 }.call(DirectHandle::from_handle(__x.first))
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Handle<String>) -> usize {
        StringHandleHash { _empty: 0 }.call(DirectHandle::from_handle(__x))
    }
}

impl UnorderedMapHasherUsizePair {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<*mut MemoryChunk, VectorUsizePairUsize>) -> usize {
        HashMemoryChunk_2 { _empty: 0 }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: *mut MemoryChunk) -> usize { HashMemoryChunk_2 { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherFunctionSig {
    #[inline]
    pub unsafe fn call_function_sig(self, __x: *const pair<FunctionSig, ModuleTypeIndex>) -> usize {
        hash::<FunctionSig> { _empty: 0, _of: PhantomData }.call_function_sig(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_value_function_sig(self, __x: *const FunctionSig) -> usize {
        hash::<FunctionSig> { _empty: 0, _of: PhantomData }.call_function_sig(__x)
    }
}

impl UnorderedMapHasherEphemeronHashTable {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>) -> usize {
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl((*__x).first.base.base))
    }
}

impl UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo {
    #[inline]
    pub unsafe fn call_heap_object(self, __x: *const pair<TaggedHeapObject, NativeContextTagInfo>) -> usize {
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl((*__x).first.base))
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
    pub unsafe fn call(self, __x: *const pair<FeedbackSource, *const ProcessedFeedback>) -> usize {
        FeedbackSourceHash { _empty: 0 }.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: *const FeedbackSource) -> usize { FeedbackSourceHash { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherPropertyAccessInfo {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<PropertyAccessTarget, PropertyAccessInfo>) -> usize {
        PropertyAccessTargetHash { _empty: 0 }.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: *const PropertyAccessTarget) -> usize {
        PropertyAccessTargetHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherGapJumpRecordRecord {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>) -> usize {
        RpoNumberHash { _empty: 0 }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: RpoNumber) -> usize { RpoNumberHash { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>) -> usize {
        ImportWrapperCacheKeyHash { _empty: 0 }.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: *const ImportWrapperCacheKey) -> usize {
        ImportWrapperCacheKeyHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>) -> usize {
        StackEntryWrapperCacheKeyHash { _empty: 0 }.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: *const StackEntryWrapperCacheKey) -> usize {
        StackEntryWrapperCacheKeyHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherStackFrame {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<CachedStackFrameKey, weak_ptr<StackFrame>>) -> usize {
        CachedStackFrameKeyHash { _empty: 0 }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: CachedStackFrameKey) -> usize {
        CachedStackFrameKeyHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherCodeToLogPerModule {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        swap_mut_5(this as *mut HashPtr<*mut NativeModule>, __y as *mut HashPtr<*mut NativeModule>);
    }
}

#[inline]
pub unsafe fn swap(__x: *mut UnorderedMapHasherCodeToLogPerModule, __y: *mut UnorderedMapHasherCodeToLogPerModule) {
    UnorderedMapHasherCodeToLogPerModule::swap(__x, __y);
}

impl UnorderedMapEqualProfileNode {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<CodeEntryAndPosition, *mut ProfileNode>,
        __y: *const pair<CodeEntryAndPosition, *mut ProfileNode>,
    ) -> bool {
        ProfileNodeEquals { _empty: 0 }.call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_value(
        self,
        __x: *const pair<CodeEntryAndPosition, *mut ProfileNode>,
        __y: CodeEntryAndPosition,
    ) -> bool {
        ProfileNodeEquals { _empty: 0 }.call((*__x).first, __y)
    }
}

impl UnorderedMapEqualHeapObjectHandle {
    #[inline]
    pub unsafe fn call(self, __x: pair<Handle<HeapObject>, usize>, __y: pair<Handle<HeapObject>, usize>) -> bool {
        HandleEqualTo::<HeapObject> { _empty: 0, _of: PhantomData }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: pair<Handle<HeapObject>, usize>, __y: Handle<HeapObject>) -> bool {
        HandleEqualTo::<HeapObject> { _empty: 0, _of: PhantomData }.call(__x.first, __y)
    }
}

impl UnorderedMapEqualModuleHandle {
    #[inline]
    pub unsafe fn call(
        self,
        __x: pair<Handle<Module>, *mut UnorderedStringSet>,
        __y: pair<Handle<Module>, *mut UnorderedStringSet>,
    ) -> bool {
        ModuleHandleEqual { _empty: 0 }.call(DirectHandle::from_handle(__x.first), DirectHandle::from_handle(__y.first))
    }

    #[inline]
    pub unsafe fn call_value(self, __x: pair<Handle<Module>, *mut UnorderedStringSet>, __y: Handle<Module>) -> bool {
        ModuleHandleEqual { _empty: 0 }.call(DirectHandle::from_handle(__x.first), DirectHandle::from_handle(__y))
    }
}

impl UnorderedMapEqualString {
    #[inline]
    pub unsafe fn call(
        self,
        __x: pair<Handle<String>, Handle<Object>>,
        __y: pair<Handle<String>, Handle<Object>>,
    ) -> bool {
        StringHandleEqual { _empty: 0 }.call(DirectHandle::from_handle(__x.first), DirectHandle::from_handle(__y.first))
    }

    #[inline]
    pub unsafe fn call_value(self, __x: pair<Handle<String>, Handle<Object>>, __y: Handle<String>) -> bool {
        StringHandleEqual { _empty: 0 }.call(DirectHandle::from_handle(__x.first), DirectHandle::from_handle(__y))
    }
}

impl UnorderedMapEqualProcessedFeedback {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<FeedbackSource, *const ProcessedFeedback>,
        __y: *const pair<FeedbackSource, *const ProcessedFeedback>,
    ) -> bool {
        FeedbackSourceEqual { _empty: 0 }.call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_value(
        self,
        __x: *const pair<FeedbackSource, *const ProcessedFeedback>,
        __y: FeedbackSource,
    ) -> bool {
        FeedbackSourceEqual { _empty: 0 }.call((*__x).first, __y)
    }
}

impl UnorderedMapEqualPropertyAccessInfo {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<PropertyAccessTarget, PropertyAccessInfo>,
        __y: *const pair<PropertyAccessTarget, PropertyAccessInfo>,
    ) -> bool {
        PropertyAccessTargetEqual { _empty: 0 }.call(&raw const (*__x).first, &raw const (*__y).first)
    }

    #[inline]
    pub unsafe fn call_value(
        self,
        __x: *const pair<PropertyAccessTarget, PropertyAccessInfo>,
        __y: *const PropertyAccessTarget,
    ) -> bool {
        PropertyAccessTargetEqual { _empty: 0 }.call(&raw const (*__x).first, __y)
    }
}

impl UnorderedMapEqualStackFrame {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<CachedStackFrameKey, weak_ptr<StackFrame>>,
        __y: *const pair<CachedStackFrameKey, weak_ptr<StackFrame>>,
    ) -> bool {
        CachedStackFrameKeyEqual { _empty: 0 }.call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_value(
        self,
        __x: *const pair<CachedStackFrameKey, weak_ptr<StackFrame>>,
        __y: CachedStackFrameKey,
    ) -> bool {
        CachedStackFrameKeyEqual { _empty: 0 }.call((*__x).first, __y)
    }
}

impl UnorderedMapEqualCodeToLogPerModule {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        swap_mut_5(this as *mut equal_to<*mut NativeModule>, __y as *mut equal_to<*mut NativeModule>);
    }
}

#[inline]
pub unsafe fn swap_unordered_map_equal(
    __x: *mut UnorderedMapEqualCodeToLogPerModule,
    __y: *mut UnorderedMapEqualCodeToLogPerModule,
) {
    UnorderedMapEqualCodeToLogPerModule::swap(__x, __y);
}

impl __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeI32I32Pair>> {
    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::inc(this);
        t
    }
}

impl UnorderedMapPairZoneAllocator<TupleValueNode, *mut Node, hash<TupleValueNode>> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __u: *const Self) {
        HashTableNodeValueNode::construct_copy(&raw mut (*this).__table, &raw const (*__u).__table);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __u: *mut Self) {
        HashTableNodeValueNode::construct_move(&raw mut (*this).__table, &raw mut (*__u).__table);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __u: *const Self) -> *mut Self {
        HashTableNodeValueNode::assign(&raw mut (*this).__table, &raw const (*__u).__table);
        this
    }
}

impl UnorderedMapI32Map {
    #[inline]
    pub unsafe fn destroy_i32_map(this: *mut Self) { HashTableI32Map::destroy_i32_map(&raw mut (*this).__table); }

    pub unsafe fn index_copy_i32_map(this: *mut Self, __k: *const i32) -> *mut MapV8InspectorSessionImpl {
        &raw mut (*HashTableI32Map::__emplace_unique_tuple_tuple_3::<tuple_1<*const i32>, *const i32>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const i32>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }

    pub unsafe fn index_i32(this: *mut Self, __k: *mut i32) -> *mut MapV8InspectorSessionImpl {
        &raw mut (*HashTableI32Map::__emplace_unique_tuple_tuple_3::<tuple_1_2<*mut i32>, *mut i32>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_2::<i32, _, tuple_1_2<*mut i32>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapBuiltin {
    #[inline]
    pub unsafe fn destroy_builtin(this: *mut Self) { HashTableBuiltin::destroy_3(&raw mut (*this).__table); }
}

impl UnorderedMapCallProbabilities {
    #[inline]
    pub unsafe fn destroy_call_probabilities(this: *mut Self) {
        HashTableCallProbabilities::destroy_call_probabilities(&raw mut (*this).__table);
    }
}

impl UnorderedMapI32FlatHashSet {
    #[inline]
    pub unsafe fn destroy_i32_flat_hash_set(this: *mut Self) {
        HashTableI32FlatHashSet::destroy_i32_flat_hash_set(&raw mut (*this).__table);
    }
}

impl UnorderedMapWeakScriptHandle {
    #[inline]
    pub unsafe fn destroy_weak_script_handle(this: *mut Self) {
        __hash_table::<
            HashValueTypeWeakScriptHandle,
            UnorderedMapHasherWeakScriptHandle,
            UnorderedMapEqualWeakScriptHandle,
            PairNativeModuleConstWeakScriptHandle,
        >::destroy_weak_script_handle(&raw mut (*this).__table);
    }
}

impl UnorderedMapPackNode {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ZoneAllocator<pair<OpIndex, *mut PackNode>> {
        ZoneAllocator::from_other(*HashTablePackNode::__node_alloc(&raw const (*this).__table))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { HashTablePackNode::size(&raw const (*this).__table) }

    #[inline]
    pub unsafe fn merge(this: *mut Self, __source: *mut Self) {
        rt::check!(Self::get_allocator(__source).eq(Self::get_allocator(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"unordered_map:1184: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        HashTablePackNode::__node_handle_merge_unique(&raw mut (*this).__table, &raw mut (*__source).__table);
    }
}

impl UnorderedMapWasmGCForegroundTask {
    #[inline]
    pub unsafe fn size_isolate(this: *const Self) -> usize {
        HashTableWasmGCForegroundTask::size(&raw const (*this).__table)
    }
}

impl UnorderedMapPackNodeZoneVector {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { HashTablePackNodeZoneVector::size(&raw const (*this).__table) }
}

impl UnorderedMapV8DebuggerBarrier {
    #[inline]
    pub unsafe fn insert_hash_value_type(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeV8DebuggerBarrier>>,
        __x: *mut pair<i32, weak_ptr<V8DebuggerBarrier>>,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeV8DebuggerBarrier>> {
        __hash_map_iterator::from___hash_value_type(
            HashTableV8DebuggerBarrier::__emplace_unique_4::<
                pair<i32, weak_ptr<V8DebuggerBarrier>>,
                *mut pair<i32, weak_ptr<V8DebuggerBarrier>>,
                i32,
            >(&raw mut (*this).__table, __x)
            .first,
        )
    }
}

impl UnorderedMapV8DebuggerId {
    #[inline]
    pub unsafe fn insert_value_v8_debugger_id(
        this: *mut Self,
        __x: *mut pair<i32, V8DebuggerId>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeV8DebuggerId>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeV8DebuggerId>>, bool>::from_pair(
            HashTableV8DebuggerId::__emplace_unique_i32_hash_value_type_v8_debugger_id(&raw mut (*this).__table, __x),
        )
    }

    #[inline]
    pub unsafe fn insert_hash_value_type(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeV8DebuggerId>>,
        __x: *mut pair<i32, V8DebuggerId>,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeV8DebuggerId>> {
        Self::insert_value_v8_debugger_id(this, __x).first
    }
}

impl UnorderedMapPairZoneAllocator<u32, VariableTrackerState, hash<u32>> {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __x: *mut pair<u32, VariableTrackerState>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeVariableTrackerState>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeVariableTrackerState>>, bool>::from_pair(
            HashTableVariableTrackerState::__emplace_unique_u32(&raw mut (*this).__table, __x),
        )
    }

    #[inline]
    pub unsafe fn insert_u32(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeVariableTrackerState>>,
        __x: *mut pair<u32, VariableTrackerState>,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeVariableTrackerState>> {
        Self::insert_pair(this, __x).first
    }
}

impl UnorderedMapPairZoneAllocator<u32, *mut VirtualObject, hash<u32>> {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __x: *mut pair<u32, *mut VirtualObject>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeVirtualObjectU32>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeVirtualObjectU32>>, bool>::from_pair(
            HashTableVirtualObjectU32::__emplace_unique_u32(&raw mut (*this).__table, __x),
        )
    }

    #[inline]
    pub unsafe fn insert_u32(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeVirtualObjectU32>>,
        __x: *mut pair<u32, *mut VirtualObject>,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeVirtualObjectU32>> {
        Self::insert_pair(this, __x).first
    }
}

impl UnorderedMapObjectString {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __x: *mut pair<Handle<String>, Handle<Cell>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeObjectString>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeObjectString>>, bool>::from_pair(
            HashTableObjectString::__emplace_unique_pair::<Handle<Cell>>(&raw mut (*this).__table, __x),
        )
    }
}

impl UnorderedMapDebugSideTable {
    #[inline]
    pub unsafe fn emplace_debug_side_table(
        this: *mut Self,
        __args: *mut *mut WasmCode,
        __args_2: *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
    ) -> PairWasmCodeHashValueTypeHashMapIterator {
        PairWasmCodeHashValueTypeHashMapIterator::from_pair(__hash_table::<
            HashValueTypeDebugSideTable,
            UnorderedMapHasherDebugSideTable,
            UnorderedMapEqualDebugSideTable,
            PairWasmCodeConst,
        >::__emplace_unique_debug_side_table(
            &raw mut (*this).__table, __args, __args_2
        ))
    }
}

impl UnorderedMapI32String {
    #[inline]
    pub unsafe fn emplace_builtin(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut Builtin,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeI32String>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeI32String>>, bool>::from_pair(
            HashTableI32String::__emplace_unique_2::<*mut string, *mut Builtin>(
                &raw mut (*this).__table,
                __args,
                __args_2,
            ),
        )
    }
}

impl UnorderedMapU32U32 {
    #[inline]
    pub unsafe fn emplace_u32(
        this: *mut Self,
        __args: *mut pair<u32, u32>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeU32U32>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeU32U32>>, bool>::from_pair(
            HashTableU32U32::__emplace_unique_pair(&raw mut (*this).__table, __args),
        )
    }
}

impl UnorderedMapUsizePtr {
    #[inline]
    pub unsafe fn emplace_usize_ptr(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut *mut usize,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizePtr>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizePtr>>, bool>::from_pair(
            HashTableUsizePtr::__emplace_unique_usize(&raw mut (*this).__table, __args, __args_2),
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl UnorderedMapContext {
    #[inline]
    pub unsafe fn emplace_usize(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut usize>,
        __args_3: *mut tuple_2<*mut *mut Isolate, *mut Local<Context>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeContext>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeContext>>, bool>::from_pair(
            HashTableContext::__emplace_unique_tuple::<
                tuple_1_2<*mut usize>,
                tuple_2<*mut *mut Isolate, *mut Local<Context>>,
                (),
                (),
            >(&raw mut (*this).__table, __args, __args_2, __args_3),
        )
    }
}

impl UnorderedMapModuleTypeIndex {
    #[inline]
    pub unsafe fn emplace_function_sig(
        this: *mut Self,
        __args: *const FunctionSig,
        __args_2: *mut ModuleTypeIndex,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeModuleTypeIndex>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeModuleTypeIndex>>, bool>::from_pair(
            HashTableModuleTypeIndex::__emplace_unique_module_type_index(&raw mut (*this).__table, __args, __args_2),
        )
    }
}

impl UnorderedMapNativeContextTagInfo {
    #[inline]
    pub unsafe fn emplace_native_context_tag_info(
        this: *mut Self,
        __args: *mut TaggedUnion<JSPrototype>,
        __args_2: *mut NativeContextTagInfo,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeNativeContextTagInfo>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeNativeContextTagInfo>>, bool>::from_pair(
            HashTableNativeContextTagInfo::__emplace_unique_native_context_tag_info_js_prototype(
                &raw mut (*this).__table,
                __args,
                __args_2,
            ),
        )
    }
}

impl UnorderedMapU32JSDispatchHandle {
    #[inline]
    pub unsafe fn try_emplace(
        this: *mut Self,
        __k: *const JSDispatchHandle,
        __args: *mut u32,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeU32JSDispatchHandle>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeU32JSDispatchHandle>>, bool>::from_pair(
            HashTableU32JSDispatchHandle::__emplace_unique_js_dispatch_handle(
                &raw mut (*this).__table,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const JSDispatchHandle>>(__k),
                &mut forward_as_tuple_2::<u32, _, tuple_1_2<*mut u32>>(__args),
            ),
        )
    }

    #[inline]
    pub unsafe fn find_mut_js_dispatch_handle(
        this: *mut Self,
        __k: *const JSDispatchHandle,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeU32JSDispatchHandle>> {
        __hash_map_iterator::from___hash_value_type(HashTableU32JSDispatchHandle::find_mut_js_dispatch_handle(
            &raw mut (*this).__table,
            __k,
        ))
    }

    pub unsafe fn index_copy_u32(this: *mut Self, __k: *const JSDispatchHandle) -> *mut u32 {
        &raw mut (*HashTableU32JSDispatchHandle::__emplace_unique_tuple_tuple_4::<tuple_1<*const JSDispatchHandle>>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const JSDispatchHandle>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

#[cfg(not(feature = "libv8.so"))]
impl UnorderedMapScriptData {
    #[inline]
    pub unsafe fn try_emplace_move(
        this: *mut Self,
        __k: *mut i32,
        __args: *mut Tagged<Script>,
        __args_2: *mut *mut isolate::Isolate,
        __args_3: *mut *mut AllocationTracker,
        __args_4: *const DisallowGarbageCollection,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeScriptData>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeScriptData>>, bool>::from_pair(
            HashTableScriptData::__emplace_unique_i32_move(
                &raw mut (*this).__table,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_2::<i32, _, tuple_1_2<*mut i32>>(__k),
                &mut forward_as_tuple_with_4_args(__args, __args_2, __args_3, __args_4),
            ),
        )
    }
}

impl UnorderedMapOpIndexNodeBase {
    #[inline]
    pub unsafe fn insert_or_assign_any(
        this: *mut Self,
        __k: *const *const NodeBase,
        __v: *mut V<Any>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeOpIndexNodeBase>>, bool> {
        let res = pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeOpIndexNodeBase>>, bool>::from_pair(
            HashTableOpIndexNodeBase::__emplace_unique::<V<Any>, V<Any>>(&raw mut (*this).__table, __k, __v),
        );
        if !res.second {
            (*res.first.arrow()).second = (*__v).base;
        }
        res
    }
}

impl UnorderedMapCodeToLogPerModule {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        HashTableCodeToLogPerModule::swap(&raw mut (*this).__table, &raw mut (*__u).__table);
    }
}

impl UnorderedMapOpIndexSnapshotTableKey {
    #[inline]
    pub unsafe fn find_mut_wasm_memory_address(
        this: *mut Self,
        __k: *const WasmMemoryAddress,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeOpIndexSnapshotTableKey>> {
        __hash_map_iterator::from___hash_value_type(HashTableOpIndexSnapshotTableKey::find_mut_wasm_memory_address(
            &raw mut (*this).__table,
            __k,
        ))
    }
}

impl UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn find_mut_stack_entry_wrapper_cache_key(
        this: *mut Self,
        __k: *const StackEntryWrapperCacheKey,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>> {
        __hash_map_iterator::from___hash_value_type(
            HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::find_mut_stack_entry_wrapper_cache_key(
                &raw mut (*this).__table,
                __k,
            ),
        )
    }
}

impl UnorderedMapPairZoneAllocator<FeedbackSource, *const ProcessedFeedback, FeedbackSourceHash, FeedbackSourceEqual> {
    #[inline]
    pub unsafe fn find(
        this: *const Self,
        __k: *const FeedbackSource,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeProcessedFeedback>> {
        __hash_map_const_iterator::from___hash_value_type(HashTableProcessedFeedback::find_feedback_source(
            &raw const (*this).__table,
            __k,
        ))
    }
}

impl UnorderedMapCharacterRange {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const u32) -> usize {
        HashTableCharacterRange::__count_unique(&raw const (*this).__table, __k)
    }
}

impl UnorderedMapI32UnorderedSet {
    #[inline]
    pub unsafe fn count_string16(this: *const Self, __k: *const String16) -> usize {
        HashTableI32UnorderedSet::__count_unique_string16(&raw const (*this).__table, __k)
    }
}

impl UnorderedMapInlinedAllocation {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const *mut InlinedAllocation) -> bool {
        !eq_hash_const_iterator(Self::find_2(this, __k), Self::end(this))
    }

    pub unsafe fn at(
        this: *mut Self,
        __k: *const *mut InlinedAllocation,
    ) -> *mut *mut ZoneUnorderedSetInlinedAllocation {
        let i = Self::find_mut_2(this, __k);
        if eq(i, Self::end_mut(this)) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.arrow()).second
    }
}

impl UnorderedMapU32ContextHash {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        HashTableU32ContextHash::__reserve_unique(&raw mut (*this).__table, __n);
    }
}

impl rt::Destroy for UnorderedMapBuiltin {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapBuiltin) { UnorderedMapBuiltin::destroy_builtin(this) }
}

impl rt::Destroy for UnorderedMapI32VectorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32VectorI32) { UnorderedMapI32VectorI32::destroy_2(this) }
}

impl rt::Destroy for UnorderedMapProfileStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapProfileStackTrace) { UnorderedMapProfileStackTrace::destroy_2(this) }
}

impl rt::Destroy for UnorderedMapUsizeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeI32) { UnorderedMapUsizeI32::destroy(this) }
}

impl rt::Destroy for UnorderedMapObjectI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapObjectI32) { UnorderedMapObjectI32::destroy(this) }
}

impl rt::Destroy for UnorderedMapScopeInfoHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapScopeInfoHandle) { UnorderedMapScopeInfoHandle::destroy(this) }
}

impl rt::Destroy for UnorderedMapScopeInfoTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapScopeInfoTagged) { UnorderedMapScopeInfoTagged::destroy(this) }
}

impl rt::Destroy for UnorderedMapI32String {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32String) { UnorderedMapI32String::destroy_5(this) }
}

impl rt::Destroy for BranchHintInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchHintInfo) { BranchHintInfo::destroy_2(this) }
}

impl rt::Destroy for UnorderedMapVoidUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapVoidUsize) { UnorderedMapVoidUsize::destroy(this) }
}

impl rt::Destroy for CallProbabilities {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProbabilities) { CallProbabilities::destroy(this) }
}

impl rt::Destroy for UnorderedMapI32Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32Scope) { UnorderedMapI32Scope::destroy(this) }
}

impl rt::Destroy for unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>) {
        unordered_map::destroy(this)
    }
}

impl rt::Destroy for UnorderedMapVirtualObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapVirtualObject) { UnorderedMapVirtualObject::destroy(this) }
}

impl rt::Destroy for UnorderedMapWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapWasmCode) { UnorderedMapWasmCode::destroy_2(this) }
}

impl rt::Destroy for UnorderedMapCodeToLogPerModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapCodeToLogPerModule) { UnorderedMapCodeToLogPerModule::destroy_2(this) }
}

impl rt::Destroy for UnorderedMapI32Pair {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32Pair) { UnorderedMapI32Pair::destroy_6(this) }
}

impl rt::Destroy for UnorderedMapPropertyPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapPropertyPreview) { UnorderedMapPropertyPreview::destroy_5(this) }
}

impl UnorderedMapBasicBlockBasicBlock {
    pub unsafe fn index_copy_basic_block(this: *mut Self, __k: *const *const BasicBlock) -> *mut *const BasicBlock {
        &raw mut (*HashTableBasicBlockBasicBlockHashValueType::__emplace_unique_tuple_tuple_2::<
            tuple_1<*const *const BasicBlock>,
            allocator<HashNodeBasicBlockBasicBlock>,
        >(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const *const BasicBlock>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapI32SmallVector {
    pub unsafe fn index_copy_i32_small_vector(this: *mut Self, __k: *const i32) -> *mut SmallVector<i32, 32> {
        &raw mut (*HashTableI32SmallVector::__emplace_unique_i32_tuple(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const i32>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapScopeInfoHandle {
    pub unsafe fn index_copy_scope_info(this: *mut Self, __k: *const i32) -> *mut Handle<ScopeInfo> {
        &raw mut (*HashTableScopeInfoHandle::__emplace_unique_tuple_tuple_2::<tuple_1<*const i32>, *const i32>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const i32>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapNodeI32 {
    pub unsafe fn index_copy_i32(this: *mut Self, __k: *const pair<i32, i8>) -> *mut *mut node::Node {
        &raw mut (*HashTableNodeI32Pair::__emplace_unique_i32(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const pair<i32, i8>>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapI32I32Pair {
    pub unsafe fn index_i32_pair(this: *mut Self, __k: *mut pair<i32, i32>) -> *mut i32 {
        &raw mut (*HashTableI32I32Pair::__emplace_unique_tuple_tuple_4::<tuple_1_2<*mut pair<i32, i32>>>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_2::<pair<i32, i32>, _, tuple_1_2<*mut pair<i32, i32>>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapPropertyPreview {
    pub unsafe fn index_string16(this: *mut Self, __k: *mut String16) -> *mut *mut PropertyPreview {
        &raw mut (*HashTablePropertyPreview::__emplace_unique_tuple::<
            tuple_1_2<*mut String16>,
            tuple_0,
            (),
            *mut String16,
        >(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_2::<String16, _, tuple_1_2<*mut String16>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapV8DebuggerScript {
    pub unsafe fn at_mut(this: *mut Self, __k: *const String16) -> *mut shared_ptr<V8DebuggerScript> {
        let i = Self::find_mut(this, __k);
        if eq(i, Self::end_mut(this)) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.arrow()).second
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        __args: *mut isolate::Isolate,
        __args_2: *mut CpuProfiler,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>> {
        __hash_map_iterator::from___hash_value_type(HashTableCpuProfiler::__emplace_multi(
            &raw mut (*this).__table,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>>,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>> {
        __hash_map_iterator::from___hash_value_type(HashTableCpuProfiler::erase(
            &raw mut (*this).__table,
            __hash_const_iterator::from___hash_node(__p.__i),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn equal_range(this: *mut Self, __k: *const *mut isolate::Isolate) -> PairIsolateHashMapIteratorIsolate {
        PairIsolateHashMapIteratorIsolate::from_pair_4(HashTableCpuProfiler::__equal_range_multi(
            &raw mut (*this).__table,
            __k,
        ))
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/unordered_map.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
