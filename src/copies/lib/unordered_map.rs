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

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::lib::functional::{HashPtr, __hash_impl_2, equal_to};
use crate::lib::hash_table::{
    HashNodeAsyncStackTraceI32, HashNodeBasicBlockBasicBlock, HashNodeBasicBlockNodeBase, HashNodeCallProbability,
    HashNodeContext, HashNodeCpuProfiler, HashNodeFunctionTypeFeedback, HashNodeI32I32Pair,
    HashNodeNativeContextTagInfo, HashNodeNodeVector, HashNodeOpIndexDoublyThreadedList, HashNodeOpIndexNodeBase,
    HashNodePackNode, HashNodeScriptData, HashNodeU32Builtin, HashNodeU32JSDispatchHandle, HashNodeU32U32,
    HashNodeUsizeI32, HashNodeUsizePtr, HashNodeV8DebuggerBarrier, HashNodeV8DebuggerId, HashNodeVariableTrackerState,
    HashTableAsyncStackTraceI32, HashTableBasicBlockBasicBlockHashValueType, HashTableBasicBlockNodeBase,
    HashTableBuiltin, HashTableCallProbabilities, HashTableCallProbability, HashTableCharacterRange,
    HashTableCodeToLogPerModule, HashTableContext, HashTableCpuProfiler, HashTableFunctionTypeFeedback,
    HashTableI32FlatHashSet, HashTableI32I32Allocator, HashTableI32Map, HashTableNativeContextTagInfo,
    HashTableNodeValueNode, HashTableNodeVector, HashTableOpIndexDoublyThreadedList, HashTableOpIndexNodeBase,
    HashTablePackNode, HashTableScopeInfoHandle, HashTableScriptData, HashTableU32Builtin, HashTableU32ContextHash,
    HashTableU32JSDispatchHandle, HashTableU32U32, HashTableUsizeI32, HashTableUsizePtr, HashTableV8DebuggerBarrier,
    HashTableVariableTrackerState, __hash_const_iterator, __hash_iterator, __hash_node, __hash_table,
};
use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, shared_ptr, unique_ptr, weak_ptr};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::tuple::{
    TupleScript, forward_as_tuple, forward_as_tuple_6, forward_as_tuple_9, forward_as_tuple_move, tuple_0, tuple_1,
    tuple_1_2, tuple_2,
};
use crate::lib::unordered_map::{
    BranchHintInfo, CallProbabilities, UnorderedMapAsyncStackTraceI32, UnorderedMapBasicBlockBasicBlock,
    UnorderedMapBasicBlockNodeBase, UnorderedMapBuiltin, UnorderedMapCallProbabilities, UnorderedMapCharacterRange,
    UnorderedMapCodeToLogPerModule, UnorderedMapContext, UnorderedMapDebugSideTable,
    UnorderedMapEqualBytecodeSequenceNode, UnorderedMapEqualCodeToLogPerModule, UnorderedMapEqualDebugSideTable,
    UnorderedMapEqualEphemeronHashTable, UnorderedMapEqualGapJumpRecordRecord, UnorderedMapEqualHeapObjectHandle,
    UnorderedMapEqualHeapObjectTaggedMap, UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
    UnorderedMapEqualI32UnorderedMapUniquePtr, UnorderedMapEqualI32ValueNode, UnorderedMapEqualI8Array,
    UnorderedMapEqualI8Isize, UnorderedMapEqualMap, UnorderedMapEqualModuleHandle, UnorderedMapEqualNativeModuleInfo,
    UnorderedMapEqualNodeIsize, UnorderedMapEqualOpIndexSnapshotTableKey, UnorderedMapEqualPerIsolateThreadData,
    UnorderedMapEqualProcessedFeedback, UnorderedMapEqualProfileNode, UnorderedMapEqualPropertyAccessInfo,
    UnorderedMapEqualStackFrame, UnorderedMapEqualString, UnorderedMapEqualStringUnorderedMap,
    UnorderedMapEqualU32JSDispatchHandle, UnorderedMapEqualU32Vector,
    UnorderedMapEqualWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, UnorderedMapEqualWeakScriptHandle,
    UnorderedMapFunctionTypeFeedback, UnorderedMapHasherBytecodeSequenceNode, UnorderedMapHasherCodeToLogPerModule,
    UnorderedMapHasherDebugSideTable, UnorderedMapHasherEphemeronHashTable, UnorderedMapHasherFunctionSig,
    UnorderedMapHasherGapJumpRecordRecord, UnorderedMapHasherHeapObjectHandle,
    UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo, UnorderedMapHasherHeapObjectUnorderedSet,
    UnorderedMapHasherI32I32Pair, UnorderedMapHasherI32Pair, UnorderedMapHasherI32UnorderedMapUniquePtr,
    UnorderedMapHasherI32ValueNode, UnorderedMapHasherI8Array, UnorderedMapHasherI8I32, UnorderedMapHasherI8Isize,
    UnorderedMapHasherMap, UnorderedMapHasherModuleHandle, UnorderedMapHasherNativeModuleInfo,
    UnorderedMapHasherOpIndexSnapshotTableKey, UnorderedMapHasherPerIsolateThreadData,
    UnorderedMapHasherProcessedFeedback, UnorderedMapHasherProfileNode, UnorderedMapHasherPropertyAccessInfo,
    UnorderedMapHasherStackFrame, UnorderedMapHasherString, UnorderedMapHasherStringUnorderedMap,
    UnorderedMapHasherU32ContextHash, UnorderedMapHasherU32JSDispatchHandle, UnorderedMapHasherU32Vector,
    UnorderedMapHasherUsizePair, UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, UnorderedMapHasherWeakScriptHandle,
    UnorderedMapI32FlatHashSet, UnorderedMapI32I32, UnorderedMapI32Map, UnorderedMapI32Pair, UnorderedMapI32Scope,
    UnorderedMapI32String, UnorderedMapI32UnorderedMapUniquePtr, UnorderedMapI32VectorI32, UnorderedMapI8,
    UnorderedMapInlinedAllocation, UnorderedMapInspectedContext, UnorderedMapNativeContextTagInfo,
    UnorderedMapNativeModuleInfo, UnorderedMapNodeVector, UnorderedMapObjectI32, UnorderedMapOpIndexDoublyThreadedList,
    UnorderedMapOpIndexNodeBase, UnorderedMapPackNode, UnorderedMapPairZoneAllocator, UnorderedMapProfileStackTrace,
    UnorderedMapPropertyPreview, UnorderedMapScopeInfoHandle, UnorderedMapScopeInfoTagged, UnorderedMapScriptData,
    UnorderedMapU32Builtin, UnorderedMapU32ContextHash, UnorderedMapU32JSDispatchHandle, UnorderedMapU32U32,
    UnorderedMapU32Vector, UnorderedMapUsizeI32, UnorderedMapUsizePtr, UnorderedMapV8DebuggerBarrier,
    UnorderedMapV8DebuggerId, UnorderedMapVirtualObject, UnorderedMapVoidUsize, UnorderedMapWasmCode,
    UnorderedMapWeakScriptHandle, __hash_map_const_iterator, __hash_map_iterator, eq, eq_hash_const_iterator,
    unordered_map,
};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairBasePageConst, PairBytecodeConst, PairI32ConstI32UnorderedMap,
    PairIsolateHashMapIteratorIsolate, PairNativeModuleConstWeakScriptHandle, PairNativeModuleHashMapIterator,
    PairNativeModulePtr, PairU32ConstU32, PairU32HashValueTypeHashMapIterator, PairUsizeConstI8,
    PairUsizeHashValueTypeHashMapIterator, PairWasmCodeConst, PairWasmCodeHashValueTypeHashMapIterator, pair,
    piecewise_construct_t, swap_mut_5,
};
use crate::lib::vector::{VectorUsizePairUsize, vector};
use crate::opaque::{
    HashValueTypeDebugSideTable, HashValueTypeI32UnorderedMap, HashValueTypeI8, HashValueTypeNativeModuleInfo,
    HashValueTypeU32, HashValueTypeWeakScriptHandle, JSDispatchHandleAliasTag,
};
use crate::src::base::hashing::hash;
use crate::src::base::strong_alias::{HashStrongAlias, JSDispatchHandle};
use crate::src::base::thread_id::ThreadId;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::compiler::node;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::backend::jump_threading::{GapJumpRecordRecord, RpoNumberHash};
use crate::src::compiler::escape_analysis::VariableTrackerState;
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSourceEqual, FeedbackSourceHash};
use crate::src::compiler::js_heap_broker::{PropertyAccessTarget, PropertyAccessTargetEqual, PropertyAccessTargetHash};
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableKeyOpIndex_2;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::lib::tuple::TupleValueNode;
use crate::src::execution::isolate;
use crate::src::execution::isolate::{PerIsolateThreadData, ThreadDataTableHasher};
use crate::src::handles::handles::{DirectHandle, Handle, HandleEqualTo, HandleHash};
use crate::src::heap::base_page::{BasePage, HashBasePage};
use crate::src::heap::marking_worklist::ContextHash;
use crate::src::heap::memory_chunk::{HashMemoryChunk_2, MemoryChunk};
use crate::src::heap::object_stats::JSObjectFieldStats;
use crate::src::inspector::v8_debugger::{CachedStackFrameKey, CachedStackFrameKeyEqual, CachedStackFrameKeyHash};
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{InlinedAllocation, Node, NodeBase, ValueNode};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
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
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::snapshot::sort_builtins::CallProbability;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_debug::DebugSideTable;
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, ImportWrapperCacheKeyHash};
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{ZoneUnorderedSetInlinedAllocation, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetI32Allocator;

impl UnorderedMapHasherI32ValueNode {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn call_value_node(self, __x: *const pair<TupleValueNode, *mut Node>) -> usize {
        hash::<TupleValueNode> { _empty: 0, _of: std::marker::PhantomData }
            .call_4::<*mut ValueNode, i32>(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_x_value_node(self, __x: *const TupleValueNode) -> usize {
        hash::<TupleValueNode> { _empty: 0, _of: std::marker::PhantomData }.call_4::<*mut ValueNode, i32>(__x)
    }
}

impl UnorderedMapHasherI32Pair {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self { this }
}

impl UnorderedMapHasherI8I32 {
    #[inline]
    pub unsafe fn call_i32_i8(self, __x: *const pair<pair<i32, i8>, *mut node::Node>) -> usize {
        hash::<pair<i32, i8>> { _empty: 0, _of: std::marker::PhantomData }.call_i32_pair(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_x_i32_pair(self, __x: *const pair<i32, i8>) -> usize {
        hash::<pair<i32, i8>> { _empty: 0, _of: std::marker::PhantomData }.call_i32_pair(__x)
    }
}

impl UnorderedMapHasherI32I32Pair {
    #[inline]
    pub unsafe fn call_i32_i32(self, __x: *const pair<pair<i32, i32>, i32>) -> usize {
        hash::<pair<i32, i32>> { _empty: 0, _of: std::marker::PhantomData }.call_i32_pair(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_x_i32_pair(self, __x: *const pair<i32, i32>) -> usize {
        hash::<pair<i32, i32>> { _empty: 0, _of: std::marker::PhantomData }.call_i32_pair(__x)
    }
}

impl UnorderedMapHasherI8Isize {
    #[inline]
    pub unsafe fn call_isize(self, __x: *const pair<pair<isize, i8>, *mut node::Node>) -> usize {
        hash::<pair<isize, i8>> { _empty: 0, _of: std::marker::PhantomData }.call_isize(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_x_isize(self, __x: *const pair<isize, i8>) -> usize {
        hash::<pair<isize, i8>> { _empty: 0, _of: std::marker::PhantomData }.call_isize(__x)
    }
}

impl UnorderedMapHasherU32ContextHash {
    #[inline]
    pub unsafe fn call(self, __x: pair<usize, u32>) -> usize { ContextHash { _empty: 0 }.call(__x.first) }

    #[inline]
    pub unsafe fn call_x(self, __x: usize) -> usize { ContextHash { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherU32JSDispatchHandle {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<JSDispatchHandle, u32>) -> usize {
        HashStrongAlias { _empty: 0 }.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: *const JSDispatchHandle) -> usize { HashStrongAlias { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherPerIsolateThreadData {
    #[inline]
    pub unsafe fn call(self, __x: pair<ThreadId, *mut PerIsolateThreadData>) -> usize {
        ThreadDataTableHasher { _empty: 0 }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: ThreadId) -> usize { ThreadDataTableHasher { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherHeapObjectUnorderedSet {
    #[inline]
    pub unsafe fn call(self, __x: PairBasePageConst) -> usize { HashBasePage { _empty: 0 }.call(__x.first) }

    #[inline]
    pub unsafe fn call_x(self, __x: *mut BasePage) -> usize { HashBasePage { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherProfileNode {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<CodeEntryAndPosition, *mut ProfileNode>) -> usize {
        ProfileNodeHasher { _empty: 0 }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: CodeEntryAndPosition) -> usize { ProfileNodeHasher { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherHeapObjectHandle {
    #[inline]
    pub unsafe fn call(self, __x: pair<Handle<HeapObject>, usize>) -> usize {
        HandleHash::<HeapObject> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: Handle<HeapObject>) -> usize {
        HandleHash::<HeapObject> { _empty: 0, _of: std::marker::PhantomData }.call(__x)
    }
}

impl UnorderedMapHasherModuleHandle {
    #[inline]
    pub unsafe fn call(self, __x: pair<Handle<Module>, *mut UnorderedStringSet>) -> usize {
        ModuleHandleHash { _empty: 0 }.call(DirectHandle::<Module>::from_handle(__x.first))
    }

    #[inline]
    pub unsafe fn call_x(self, __x: Handle<Module>) -> usize {
        ModuleHandleHash { _empty: 0 }.call(DirectHandle::<Module>::from_handle(__x))
    }
}

impl UnorderedMapHasherString {
    #[inline]
    pub unsafe fn call(self, __x: pair<Handle<String>, Handle<Object>>) -> usize {
        StringHandleHash { _empty: 0 }.call(DirectHandle::<String>::from_handle(__x.first))
    }

    #[inline]
    pub unsafe fn call_x(self, __x: Handle<String>) -> usize {
        StringHandleHash { _empty: 0 }.call(DirectHandle::<String>::from_handle(__x))
    }
}

impl UnorderedMapHasherStringUnorderedMap {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<InstanceType, UnorderedMapI32String>) -> usize {
        __hash_impl_2::<InstanceType> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: InstanceType) -> usize {
        __hash_impl_2::<InstanceType> { _empty: 0, _of: std::marker::PhantomData }.call(__x)
    }
}

impl UnorderedMapHasherUsizePair {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<*mut MemoryChunk, VectorUsizePairUsize>) -> usize {
        HashMemoryChunk_2 { _empty: 0 }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: *mut MemoryChunk) -> usize { HashMemoryChunk_2 { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherFunctionSig {
    #[inline]
    pub unsafe fn call_function_sig(self, __x: *const pair<FunctionSig, ModuleTypeIndex>) -> usize {
        hash::<FunctionSig> { _empty: 0, _of: std::marker::PhantomData }.call_function_sig(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_x_function_sig(self, __x: *const FunctionSig) -> usize {
        hash::<FunctionSig> { _empty: 0, _of: std::marker::PhantomData }.call_function_sig(__x)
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
    pub unsafe fn call_x(self, __x: *const FeedbackSource) -> usize { FeedbackSourceHash { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherPropertyAccessInfo {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<PropertyAccessTarget, PropertyAccessInfo>) -> usize {
        PropertyAccessTargetHash { _empty: 0 }.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: *const PropertyAccessTarget) -> usize {
        PropertyAccessTargetHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherGapJumpRecordRecord {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>) -> usize {
        RpoNumberHash { _empty: 0 }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: RpoNumber) -> usize { RpoNumberHash { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherOpIndexSnapshotTableKey {
    #[inline]
    pub unsafe fn call_wasm_memory_address(
        self,
        __x: *const pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
    ) -> usize {
        hash::<WasmMemoryAddress> { _empty: 0, _of: std::marker::PhantomData }.call_2(&raw const (*__x).first)
    }
}

impl UnorderedMapHasherBytecodeSequenceNode {
    #[inline]
    pub unsafe fn call(self, __x: PairBytecodeConst) -> usize {
        __hash_impl_2::<Bytecode> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: Bytecode) -> usize {
        __hash_impl_2::<Bytecode> { _empty: 0, _of: std::marker::PhantomData }.call(__x)
    }
}

impl UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>) -> usize {
        ImportWrapperCacheKeyHash { _empty: 0 }.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: *const ImportWrapperCacheKey) -> usize {
        ImportWrapperCacheKeyHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>) -> usize {
        StackEntryWrapperCacheKeyHash { _empty: 0 }.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: *const StackEntryWrapperCacheKey) -> usize {
        StackEntryWrapperCacheKeyHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherStackFrame {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<CachedStackFrameKey, weak_ptr<StackFrame>>) -> usize {
        CachedStackFrameKeyHash { _empty: 0 }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: CachedStackFrameKey) -> usize { CachedStackFrameKeyHash { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherCodeToLogPerModule {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        swap_mut_5::<HashPtr<*mut NativeModule>>(
            this as *mut HashPtr<*mut NativeModule>,
            __y as *mut HashPtr<*mut NativeModule>,
        );
    }
}

#[inline]
pub unsafe fn swap(__x: *mut UnorderedMapHasherCodeToLogPerModule, __y: *mut UnorderedMapHasherCodeToLogPerModule) {
    UnorderedMapHasherCodeToLogPerModule::swap(__x, __y);
}

impl UnorderedMapEqualNodeIsize {
    #[inline]
    pub unsafe fn call(self, __x: pair<isize, *mut node::Node>, __y: pair<isize, *mut node::Node>) -> bool {
        equal_to::<isize> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: pair<isize, *mut node::Node>, __y: isize) -> bool {
        equal_to::<isize> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y)
    }
}

impl UnorderedMapEqualI8Isize {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<pair<isize, i8>, *mut node::Node>,
        __y: *const pair<pair<isize, i8>, *mut node::Node>,
    ) -> bool {
        equal_to::<pair<isize, i8>> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: *const pair<pair<isize, i8>, *mut node::Node>, __y: pair<isize, i8>) -> bool {
        equal_to::<pair<isize, i8>> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, __y)
    }
}

impl UnorderedMapEqualI32ValueNode {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<TupleValueNode, *mut Node>,
        __y: *const pair<TupleValueNode, *mut Node>,
    ) -> bool {
        equal_to::<TupleValueNode> { _empty: 0, _of: std::marker::PhantomData }
            .call(&raw const (*__x).first, &raw const (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: *const pair<TupleValueNode, *mut Node>, __y: *const TupleValueNode) -> bool {
        equal_to::<TupleValueNode> { _empty: 0, _of: std::marker::PhantomData }.call(&raw const (*__x).first, __y)
    }
}

impl UnorderedMapEqualU32JSDispatchHandle {
    #[inline]
    pub unsafe fn call(self, __x: pair<JSDispatchHandle, u32>, __y: pair<JSDispatchHandle, u32>) -> bool {
        equal_to::<JSDispatchHandle> { _empty: 0, _of: std::marker::PhantomData }
            .call_3::<JSDispatchHandleAliasTag, u32>(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: pair<JSDispatchHandle, u32>, __y: JSDispatchHandle) -> bool {
        equal_to::<JSDispatchHandle> { _empty: 0, _of: std::marker::PhantomData }
            .call_3::<JSDispatchHandleAliasTag, u32>(__x.first, __y)
    }
}

impl UnorderedMapEqualPerIsolateThreadData {
    #[inline]
    pub unsafe fn call(
        self,
        __x: pair<ThreadId, *mut PerIsolateThreadData>,
        __y: pair<ThreadId, *mut PerIsolateThreadData>,
    ) -> bool {
        equal_to::<ThreadId> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: pair<ThreadId, *mut PerIsolateThreadData>, __y: ThreadId) -> bool {
        equal_to::<ThreadId> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y)
    }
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
    pub unsafe fn call_y(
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
        HandleEqualTo::<HeapObject> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: pair<Handle<HeapObject>, usize>, __y: Handle<HeapObject>) -> bool {
        HandleEqualTo::<HeapObject> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y)
    }
}

impl UnorderedMapEqualModuleHandle {
    #[inline]
    pub unsafe fn call(
        self,
        __x: pair<Handle<Module>, *mut UnorderedStringSet>,
        __y: pair<Handle<Module>, *mut UnorderedStringSet>,
    ) -> bool {
        ModuleHandleEqual { _empty: 0 }
            .call(DirectHandle::<Module>::from_handle(__x.first), DirectHandle::<Module>::from_handle(__y.first))
    }

    #[inline]
    pub unsafe fn call_y(self, __x: pair<Handle<Module>, *mut UnorderedStringSet>, __y: Handle<Module>) -> bool {
        ModuleHandleEqual { _empty: 0 }
            .call(DirectHandle::<Module>::from_handle(__x.first), DirectHandle::<Module>::from_handle(__y))
    }
}

impl UnorderedMapEqualString {
    #[inline]
    pub unsafe fn call(
        self,
        __x: pair<Handle<String>, Handle<Object>>,
        __y: pair<Handle<String>, Handle<Object>>,
    ) -> bool {
        StringHandleEqual { _empty: 0 }
            .call(DirectHandle::<String>::from_handle(__x.first), DirectHandle::<String>::from_handle(__y.first))
    }

    #[inline]
    pub unsafe fn call_y(self, __x: pair<Handle<String>, Handle<Object>>, __y: Handle<String>) -> bool {
        StringHandleEqual { _empty: 0 }
            .call(DirectHandle::<String>::from_handle(__x.first), DirectHandle::<String>::from_handle(__y))
    }
}

impl UnorderedMapEqualStringUnorderedMap {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<InstanceType, UnorderedMapI32String>,
        __y: *const pair<InstanceType, UnorderedMapI32String>,
    ) -> bool {
        equal_to::<u16> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: *const pair<InstanceType, UnorderedMapI32String>, __y: InstanceType) -> bool {
        equal_to::<u16> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, __y)
    }
}

impl UnorderedMapEqualEphemeronHashTable {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
        __y: *const pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
    ) -> bool {
        equal_to::<Tagged<EphemeronHashTable>> { _empty: 0, _of: std::marker::PhantomData }
            .call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(
        self,
        __x: *const pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
        __y: Tagged<EphemeronHashTable>,
    ) -> bool {
        equal_to::<Tagged<EphemeronHashTable>> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, __y)
    }
}

impl UnorderedMapEqualHeapObjectTaggedMap {
    #[inline]
    pub unsafe fn call(
        self,
        __x: pair<TaggedHeapObject, Tagged<Map>>,
        __y: pair<TaggedHeapObject, Tagged<Map>>,
    ) -> bool {
        equal_to::<TaggedHeapObject> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: pair<TaggedHeapObject, Tagged<Map>>, __y: TaggedHeapObject) -> bool {
        equal_to::<TaggedHeapObject> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y)
    }
}

impl UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<TaggedHeapObject, NativeContextTagInfo>,
        __y: *const pair<TaggedHeapObject, NativeContextTagInfo>,
    ) -> bool {
        equal_to::<TaggedHeapObject> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(
        self,
        __x: *const pair<TaggedHeapObject, NativeContextTagInfo>,
        __y: TaggedHeapObject,
    ) -> bool {
        equal_to::<TaggedHeapObject> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, __y)
    }
}

impl UnorderedMapEqualMap {
    #[inline]
    pub unsafe fn call(
        self,
        __x: pair<Tagged<Map>, JSObjectFieldStats>,
        __y: pair<Tagged<Map>, JSObjectFieldStats>,
    ) -> bool {
        equal_to::<Tagged<Map>> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: pair<Tagged<Map>, JSObjectFieldStats>, __y: Tagged<Map>) -> bool {
        equal_to::<Tagged<Map>> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y)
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
    pub unsafe fn call_y(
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
    pub unsafe fn call_y(
        self,
        __x: *const pair<PropertyAccessTarget, PropertyAccessInfo>,
        __y: *const PropertyAccessTarget,
    ) -> bool {
        PropertyAccessTargetEqual { _empty: 0 }.call(&raw const (*__x).first, __y)
    }
}

impl UnorderedMapEqualGapJumpRecordRecord {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
        __y: *const pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
    ) -> bool {
        equal_to::<RpoNumber> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: *const pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>, __y: RpoNumber) -> bool {
        equal_to::<RpoNumber> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, __y)
    }
}

impl UnorderedMapEqualOpIndexSnapshotTableKey {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
        __y: *const pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
    ) -> bool {
        equal_to::<WasmMemoryAddress> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(
        self,
        __x: *const pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
        __y: WasmMemoryAddress,
    ) -> bool {
        equal_to::<WasmMemoryAddress> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, __y)
    }
}

impl UnorderedMapEqualBytecodeSequenceNode {
    #[inline]
    pub unsafe fn call(self, __x: PairBytecodeConst, __y: PairBytecodeConst) -> bool {
        equal_to::<Bytecode> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: PairBytecodeConst, __y: Bytecode) -> bool {
        equal_to::<Bytecode> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y)
    }
}

impl UnorderedMapEqualWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
        __y: *const pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    ) -> bool {
        equal_to::<StackEntryWrapperCacheKey> { _empty: 0, _of: std::marker::PhantomData }
            .call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y(
        self,
        __x: *const pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
        __y: StackEntryWrapperCacheKey,
    ) -> bool {
        equal_to::<StackEntryWrapperCacheKey> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first, __y)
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
    pub unsafe fn call_y(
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
        swap_mut_5::<equal_to<*mut NativeModule>>(
            this as *mut equal_to<*mut NativeModule>,
            __y as *mut equal_to<*mut NativeModule>,
        );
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
        ZoneAllocator::<pair<OpIndex, *mut PackNode>>::from_other::<HashNodePackNode>(*HashTablePackNode::__node_alloc(
            &raw const (*this).__table,
        ))
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self, __source: *mut Self) {
        rt::check!(Self::get_allocator(__source).eq(Self::get_allocator(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"unordered_map:1184: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        HashTablePackNode::__node_handle_merge_unique(&raw mut (*this).__table, &raw mut (*__source).__table);
    }

    #[inline]
    pub unsafe fn find_mut_op_index(
        this: *mut Self,
        __k: *const OpIndex,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodePackNode>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodePackNode>>::from___hash_value_type(
            HashTablePackNode::find_mut_op_index(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedMapV8DebuggerBarrier {
    #[inline]
    pub unsafe fn insert_hash_value_type(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeV8DebuggerBarrier>>,
        __x: *mut pair<i32, weak_ptr<V8DebuggerBarrier>>,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeV8DebuggerBarrier>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeV8DebuggerBarrier>>::from___hash_value_type(
            HashTableV8DebuggerBarrier::__emplace_unique_pair::<*mut pair<i32, weak_ptr<V8DebuggerBarrier>>>(
                &raw mut (*this).__table,
                __x,
            )
            .first,
        )
    }
}

impl UnorderedMapI8 {
    #[inline]
    pub unsafe fn insert_x_usize(this: *mut Self, __x: *mut PairUsizeConstI8) -> PairUsizeHashValueTypeHashMapIterator {
        PairUsizeHashValueTypeHashMapIterator::from_pair::<__hash_iterator<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>>(__hash_table::<HashValueTypeI8, UnorderedMapHasherI8Array, UnorderedMapEqualI8Array, PairUsizeConstI8>::__emplace_unique_usize_hash_value_type(&raw mut (*this).__table, __x))
    }

    pub unsafe fn index_copy_usize_i8(this: *mut Self, __k: *const usize) -> *mut UniquePtrArray_2<[i8; 0], *mut i8> {
        &raw mut (*__hash_table::<HashValueTypeI8, UnorderedMapHasherI8Array, UnorderedMapEqualI8Array, PairUsizeConstI8>::__emplace_unique_usize_tuple_usize(&raw mut (*this).__table, PIECEWISE_CONSTRUCT_STATIC.p(), &mut forward_as_tuple_9::<*const usize, tuple_1<*const usize>>(__k), &mut forward_as_tuple()).first.arrow()).second
    }
}

impl UnorderedMapNativeModuleInfo {
    #[inline]
    pub unsafe fn insert_x_native_module(
        this: *mut Self,
        __x: *mut PairNativeModulePtr,
    ) -> PairNativeModuleHashMapIterator {
        PairNativeModuleHashMapIterator::from_pair::<
            __hash_iterator<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>,
        >(__hash_table::<
            HashValueTypeNativeModuleInfo,
            UnorderedMapHasherNativeModuleInfo,
            UnorderedMapEqualNativeModuleInfo,
            PairNativeModulePtr,
        >::__emplace_unique_native_module(&raw mut (*this).__table, __x))
    }
}

impl UnorderedMapV8DebuggerId {
    #[inline]
    pub unsafe fn insert_hash_value_type(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeV8DebuggerId>>,
        __x: *mut pair<i32, V8DebuggerId>,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeV8DebuggerId>> {
        Self::insert_x::<*mut pair<i32, V8DebuggerId>>(this, __x).first
    }
}

impl UnorderedMapDebugSideTable {
    #[inline]
    pub unsafe fn emplace_debug_side_table(
        this: *mut Self,
        __args: *mut *mut WasmCode,
        __args_2: *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
    ) -> PairWasmCodeHashValueTypeHashMapIterator {
        PairWasmCodeHashValueTypeHashMapIterator::from_pair::<
            __hash_iterator<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>,
        >(__hash_table::<
            HashValueTypeDebugSideTable,
            UnorderedMapHasherDebugSideTable,
            UnorderedMapEqualDebugSideTable,
            PairWasmCodeConst,
        >::__emplace_unique_debug_side_table(&raw mut (*this).__table, __args, __args_2))
    }

    pub unsafe fn index_copy_wasm_code(
        this: *mut Self,
        __k: *const *const WasmCode,
    ) -> *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>> {
        &raw mut (*__hash_table::<
            HashValueTypeDebugSideTable,
            UnorderedMapHasherDebugSideTable,
            UnorderedMapEqualDebugSideTable,
            PairWasmCodeConst,
        >::__emplace_unique_wasm_code(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_9::<*const *const WasmCode, tuple_1<*const *const WasmCode>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapAsyncStackTraceI32 {
    #[inline]
    pub unsafe fn emplace_async_stack_trace(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut shared_ptr<AsyncStackTrace>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeAsyncStackTraceI32>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeAsyncStackTraceI32>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeAsyncStackTraceI32>,
        >(HashTableAsyncStackTraceI32::__emplace_unique_async_stack_trace(
            &raw mut (*this).__table,
            __args,
            __args_2,
        ))
    }
}

impl UnorderedMapUsizeI32 {
    #[inline]
    pub unsafe fn emplace_usize(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut usize,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizeI32>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizeI32>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeUsizeI32>,
        >(HashTableUsizeI32::__emplace_unique_usize(&raw mut (*this).__table, __args, __args_2))
    }
}

impl UnorderedMapU32Vector {
    #[inline]
    pub unsafe fn emplace_u32_vector(
        this: *mut Self,
        __args: *const i32,
        __args_2: *mut vector<u32, allocator<u32>>,
    ) -> PairU32HashValueTypeHashMapIterator {
        PairU32HashValueTypeHashMapIterator::from_pair::<
            __hash_iterator<*mut __hash_node<HashValueTypeU32, PairU32ConstU32>>,
        >(__hash_table::<
            HashValueTypeU32,
            UnorderedMapHasherU32Vector,
            UnorderedMapEqualU32Vector,
            PairU32ConstU32,
        >::__emplace_unique_u32_vector(&raw mut (*this).__table, __args, __args_2))
    }
}

impl UnorderedMapU32U32 {
    #[inline]
    pub unsafe fn emplace_u32_2(
        this: *mut Self,
        __args: *mut pair<u32, u32>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeU32U32>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeU32U32>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeU32U32>,
        >(HashTableU32U32::__emplace_unique_pair::<pair<u32, u32>>(&raw mut (*this).__table, __args))
    }

    pub unsafe fn index_u32(this: *mut Self, __k: *mut u32) -> *mut u32 {
        &raw mut (*HashTableU32U32::__emplace_unique_u32_move(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_move::<*mut u32, tuple_1_2<*mut u32>, u32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapUsizePtr {
    #[inline]
    pub unsafe fn emplace_usize_ptr(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut *mut usize,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizePtr>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizePtr>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeUsizePtr>,
        >(HashTableUsizePtr::__emplace_unique_usize_ptr(&raw mut (*this).__table, __args, __args_2))
    }
}

impl UnorderedMapContext {
    #[inline]
    pub unsafe fn emplace_usize_ref(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut usize>,
        __args_3: *mut tuple_2<*mut *mut Isolate, *mut Local<Context>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeContext>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeContext>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeContext>,
        >(HashTableContext::__emplace_unique_usize_ref(&raw mut (*this).__table, __args, __args_2, __args_3))
    }

    #[inline]
    pub unsafe fn erase_k_usize(this: *mut Self, __k: *const usize) -> usize {
        HashTableContext::__erase_unique_usize(&raw mut (*this).__table, __k)
    }
}

impl UnorderedMapNativeContextTagInfo {
    #[inline]
    pub unsafe fn emplace_native_context_tag_info(
        this: *mut Self,
        __args: *mut TaggedUnion<JSPrototype>,
        __args_2: *mut NativeContextTagInfo,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeNativeContextTagInfo>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeNativeContextTagInfo>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeNativeContextTagInfo>,
        >(HashTableNativeContextTagInfo::__emplace_unique_native_context_tag_info(
            &raw mut (*this).__table,
            __args,
            __args_2,
        ))
    }
}

impl UnorderedMapU32JSDispatchHandle {
    #[inline]
    pub unsafe fn try_emplace(
        this: *mut Self,
        __k: *const JSDispatchHandle,
        __args: *mut u32,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeU32JSDispatchHandle>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeU32JSDispatchHandle>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeU32JSDispatchHandle>,
        >(HashTableU32JSDispatchHandle::__emplace_unique_tuple::<
            tuple_1_2<*mut u32>,
            piecewise_construct_t,
            tuple_1<*const JSDispatchHandle>,
            tuple_1_2<*mut u32>,
            (),
            (),
        >(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_9::<*const JSDispatchHandle, tuple_1<*const JSDispatchHandle>>(__k),
            &mut forward_as_tuple_move::<*mut u32, tuple_1_2<*mut u32>, u32>(__args),
        ))
    }
}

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
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeScriptData>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeScriptData>,
        >(HashTableScriptData::__emplace_unique_move_tuple::<
            TupleScript,
            *const piecewise_construct_t,
            *mut tuple_1_2<*mut i32>,
            *mut TupleScript,
            (),
        >(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_move::<*mut i32, tuple_1_2<*mut i32>, i32>(__k),
            &mut forward_as_tuple_6::<
                *mut Tagged<Script>,
                *mut *mut isolate::Isolate,
                *mut *mut AllocationTracker,
                *const DisallowGarbageCollection,
            >(__args, __args_2, __args_3, __args_4),
        ))
    }
}

impl UnorderedMapOpIndexNodeBase {
    #[inline]
    pub unsafe fn insert_or_assign_any(
        this: *mut Self,
        __k: *const *const NodeBase,
        __v: *mut V<Any>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeOpIndexNodeBase>>, bool> {
        let res = pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeOpIndexNodeBase>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeOpIndexNodeBase>,
        >(HashTableOpIndexNodeBase::__emplace_unique::<V<Any>, *mut V<Any>>(
            &raw mut (*this).__table,
            __k,
            __v,
        ));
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

impl UnorderedMapOpIndexDoublyThreadedList {
    #[inline]
    pub unsafe fn find_mut_i32(
        this: *mut Self,
        __k: *const i32,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeOpIndexDoublyThreadedList>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeOpIndexDoublyThreadedList>>::from___hash_value_type(
            HashTableOpIndexDoublyThreadedList::find_mut_i32(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedMapPairZoneAllocator<u32, VariableTrackerState, hash<u32>> {
    #[inline]
    pub unsafe fn find_mut_u32(
        this: *mut Self,
        __k: *const u32,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeVariableTrackerState>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeVariableTrackerState>>::from___hash_value_type(
            HashTableVariableTrackerState::find_mut_u32(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedMapFunctionTypeFeedback {
    #[inline]
    pub unsafe fn find_mut_u32(
        this: *mut Self,
        __k: *const u32,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeFunctionTypeFeedback>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeFunctionTypeFeedback>>::from___hash_value_type(
            HashTableFunctionTypeFeedback::find_mut_u32(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedMapU32Builtin {
    #[inline]
    pub unsafe fn find_mut_builtin(
        this: *mut Self,
        __k: *const Builtin,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeU32Builtin>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeU32Builtin>>::from___hash_value_type(
            HashTableU32Builtin::find_mut_builtin_hash_value_type(&raw mut (*this).__table, __k),
        )
    }

    pub unsafe fn at_mut_builtin(this: *mut Self, __k: *const Builtin) -> *mut u32 {
        let i = Self::find_mut_builtin(this, __k);
        if eq::<Builtin, u32>(i, Self::end_mut(this)) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.arrow()).second
    }
}

impl UnorderedMapNodeVector {
    #[inline]
    pub unsafe fn find_mut_node(
        this: *mut Self,
        __k: *const *mut node::Node,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeNodeVector>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeNodeVector>>::from___hash_value_type(
            HashTableNodeVector::find_mut_node(&raw mut (*this).__table, __k),
        )
    }
}

impl CallProbabilities {
    #[inline]
    pub unsafe fn find_builtin(
        this: *const Self,
        __k: *const Builtin,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeCallProbability>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeCallProbability>>::from___hash_value_type(
            HashTableCallProbability::find(&raw const (*this).__table, __k),
        )
    }

    pub unsafe fn at_builtin(this: *const Self, __k: *const Builtin) -> *const CallProbability {
        let i = Self::find_builtin(this, __k);
        if eq_hash_const_iterator::<Builtin, CallProbability>(i, Self::end(this)) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".as_ptr());
        }
        &raw const (*i.arrow()).second
    }
}

impl UnorderedMapCharacterRange {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const u32) -> usize {
        HashTableCharacterRange::__count_unique::<u32>(&raw const (*this).__table, __k)
    }
}

impl UnorderedMapInlinedAllocation {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const *mut InlinedAllocation) -> bool {
        !eq_hash_const_iterator::<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>(
            Self::find(this, __k),
            Self::end(this),
        )
    }

    pub unsafe fn at(
        this: *mut Self,
        __k: *const *mut InlinedAllocation,
    ) -> *mut *mut ZoneUnorderedSetInlinedAllocation {
        let i = Self::find_mut(this, __k);
        if eq::<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>(i, Self::end_mut(this)) {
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
        unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::destroy(this)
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
        &raw mut (*HashTableBasicBlockBasicBlockHashValueType::__emplace_unique_tuple::<
            tuple_0,
            piecewise_construct_t,
            tuple_1<*const *const BasicBlock>,
            tuple_0,
            allocator<HashNodeBasicBlockBasicBlock>,
            allocator<HashNodeBasicBlockBasicBlock>,
        >(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_9::<*const *const BasicBlock, tuple_1<*const *const BasicBlock>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapBasicBlockNodeBase {
    pub unsafe fn index_copy_node_base(this: *mut Self, __k: *const *const NodeBase) -> *mut *const BasicBlock {
        &raw mut (*HashTableBasicBlockNodeBase::__emplace_unique_tuple::<
            tuple_0,
            piecewise_construct_t,
            tuple_1<*const *const NodeBase>,
            tuple_0,
            allocator<HashNodeBasicBlockNodeBase>,
            allocator<HashNodeBasicBlockNodeBase>,
        >(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_9::<*const *const NodeBase, tuple_1<*const *const NodeBase>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapI32I32 {
    pub unsafe fn index_copy_i32(this: *mut Self, __k: *const i32) -> *mut i32 {
        &raw mut (*HashTableI32I32Allocator::__emplace_unique_i32_tuple_piecewise_construct_t::<()>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_9::<*const i32, tuple_1<*const i32>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapI32UnorderedMapUniquePtr {
    pub unsafe fn index_copy_i32(
        this: *mut Self,
        __k: *const i32,
    ) -> *mut unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>> {
        &raw mut (*__hash_table::<
            HashValueTypeI32UnorderedMap,
            UnorderedMapHasherI32UnorderedMapUniquePtr,
            UnorderedMapEqualI32UnorderedMapUniquePtr,
            PairI32ConstI32UnorderedMap,
        >::__emplace_unique_i32_tuple_i32(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_9::<*const i32, tuple_1<*const i32>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapScopeInfoHandle {
    pub unsafe fn index_copy_i32(this: *mut Self, __k: *const i32) -> *mut Handle<ScopeInfo> {
        &raw mut (*HashTableScopeInfoHandle::__emplace_unique_i32_tuple_piecewise_construct_t::<*const i32>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_9::<*const i32, tuple_1<*const i32>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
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
        this: *mut Self,
        __args: *mut isolate::Isolate,
        __args_2: *mut CpuProfiler,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeCpuProfiler>>::from___hash_value_type(
            HashTableCpuProfiler::__emplace_multi(&raw mut (*this).__table, __args, __args_2),
        )
    }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>>,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeCpuProfiler>>::from___hash_value_type(
            HashTableCpuProfiler::erase(
                &raw mut (*this).__table,
                __hash_const_iterator::<*mut HashNodeCpuProfiler>::from___hash_node(__p.__i),
            ),
        )
    }

    #[inline]
    pub unsafe fn equal_range(this: *mut Self, __k: *const *mut isolate::Isolate) -> PairIsolateHashMapIteratorIsolate {
        PairIsolateHashMapIteratorIsolate::from_pair_4::<__hash_iterator<*mut HashNodeCpuProfiler>>(
            HashTableCpuProfiler::__equal_range_multi(&raw mut (*this).__table, __k),
        )
    }
}
