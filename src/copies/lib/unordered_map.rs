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
use crate::lib::functional::{
    EqualToIsize, EqualToJSDispatchHandle, EqualToValueNode, HashPtr, __hash_impl, __hash_impl_2, equal_to,
};
use crate::lib::hash_table::{
    HashConstIteratorI32HashValueTypeHashNodePtr_5, HashConstIteratorI32PairHashValueTypeHashNodePtr,
    HashIteratorI32HashValueTypeHashNodePtr_5, HashIteratorI32HashValueTypeHashNodePtr_7, HashIteratorJSDispatchHandle,
    HashIteratorNodePtrHashValueTypeHashNodePtr, HashIteratorUsizeHashValueTypeHashNodePtr_3, HashNodeCallProbability,
    HashNodeCpuProfiler, HashNodeFunctionTypeFeedback, HashNodeI8ArrayUniquePtr, HashNodeNativeModuleInfo,
    HashNodeOpIndexNodeBase, HashNodePackNode, HashNodeScriptData, HashNodeU32Builtin, HashNodeU32U32,
    HashNodeUsizeI32, HashNodeUsizeVoid, HashNodeVariableTrackerState, HashTableCallProbabilities,
    HashTableCallProbability, HashTableCharacterRange, HashTableCodeToLogPerModule, HashTableContext,
    HashTableCpuProfiler, HashTableDebugSideTable, HashTableFunctionTypeFeedback, HashTableI32FlatHashSet,
    HashTableI32Map, HashTableI32UnorderedMapUniquePtr, HashTableI8ArrayUniquePtr, HashTableNativeModuleInfo,
    HashTableNodePtrValueNode, HashTableNodePtrZoneVector, HashTableOpIndexNodeBase,
    HashTableOpIndexSnapshotTableKeyDoublyThreadedList, HashTablePackNodePtr, HashTableScriptData, HashTableU32Builtin,
    HashTableU32ContextHash, HashTableU32JSDispatchHandle, HashTableU32U32, HashTableUsizeI32,
    HashTableUsizePairVector, HashTableUsizeVoid, HashTableV8DebuggerBarrier, HashTableVariableTrackerState,
    HashTableWeakScriptHandle, __hash_const_iterator, __hash_iterator,
};
use crate::lib::memory::{
    UniquePtrBytecodeSequenceNode, UniquePtrDebugSideTable, UniquePtrI32UnorderedMap, UniquePtrI8Array,
    UniquePtrNativeModuleInfo,
};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::tuple::{
    TupleContextLocalMove, TupleIsolatePtrRef, forward_as_tuple, forward_as_tuple_10, forward_as_tuple_2,
    forward_as_tuple_7, tuple, tuple_2,
};
use crate::lib::unordered_map::{
    UnorderedMapBranchHintMap, UnorderedMapBuiltin, UnorderedMapCallProbabilities, UnorderedMapCallProbability,
    UnorderedMapCharacterRange, UnorderedMapCodeToLogPerModule, UnorderedMapContext, UnorderedMapDebugSideTable,
    UnorderedMapEqualBytecodeSequenceNode, UnorderedMapEqualCodeToLogPerModule, UnorderedMapEqualCpuProfiler,
    UnorderedMapEqualDebugSideTable, UnorderedMapEqualEphemeronHashTable, UnorderedMapEqualGapJumpRecordRecord,
    UnorderedMapEqualHeapObjectHandleConst, UnorderedMapEqualHeapObjectTaggedConstMap,
    UnorderedMapEqualHeapObjectTaggedConstNativeContextTagInfo, UnorderedMapEqualI32ValueNode,
    UnorderedMapEqualI8Isize, UnorderedMapEqualMap, UnorderedMapEqualModuleHandleConst, UnorderedMapEqualNodePtrIsize,
    UnorderedMapEqualOpIndexSnapshotTableKey, UnorderedMapEqualPackNodePtr, UnorderedMapEqualPerIsolateThreadData,
    UnorderedMapEqualProcessedFeedback, UnorderedMapEqualProfileNode, UnorderedMapEqualPropertyAccessInfo,
    UnorderedMapEqualStackFrame, UnorderedMapEqualString, UnorderedMapEqualStringUnorderedMap,
    UnorderedMapEqualU32JSDispatchHandle, UnorderedMapEqualU32Vector, UnorderedMapEqualUsizePtr,
    UnorderedMapEqualWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, UnorderedMapFunctionTypeFeedback,
    UnorderedMapHasherBytecodeSequenceNode, UnorderedMapHasherCodeToLogPerModule, UnorderedMapHasherFunctionSig,
    UnorderedMapHasherGapJumpRecordRecord, UnorderedMapHasherHeapObjectHandleConst,
    UnorderedMapHasherHeapObjectTaggedConstNativeContextTagInfo,
    UnorderedMapHasherHeapObjectTaggedUnorderedSetUniquePtr, UnorderedMapHasherI32I32Pair,
    UnorderedMapHasherI32PairVector, UnorderedMapHasherI32ValueNode, UnorderedMapHasherI8I32,
    UnorderedMapHasherI8Isize, UnorderedMapHasherModuleHandleConst, UnorderedMapHasherPackNodePtr,
    UnorderedMapHasherPerIsolateThreadData, UnorderedMapHasherProcessedFeedback, UnorderedMapHasherProfileNode,
    UnorderedMapHasherPropertyAccessInfo, UnorderedMapHasherStackFrame, UnorderedMapHasherString,
    UnorderedMapHasherStringUnorderedMap, UnorderedMapHasherU32ContextHash, UnorderedMapHasherU32JSDispatchHandle,
    UnorderedMapHasherU32Vector, UnorderedMapHasherUsizePairVector, UnorderedMapHasherUsizePtr,
    UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, UnorderedMapHeapObjectTagged,
    UnorderedMapI32FlatHashSet, UnorderedMapI32Map, UnorderedMapI32PairVector, UnorderedMapI32Scope,
    UnorderedMapI32String, UnorderedMapI32UnorderedMapUniquePtr, UnorderedMapI32VectorI32, UnorderedMapI8,
    UnorderedMapInlinedAllocation, UnorderedMapNativeModuleInfo, UnorderedMapNodePtrValueNode,
    UnorderedMapNodePtrZoneVector, UnorderedMapObjectI32, UnorderedMapOpIndexNodeBase,
    UnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList, UnorderedMapPackNodePtr, UnorderedMapProfileStackTrace,
    UnorderedMapPropertyPreview, UnorderedMapScopeInfoHandle, UnorderedMapScopeInfoTagged, UnorderedMapScriptData,
    UnorderedMapU32Builtin, UnorderedMapU32ContextHash, UnorderedMapU32JSDispatchHandle, UnorderedMapU32U32,
    UnorderedMapUsizeI32, UnorderedMapUsizePairVector, UnorderedMapUsizeVoid, UnorderedMapV8DebuggerBarrier,
    UnorderedMapVariableTrackerState, UnorderedMapVirtualObjectValueNode, UnorderedMapVoidPtrUsize,
    UnorderedMapWasmCode, UnorderedMapWeakScriptHandle, __hash_map_const_iterator, __hash_map_iterator, eq,
    eq_hash_const_iterator,
};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairCachedStackFrameKeyConst, PairEphemeronHashTableTaggedConst,
    PairHeapObjectHandleConst, PairHeapObjectTaggedConstMap, PairI32ConstV8DebuggerBarrier,
    PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_12,
    PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_9, PairIsizePairConstNode,
    PairIsolatePtrHashValueTypeHashNodePtrHashIteratorHashMapIteratorIsolate,
    PairJSDispatchHandleHashValueTypeHashNodePtrHashIteratorHashMapIterator, PairJSDispatchHandleStrongAliasConst,
    PairMapTaggedConst, PairModuleHandleConst, PairNativeModulePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator,
    PairNodeBasePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator,
    PairPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator_3, PairRpoNumberConst, PairStackEntryWrapperCacheKey,
    PairStringHandleConst, PairU32HashValueTypeHashNodePtrHashIteratorHashMapIterator_2,
    PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_4,
    PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_7, PairValueNodePtrTupleConst, pair,
    piecewise_construct_t, swap_ref_5,
};
use crate::lib::vector::VectorU32Allocator;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::hashing::{HashI32I32, HashI32I8, HashIsizeI8, HashValueNode, hash};
use crate::src::base::strong_alias::{HashJSDispatchHandle, StrongAlias};
use crate::src::base::thread_id::ThreadId;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::signature::Signature;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::backend::jump_threading::RpoNumberHash;
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSourceEqual, FeedbackSourceHash};
use crate::src::compiler::js_heap_broker::{PropertyAccessTarget, PropertyAccessTargetEqual, PropertyAccessTargetHash};
use crate::src::compiler::node::Node;
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableKeyKeyDataOpIndex_2;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::execution::isolate::{Isolate, PerIsolateThreadData, ThreadDataTableHasher};
use crate::src::handles::handles::{DirectHandle, Handle, HandleEqualTo, HandleHash};
use crate::src::heap::base_page::{BasePage, HashBasePage};
use crate::src::heap::marking_worklist::ContextHash;
use crate::src::heap::memory_chunk::{HashMemoryChunk_2, MemoryChunk};
use crate::src::inspector::v8_debugger::{CachedStackFrameKey, CachedStackFrameKeyEqual, CachedStackFrameKeyHash};
use crate::src::maglev::maglev_ir::{InlinedAllocation, NodeBase, ValueNode};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::map::Map;
use crate::src::objects::module::{Module, ModuleHandleEqual, ModuleHandleHash};
use crate::src::objects::objects::ObjectHasher;
use crate::src::objects::script::Script;
use crate::src::objects::source_text_module::{StringHandleEqual, StringHandleHash};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::profiler::allocation_tracker::AllocationTracker;
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::profiler::heap_snapshot_generator::NativeContextTagInfo;
use crate::src::profiler::profile_generator::{CodeEntryAndPosition, ProfileNode, ProfileNodeEquals, ProfileNodeHasher};
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::snapshot::sort_builtins::CallProbability;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, ImportWrapperCacheKeyHash};
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash};
use crate::src::zone::zone_allocator::ZoneAllocatorOpIndexPairPackNode;
use crate::src::zone::zone_containers::ZoneUnorderedSetInlinedAllocation;

impl UnorderedMapHasherI32ValueNode {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn call_x_value_node(self, __x: *const tuple_2<*mut ValueNode, i32>) -> usize {
        HashValueNode { _empty: 0, _of: std::marker::PhantomData }.call_3::<*mut ValueNode, i32>(__x)
    }
}

impl UnorderedMapHasherI32PairVector {
    #[inline]
    pub unsafe fn assign_move_string16(this: *mut Self, p1: *mut Self) -> *mut Self { this }
}

impl UnorderedMapHasherU32Vector {
    #[inline]
    pub unsafe fn call_u32(self, __x: *const pair<u32, VectorU32Allocator>) -> usize {
        __hash_impl::<u32> { _empty: 0, _of: std::marker::PhantomData }.call((*__x).first)
    }
}

impl UnorderedMapHasherUsizePtr {
    #[inline]
    pub unsafe fn call_u32(self, __x: pair<u32, *mut usize>) -> usize {
        __hash_impl::<u32> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first)
    }
}

impl UnorderedMapHasherHeapObjectTaggedConstNativeContextTagInfo {
    #[inline]
    pub unsafe fn call_heap_object(self, __x: *const pair<TaggedHeapObject, NativeContextTagInfo>) -> usize {
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl((*__x).first.base))
    }
}

impl UnorderedMapHasherPackNodePtr {
    #[inline]
    pub unsafe fn call_op_index(self, __x: pair<OpIndex, *mut PackNode>) -> usize {
        hash::<OpIndex> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first)
    }
}

impl UnorderedMapHasherI8I32 {
    #[inline]
    pub unsafe fn call_x_i32_pair(self, __x: *const pair<i32, i8>) -> usize {
        HashI32I8 { _empty: 0, _of: std::marker::PhantomData }.call_i32_pair(__x)
    }
}

impl UnorderedMapHasherI32I32Pair {
    #[inline]
    pub unsafe fn call_x_i32_pair(self, __x: *const pair<i32, i32>) -> usize {
        HashI32I32 { _empty: 0, _of: std::marker::PhantomData }.call_i32_pair(__x)
    }
}

impl UnorderedMapHasherI8Isize {
    #[inline]
    pub unsafe fn call_x_isize(self, __x: *const pair<isize, i8>) -> usize {
        HashIsizeI8 { _empty: 0, _of: std::marker::PhantomData }.call_isize(__x)
    }
}

impl UnorderedMapHasherU32ContextHash {
    #[inline]
    pub unsafe fn call_x_usize_usize(self, __x: usize) -> usize { ContextHash { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherU32JSDispatchHandle {
    #[inline]
    pub unsafe fn call_x_js_dispatch_handle(self, __x: *const StrongAlias<JSDispatchHandleAliasTag, u32>) -> usize {
        HashJSDispatchHandle { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherPerIsolateThreadData {
    #[inline]
    pub unsafe fn call_x_thread_id(self, __x: ThreadId) -> usize { ThreadDataTableHasher { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherHeapObjectTaggedUnorderedSetUniquePtr {
    #[inline]
    pub unsafe fn call_x_base_page(self, __x: *mut BasePage) -> usize { HashBasePage { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherProfileNode {
    #[inline]
    pub unsafe fn call_x_code_entry_and_position(self, __x: CodeEntryAndPosition) -> usize {
        ProfileNodeHasher { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherHeapObjectHandleConst {
    #[inline]
    pub unsafe fn call_x_heap_object_handle(self, __x: Handle<HeapObject>) -> usize {
        HandleHash::<HeapObject> { _empty: 0, _of: std::marker::PhantomData }.call(__x)
    }
}

impl UnorderedMapHasherModuleHandleConst {
    #[inline]
    pub unsafe fn call_x_module(self, __x: Handle<Module>) -> usize {
        ModuleHandleHash { _empty: 0 }.call(DirectHandle::<Module>::from_handle(__x))
    }
}

impl UnorderedMapHasherString {
    #[inline]
    pub unsafe fn call_x_string(self, __x: Handle<String>) -> usize {
        StringHandleHash { _empty: 0 }.call(DirectHandle::<String>::from_handle(__x))
    }
}

impl UnorderedMapHasherStringUnorderedMap {
    #[inline]
    pub unsafe fn call_x_instance_type(self, __x: InstanceType) -> usize {
        __hash_impl_2::<InstanceType> { _empty: 0, _of: std::marker::PhantomData }.call(__x)
    }
}

impl UnorderedMapHasherUsizePairVector {
    #[inline]
    pub unsafe fn call_x_memory_chunk(self, __x: *mut MemoryChunk) -> usize {
        HashMemoryChunk_2 { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherFunctionSig {
    #[inline]
    pub unsafe fn call_x_function_sig(self, __x: *const Signature<ValueType>) -> usize {
        hash::<Signature<ValueType>> { _empty: 0, _of: std::marker::PhantomData }.call_function_sig(__x)
    }
}

impl UnorderedMapHasherProcessedFeedback {
    #[inline]
    pub unsafe fn call_x_feedback_source(self, __x: *const FeedbackSource) -> usize {
        FeedbackSourceHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherPropertyAccessInfo {
    #[inline]
    pub unsafe fn call_x_property_access_target(self, __x: *const PropertyAccessTarget) -> usize {
        PropertyAccessTargetHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherGapJumpRecordRecord {
    #[inline]
    pub unsafe fn call_x_rpo_number(self, __x: RpoNumber) -> usize { RpoNumberHash { _empty: 0 }.call(__x) }
}

impl UnorderedMapHasherBytecodeSequenceNode {
    #[inline]
    pub unsafe fn call_x_bytecode(self, __x: Bytecode) -> usize {
        __hash_impl_2::<Bytecode> { _empty: 0, _of: std::marker::PhantomData }.call(__x)
    }
}

impl UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey {
    #[inline]
    pub unsafe fn call_x_import_wrapper_cache_key(self, __x: *const ImportWrapperCacheKey) -> usize {
        ImportWrapperCacheKeyHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn call_x_stack_entry_wrapper_cache_key(self, __x: *const StackEntryWrapperCacheKey) -> usize {
        StackEntryWrapperCacheKeyHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherStackFrame {
    #[inline]
    pub unsafe fn call_x_cached_stack_frame_key(self, __x: CachedStackFrameKey) -> usize {
        CachedStackFrameKeyHash { _empty: 0 }.call(__x)
    }
}

impl UnorderedMapHasherCodeToLogPerModule {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        swap_ref_5::<HashPtr<*mut NativeModule>>(
            this as *mut HashPtr<*mut NativeModule>,
            __y as *mut HashPtr<*mut NativeModule>,
        );
    }
}

#[inline]
pub unsafe fn swap(__x: *mut UnorderedMapHasherCodeToLogPerModule, __y: *mut UnorderedMapHasherCodeToLogPerModule) {
    UnorderedMapHasherCodeToLogPerModule::swap(__x, __y);
}

impl UnorderedMapEqualDebugSideTable {
    #[inline]
    pub unsafe fn call_debug_side_table(
        self,
        __x: pair<*const WasmCode, UniquePtrDebugSideTable>,
        __y: pair<*const WasmCode, UniquePtrDebugSideTable>,
    ) -> bool {
        equal_to::<*const WasmCode> { _empty: 0, _of: std::marker::PhantomData }.call_3(__x.first, __y.first)
    }
}

impl UnorderedMapEqualU32Vector {
    #[inline]
    pub unsafe fn call_u32(
        self,
        __x: *const pair<u32, VectorU32Allocator>,
        __y: *const pair<u32, VectorU32Allocator>,
    ) -> bool {
        equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_5((*__x).first, (*__y).first)
    }
}

impl UnorderedMapEqualUsizePtr {
    #[inline]
    pub unsafe fn call_usize(self, __x: pair<u32, *mut usize>, __y: pair<u32, *mut usize>) -> bool {
        equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_5(__x.first, __y.first)
    }
}

impl UnorderedMapEqualCpuProfiler {
    #[inline]
    pub unsafe fn call_cpu_profiler(
        self,
        __x: pair<*mut Isolate, *mut CpuProfiler>,
        __y: pair<*mut Isolate, *mut CpuProfiler>,
    ) -> bool {
        equal_to::<*mut Isolate> { _empty: 0, _of: std::marker::PhantomData }.call_ptr(__x.first, __y.first)
    }
}

impl UnorderedMapEqualHeapObjectTaggedConstNativeContextTagInfo {
    #[inline]
    pub unsafe fn call_heap_object(
        self,
        __x: *const pair<TaggedHeapObject, NativeContextTagInfo>,
        __y: *const pair<TaggedHeapObject, NativeContextTagInfo>,
    ) -> bool {
        equal_to::<TaggedHeapObject> { _empty: 0, _of: std::marker::PhantomData }
            .call_heap_object((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_y_heap_object_tagged(
        self,
        __x: *const pair<TaggedHeapObject, NativeContextTagInfo>,
        __y: TaggedHeapObject,
    ) -> bool {
        equal_to::<TaggedHeapObject> { _empty: 0, _of: std::marker::PhantomData }.call_heap_object((*__x).first, __y)
    }
}

impl UnorderedMapEqualPackNodePtr {
    #[inline]
    pub unsafe fn call_pack_node(self, __x: pair<OpIndex, *mut PackNode>, __y: pair<OpIndex, *mut PackNode>) -> bool {
        equal_to::<OpIndex> { _empty: 0, _of: std::marker::PhantomData }.call_op_index(__x.first, __y.first)
    }
}

impl UnorderedMapEqualNodePtrIsize {
    #[inline]
    pub unsafe fn call_y_isize(self, __x: pair<isize, *mut Node>, __y: isize) -> bool {
        equal_to::<isize> { _empty: 0, _of: std::marker::PhantomData }.call_isize(__x.first, __y)
    }
}

impl UnorderedMapEqualI8Isize {
    #[inline]
    pub unsafe fn call_y_isize_pair(self, __x: *const PairIsizePairConstNode, __y: pair<isize, i8>) -> bool {
        EqualToIsize { _empty: 0, _of: std::marker::PhantomData }.call_pair((*__x).first, __y)
    }
}

impl UnorderedMapEqualI32ValueNode {
    #[inline]
    pub unsafe fn call_y_value_node(
        self,
        __x: *const PairValueNodePtrTupleConst,
        __y: *const tuple_2<*mut ValueNode, i32>,
    ) -> bool {
        EqualToValueNode { _empty: 0, _of: std::marker::PhantomData }.call(&raw const (*__x).first, __y)
    }
}

impl UnorderedMapEqualU32JSDispatchHandle {
    #[inline]
    pub unsafe fn call_y_js_dispatch_handle(
        self,
        __x: PairJSDispatchHandleStrongAliasConst,
        __y: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) -> bool {
        EqualToJSDispatchHandle { _empty: 0, _of: std::marker::PhantomData }
            .call_6::<JSDispatchHandleAliasTag, u32>(__x.first, __y)
    }
}

impl UnorderedMapEqualPerIsolateThreadData {
    #[inline]
    pub unsafe fn call_y_thread_id(self, __x: pair<ThreadId, *mut PerIsolateThreadData>, __y: ThreadId) -> bool {
        equal_to::<ThreadId> { _empty: 0, _of: std::marker::PhantomData }.call_thread_id(__x.first, __y)
    }
}

impl UnorderedMapEqualProfileNode {
    #[inline]
    pub unsafe fn call_y_code_entry_and_position(
        self,
        __x: *const pair<CodeEntryAndPosition, *mut ProfileNode>,
        __y: CodeEntryAndPosition,
    ) -> bool {
        ProfileNodeEquals { _empty: 0 }.call((*__x).first, __y)
    }
}

impl UnorderedMapEqualHeapObjectHandleConst {
    #[inline]
    pub unsafe fn call_y_heap_object_handle(self, __x: PairHeapObjectHandleConst, __y: Handle<HeapObject>) -> bool {
        HandleEqualTo::<HeapObject> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y)
    }
}

impl UnorderedMapEqualModuleHandleConst {
    #[inline]
    pub unsafe fn call_y_module_handle(self, __x: PairModuleHandleConst, __y: Handle<Module>) -> bool {
        ModuleHandleEqual { _empty: 0 }
            .call(DirectHandle::<Module>::from_handle(__x.first), DirectHandle::<Module>::from_handle(__y))
    }
}

impl UnorderedMapEqualString {
    #[inline]
    pub unsafe fn call_y_string(self, __x: PairStringHandleConst, __y: Handle<String>) -> bool {
        StringHandleEqual { _empty: 0 }
            .call(DirectHandle::<String>::from_handle(__x.first), DirectHandle::<String>::from_handle(__y))
    }
}

impl UnorderedMapEqualStringUnorderedMap {
    #[inline]
    pub unsafe fn call_y_instance_type(
        self,
        __x: *const pair<InstanceType, UnorderedMapI32String>,
        __y: InstanceType,
    ) -> bool {
        equal_to::<u16> { _empty: 0, _of: std::marker::PhantomData }.call_5((*__x).first, __y)
    }
}

impl UnorderedMapEqualEphemeronHashTable {
    #[inline]
    pub unsafe fn call_y_ephemeron_hash_table(
        self,
        __x: *const PairEphemeronHashTableTaggedConst,
        __y: Tagged<EphemeronHashTable>,
    ) -> bool {
        equal_to::<Tagged<EphemeronHashTable>> { _empty: 0, _of: std::marker::PhantomData }
            .call_tagged((*__x).first, __y)
    }
}

impl UnorderedMapEqualHeapObjectTaggedConstMap {
    #[inline]
    pub unsafe fn call_y_heap_object_tagged(self, __x: PairHeapObjectTaggedConstMap, __y: TaggedHeapObject) -> bool {
        equal_to::<TaggedHeapObject> { _empty: 0, _of: std::marker::PhantomData }.call_heap_object(__x.first, __y)
    }
}

impl UnorderedMapEqualMap {
    #[inline]
    pub unsafe fn call_y_map(self, __x: PairMapTaggedConst, __y: Tagged<Map>) -> bool {
        equal_to::<Tagged<Map>> { _empty: 0, _of: std::marker::PhantomData }.call_tagged(__x.first, __y)
    }
}

impl UnorderedMapEqualProcessedFeedback {
    #[inline]
    pub unsafe fn call_y_feedback_source(
        self,
        __x: *const pair<FeedbackSource, *const ProcessedFeedback>,
        __y: FeedbackSource,
    ) -> bool {
        FeedbackSourceEqual { _empty: 0 }.call((*__x).first, __y)
    }
}

impl UnorderedMapEqualPropertyAccessInfo {
    #[inline]
    pub unsafe fn call_y_property_access_target(
        self,
        __x: *const pair<PropertyAccessTarget, PropertyAccessInfo>,
        __y: *const PropertyAccessTarget,
    ) -> bool {
        PropertyAccessTargetEqual { _empty: 0 }.call(&raw const (*__x).first, __y)
    }
}

impl UnorderedMapEqualGapJumpRecordRecord {
    #[inline]
    pub unsafe fn call_y_rpo_number(self, __x: *const PairRpoNumberConst, __y: RpoNumber) -> bool {
        equal_to::<RpoNumber> { _empty: 0, _of: std::marker::PhantomData }.call_rpo_number((*__x).first, __y)
    }
}

impl UnorderedMapEqualOpIndexSnapshotTableKey {
    #[inline]
    pub unsafe fn call_y_wasm_memory_address(
        self,
        __x: *const pair<WasmMemoryAddress, SnapshotTableKeyKeyDataOpIndex_2>,
        __y: WasmMemoryAddress,
    ) -> bool {
        equal_to::<WasmMemoryAddress> { _empty: 0, _of: std::marker::PhantomData }
            .call_wasm_memory_address((*__x).first, __y)
    }
}

impl UnorderedMapEqualBytecodeSequenceNode {
    #[inline]
    pub unsafe fn call_y_bytecode(self, __x: pair<Bytecode, UniquePtrBytecodeSequenceNode>, __y: Bytecode) -> bool {
        equal_to::<Bytecode> { _empty: 0, _of: std::marker::PhantomData }.call_bytecode(__x.first, __y)
    }
}

impl UnorderedMapEqualWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn call_y_stack_entry_wrapper_cache_key(
        self,
        __x: *const PairStackEntryWrapperCacheKey,
        __y: StackEntryWrapperCacheKey,
    ) -> bool {
        equal_to::<StackEntryWrapperCacheKey> { _empty: 0, _of: std::marker::PhantomData }
            .call_stack_entry_wrapper_cache_key((*__x).first, __y)
    }
}

impl UnorderedMapEqualStackFrame {
    #[inline]
    pub unsafe fn call_y_cached_stack_frame_key(
        self,
        __x: *const PairCachedStackFrameKeyConst,
        __y: CachedStackFrameKey,
    ) -> bool {
        CachedStackFrameKeyEqual { _empty: 0 }.call((*__x).first, __y)
    }
}

impl UnorderedMapEqualCodeToLogPerModule {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        swap_ref_5::<equal_to<*mut NativeModule>>(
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

impl __hash_map_const_iterator<HashConstIteratorI32PairHashValueTypeHashNodePtr> {
    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::inc(this);
        t
    }
}

impl UnorderedMapNodePtrValueNode {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __u: *const Self) {
        HashTableNodePtrValueNode::construct_copy(&raw mut (*this).__table, &raw const (*__u).__table);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __u: *mut Self) {
        HashTableNodePtrValueNode::construct_move(&raw mut (*this).__table, &raw mut (*__u).__table);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __u: *const Self) -> *mut Self {
        HashTableNodePtrValueNode::assign(&raw mut (*this).__table, &raw const (*__u).__table);
        this
    }
}

impl UnorderedMapI32Map {
    #[inline]
    pub unsafe fn destroy_i32_map(this: *mut Self) { HashTableI32Map::destroy_i32_map(&raw mut (*this).__table); }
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
        HashTableWeakScriptHandle::destroy_weak_script_handle(&raw mut (*this).__table);
    }
}

impl UnorderedMapPackNodePtr {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ZoneAllocatorOpIndexPairPackNode {
        ZoneAllocatorOpIndexPairPackNode::from_other::<HashNodePackNode>(*HashTablePackNodePtr::__node_alloc_const(
            &raw const (*this).__table,
        ))
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self, __source: *mut Self) {
        rt::check!(Self::get_allocator(__source).eq(Self::get_allocator(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"unordered_map:1184: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        HashTablePackNodePtr::__node_handle_merge_unique(&raw mut (*this).__table, &raw mut (*__source).__table);
    }

    #[inline]
    pub unsafe fn find_op_index(
        this: *mut Self,
        __k: *const OpIndex,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodePackNode>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodePackNode>>::from___hash_value_type(
            HashTablePackNodePtr::find_op_index_hash_value_type(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedMapUsizeVoid {
    #[inline]
    pub unsafe fn insert_move_void(
        this: *mut Self,
        __x: *mut pair<*const rt::c_void, usize>,
    ) -> PairPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator_3 {
        PairPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator_3::from_pair_move::<
            __hash_iterator<*mut HashNodeUsizeVoid>,
        >(HashTableUsizeVoid::__emplace_unique_void(&raw mut (*this).__table, __x))
    }
}

impl UnorderedMapV8DebuggerBarrier {
    #[inline]
    pub unsafe fn insert_hash_value_type(
        this: *mut Self,
        p1: __hash_map_const_iterator<HashConstIteratorI32HashValueTypeHashNodePtr_5>,
        __x: *mut PairI32ConstV8DebuggerBarrier,
    ) -> __hash_map_iterator<HashIteratorI32HashValueTypeHashNodePtr_5> {
        __hash_map_iterator::<HashIteratorI32HashValueTypeHashNodePtr_5>::from___hash_value_type(
            HashTableV8DebuggerBarrier::__emplace_unique::<
                *mut PairI32ConstV8DebuggerBarrier,
                PairI32ConstV8DebuggerBarrier,
                i32,
            >(&raw mut (*this).__table, __x)
            .first,
        )
    }
}

impl UnorderedMapI8 {
    #[inline]
    pub unsafe fn insert_x_i8(
        this: *mut Self,
        __x: *mut pair<usize, UniquePtrI8Array>,
    ) -> PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_4 {
        PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_4::from_pair_move::<
            __hash_iterator<*mut HashNodeI8ArrayUniquePtr>,
        >(HashTableI8ArrayUniquePtr::__emplace_unique_usize___hash_value_type(&raw mut (*this).__table, __x))
    }

    pub unsafe fn index_usize_i8(this: *mut Self, __k: *const usize) -> *mut UniquePtrI8Array {
        &raw mut (*HashTableI8ArrayUniquePtr::__emplace_unique_usize_tuple_usize(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_10::<*const usize>(__k),
            &mut forward_as_tuple_2(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapNativeModuleInfo {
    #[inline]
    pub unsafe fn insert_x_native_module_info(
        this: *mut Self,
        __x: *mut pair<*mut NativeModule, UniquePtrNativeModuleInfo>,
    ) -> PairNativeModulePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator {
        PairNativeModulePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator::from_pair_move::<
            __hash_iterator<*mut HashNodeNativeModuleInfo>,
        >(HashTableNativeModuleInfo::__emplace_unique_native_module(&raw mut (*this).__table, __x))
    }
}

impl UnorderedMapUsizeI32 {
    #[inline]
    pub unsafe fn emplace_i32(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut usize,
    ) -> PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_9 {
        PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_9::from_pair_move::<
            __hash_iterator<*mut HashNodeUsizeI32>,
        >(HashTableUsizeI32::__emplace_unique_usize(&raw mut (*this).__table, __args, __args_2))
    }
}

impl UnorderedMapU32U32 {
    #[inline]
    pub unsafe fn emplace_u32(
        this: *mut Self,
        __args: *mut pair<u32, u32>,
    ) -> PairU32HashValueTypeHashNodePtrHashIteratorHashMapIterator_2 {
        PairU32HashValueTypeHashNodePtrHashIteratorHashMapIterator_2::from_pair_move::<
            __hash_iterator<*mut HashNodeU32U32>,
        >(HashTableU32U32::__emplace_unique::<*mut pair<u32, u32>, pair<u32, u32>, u32>(
            &raw mut (*this).__table,
            __args,
        ))
    }

    pub unsafe fn index_move_u32(this: *mut Self, __k: *mut u32) -> *mut u32 {
        &raw mut (*HashTableU32U32::__emplace_unique_u32_move_tuple(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple::<*mut u32>(__k),
            &mut forward_as_tuple_2(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapContext {
    #[inline]
    pub unsafe fn emplace_isolate(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*mut usize>,
        __args_3: *mut TupleContextLocalMove,
    ) -> PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_7 {
        PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_7::from_pair_move::<
            HashIteratorUsizeHashValueTypeHashNodePtr_3,
        >(HashTableContext::__emplace_unique_usize_ref_tuple(
            &raw mut (*this).__table,
            __args,
            __args_2,
            __args_3,
        ))
    }

    #[inline]
    pub unsafe fn erase_k_usize(this: *mut Self, __k: *const usize) -> usize {
        HashTableContext::__erase_unique_usize(&raw mut (*this).__table, __k)
    }
}

impl UnorderedMapU32JSDispatchHandle {
    #[inline]
    pub unsafe fn try_emplace(
        this: *mut Self,
        __k: *const StrongAlias<JSDispatchHandleAliasTag, u32>,
        __args: *mut u32,
    ) -> PairJSDispatchHandleHashValueTypeHashNodePtrHashIteratorHashMapIterator {
        PairJSDispatchHandleHashValueTypeHashNodePtrHashIteratorHashMapIterator::from_pair_move::<
            HashIteratorJSDispatchHandle,
        >(HashTableU32JSDispatchHandle::__emplace_unique_tuple::<
            *const StrongAlias<JSDispatchHandleAliasTag, u32>,
            tuple<*mut u32>,
        >(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_10::<*const StrongAlias<JSDispatchHandleAliasTag, u32>>(__k),
            &mut forward_as_tuple::<*mut u32>(__args),
        ))
    }
}

impl UnorderedMapScriptData {
    #[inline]
    pub unsafe fn try_emplace_move(
        this: *mut Self,
        __k: *mut i32,
        __args: *mut Tagged<Script>,
        __args_3: *mut *mut Isolate,
        __args_4: *mut *mut AllocationTracker,
        __args_5: *const PerThreadAssertScopeEmpty<false>,
    ) -> PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_12 {
        PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_12::from_pair_move::<
            __hash_iterator<*mut HashNodeScriptData>,
        >(HashTableScriptData::__emplace_unique_tuple::<*mut i32, TupleIsolatePtrRef>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple::<*mut i32>(__k),
            &mut forward_as_tuple_7::<
                *mut Tagged<Script>,
                *mut *mut Isolate,
                *mut *mut AllocationTracker,
                *const PerThreadAssertScopeEmpty<false>,
            >(__args, __args_3, __args_4, __args_5),
        ))
    }
}

impl UnorderedMapOpIndexNodeBase {
    #[inline]
    pub unsafe fn insert_or_assign_any(
        this: *mut Self,
        __k: *const *const NodeBase,
        __v: *mut V<Any>,
    ) -> PairNodeBasePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator {
        let res =
            PairNodeBasePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator::from_pair_move::<
                __hash_iterator<*mut HashNodeOpIndexNodeBase>,
            >(HashTableOpIndexNodeBase::__emplace_unique_2::<*const *const NodeBase, V<Any>, *mut V<Any>>(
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

impl UnorderedMapUsizePairVector {
    #[inline]
    pub unsafe fn clear_memory_chunk(this: *mut Self) { HashTableUsizePairVector::clear(&raw mut (*this).__table); }
}

impl UnorderedMapCodeToLogPerModule {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        HashTableCodeToLogPerModule::swap(&raw mut (*this).__table, &raw mut (*__u).__table);
    }
}

impl UnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList {
    #[inline]
    pub unsafe fn find_i32(
        this: *mut Self,
        __k: *const i32,
    ) -> __hash_map_iterator<HashIteratorI32HashValueTypeHashNodePtr_7> {
        __hash_map_iterator::<HashIteratorI32HashValueTypeHashNodePtr_7>::from___hash_value_type(
            HashTableOpIndexSnapshotTableKeyDoublyThreadedList::find_i32___hash_value_type(
                &raw mut (*this).__table,
                __k,
            ),
        )
    }
}

impl UnorderedMapVariableTrackerState {
    #[inline]
    pub unsafe fn find_u32(
        this: *mut Self,
        __k: *const u32,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeVariableTrackerState>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeVariableTrackerState>>::from___hash_value_type(
            HashTableVariableTrackerState::find_u32___hash_value_type(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedMapFunctionTypeFeedback {
    #[inline]
    pub unsafe fn find_u32(
        this: *mut Self,
        __k: *const u32,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeFunctionTypeFeedback>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeFunctionTypeFeedback>>::from___hash_value_type(
            HashTableFunctionTypeFeedback::find_u32___hash_value_type(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedMapU32Builtin {
    #[inline]
    pub unsafe fn find_builtin_u32(
        this: *mut Self,
        __k: *const Builtin,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeU32Builtin>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeU32Builtin>>::from___hash_value_type(
            HashTableU32Builtin::find_builtin_hash_value_type(&raw mut (*this).__table, __k),
        )
    }

    pub unsafe fn at_builtin_u32(this: *mut Self, __k: *const Builtin) -> *mut u32 {
        let i = Self::find_builtin_u32(this, __k);
        if eq::<Builtin, u32>(i, Self::end(this)) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.arrow()).second
    }
}

impl UnorderedMapNodePtrZoneVector {
    #[inline]
    pub unsafe fn find_node(
        this: *mut Self,
        __k: *const *mut Node,
    ) -> __hash_map_iterator<HashIteratorNodePtrHashValueTypeHashNodePtr> {
        __hash_map_iterator::<HashIteratorNodePtrHashValueTypeHashNodePtr>::from___hash_value_type(
            HashTableNodePtrZoneVector::find_node_ptr_hash_value_type(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedMapCallProbability {
    #[inline]
    pub unsafe fn find_const_builtin(
        this: *const Self,
        __k: *const Builtin,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeCallProbability>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeCallProbability>>::from___hash_value_type(
            HashTableCallProbability::find_const_builtin_2(&raw const (*this).__table, __k),
        )
    }

    pub unsafe fn at_const_builtin(this: *const Self, __k: *const Builtin) -> *const CallProbability {
        let i = Self::find_const_builtin(this, __k);
        if eq_hash_const_iterator::<Builtin, CallProbability>(i, Self::end_const(this)) {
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
            Self::find_const(this, __k),
            Self::end_const(this),
        )
    }

    pub unsafe fn at(
        this: *mut Self,
        __k: *const *mut InlinedAllocation,
    ) -> *mut *mut ZoneUnorderedSetInlinedAllocation {
        let i = Self::find(this, __k);
        if eq::<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>(i, Self::end(this)) {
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
    unsafe fn destroy(this: *mut UnorderedMapBuiltin) { UnorderedMapBuiltin::destroy_2(this) }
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
    unsafe fn destroy(this: *mut UnorderedMapI32String) { UnorderedMapI32String::destroy_6(this) }
}

impl rt::Destroy for UnorderedMapBranchHintMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapBranchHintMap) { UnorderedMapBranchHintMap::destroy_2(this) }
}

impl rt::Destroy for UnorderedMapVoidPtrUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapVoidPtrUsize) { UnorderedMapVoidPtrUsize::destroy(this) }
}

impl rt::Destroy for UnorderedMapCallProbability {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapCallProbability) { UnorderedMapCallProbability::destroy(this) }
}

impl rt::Destroy for UnorderedMapI32Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32Scope) { UnorderedMapI32Scope::destroy(this) }
}

impl rt::Destroy for UnorderedMapHeapObjectTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapHeapObjectTagged) { UnorderedMapHeapObjectTagged::destroy(this) }
}

impl rt::Destroy for UnorderedMapVirtualObjectValueNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapVirtualObjectValueNode) {
        UnorderedMapVirtualObjectValueNode::destroy(this)
    }
}

impl rt::Destroy for UnorderedMapWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapWasmCode) { UnorderedMapWasmCode::destroy_2(this) }
}

impl rt::Destroy for UnorderedMapCodeToLogPerModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapCodeToLogPerModule) { UnorderedMapCodeToLogPerModule::destroy_2(this) }
}

impl rt::Destroy for UnorderedMapI32PairVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32PairVector) { UnorderedMapI32PairVector::destroy_7(this) }
}

impl rt::Destroy for UnorderedMapPropertyPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapPropertyPreview) { UnorderedMapPropertyPreview::destroy_6(this) }
}

impl UnorderedMapDebugSideTable {
    pub unsafe fn index_wasm_code(this: *mut Self, __k: *const *const WasmCode) -> *mut UniquePtrDebugSideTable {
        &raw mut (*HashTableDebugSideTable::__emplace_unique_wasm_code(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_10::<*const *const WasmCode>(__k),
            &mut forward_as_tuple_2(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapI32UnorderedMapUniquePtr {
    pub unsafe fn index_i32_i32(this: *mut Self, __k: *const i32) -> *mut UniquePtrI32UnorderedMap {
        &raw mut (*HashTableI32UnorderedMapUniquePtr::__emplace_unique_i32_tuple_i32(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_10::<*const i32>(__k),
            &mut forward_as_tuple_2(),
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
        __args: *mut Isolate,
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
    pub unsafe fn equal_range(
        this: *mut Self,
        __k: *const *mut Isolate,
    ) -> PairIsolatePtrHashValueTypeHashNodePtrHashIteratorHashMapIteratorIsolate {
        PairIsolatePtrHashValueTypeHashNodePtrHashIteratorHashMapIteratorIsolate::from_pair_move_5::<
            __hash_iterator<*mut HashNodeCpuProfiler>,
        >(HashTableCpuProfiler::__equal_range_multi(&raw mut (*this).__table, __k))
    }
}
