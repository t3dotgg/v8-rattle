// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__hash_table

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::TraceStateObserver;
use crate::lib::memory;
use crate::lib::algorithm::fill_n_hash_node;
use crate::lib::functional::{EqualToSharedFunctionInfo, HashPtr, __hash_impl, __hash_impl_2, equal_to, hash};
use crate::lib::hash_table::{
    BucketListDeallocatorCodeEntry, BucketListDeallocatorHashNodePtrHashNodeBasePtr, BucketListDeallocatorI32HashNode,
    BucketListDeallocatorTraceStateObserver, CopyConstructClosureValueNode, HashConstIteratorString,
    HashIteratorHeapObject, HashIteratorModule, HashIteratorSourceTextModule, HashIteratorString, HashNodeAbstractCode,
    HashNodeAsyncStackTraceI32, HashNodeBackingStore, HashNodeBaseData, HashNodeBaseHeapObject, HashNodeBaseModule,
    HashNodeBaseSourceTextModule, HashNodeBaseString, HashNodeBoolNode, HashNodeCallProbabilities,
    HashNodeCallProbability, HashNodeCharacterRange, HashNodeCodeToLogPerModule, HashNodeConstant, HashNodeContext,
    HashNodeCpuProfiler, HashNodeFixedUInt16Array, HashNodeFunctionTypeFeedback, HashNodeGapJumpRecordRecord,
    HashNodeHeapObject, HashNodeI32FlatHashSet, HashNodeI32I32Pair, HashNodeI32Map, HashNodeI32SmallVector,
    HashNodeI32UnorderedMap, HashNodeInlinedAllocation, HashNodeInstanceType, HashNodeIsize,
    HashNodeJSObjectFieldStats, HashNodeMap, HashNodeModuleTypeIndex, HashNodeNativeContextTagInfo,
    HashNodeNodeI32Pair, HashNodeNodeIsizeHashValueType, HashNodeNodeIsizePair, HashNodeNodeValueNode,
    HashNodeNodeVector, HashNodeObjectString, HashNodeOpIndexDoublyThreadedList, HashNodeOpIndexSnapshotTableKey,
    HashNodePackNode, HashNodePerIsolateThreadData, HashNodeProcessedFeedback, HashNodeProfileNode,
    HashNodePropertyAccessInfo, HashNodeScript, HashNodeScriptData, HashNodeStackFrame, HashNodeStrHeapObject,
    HashNodeStringUnorderedMap, HashNodeU32Builtin, HashNodeU32JSDispatchHandle, HashNodeU32U32, HashNodeU32Usize,
    HashNodeU8, HashNodeUnorderedStringSet, HashNodeUsizeHeapObject, HashNodeUsizeI32, HashNodeUsizePair,
    HashNodeUsizePtr, HashNodeUsizeVoid, HashNodeV8DebuggerBarrier, HashNodeV8DebuggerId, HashNodeValueType,
    HashNodeVariableTrackerState, HashNodeVirtualObjectU32, HashNodeVoidPtr, HashNodeVoidUsize,
    HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey, HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    HashTableAbstractCode, HashTableAsyncStackTraceI32, HashTableBackingStore, HashTableBaseData,
    HashTableCallProbabilities, HashTableCallProbability, HashTableCharacterRange, HashTableCodeToLogPerModule,
    HashTableConstant, HashTableContext, HashTableCpuProfiler, HashTableEmplaceUniqueClosureAbstractCode,
    HashTableEmplaceUniqueClosureAsyncStackTrace, HashTableEmplaceUniqueClosureBuiltin,
    HashTableEmplaceUniqueClosureBuiltinRef, HashTableEmplaceUniqueClosureBytecode,
    HashTableEmplaceUniqueClosureCallProbability, HashTableEmplaceUniqueClosureCodeEntry,
    HashTableEmplaceUniqueClosureCodeEntryAndPosition, HashTableEmplaceUniqueClosureCompilationDependency,
    HashTableEmplaceUniqueClosureConstant, HashTableEmplaceUniqueClosureDebugSideTable,
    HashTableEmplaceUniqueClosureEphemeronHashTable, HashTableEmplaceUniqueClosureFeedbackSource,
    HashTableEmplaceUniqueClosureFixedUInt16Array, HashTableEmplaceUniqueClosureHeapObjectHandle,
    HashTableEmplaceUniqueClosureHeapObjectHashValueType, HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject,
    HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe, HashTableEmplaceUniqueClosureHeapObjectTaggedRef,
    HashTableEmplaceUniqueClosureHeapObjectTuple, HashTableEmplaceUniqueClosureHeapObjectUniquePtr,
    HashTableEmplaceUniqueClosureI32FlatHashSet, HashTableEmplaceUniqueClosureI32HashValueTypeOpIndex,
    HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerBarrier,
    HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId, HashTableEmplaceUniqueClosureI32PairMove,
    HashTableEmplaceUniqueClosureI32PairTuple, HashTableEmplaceUniqueClosureI32TupleI32UnorderedMap,
    HashTableEmplaceUniqueClosureImportWrapperCacheKey, HashTableEmplaceUniqueClosureInlinedAllocationHashValueType,
    HashTableEmplaceUniqueClosureIsizePair, HashTableEmplaceUniqueClosureIsizeTuple, HashTableEmplaceUniqueClosureMap,
    HashTableEmplaceUniqueClosureMemoryChunk, HashTableEmplaceUniqueClosureMemoryChunkTuple,
    HashTableEmplaceUniqueClosureModuleHandle, HashTableEmplaceUniqueClosureModuleTypeIndex,
    HashTableEmplaceUniqueClosureMutablePageMove, HashTableEmplaceUniqueClosureMutablePageTuple,
    HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype,
    HashTableEmplaceUniqueClosureNativeModuleHashValueType, HashTableEmplaceUniqueClosureNodeNodeHashCode,
    HashTableEmplaceUniqueClosureNodeVector, HashTableEmplaceUniqueClosureObject,
    HashTableEmplaceUniqueClosureOpIndexHashValueType, HashTableEmplaceUniqueClosureOpIndexZoneAllocator,
    HashTableEmplaceUniqueClosureOperation, HashTableEmplaceUniqueClosurePropertyAccessTarget,
    HashTableEmplaceUniqueClosureRpoNumber, HashTableEmplaceUniqueClosureSourceTextModule,
    HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey, HashTableEmplaceUniqueClosureStackFrame,
    HashTableEmplaceUniqueClosureString16, HashTableEmplaceUniqueClosureStringHandleHash,
    HashTableEmplaceUniqueClosureStringHashValueType, HashTableEmplaceUniqueClosureStringStringHandleHash,
    HashTableEmplaceUniqueClosureThreadId, HashTableEmplaceUniqueClosureU32HashValueTypeU32,
    HashTableEmplaceUniqueClosureU32HashValueTypeVariableTrackerState,
    HashTableEmplaceUniqueClosureU32HashValueTypeVirtualObject, HashTableEmplaceUniqueClosureU32I32,
    HashTableEmplaceUniqueClosureU32MoveU32, HashTableEmplaceUniqueClosureU32TupleCharacterRange,
    HashTableEmplaceUniqueClosureU32Usize, HashTableEmplaceUniqueClosureU32Vector, HashTableEmplaceUniqueClosureU8,
    HashTableEmplaceUniqueClosureUsizeHashValueTypeI8, HashTableEmplaceUniqueClosureUsizeI32,
    HashTableEmplaceUniqueClosureUsizePtr, HashTableEmplaceUniqueClosureUsizeRefTuple,
    HashTableEmplaceUniqueClosureUsizeTupleI8, HashTableEmplaceUniqueClosureValueNodeTuple,
    HashTableEmplaceUniqueClosureVoidHashValueTypeBackingStore, HashTableEmplaceUniqueClosureVoidHashValueTypeUsize_2,
    HashTableEmplaceUniqueClosureVoidPtr, HashTableEmplaceUniqueClosureVoidUsize,
    HashTableEmplaceUniqueClosureWasmCodeTuple, HashTableEmplaceUniqueClosureWasmMemoryAddress,
    HashTableFixedUInt16Array, HashTableFunctionTypeFeedback, HashTableGapJumpRecordRecord, HashTableHeapObjectHandle,
    HashTableHeapObjectTagged, HashTableI32FlatHashSet, HashTableI32I32, HashTableI32I32Pair, HashTableI32Map,
    HashTableI32SmallVector, HashTableInlinedAllocationZoneUnorderedSet, HashTableIsizeMutablePage,
    HashTableJSObjectFieldStats, HashTableMap, HashTableModule, HashTableModuleTypeIndex,
    HashTableNativeContextTagInfo, HashTableNodeI32Pair, HashTableNodeIsizePair, HashTableNodeIsizeZoneAllocator,
    HashTableNodeNodeZoneAllocator, HashTableNodeValueNode, HashTableNodeVector, HashTableObjectString,
    HashTableOpIndexDoublyThreadedList, HashTableOpIndexOpIndexZoneAllocator, HashTableOpIndexSnapshotTableKey,
    HashTableOperation, HashTablePackNode, HashTablePerIsolateThreadData, HashTableProcessedFeedback,
    HashTableProfileNode, HashTablePropertyAccessInfo, HashTableScript, HashTableScriptData, HashTableSourceTextModule,
    HashTableStackFrame, HashTableStrHeapObject, HashTableStringHandleHash, HashTableStringStringHandleHash,
    HashTableStringUnorderedMap, HashTableTraceStateObserver, HashTableU32, HashTableU32Builtin,
    HashTableU32ContextHash, HashTableU32JSDispatchHandle, HashTableU32U32, HashTableU8, HashTableUnorderedStringSet,
    HashTableUsizeHeapObject, HashTableUsizeI32, HashTableUsizePair, HashTableUsizePtr, HashTableUsizeUsize,
    HashTableUsizeVoid, HashTableV8DebuggerBarrier, HashTableV8DebuggerId, HashTableValueType,
    HashTableVariableTrackerState, HashTableVirtualObjectU32, HashTableVoidPtr, HashTableVoidUsize,
    HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle, HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, HashTableZoneAllocator, __bucket_list_deallocator,
    __constrain_hash_2, __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_base, __hash_node_destructor,
    __hash_table, __is_hash_power2_2, eq, ne, ne_hash_const_iterator,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    AllocatorHeapObjectHandle, AllocatorTraitsI32HashNode, AllocatorTraitsTraceStateObserver,
    AllocatorWasmWrapperHandle, UniquePtrArray, UniquePtrArrayBasePage, UniquePtrArrayBuiltin_2,
    UniquePtrArrayBuiltin_3, UniquePtrArrayBuiltin_4, UniquePtrArrayBytecode, UniquePtrArrayCachedStackFrameKey,
    UniquePtrArrayCodeEntry, UniquePtrArrayCodeEntryAndPosition, UniquePtrArrayCompilationDependency,
    UniquePtrArrayEphemeronHashTable, UniquePtrArrayFeedbackSource, UniquePtrArrayFunctionSig,
    UniquePtrArrayHeapObject, UniquePtrArrayHeapObjectHandle, UniquePtrArrayHeapObjectTagged,
    UniquePtrArrayHeapObjectTagged_2, UniquePtrArrayHeapObjectTagged_3, UniquePtrArrayHeapObjectTagged_4,
    UniquePtrArrayI32HashNode, UniquePtrArrayI32HashValueTypeAllocator_13, UniquePtrArrayI32HashValueTypeAllocator_14,
    UniquePtrArrayI32HashValueTypeAllocator_2, UniquePtrArrayI32HashValueTypeAllocator_22,
    UniquePtrArrayI32HashValueTypeAllocator_7, UniquePtrArrayI32HashValueTypeZoneAllocator,
    UniquePtrArrayI32HashValueTypeZoneAllocator_2, UniquePtrArrayI32PairAllocator, UniquePtrArrayI32PairZoneAllocator,
    UniquePtrArrayImportWrapperCacheKey, UniquePtrArrayInlinedAllocationHashValueType, UniquePtrArrayInstanceType,
    UniquePtrArrayIsizeHashValueType, UniquePtrArrayIsizePair, UniquePtrArrayIsolateHashValueType_2,
    UniquePtrArrayJSDispatchHandle, UniquePtrArrayMap, UniquePtrArrayMemoryChunkHashNode,
    UniquePtrArrayMemoryChunkHashValueType, UniquePtrArrayModuleHandle, UniquePtrArrayMutablePage,
    UniquePtrArrayMutablePage_2, UniquePtrArrayNativeModuleHashValueType, UniquePtrArrayNativeModuleHashValueType_2,
    UniquePtrArrayNativeModuleHashValueType_4, UniquePtrArrayNodeHashNodeZoneAllocator,
    UniquePtrArrayNodeHashValueType_3, UniquePtrArrayObject, UniquePtrArrayOpIndexHashNodeZoneAllocator,
    UniquePtrArrayOpIndexHashValueType_3, UniquePtrArrayOpIndexHashValueType_4, UniquePtrArrayOpIndexHashValueType_5,
    UniquePtrArrayOperation, UniquePtrArrayPropertyAccessTarget, UniquePtrArrayPtr, UniquePtrArrayPtr_2,
    UniquePtrArrayPtr_3, UniquePtrArrayRpoNumber, UniquePtrArraySharedFunctionInfo,
    UniquePtrArrayStackEntryWrapperCacheKey, UniquePtrArrayString, UniquePtrArrayString16HashNode,
    UniquePtrArrayString16HashValueType_2, UniquePtrArrayStringHashNode, UniquePtrArrayThreadId,
    UniquePtrArrayTraceStateObserver, UniquePtrArrayTuple, UniquePtrArrayU32HashNode,
    UniquePtrArrayU32HashValueTypeAllocator_4, UniquePtrArrayU32HashValueTypeAllocator_8,
    UniquePtrArrayU32HashValueTypeZoneAllocator_2, UniquePtrArrayU32HashValueTypeZoneAllocator_3,
    UniquePtrArrayU32HashValueTypeZoneAllocator_4, UniquePtrArrayU32HashValueTypeZoneAllocator_5,
    UniquePtrArrayUsizeHashNode, UniquePtrArrayUsizeHashValueType_12, UniquePtrArrayUsizeHashValueType_4,
    UniquePtrArrayUsizeHashValueType_8, UniquePtrArrayWasmCodeHashValueType, UniquePtrArrayWasmCodeHashValueType_2,
    UniquePtrArrayWasmMemoryAddress, UniquePtrArray_2, UniquePtrBasePageHashValueType, UniquePtrBytecode,
    UniquePtrCodeEntry, UniquePtrCompilationDependency, UniquePtrHeapObjectHandle, UniquePtrHeapObjectTagged,
    UniquePtrI32HashNode, UniquePtrI32HashValueTypeI32UnorderedMap, UniquePtrMemoryChunkHashNode,
    UniquePtrModuleZoneAllocator, UniquePtrMutablePage, UniquePtrNativeModuleHashValueTypeNativeModuleInfo,
    UniquePtrNodeHashNodeZoneAllocator, UniquePtrObjectTagged, UniquePtrOpIndexHashNodeZoneAllocator,
    UniquePtrOperation, UniquePtrSourceTextModuleTagged, UniquePtrString16HashNode, UniquePtrStringHandle,
    UniquePtrU32HashNode, UniquePtrU32HashValueTypeU32, UniquePtrUsizeHashValueTypeI8, UniquePtrWasmCodeHashValueType,
    UniquePtrWasmWrapperHandle, __construct_at_5, __construct_at_i32_hash_node, __construct_at_i32_hash_node_2,
    __construct_at_i32_hash_value_type, __construct_at_i32_i32_move, __construct_at_i32_ptr_hash_value_type,
    __construct_at_i32_ptr_ref, __construct_at_i32_ref, __construct_at_i32_zone_allocator,
    __construct_at_usize_hash_value_type, __construct_at_usize_ptr, __construct_at_usize_usize, __destroy_at,
    allocator, allocator_traits, default_delete, shared_ptr, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::string::{HashBasicString, __string_hash, string};
use crate::lib::tuple::{TupleScript, tuple_0, tuple_1, tuple_1_2, tuple_2};
use crate::lib::type_traits::false_type;
use crate::lib::unordered_map::{
    UnorderedMapEqualBytecodeSequenceNode, UnorderedMapEqualCodeToLogPerModule, UnorderedMapEqualDebugSideTable,
    UnorderedMapEqualHeapObjectUnorderedSet, UnorderedMapEqualI32UnorderedMapUniquePtr, UnorderedMapEqualI32ValueNode,
    UnorderedMapEqualI8Array, UnorderedMapEqualNativeModuleInfo, UnorderedMapEqualTypedSlots,
    UnorderedMapEqualU32Vector, UnorderedMapEqualWeakScriptHandle, UnorderedMapHasherBytecodeSequenceNode,
    UnorderedMapHasherCodeToLogPerModule, UnorderedMapHasherDebugSideTable, UnorderedMapHasherHeapObjectUnorderedSet,
    UnorderedMapHasherI32UnorderedMapUniquePtr, UnorderedMapHasherI32ValueNode, UnorderedMapHasherI8Array,
    UnorderedMapHasherNativeModuleInfo, UnorderedMapHasherTypedSlots, UnorderedMapHasherU32Vector,
    UnorderedMapHasherWeakScriptHandle, UnorderedMapI32String, UnorderedMapInspectedContext,
};
use crate::lib::unordered_set::UnorderedSetHeapObject;
use crate::lib::utility::{
    PairBasePageConst, PairBasePageHashIterator, PairBytecodeConst, PairBytecodeHashValueType,
    PairCodeEntryHashIterator, PairCompilationDependencyHashIterator, PairHeapObjectHashIterator,
    PairI32ConstI32UnorderedMap, PairI32HashNodeHashIterator, PairI32HashValueType, PairMemoryChunkHashIterator,
    PairMutablePage, PairMutablePageHashValueType, PairNativeModuleConstWeakScriptHandle,
    PairNativeModuleHashIteratorHashValueType, PairNativeModulePtr, PairNodeHashNodeHashIterator,
    PairObjectHashIterator, PairOpIndexHashNodeHashIterator, PairOperationHashIterator,
    PairString16HashNodeHashIterator, PairStringHashNodeHashIterator, PairU32ConstU32, PairU32HashNodeHashIterator,
    PairU32HashValueType, PairUsizeConstI8, PairUsizeHashValueType, PairWasmCodeConst, PairWasmCodeHashValueType,
    __exception_guard_noexceptions, __make_exception_guard, __try_key_extraction_emplace_unique_closure, pair,
    piecewise_construct_t, swap_mut,
};
use crate::lib::vector::{VectorUsizePairUsize, vector};
use crate::opaque::{
    HashValueTypeBytecodeSequenceNode, HashValueTypeDebugSideTable, HashValueTypeHeapObject,
    HashValueTypeI32UnorderedMap, HashValueTypeI8, HashValueTypeNativeModuleInfo, HashValueTypeTypedSlots,
    HashValueTypeU32, HashValueTypeWeakScriptHandle, __hash_value_type,
};
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::signature::FunctionSig;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::{Constant, RpoNumber};
use crate::src::compiler::backend::jump_threading::GapJumpRecordRecord;
use crate::src::compiler::compilation_dependencies::{
    CompilationDependency, CompilationDependencyEqual, CompilationDependencyHash,
};
use crate::src::compiler::escape_analysis::{VariableTrackerState, VirtualObject};
use crate::src::compiler::escape_analysis_reducer::{NodeEquals, NodeHashCode};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::node::Node;
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableKeyOpIndex_2;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{BaseData, OffsetListTraits, WasmMemoryAddress};
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::copies::lib::memory::{
    __construct_at_i32_hash_value_type_i32, __construct_at_i32_hash_value_type_usize,
    __construct_at_string_hash_value_type_i32, __construct_at_string_hash_value_type_usize,
};
use crate::src::copies::lib::tuple::TupleValueNode;
use crate::src::copies::lib::unordered_map::{swap, swap_unordered_map_equal};
use crate::src::copies::lib::utility::{
    __try_key_extraction_builtin, __try_key_extraction_builtin_ref, __try_key_extraction_i32_ref_closure,
    __try_key_extraction_i32_ref_i32_ref, __try_key_extraction_i32_u32_u32, __try_key_extraction_i32_u32_usize,
    __try_key_extraction_js_prototype, __try_key_extraction_native_module_ptr,
    __try_key_extraction_piecewise_construct_t_i32, __try_key_extraction_piecewise_construct_t_u32,
    __try_key_extraction_piecewise_construct_t_usize_ref, __try_key_extraction_piecewise_construct_t_usize_tuple,
    __try_key_extraction_piecewise_construct_t_wasm_code, __try_key_extraction_shared_function_info,
    __try_key_extraction_usize_pair, __try_key_extraction_wasm_code_ptr_wasm_code,
};
use crate::src::execution::isolate;
use crate::src::execution::isolate::PerIsolateThreadData;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::memory_chunk::{HashMemoryChunk, MemoryChunk};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::object_stats::JSObjectFieldStats;
use crate::src::heap::slot_set::TypedSlots;
use crate::src::inspector::string_16::{HashString16, String16};
use crate::src::inspector::v8_debugger::CachedStackFrameKey;
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
use crate::src::logging::log::EnumerateCompiledFunctionsClosure;
use crate::src::maglev::maglev_ir;
use crate::src::maglev::maglev_ir::InlinedAllocation;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::cell::Cell;
use crate::src::objects::fixed_primitive_array::FixedUInt16Array;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::map::Map;
use crate::src::objects::module::Module;
use crate::src::objects::objects::{KeyEqualSafe, Object, ObjectHasher};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::{SourceTextModule, UnorderedStringSet};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::JSPrototype;
use crate::src::profiler::allocation_tracker::AllocationTrackerScriptData;
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::profiler::heap_snapshot_generator::NativeContextTagInfo;
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CodeEntryEquals, CodeEntryHasher, ProfileNode,
};
use crate::src::regexp::regexp_bytecode_peephole::BytecodeSequenceNode;
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::snapshot::sort_builtins::CallProbability;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_debug::DebugSideTable;
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocatorModule, ZoneAllocatorSourceTextModuleHashNode, ZoneAllocatorStringHashNode,
};
use crate::src::zone::zone_containers::{NodeVector, ZoneUnorderedSetInlinedAllocation, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetI32Allocator;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

impl HashNodeI32SmallVector {
    #[inline]
    pub unsafe fn construct_i32_small_vector(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const i32>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_allocator_tuple_pair_2::<
            i32,
            SmallVector<i32, 32>,
            { INLINE_SIZE_32 },
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl HashNodeInstanceType {
    #[inline]
    pub unsafe fn construct_instance_type(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_string_allocator_hash_value_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashNodeU32U32 {
    #[inline]
    pub unsafe fn construct_u32(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut u32>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_ref_tuple::<allocator<Self>, u32>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashNodeObjectString {
    #[inline]
    pub unsafe fn construct_object(
        this: *mut Self,
        __hash: usize,
        __na: *mut ZoneAllocator<Self>,
        __args: pair<Handle<String>, Handle<Cell>>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<ZoneAllocator<Self>>::construct(__na, Self::__get_value(this), __args);
    }
}

impl HashNodeIsize {
    #[inline]
    pub unsafe fn construct_isize(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut *mut MutablePage>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_mutable_page(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashNodeBoolNode {
    #[inline]
    pub unsafe fn construct_bool(
        this: *mut Self,
        __hash: usize,
        __na: *mut ZoneAllocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const *mut Node>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<ZoneAllocator<Self>>::construct_ref_tuple_7::<*mut ZoneAllocator<Self>, *mut Node>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __hash_node<u32, u32> {
    #[inline]
    pub unsafe fn construct_void(this: *mut Self, __hash: usize, __na: allocator<__hash_node<u32, u32>>, __args: i32) {
        *(this as *mut __hash_node_base<*mut __hash_node<u32, u32>>) =
            __hash_node_base::<*mut __hash_node<u32, u32>>::with_next(std::ptr::null_mut::<
                __hash_node_base<*mut __hash_node<u32, u32>>,
            >());
        (*this).__hash = __hash;
        allocator_traits::<allocator<__hash_node<u32, u32>>>::construct_u32(__na, Self::__get_value(this), __args);
    }
}

impl BucketListDeallocatorI32HashNode {
    #[inline]
    pub unsafe fn with_a(__a: allocator<*mut __hash_node_base<*mut __hash_node<i32, i32>>>, __size: usize) -> Self {
        Self { __size, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __alloc(this: *const Self) -> *const allocator<*mut __hash_node_base<*mut __hash_node<i32, i32>>> {
        &raw const (*this).__size as *const allocator<*mut __hash_node_base<*mut __hash_node<i32, i32>>>
    }
}

impl BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>>> {
    #[inline]
    pub unsafe fn __alloc(
        this: *const Self,
    ) -> *const ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>> {
        &raw const (*this).__alloc
    }
}

impl __hash_node_destructor<allocator<HashNodeI32Map>> {
    #[inline]
    pub unsafe fn call_i32(this: *mut Self, __p: *mut HashNodeI32Map) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeI32Map>>::destroy_i32_hash_value_type(
                *(*this).__na,
                HashNodeI32Map::__get_value(__p),
            );
            __destroy_at::<HashNodeI32Map, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<HashNodeI32Map>>::deallocate::<HashNodeI32Map>((*this).__na, __p, 1);
        }
    }
}

impl __hash_node_destructor<allocator<HashNodeI32UnorderedMap>> {
    #[inline]
    pub unsafe fn call_builtin(this: *mut Self, __p: *mut HashNodeI32UnorderedMap) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeI32UnorderedMap>>::destroy_builtin(
                *(*this).__na,
                HashNodeI32UnorderedMap::__get_value(__p),
            );
            __destroy_at::<HashNodeI32UnorderedMap, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<HashNodeI32UnorderedMap>>::deallocate::<HashNodeI32UnorderedMap>(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl __hash_node_destructor<allocator<HashNodeCallProbabilities>> {
    #[inline]
    pub unsafe fn call_builtin(this: *mut Self, __p: *mut HashNodeCallProbabilities) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeCallProbabilities>>::destroy_builtin(
                *(*this).__na,
                HashNodeCallProbabilities::__get_value(__p),
            );
            __destroy_at::<HashNodeCallProbabilities, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<HashNodeCallProbabilities>>::deallocate::<HashNodeCallProbabilities>(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl __hash_node_destructor<allocator<HashNodeStringUnorderedMap>> {
    #[inline]
    pub unsafe fn call_instance_type(this: *mut Self, __p: *mut HashNodeStringUnorderedMap) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeStringUnorderedMap>>::destroy_instance_type(
                *(*this).__na,
                HashNodeStringUnorderedMap::__get_value(__p),
            );
            __destroy_at::<HashNodeStringUnorderedMap, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<HashNodeStringUnorderedMap>>::deallocate::<HashNodeStringUnorderedMap>(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl __hash_node_destructor<allocator<HashNodeI32FlatHashSet>> {
    #[inline]
    pub unsafe fn call_ephemeron_hash_table(this: *mut Self, __p: *mut HashNodeI32FlatHashSet) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeI32FlatHashSet>>::destroy_ephemeron_hash_table(
                *(*this).__na,
                HashNodeI32FlatHashSet::__get_value(__p),
            );
            __destroy_at::<HashNodeI32FlatHashSet, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<HashNodeI32FlatHashSet>>::deallocate::<HashNodeI32FlatHashSet>(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl
    __hash_node_destructor<allocator<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>>
{
    #[inline]
    pub unsafe fn call_native_module(
        this: *mut Self,
        __p: *mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<
                allocator<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>,
            >::destroy_pair_4::<*mut NativeModule, WeakScriptHandle>(
                *(*this).__na,
                __hash_node::<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>::__get_value(__p),
            );
            __destroy_at::<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>, (), (), 0>(
                __p,
            );
        }
        if !__p.is_null() {
            allocator_traits::<
                allocator<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>,
            >::deallocate::<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl HashTableNodeValueNode {
    #[inline]
    pub unsafe fn __copy_construct_with_own_iter(
        this: *mut Self,
        mut __other_iter: *mut __hash_node_base<*mut HashNodeNodeValueNode>,
        mut __own_iter: *mut __hash_node_base<*mut HashNodeNodeValueNode>,
        mut __current_chash: usize,
    ) {
        let bucket_count = Self::bucket_count(this);
        while !__other_iter.is_null() {
            {
                rt::scoped!(unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>, new_node = Self::__construct_node_hash_2(this, __hash_node_base::<*mut HashNodeNodeValueNode>::__hash(__other_iter), HashNodeNodeValueNode::__get_value(__hash_node_base::<*mut HashNodeNodeValueNode>::__upcast(__other_iter))));
                let new_chash = __constrain_hash_2(
                    __hash_node_base::<*mut HashNodeNodeValueNode>::__hash(<unique_ptr_2<
                        HashNodeNodeValueNode,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>,
                    >>::arrow(
                        &raw const new_node
                    )
                        as *const __hash_node_base<*mut HashNodeNodeValueNode>),
                    bucket_count,
                );
                if new_chash != __current_chash {
                    *UniquePtrArrayTuple::index(&raw const (*this).__bucket_list, new_chash) = __own_iter;
                    __current_chash = new_chash;
                }
                (*__own_iter).__next = <unique_ptr_2<
                    HashNodeNodeValueNode,
                    __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>,
                >>::release(&raw mut new_node)
                    as *mut __hash_node_base<*mut HashNodeNodeValueNode>;
                __own_iter = (*__own_iter).__next;
            }
            __other_iter = (*__other_iter).__next;
        }
    }

    #[inline]
    pub unsafe fn __copy_construct(
        this: *mut Self,
        mut __other_iter: *mut __hash_node_base<*mut HashNodeNodeValueNode>,
    ) {
        let mut own_iter = __hash_node_base::<*mut HashNodeNodeValueNode>::__ptr(&raw mut (*this).__first_node);
        // If copying a node throws, the nodes that have already been constructed and linked into the
        // list have to be deallocated. When this is called from the copy constructor the enclosing
        // __hash_table is not fully constructed yet, so its destructor would not run to release them.
        // This is also reached from operator= when assigning into an empty table; there the table
        // stays alive, so we must leave it in a valid empty state: besides releasing the nodes we
        // clear the bucket pointers, which were made to point into the now-deallocated node list.
        let mut guard = rt::room!(__exception_guard_noexceptions<CopyConstructClosureValueNode>);
        __make_exception_guard::<
            __exception_guard_noexceptions<CopyConstructClosureValueNode>,
            CopyConstructClosureValueNode,
        >(&raw mut guard, CopyConstructClosureValueNode { this_: this, _of: std::marker::PhantomData });
        {
            rt::scoped!(unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>, new_node = Self::__construct_node_hash_2(this, __hash_node_base::<*mut HashNodeNodeValueNode>::__hash(__other_iter), HashNodeNodeValueNode::__get_value(__hash_node_base::<*mut HashNodeNodeValueNode>::__upcast(__other_iter))));
            (*own_iter).__next = <unique_ptr_2<
                HashNodeNodeValueNode,
                __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>,
            >>::release(&raw mut new_node)
                as *mut __hash_node_base<*mut HashNodeNodeValueNode>;
        }
        let current_chash = __constrain_hash_2(
            __hash_node_base::<*mut HashNodeNodeValueNode>::__hash((*own_iter).__next),
            Self::bucket_count(this),
        );
        *UniquePtrArrayTuple::index(&raw const (*this).__bucket_list, current_chash) = own_iter;
        __other_iter = (*__other_iter).__next;
        own_iter = (*own_iter).__next;
        Self::__copy_construct_with_own_iter(this, __other_iter, own_iter, current_chash);
        __exception_guard_noexceptions::<CopyConstructClosureValueNode>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn max_load_factor(this: *const Self) -> f32 { (*this).__max_load_factor }

    #[inline]
    pub unsafe fn __assign_value(
        this: *mut Self,
        __lhs: *mut pair<TupleValueNode, *mut maglev_ir::Node>,
        __rhs: *mut pair<TupleValueNode, *mut maglev_ir::Node>,
    ) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        TupleValueNode::assign(&raw mut (*__lhs).first, &raw const (*__rhs).first);
        (*__lhs).second = (*__rhs).second;
    }

    pub unsafe fn construct_copy(this: *mut Self, __other: *const Self) {
        (*this).__bucket_list = UniquePtrArrayTuple::with_mutrtcvoid(std::ptr::null_mut::<rt::c_void>(), &mut BucketListDeallocatorHashNodePtrHashNodeBasePtr::<ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>>>::new(allocator_traits::<ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>>>::select_on_container_copy_construction(*BucketListDeallocatorHashNodePtrHashNodeBasePtr::<ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>>>::__alloc(UniquePtrArrayTuple::get_deleter(&raw const (*__other).__bucket_list))), 0));
        (*this).__first_node = __hash_node_base::<*mut HashNodeNodeValueNode>::new();
        (*this).__node_alloc =
            allocator_traits::<ZoneAllocator<HashNodeNodeValueNode>>::select_on_container_copy_construction(
                *Self::__node_alloc(__other),
            );
        (*this).__size = 0;
        _ = *Self::hash_function(__other);
        (*this).__max_load_factor = (*__other).__max_load_factor;
        if Self::size(__other) == 0 {
            return;
        }
        let bucket_list_del = UniquePtrArrayTuple::get_deleter_mut(&raw mut (*this).__bucket_list);
        let bucket_count = Self::bucket_count(__other);
        UniquePtrArrayTuple::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            allocator_traits::<ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>>>::allocate::<
                *mut __hash_node_base<*mut HashNodeNodeValueNode>,
            >(
                BucketListDeallocatorHashNodePtrHashNodeBasePtr::<
                    ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>>,
                >::__alloc_mut(bucket_list_del),
                bucket_count,
            ),
        );
        *BucketListDeallocatorHashNodePtrHashNodeBasePtr::<
            ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>>,
        >::size_mut(bucket_list_del) = bucket_count;
        fill_n_hash_node::<
            __hash_value_type<TupleValueNode, *mut maglev_ir::Node>,
            pair<TupleValueNode, *mut maglev_ir::Node>,
        >(
            UniquePtrArrayTuple::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        Self::__copy_construct(this, (*__other).__first_node.__next);
        (*this).__size = Self::size(__other);
    }

    pub unsafe fn construct_move(this: *mut Self, __u: *mut Self) {
        (*this).__bucket_list = UniquePtrArrayTuple::new_move(&raw mut (*__u).__bucket_list);
        (*this).__first_node = (*__u).__first_node;
        (*this).__node_alloc = (*__u).__node_alloc;
        (*this).__size = (*__u).__size;
        (*this).__max_load_factor = (*__u).__max_load_factor;
        if *Self::size_mut(this) > 0 {
            *UniquePtrArrayTuple::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(
                    __hash_node_base::<*mut HashNodeNodeValueNode>::__hash((*this).__first_node.__next),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base::<*mut HashNodeNodeValueNode>::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeValueNode>>();
            *Self::size_mut(__u) = 0;
        }
    }

    pub unsafe fn assign(this: *mut Self, __other: *const Self) -> *mut Self {
        if this as *const Self == __other {
            return this;
        }
        UnorderedMapHasherI32ValueNode::assign(Self::hash_function_mut(this), Self::hash_function(__other));
        UnorderedMapEqualI32ValueNode::assign(Self::key_eq_mut(this), Self::key_eq(__other));
        *Self::max_load_factor_mut(this) = Self::max_load_factor(__other);
        if Self::size(__other) == 0 {
            Self::clear(this);
            return this;
        }
        let bucket_count = Self::bucket_count(__other);
        if bucket_count != Self::bucket_count(this) {
            let bucket_list_del = UniquePtrArrayTuple::get_deleter_mut(&raw mut (*this).__bucket_list);
            UniquePtrArrayTuple::reset_with_ptr(
                &raw mut (*this).__bucket_list,
                allocator_traits::<ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>>>::allocate::<
                    *mut __hash_node_base<*mut HashNodeNodeValueNode>,
                >(
                    BucketListDeallocatorHashNodePtrHashNodeBasePtr::<
                        ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>>,
                    >::__alloc_mut(bucket_list_del),
                    bucket_count,
                ),
            );
            *BucketListDeallocatorHashNodePtrHashNodeBasePtr::<
                ZoneAllocator<*mut __hash_node_base<*mut HashNodeNodeValueNode>>,
            >::size_mut(bucket_list_del) = bucket_count;
        }
        fill_n_hash_node::<
            __hash_value_type<TupleValueNode, *mut maglev_ir::Node>,
            pair<TupleValueNode, *mut maglev_ir::Node>,
        >(
            UniquePtrArrayTuple::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        if (*this).__first_node.__next.is_null() {
            Self::__copy_construct(this, (*__other).__first_node.__next);
            (*this).__size = Self::size(__other);
            return this;
        }
        let mut other_iter = (*__other).__first_node.__next;
        let mut own_iter = __hash_node_base::<*mut HashNodeNodeValueNode>::__ptr(&raw mut (*this).__first_node);
        let next = __hash_node_base::<*mut HashNodeNodeValueNode>::__upcast((*own_iter).__next);
        Self::__assign_value(
            this,
            HashNodeNodeValueNode::__get_value(next),
            HashNodeNodeValueNode::__get_value(__hash_node_base::<*mut HashNodeNodeValueNode>::__upcast(other_iter)),
        );
        (*next).__hash = __hash_node_base::<*mut HashNodeNodeValueNode>::__hash(other_iter);
        let mut current_chash = __constrain_hash_2(
            __hash_node_base::<*mut HashNodeNodeValueNode>::__hash((*own_iter).__next),
            bucket_count,
        );
        *UniquePtrArrayTuple::index(&raw const (*this).__bucket_list, current_chash) = own_iter;
        other_iter = (*other_iter).__next;
        own_iter = (*own_iter).__next;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !(*own_iter).__next.is_null() {
            let next_2 = __hash_node_base::<*mut HashNodeNodeValueNode>::__upcast((*own_iter).__next);
            Self::__assign_value(
                this,
                HashNodeNodeValueNode::__get_value(next_2),
                HashNodeNodeValueNode::__get_value(__hash_node_base::<*mut HashNodeNodeValueNode>::__upcast(
                    other_iter,
                )),
            );
            (*next_2).__hash = __hash_node_base::<*mut HashNodeNodeValueNode>::__hash(other_iter);
            let new_chash = __constrain_hash_2((*next_2).__hash, bucket_count);
            if new_chash != current_chash {
                *UniquePtrArrayTuple::index(&raw const (*this).__bucket_list, new_chash) = own_iter;
                current_chash = new_chash;
            }
            other_iter = (*other_iter).__next;
            own_iter = (*own_iter).__next;
        }
        // At this point we either have consumed the whole incoming hash table, or we don't have any more nodes to reuse in
        // the destination. Either continue with constructing new nodes, or deallocate the left over nodes.
        if !(*own_iter).__next.is_null() {
            (*own_iter).__next = std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeValueNode>>();
        } else {
            Self::__copy_construct_with_own_iter(this, other_iter, own_iter, current_chash);
        }
        (*this).__size = Self::size(__other);
        this
    }

    /// Prepare the container for an insertion of the value __value with the hash
    /// __hash. This does a lookup into the container to see if __value is already
    /// present, and performs a rehash if necessary. Returns a pointer to the
    /// existing element if it exists, otherwise nullptr.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<TupleValueNode, *mut maglev_ir::Node>,
    ) -> *mut __hash_node_base<*mut HashNodeNodeValueNode> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayTuple::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeNodeValueNode>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeValueNode>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeNodeValueNode>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodeNodeValueNode::__get_value(
                                __hash_node_base::<*mut HashNodeNodeValueNode>::__upcast(ndptr),
                            ),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeValueNode>>()
    }

    pub unsafe fn __node_insert_unique_value_node(
        this: *mut Self,
        __nd: *mut HashNodeNodeValueNode,
    ) -> pair<__hash_iterator<*mut HashNodeNodeValueNode>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call_value_node(HashNodeNodeValueNode::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeNodeValueNode>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeNodeValueNode>,
            ),
            HashNodeNodeValueNode::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeNodeValueNode>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeNodeValueNode>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeNodeValueNode>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(this: *mut Self, __k: *const TupleValueNode) -> __hash_iterator<*mut HashNodeNodeValueNode> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x_value_node(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayTuple::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeNodeValueNode>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeValueNode>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeNodeValueNode>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            HashNodeNodeValueNode::__get_value(
                                __hash_node_base::<*mut HashNodeNodeValueNode>::__upcast(nd),
                            ),
                            __k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node_value_node(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const TupleValueNode>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>>::with_p_move(allocator_traits::<ZoneAllocator<HashNodeNodeValueNode>>::allocate::<HashNodeNodeValueNode>(na, 1), __hash_node_destructor::<ZoneAllocator<HashNodeNodeValueNode>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            TupleValueNode,
            *mut maglev_ir::Node,
            *mut ZoneAllocator<HashNodeNodeValueNode>,
            tuple_1<*const TupleValueNode>,
            tuple_0,
            (),
        >(
            <unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call_value_node(HashNodeNodeValueNode::__get_value(<unique_ptr_2<
            HashNodeNodeValueNode,
            __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableI32I32 {
    #[inline]
    pub unsafe fn __node_alloc(this: *const Self) -> *const allocator<__hash_node<i32, i32>> {
        &raw const (*this).__bucket_list as *const allocator<__hash_node<i32, i32>>
    }

    #[inline]
    pub unsafe fn __emplace_unique_builtin(this: *mut Self, __args: *const Builtin) -> PairI32HashNodeHashIterator {
        __try_key_extraction_builtin(
            HashTableEmplaceUniqueClosureBuiltin { this_: this, _of: std::marker::PhantomData },
            move |__args2: Builtin| -> PairI32HashNodeHashIterator {
                rt::scoped!(UniquePtrI32HashNode, h = Self::__construct_node(this, __args2));
                let r = Self::__node_insert_unique_builtin(this, UniquePtrI32HashNode::get(&raw const h));
                if r.second {
                    UniquePtrI32HashNode::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_builtin_ref(this: *mut Self, __args: *mut Builtin) -> PairI32HashNodeHashIterator {
        __try_key_extraction_builtin_ref(
            HashTableEmplaceUniqueClosureBuiltinRef { this_: this, _of: std::marker::PhantomData },
            move |__args2: Builtin| -> PairI32HashNodeHashIterator {
                rt::scoped!(UniquePtrI32HashNode, h = Self::__construct_node(this, __args2));
                let r = Self::__node_insert_unique_builtin(this, UniquePtrI32HashNode::get(&raw const h));
                if r.second {
                    UniquePtrI32HashNode::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn construct_copy(this: *mut Self, __other: *const Self) {
        (*this).__bucket_list = UniquePtrArrayI32HashNode::with_mutrtcvoid(
            std::ptr::null_mut::<rt::c_void>(),
            &mut BucketListDeallocatorI32HashNode::with_a(
                AllocatorTraitsI32HashNode::select_on_container_copy_construction(
                    *BucketListDeallocatorI32HashNode::__alloc(UniquePtrArrayI32HashNode::get_deleter(
                        &raw const (*__other).__bucket_list,
                    )),
                ),
                0,
            ),
        );
        (*this).__first_node = __hash_node_base::<*mut __hash_node<i32, i32>>::new();
        _ = allocator_traits::<allocator<__hash_node<i32, i32>>>::select_on_container_copy_construction(
            *Self::__node_alloc(__other),
        );
        (*this).__size = 0;
        _ = *Self::hash_function(__other);
        (*this).__max_load_factor = (*__other).__max_load_factor;
        if Self::size(__other) == 0 {
            return;
        }
        let bucket_list_del = UniquePtrArrayI32HashNode::get_deleter_mut(&raw mut (*this).__bucket_list);
        let bucket_count = Self::bucket_count(__other);
        UniquePtrArrayI32HashNode::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            AllocatorTraitsI32HashNode::allocate::<*mut __hash_node_base<*mut __hash_node<i32, i32>>>(
                BucketListDeallocatorI32HashNode::__alloc_mut(bucket_list_del),
                bucket_count,
            ),
        );
        *BucketListDeallocatorI32HashNode::size_mut(bucket_list_del) = bucket_count;
        fill_n_hash_node::<Builtin, Builtin>(
            UniquePtrArrayI32HashNode::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        Self::__copy_construct(this, (*__other).__first_node.__next);
        (*this).__size = Self::size(__other);
    }

    pub unsafe fn __move_assign(this: *mut Self, __u: *mut Self, p2: false_type) {
        Self::clear(this);
        UniquePtrArrayI32HashNode::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            UniquePtrArrayI32HashNode::release(&raw mut (*__u).__bucket_list),
        );
        *BucketListDeallocatorI32HashNode::size_mut(UniquePtrArrayI32HashNode::get_deleter_mut(
            &raw mut (*this).__bucket_list,
        )) = *BucketListDeallocatorI32HashNode::size_mut(UniquePtrArrayI32HashNode::get_deleter_mut(
            &raw mut (*__u).__bucket_list,
        ));
        *BucketListDeallocatorI32HashNode::size_mut(UniquePtrArrayI32HashNode::get_deleter_mut(
            &raw mut (*__u).__bucket_list,
        )) = 0;
        Self::__move_assign_alloc(this, __u);
        *Self::size_mut(this) = *Self::size_mut(__u);
        hash::<i32>::assign_move_builtin(Self::hash_function_mut(this), *Self::hash_function_mut(__u));
        *Self::max_load_factor_mut(this) = *Self::max_load_factor_mut(__u);
        equal_to::<i32>::assign_move(Self::key_eq_mut(this), *Self::key_eq_mut(__u));
        (*this).__first_node.__next = (*__u).__first_node.__next;
        if *Self::size_mut(this) > 0 {
            *UniquePtrArrayI32HashNode::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(
                    __hash_node_base::<*mut __hash_node<i32, i32>>::__hash((*this).__first_node.__next),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base::<*mut __hash_node<i32, i32>>::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<i32, i32>>>();
            *Self::size_mut(__u) = 0;
        }
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<i32, i32>,
    ) -> PairI32HashNodeHashIterator {
        (*__nd).__hash = (*(Self::hash_function_mut(this) as *const __hash_impl<i32>))
            .call(*__hash_node::<i32, i32>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<i32, i32>>,
            ),
            __hash_node::<i32, i32>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<i32, i32>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<i32, i32>>,
            );
            inserted = true;
        }
        PairI32HashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<i32, i32>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn __node_insert_unique_builtin(
        this: *mut Self,
        __nd: *mut __hash_node<i32, i32>,
    ) -> PairI32HashNodeHashIterator {
        (*__nd).__hash =
            (*(Self::hash_function_mut(this) as *const __hash_impl_2<Builtin>))
                .call(*__hash_node::<i32, i32>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<i32, i32>>,
            ),
            __hash_node::<i32, i32>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<i32, i32>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<i32, i32>>,
            );
            inserted = true;
        }
        PairI32HashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<i32, i32>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn find_mut(this: *mut Self, __k: *const i32) -> __hash_iterator<*mut __hash_node<i32, i32>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*(Self::hash_function_mut(this) as *const __hash_impl<i32>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayI32HashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<i32, i32>::__get_value(
                                __hash_node_base::<*mut __hash_node<i32, i32>>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn find(this: *const Self, __k: *const i32) -> __hash_const_iterator<*mut __hash_node<i32, i32>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*(Self::hash_function(this) as *const __hash_impl<i32>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayI32HashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node::<i32, i32>::__get_value(
                                __hash_node_base::<*mut __hash_node<i32, i32>>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn find_builtin(
        this: *const Self,
        __k: *const Builtin,
    ) -> __hash_const_iterator<*mut __hash_node<i32, i32>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*(Self::hash_function(this) as *const __hash_impl_2<Builtin>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayI32HashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node::<i32, i32>::__get_value(
                                __hash_node_base::<*mut __hash_node<i32, i32>>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    #[inline]
    pub unsafe fn __count_unique_builtin_builtin(this: *const Self, __k: *const Builtin) -> usize {
        ne_hash_const_iterator::<Builtin, Builtin>(Self::find_builtin(this, __k), Self::end(this)) as usize
    }
}

impl
    __hash_table<
        HashValueTypeDebugSideTable,
        UnorderedMapHasherDebugSideTable,
        UnorderedMapEqualDebugSideTable,
        PairWasmCodeConst,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_wasm_code(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const *const WasmCode>,
        __args_3: *mut tuple_0,
    ) -> PairWasmCodeHashValueType {
        __try_key_extraction_piecewise_construct_t_wasm_code(
            HashTableEmplaceUniqueClosureWasmCodeTuple { this_: this, _of: std::marker::PhantomData },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const *const WasmCode>,
                  __args2_3: *mut tuple_0|
                  -> PairWasmCodeHashValueType {
                rt::scoped!(
                    UniquePtrWasmCodeHashValueType,
                    h = Self::__construct_node_ptr_tuple(this, __args2, __args2_2, __args2_3)
                );
                let r = Self::__node_insert_unique(this, UniquePtrWasmCodeHashValueType::get(&raw const h));
                if r.second {
                    UniquePtrWasmCodeHashValueType::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_debug_side_table(
        this: *mut Self,
        __args: *mut *mut WasmCode,
        __args_2: *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
    ) -> PairWasmCodeHashValueType {
        __try_key_extraction_wasm_code_ptr_wasm_code(
            HashTableEmplaceUniqueClosureDebugSideTable { this_: this, _of: std::marker::PhantomData },
            move |__args2: *mut *mut WasmCode,
                  __args2_2: *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>|
                  -> PairWasmCodeHashValueType {
                rt::scoped!(
                    UniquePtrWasmCodeHashValueType,
                    h = Self::__construct_node_unique_ptr::<WasmCode, *mut WasmCode>(this, __args2, __args2_2)
                );
                let r = Self::__node_insert_unique(this, UniquePtrWasmCodeHashValueType::get(&raw const h));
                if r.second {
                    UniquePtrWasmCodeHashValueType::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }
}

impl
    __hash_table<
        HashValueTypeI32UnorderedMap,
        UnorderedMapHasherI32UnorderedMapUniquePtr,
        UnorderedMapEqualI32UnorderedMapUniquePtr,
        PairI32ConstI32UnorderedMap,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_i32_tuple_i32(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: *mut tuple_0,
    ) -> PairI32HashValueType {
        __try_key_extraction_piecewise_construct_t_i32(
            HashTableEmplaceUniqueClosureI32TupleI32UnorderedMap { this_: this, _of: std::marker::PhantomData },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const i32>,
                  __args2_3: *mut tuple_0|
                  -> PairI32HashValueType {
                rt::scoped!(
                    UniquePtrI32HashValueTypeI32UnorderedMap,
                    h = Self::__construct_node_i32_tuple(this, __args2, __args2_2, __args2_3)
                );
                let r =
                    Self::__node_insert_unique_i32(this, UniquePtrI32HashValueTypeI32UnorderedMap::get(&raw const h));
                if r.second {
                    UniquePtrI32HashValueTypeI32UnorderedMap::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_i32_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: *mut tuple_0,
    ) -> UniquePtrI32HashValueTypeI32UnorderedMap {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrI32HashValueTypeI32UnorderedMap::with_p_move(allocator_traits::<allocator<__hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>>::allocate::<__hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>(na, 1), __hash_node_destructor::<allocator<__hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            i32,
            unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>,
            allocator<__hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>,
            tuple_1<*const i32>,
            tuple_0,
            (),
        >(
            UniquePtrI32HashValueTypeI32UnorderedMap::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*UniquePtrI32HashValueTypeI32UnorderedMap::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrI32HashValueTypeI32UnorderedMap::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call_i32(*__hash_node::<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>::__get_value(
                UniquePtrI32HashValueTypeI32UnorderedMap::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableAsyncStackTraceI32 {
    #[inline]
    pub unsafe fn __emplace_unique_async_stack_trace(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut shared_ptr<AsyncStackTrace>,
    ) -> pair<__hash_iterator<*mut HashNodeAsyncStackTraceI32>, bool> {
        __try_key_extraction_emplace_unique_closure::<
            i32,
            weak_ptr<AsyncStackTrace>,
            hash<i32>,
            equal_to<i32>,
            allocator<pair<i32, weak_ptr<AsyncStackTrace>>>,
            *mut i32,
            *mut shared_ptr<AsyncStackTrace>,
            Self,
            *mut i32,
            *mut shared_ptr<AsyncStackTrace>,
            shared_ptr<AsyncStackTrace>,
        >(
            HashTableEmplaceUniqueClosureAsyncStackTrace { this_: this, _of: std::marker::PhantomData },
            move |__args2: *mut i32,
                  __args2_2: *mut shared_ptr<AsyncStackTrace>|
                  -> pair<__hash_iterator<*mut HashNodeAsyncStackTraceI32>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeAsyncStackTraceI32, __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>>, h = Self::__construct_node_async_stack_trace(this, __args2, __args2_2));
                let r = Self::__node_insert_unique(
                    this,
                    <unique_ptr_2<
                        HashNodeAsyncStackTraceI32,
                        __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>,
                    >>::get(&raw const h),
                );
                if r.second {
                    <unique_ptr_2<
                        HashNodeAsyncStackTraceI32,
                        __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>,
                    >>::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_async_stack_trace(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut shared_ptr<AsyncStackTrace>,
    ) -> unique_ptr_2<HashNodeAsyncStackTraceI32, __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeAsyncStackTraceI32,
            __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeAsyncStackTraceI32>>::allocate::<HashNodeAsyncStackTraceI32>(na, 1),
            __hash_node_destructor::<allocator<HashNodeAsyncStackTraceI32>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<__hash_value_type<i32, weak_ptr<AsyncStackTrace>>, i32, weak_ptr<AsyncStackTrace>, allocator<HashNodeAsyncStackTraceI32>, i32, shared_ptr<AsyncStackTrace>, allocator<HashNodeAsyncStackTraceI32>, *mut i32, *mut shared_ptr<AsyncStackTrace>>(<unique_ptr_2<HashNodeAsyncStackTraceI32, __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>>>::deref(&raw const h), /* hash = */ 0, *na, *__args, *__args_2);
        (*<unique_ptr_2<HashNodeAsyncStackTraceI32, __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeAsyncStackTraceI32, __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>>>::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(HashNodeAsyncStackTraceI32::__get_value(<unique_ptr_2<HashNodeAsyncStackTraceI32, __hash_node_destructor<allocator<HashNodeAsyncStackTraceI32>>>>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableUsizeI32 {
    #[inline]
    pub unsafe fn __emplace_unique_usize(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut usize,
    ) -> pair<__hash_iterator<*mut HashNodeUsizeI32>, bool> {
        __try_key_extraction_i32_ref_closure(
            HashTableEmplaceUniqueClosureUsizeI32 { this_: this, _of: std::marker::PhantomData },
            move |__args2: i32, __args2_2: usize| -> pair<__hash_iterator<*mut HashNodeUsizeI32>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>, h = Self::__construct_node_usize(this, __args2, __args2_2));
                let r = Self::__node_insert_unique_i32(
                    this,
                    <unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::get(
                        &raw const h,
                    ),
                );
                if r.second {
                    <unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::release(
                        &raw mut h,
                    );
                }
                r
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_usize(
        this: *mut Self,
        __args: i32,
        __args_2: usize,
    ) -> unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::with_p_move(
            allocator_traits::<allocator<HashNodeUsizeI32>>::allocate::<HashNodeUsizeI32>(na, 1),
            __hash_node_destructor::<allocator<HashNodeUsizeI32>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            __hash_value_type<i32, usize>,
            i32,
            usize,
            allocator<HashNodeUsizeI32>,
            i32,
            usize,
            allocator<HashNodeUsizeI32>,
            *mut i32,
            usize,
        >(
            <unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
            __args_2,
        );
        (*<unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::arrow(&raw const h))
            .__hash = (*Self::hash_function_mut(this)).call_i32(*HashNodeUsizeI32::__get_value(<unique_ptr_2<
            HashNodeUsizeI32,
            __hash_node_destructor<allocator<HashNodeUsizeI32>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<HashValueTypeU32, UnorderedMapHasherU32Vector, UnorderedMapEqualU32Vector, PairU32ConstU32> {
    #[inline]
    pub unsafe fn __emplace_unique_u32_vector(
        this: *mut Self,
        __args: *const i32,
        __args_2: *mut vector<u32, allocator<u32>>,
    ) -> PairU32HashValueType {
        __try_key_extraction_i32_u32_u32(
            HashTableEmplaceUniqueClosureU32Vector { this_: this, _of: std::marker::PhantomData },
            move |__args2: *const i32, __args2_2: *mut vector<u32, allocator<u32>>| -> PairU32HashValueType {
                rt::scoped!(
                    UniquePtrU32HashValueTypeU32,
                    h = Self::__construct_node_u32_vector(this, __args2, __args2_2)
                );
                let r = Self::__node_insert_unique_u32(this, UniquePtrU32HashValueTypeU32::get(&raw const h));
                if r.second {
                    UniquePtrU32HashValueTypeU32::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_u32_vector(
        this: *mut Self,
        __args: *const i32,
        __args_2: *mut vector<u32, allocator<u32>>,
    ) -> UniquePtrU32HashValueTypeU32 {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrU32HashValueTypeU32::with_p_move(
            allocator_traits::<allocator<__hash_node<HashValueTypeU32, PairU32ConstU32>>>::allocate::<
                __hash_node<HashValueTypeU32, PairU32ConstU32>,
            >(na, 1),
            __hash_node_destructor::<allocator<__hash_node<HashValueTypeU32, PairU32ConstU32>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            HashValueTypeU32,
            u32,
            vector<u32, allocator<u32>>,
            allocator<__hash_node<HashValueTypeU32, PairU32ConstU32>>,
            i32,
            *mut vector<u32, allocator<u32>>,
            allocator<__hash_node<HashValueTypeU32, PairU32ConstU32>>,
            *const i32,
            vector<u32, allocator<u32>>,
        >(UniquePtrU32HashValueTypeU32::deref(&raw const h), /* hash = */ 0, *na, *__args, __args_2);
        (*UniquePtrU32HashValueTypeU32::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrU32HashValueTypeU32::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call_u32(__hash_node::<HashValueTypeU32, PairU32ConstU32>::__get_value(
                UniquePtrU32HashValueTypeU32::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableU32U32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut u32>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeU32U32>, bool> {
        __try_key_extraction_piecewise_construct_t_u32(
            HashTableEmplaceUniqueClosureU32MoveU32 { this_: this, _of: std::marker::PhantomData },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1_2<*mut u32>,
                  __args2_3: tuple_0|
                  -> pair<__hash_iterator<*mut HashNodeU32U32>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>, h = Self::__construct_node::<tuple_1_2<*mut u32>>(this, __args2, __args2_2, __args2_3));
                let r = Self::__node_insert_unique(
                    this,
                    <unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::get(
                        &raw const h,
                    ),
                );
                if r.second {
                    <unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::release(
                        &raw mut h,
                    );
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_u32_hash_value_type(
        this: *mut Self,
        __args: pair<u32, u32>,
    ) -> unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::with_p_move(
            allocator_traits::<allocator<HashNodeU32U32>>::allocate::<HashNodeU32U32>(na, 1),
            __hash_node_destructor::<allocator<HashNodeU32U32>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type::<
            u32,
            u32,
            allocator<HashNodeU32U32>,
            pair<u32, u32>,
            allocator<HashNodeU32U32>,
        >(
            <unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*<unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::get_deleter(&raw mut h))
            .__value_constructed = true;
        (*<unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::arrow(&raw const h))
            .__hash =
            (*Self::hash_function_mut(this)).call(*HashNodeU32U32::__get_value(<unique_ptr_2<
                HashNodeU32U32,
                __hash_node_destructor<allocator<HashNodeU32U32>>,
            >>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableUsizePtr {
    #[inline]
    pub unsafe fn __emplace_unique_usize_ptr(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut *mut usize,
    ) -> pair<__hash_iterator<*mut HashNodeUsizePtr>, bool> {
        __try_key_extraction_i32_u32_usize(
            HashTableEmplaceUniqueClosureUsizePtr { this_: this, _of: std::marker::PhantomData },
            move |__args2: i32, __args2_2: *mut usize| -> pair<__hash_iterator<*mut HashNodeUsizePtr>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeUsizePtr, __hash_node_destructor<allocator<HashNodeUsizePtr>>>, h = Self::__construct_node_ref::<i32, i32>(this, __args2, __args2_2));
                let r = Self::__node_insert_unique(
                    this,
                    <unique_ptr_2<HashNodeUsizePtr, __hash_node_destructor<allocator<HashNodeUsizePtr>>>>::get(
                        &raw const h,
                    ),
                );
                if r.second {
                    <unique_ptr_2<HashNodeUsizePtr, __hash_node_destructor<allocator<HashNodeUsizePtr>>>>::release(
                        &raw mut h,
                    );
                }
                r
            },
            *__args,
            *__args_2,
        )
    }
}

impl __hash_table<HashValueTypeI8, UnorderedMapHasherI8Array, UnorderedMapEqualI8Array, PairUsizeConstI8> {
    #[inline]
    pub unsafe fn __emplace_unique_usize_tuple_usize(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const usize>,
        __args_3: *mut tuple_0,
    ) -> PairUsizeHashValueType {
        __try_key_extraction_piecewise_construct_t_usize_tuple(
            HashTableEmplaceUniqueClosureUsizeTupleI8 { this_: this, _of: std::marker::PhantomData },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const usize>,
                  __args2_3: *mut tuple_0|
                  -> PairUsizeHashValueType {
                rt::scoped!(
                    UniquePtrUsizeHashValueTypeI8,
                    h = Self::__construct_node_usize_tuple(this, __args2, __args2_2, __args2_3)
                );
                let r = Self::__node_insert_unique(this, UniquePtrUsizeHashValueTypeI8::get(&raw const h));
                if r.second {
                    UniquePtrUsizeHashValueTypeI8::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_usize_hash_value_type(
        this: *mut Self,
        __args: *mut PairUsizeConstI8,
    ) -> PairUsizeHashValueType {
        __try_key_extraction_usize_pair(
            HashTableEmplaceUniqueClosureUsizeHashValueTypeI8 { this_: this, _of: std::marker::PhantomData },
            move |__args2: *mut PairUsizeConstI8| -> PairUsizeHashValueType {
                rt::scoped!(
                    UniquePtrUsizeHashValueTypeI8,
                    h = Self::__construct_node_usize_pair::<*mut PairUsizeConstI8>(this, __args2)
                );
                let r = Self::__node_insert_unique(this, UniquePtrUsizeHashValueTypeI8::get(&raw const h));
                if r.second {
                    UniquePtrUsizeHashValueTypeI8::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_usize_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const usize>,
        __args_3: *mut tuple_0,
    ) -> UniquePtrUsizeHashValueTypeI8 {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrUsizeHashValueTypeI8::with_p_move(
            allocator_traits::<allocator<__hash_node<HashValueTypeI8, PairUsizeConstI8>>>::allocate::<
                __hash_node<HashValueTypeI8, PairUsizeConstI8>,
            >(na, 1),
            __hash_node_destructor::<allocator<__hash_node<HashValueTypeI8, PairUsizeConstI8>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            usize,
            UniquePtrArray_2<[i8; 0], *mut i8>,
            allocator<__hash_node<HashValueTypeI8, PairUsizeConstI8>>,
            tuple_1<*const usize>,
            tuple_0,
            (),
        >(
            UniquePtrUsizeHashValueTypeI8::deref(&raw const h), /* hash = */ 0, *na, *__args, *__args_2, *__args_3
        );
        (*UniquePtrUsizeHashValueTypeI8::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(*__hash_node::<HashValueTypeI8, PairUsizeConstI8>::__get_value(
                UniquePtrUsizeHashValueTypeI8::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableContext {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __emplace_unique_usize_ref(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut usize>,
        __args_3: *mut tuple_2<*mut *mut Isolate, *mut Local<Context>>,
    ) -> pair<__hash_iterator<*mut HashNodeContext>, bool> {
        __try_key_extraction_piecewise_construct_t_usize_ref(
            HashTableEmplaceUniqueClosureUsizeRefTuple { this_: this, _of: std::marker::PhantomData },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut usize>,
                  __args2_3: *mut tuple_2<*mut *mut Isolate, *mut Local<Context>>|
                  -> pair<__hash_iterator<*mut HashNodeContext>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>, h = Self::__construct_node_tuple::<tuple_1_2<*mut usize>, tuple_2<*mut *mut Isolate, *mut Local<Context>>, ()>(this, __args2, __args2_2, __args2_3));
                let r = Self::__node_insert_unique_usize(
                    this,
                    <unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::get(
                        &raw const h,
                    ),
                );
                if r.second {
                    <unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::release(
                        &raw mut h,
                    );
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __erase_unique_usize(this: *mut Self, __k: *const usize) -> usize {
        let i = Self::find_mut(this, __k);
        if eq::<__hash_value_type<usize, Global<Context>>, pair<usize, Global<Context>>>(i, Self::end_mut(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator::<*mut HashNodeContext>::from___hash_node(i));
        1
    }
}

impl HashTableNativeContextTagInfo {
    #[inline]
    pub unsafe fn __emplace_unique_native_context_tag_info(
        this: *mut Self,
        __args: *mut TaggedUnion<JSPrototype>,
        __args_2: *mut NativeContextTagInfo,
    ) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> {
        __try_key_extraction_js_prototype(
            HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype { this_: this, _of: std::marker::PhantomData },
            move |__args2: TaggedUnion<JSPrototype>,
                  __args2_2: NativeContextTagInfo|
                  -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeNativeContextTagInfo, __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>>, h = Self::__construct_node::<TaggedUnion<JSPrototype>, TaggedUnion<JSPrototype>>(this, __args2, __args2_2));
                let r = Self::__node_insert_unique_heap_object(
                    this,
                    <unique_ptr_2<
                        HashNodeNativeContextTagInfo,
                        __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>,
                    >>::get(&raw const h),
                );
                if r.second {
                    <unique_ptr_2<
                        HashNodeNativeContextTagInfo,
                        __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>,
                    >>::release(&raw mut h);
                }
                r
            },
            *__args,
            *__args_2,
        )
    }

    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<TaggedHeapObject, NativeContextTagInfo>,
    ) -> *mut __hash_node_base<*mut HashNodeNativeContextTagInfo> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayHeapObjectTagged_4::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodeNativeContextTagInfo::__get_value(__hash_node_base::<
                                *mut HashNodeNativeContextTagInfo,
                            >::__upcast(ndptr)),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeNativeContextTagInfo>>()
    }

    pub unsafe fn __node_insert_unique_heap_object(
        this: *mut Self,
        __nd: *mut HashNodeNativeContextTagInfo,
    ) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> {
        (*__nd).__hash =
            (*Self::hash_function_mut(this)).call_heap_object(HashNodeNativeContextTagInfo::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeNativeContextTagInfo>,
            ),
            HashNodeNativeContextTagInfo::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeNativeContextTagInfo>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeNativeContextTagInfo>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeNativeContextTagInfo>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_iterator<*mut HashNodeNativeContextTagInfo> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayHeapObjectTagged_4::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            HashNodeNativeContextTagInfo::__get_value(__hash_node_base::<
                                *mut HashNodeNativeContextTagInfo,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }
}

impl
    __hash_table<
        HashValueTypeNativeModuleInfo,
        UnorderedMapHasherNativeModuleInfo,
        UnorderedMapEqualNativeModuleInfo,
        PairNativeModulePtr,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_native_module(
        this: *mut Self,
        __args: *mut PairNativeModulePtr,
    ) -> PairNativeModuleHashIteratorHashValueType {
        __try_key_extraction_native_module_ptr(
            HashTableEmplaceUniqueClosureNativeModuleHashValueType { this_: this, _of: std::marker::PhantomData },
            move |__args2: *mut PairNativeModulePtr| -> PairNativeModuleHashIteratorHashValueType {
                rt::scoped!(
                    UniquePtrNativeModuleHashValueTypeNativeModuleInfo,
                    h = Self::__construct_node_ptr_pair::<*mut PairNativeModulePtr>(this, __args2)
                );
                let r = Self::__node_insert_unique(
                    this,
                    UniquePtrNativeModuleHashValueTypeNativeModuleInfo::get(&raw const h),
                );
                if r.second {
                    UniquePtrNativeModuleHashValueTypeNativeModuleInfo::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }
}

impl HashTableAbstractCode {
    #[inline]
    pub unsafe fn __emplace_unique_abstract_code(
        this: *mut Self,
        __args: *mut Tagged<SharedFunctionInfo>,
        __args_2: *mut Tagged<AbstractCode>,
    ) -> pair<__hash_iterator<*mut HashNodeAbstractCode>, bool> {
        __try_key_extraction_shared_function_info(
            HashTableEmplaceUniqueClosureAbstractCode { this_: this, _of: std::marker::PhantomData },
            move |__args2: Tagged<SharedFunctionInfo>,
                  __args2_2: Tagged<AbstractCode>|
                  -> pair<__hash_iterator<*mut HashNodeAbstractCode>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>, h = Self::__construct_node(this, __args2, __args2_2));
                let r = Self::__node_insert_unique(
                    this,
                    <unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>>::get(
                        &raw const h,
                    ),
                );
                if r.second {
                    <unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>>::release(&raw mut h);
                }
                r
            },
            *__args,
            *__args_2,
        )
    }

    #[inline]
    pub unsafe fn with_hf(
        __hf: *const EnumerateCompiledFunctionsClosure,
        __eql: *const EqualToSharedFunctionInfo,
    ) -> Self {
        Self {
            __bucket_list: UniquePtrArraySharedFunctionInfo::with_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
                &mut __bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut HashNodeAbstractCode>>>::new(),
            ),
            __first_node: __hash_node_base::<*mut HashNodeAbstractCode>::new(),
            __size: 0,
            __max_load_factor: 1.0,
            _of: std::marker::PhantomData,
        }
    }

    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
    ) -> *mut __hash_node_base<*mut HashNodeAbstractCode> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArraySharedFunctionInfo::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeAbstractCode>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeAbstractCode>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeAbstractCode>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeAbstractCode::__get_value(
                                __hash_node_base::<*mut HashNodeAbstractCode>::__upcast(ndptr),
                            ),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeAbstractCode>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeAbstractCode,
    ) -> pair<__hash_iterator<*mut HashNodeAbstractCode>, bool> {
        (*__nd).__hash = EnumerateCompiledFunctionsClosure::call(
            Self::hash_function_mut(this),
            *HashNodeAbstractCode::__get_value(__nd),
        );
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeAbstractCode>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeAbstractCode>,
            ),
            HashNodeAbstractCode::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeAbstractCode>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeAbstractCode>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeAbstractCode>::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: Tagged<SharedFunctionInfo>,
        __args_2: Tagged<AbstractCode>,
    ) -> unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>>::with_p_move(
                allocator_traits::<allocator<HashNodeAbstractCode>>::allocate::<HashNodeAbstractCode>(na, 1),
                __hash_node_destructor::<allocator<HashNodeAbstractCode>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
            Tagged<SharedFunctionInfo>,
            Tagged<AbstractCode>,
            allocator<HashNodeAbstractCode>,
            Tagged<SharedFunctionInfo>,
            Tagged<AbstractCode>,
            allocator<HashNodeAbstractCode>,
            *mut Tagged<SharedFunctionInfo>,
            *mut Tagged<AbstractCode>,
        >(
            <unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            __args,
            __args_2,
        );
        (*<unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeAbstractCode, __hash_node_destructor<allocator<HashNodeAbstractCode>>>>::arrow(
            &raw const h,
        ))
        .__hash = EnumerateCompiledFunctionsClosure::call(
            Self::hash_function_mut(this),
            *HashNodeAbstractCode::__get_value(<unique_ptr_2<
                HashNodeAbstractCode,
                __hash_node_destructor<allocator<HashNodeAbstractCode>>,
            >>::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }
}

impl HashTableU32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32_i32(this: *mut Self, __args: *mut i32) -> PairU32HashNodeHashIterator {
        __try_key_extraction_i32_ref_i32_ref(
            HashTableEmplaceUniqueClosureU32I32 { this_: this, _of: std::marker::PhantomData },
            move |__args2: i32| -> PairU32HashNodeHashIterator {
                rt::scoped!(UniquePtrU32HashNode, h = Self::__construct_node::<i32, *mut i32>(this, __args2));
                let r = Self::__node_insert_unique(this, UniquePtrU32HashNode::get(&raw const h));
                if r.second {
                    UniquePtrU32HashNode::release(&raw mut h);
                }
                r
            },
            *__args,
        )
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<u32, u32>,
    ) -> PairU32HashNodeHashIterator {
        (*__nd).__hash = (*(Self::hash_function_mut(this) as *const __hash_impl<u32>))
            .call(*__hash_node::<u32, u32>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<u32, u32>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<u32, u32>>,
            ),
            __hash_node::<u32, u32>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<u32, u32>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<u32, u32>>,
            );
            inserted = true;
        }
        PairU32HashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<u32, u32>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn find(this: *const Self, __k: *const u32) -> __hash_const_iterator<*mut __hash_node<u32, u32>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*(Self::hash_function(this) as *const __hash_impl<u32>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayU32HashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut __hash_node<u32, u32>>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut __hash_node<u32, u32>>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<u32, u32>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node::<u32, u32>::__get_value(
                                __hash_node_base::<*mut __hash_node<u32, u32>>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableEmplaceUniqueClosureMemoryChunk {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const MemoryChunk,
        __args2: *mut *const MemoryChunk,
    ) -> PairMemoryChunkHashIterator {
        let hash =
            (*<__hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>>::hash_function_mut(
                (*this).this_,
            ))
            .call(*__key);
        let mut bc = <__hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>>::bucket_count(
            (*this).this_,
        );
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayMemoryChunkHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__hash(
                                    nd,
                                ),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__hash(nd) == hash && (*<__hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>>::key_eq_mut((*this).this_)).call(*__hash_node::<*const MemoryChunk, *const MemoryChunk>::__get_value(__hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(UniquePtrMemoryChunkHashNode, h = <__hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>>::__construct_node_hash((*this).this_, hash, *__args2));
                if (*<__hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>>::size_mut((*this).this_)).wrapping_add(1) as f32 > bc as f32 * *<__hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>>::max_load_factor_mut((*this).this_) {
                    <__hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>>::__rehash_unique((*this).this_, 2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2((*<__hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>>::size_mut((*this).this_)).wrapping_add(1) as f32 / *<__hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>>::max_load_factor_mut((*this).this_)))));
                    bc = <__hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>>::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayMemoryChunkHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrMemoryChunkHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__ptr(
                        UniquePtrMemoryChunkHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayMemoryChunkHashNode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrMemoryChunkHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayMemoryChunkHashNode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__hash(
                                    (*(UniquePtrMemoryChunkHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<*const MemoryChunk, *const MemoryChunk>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__ptr(
                            UniquePtrMemoryChunkHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>,
                        );
                    }
                } else {
                    (*(UniquePtrMemoryChunkHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrMemoryChunkHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>;
                }
                nd = UniquePtrMemoryChunkHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>;
                // increment size
                let p = <__hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>>::size_mut(
                    (*this).this_,
                );
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairMemoryChunkHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureCompilationDependency {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const CompilationDependency,
        __args2: *const *const CompilationDependency,
    ) -> PairCompilationDependencyHashIterator {
        let hash = CompilationDependencyHash::call(
            HashTableZoneAllocator::<
                *const CompilationDependency,
                CompilationDependencyHash,
                CompilationDependencyEqual,
                *const CompilationDependency,
            >::hash_function_mut((*this).this_),
            *__key,
        );
        let mut bc = HashTableZoneAllocator::<
            *const CompilationDependency,
            CompilationDependencyHash,
            CompilationDependencyEqual,
            *const CompilationDependency,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<
            __hash_node_base<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>,
        >();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayCompilationDependency::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<
                            *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                        >::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<
                                    *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                                >::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<
                            *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                        >::__hash(nd)
                            == hash
                            && CompilationDependencyEqual::call(
                                HashTableZoneAllocator::<
                                    *const CompilationDependency,
                                    CompilationDependencyHash,
                                    CompilationDependencyEqual,
                                    *const CompilationDependency,
                                >::key_eq_mut((*this).this_),
                                *__hash_node::<*const CompilationDependency, *const CompilationDependency>::__get_value(
                                    __hash_node_base::<
                                        *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                                    >::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrCompilationDependency,
                    h = HashTableZoneAllocator::<
                        *const CompilationDependency,
                        CompilationDependencyHash,
                        CompilationDependencyEqual,
                        *const CompilationDependency,
                    >::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableZoneAllocator::<
                    *const CompilationDependency,
                    CompilationDependencyHash,
                    CompilationDependencyEqual,
                    *const CompilationDependency,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *HashTableZoneAllocator::<
                            *const CompilationDependency,
                            CompilationDependencyHash,
                            CompilationDependencyEqual,
                            *const CompilationDependency,
                        >::max_load_factor_mut((*this).this_)
                {
                    HashTableZoneAllocator::<
                        *const CompilationDependency,
                        CompilationDependencyHash,
                        CompilationDependencyEqual,
                        *const CompilationDependency,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableZoneAllocator::<
                                    *const CompilationDependency,
                                    CompilationDependencyHash,
                                    CompilationDependencyEqual,
                                    *const CompilationDependency,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *HashTableZoneAllocator::<
                                        *const CompilationDependency,
                                        CompilationDependencyHash,
                                        CompilationDependencyEqual,
                                        *const CompilationDependency,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableZoneAllocator::<
                        *const CompilationDependency,
                        CompilationDependencyHash,
                        CompilationDependencyEqual,
                        *const CompilationDependency,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayCompilationDependency::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrCompilationDependency::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<
                        *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                    >::__ptr(UniquePtrCompilationDependency::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                        >);
                    // fix up __bucket_list_
                    *UniquePtrArrayCompilationDependency::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrCompilationDependency::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayCompilationDependency::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<
                                    *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                                >::__hash(
                                    (*UniquePtrCompilationDependency::arrow(&raw const h)).base.__next
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<
                            *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                        >::__ptr(UniquePtrCompilationDependency::get(&raw const h)
                            as *mut __hash_node_base<
                                *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                            >);
                    }
                } else {
                    (*UniquePtrCompilationDependency::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrCompilationDependency::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                        >;
                }
                nd = UniquePtrCompilationDependency::release(&raw mut h)
                    as *mut __hash_node_base<
                        *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                    >;
                // increment size
                let p = HashTableZoneAllocator::<
                    *const CompilationDependency,
                    CompilationDependencyHash,
                    CompilationDependencyEqual,
                    *const CompilationDependency,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairCompilationDependencyHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>::with_node(
                nd,
            ),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureOperation {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const Operation,
        __args2: *mut *const Operation,
    ) -> PairOperationHashIterator {
        let hash = (*HashTableOperation::hash_function_mut((*this).this_)).call_3::<Operation>(*__key);
        let mut bc = HashTableOperation::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<*const Operation, *const Operation>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayOperation::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__hash(nd) == hash
                            && (*HashTableOperation::key_eq_mut((*this).this_)).call(
                                *__hash_node::<*const Operation, *const Operation>::__get_value(__hash_node_base::<
                                    *mut __hash_node<*const Operation, *const Operation>,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrOperation,
                    h = HashTableOperation::__construct_node_hash_move((*this).this_, hash, __args2)
                );
                if (*HashTableOperation::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableOperation::max_load_factor_mut((*this).this_)
                {
                    HashTableOperation::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableOperation::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableOperation::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableOperation::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayOperation::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*UniquePtrOperation::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__ptr(
                        UniquePtrOperation::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<*const Operation, *const Operation>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayOperation::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrOperation::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayOperation::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__hash(
                                    (*UniquePtrOperation::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__ptr(
                            UniquePtrOperation::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<*const Operation, *const Operation>>,
                        );
                    }
                } else {
                    (*UniquePtrOperation::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrOperation::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const Operation, *const Operation>>;
                }
                nd = UniquePtrOperation::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<*const Operation, *const Operation>>;
                // increment size
                let p = HashTableOperation::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairOperationHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<*const Operation, *const Operation>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureBuiltin {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, __key: *const i32, __args2: *const i32) -> PairI32HashNodeHashIterator {
        let hash = (*(HashTableI32I32::hash_function_mut((*this).this_) as *const __hash_impl<i32>)).call(*__key);
        let mut bc = HashTableI32I32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<i32, i32>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd) == hash
                            && (*HashTableI32I32::key_eq_mut((*this).this_)).call(
                                *__hash_node::<i32, i32>::__get_value(
                                    __hash_node_base::<*mut __hash_node<i32, i32>>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashNode,
                    h = HashTableI32I32::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableI32I32::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32::max_load_factor_mut((*this).this_)
                {
                    HashTableI32I32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayI32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<i32, i32>>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<i32, i32>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut __hash_node<i32, i32>>::__ptr(UniquePtrI32HashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<i32, i32>>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrI32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<i32, i32>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashNode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(
                                    (*(UniquePtrI32HashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<i32, i32>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<i32, i32>>::__ptr(UniquePtrI32HashNode::get(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node<i32, i32>>);
                    }
                } else {
                    (*(UniquePtrI32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<i32, i32>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrI32HashNode::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<i32, i32>>;
                }
                nd = UniquePtrI32HashNode::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<i32, i32>>;
                // increment size
                let p = HashTableI32I32::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashNodeHashIterator::with_u1(__hash_iterator::<*mut __hash_node<i32, i32>>::with_node(nd), inserted)
    }

    #[inline]
    pub unsafe fn call_builtin(
        this: *const Self,
        __key: *const Builtin,
        __args2: *const Builtin,
    ) -> PairI32HashNodeHashIterator {
        let hash = (*(HashTableI32I32::hash_function_mut((*this).this_) as *const __hash_impl_2<Builtin>)).call(*__key);
        let mut bc = HashTableI32I32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<i32, i32>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd) == hash
                            && (*HashTableI32I32::key_eq_mut((*this).this_)).call(
                                *__hash_node::<i32, i32>::__get_value(
                                    __hash_node_base::<*mut __hash_node<i32, i32>>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashNode,
                    h = HashTableI32I32::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableI32I32::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32::max_load_factor_mut((*this).this_)
                {
                    HashTableI32I32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayI32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<i32, i32>>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<i32, i32>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut __hash_node<i32, i32>>::__ptr(UniquePtrI32HashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<i32, i32>>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrI32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<i32, i32>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashNode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(
                                    (*(UniquePtrI32HashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<i32, i32>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<i32, i32>>::__ptr(UniquePtrI32HashNode::get(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node<i32, i32>>);
                    }
                } else {
                    (*(UniquePtrI32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<i32, i32>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrI32HashNode::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<i32, i32>>;
                }
                nd = UniquePtrI32HashNode::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<i32, i32>>;
                // increment size
                let p = HashTableI32I32::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashNodeHashIterator::with_u1(__hash_iterator::<*mut __hash_node<i32, i32>>::with_node(nd), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl HashTableEmplaceUniqueClosureWasmCodeTuple {
    #[inline]
    pub unsafe fn call_piecewise_construct_t(
        this: *const Self,
        __key: *const *const WasmCode,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const *const WasmCode>,
        __args2_3: *mut tuple_0,
    ) -> PairWasmCodeHashValueType {
        let hash = (*__hash_table::<
            HashValueTypeDebugSideTable,
            UnorderedMapHasherDebugSideTable,
            UnorderedMapEqualDebugSideTable,
            PairWasmCodeConst,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeDebugSideTable,
            UnorderedMapHasherDebugSideTable,
            UnorderedMapEqualDebugSideTable,
            PairWasmCodeConst,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            std::ptr::null_mut::<__hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayWasmCodeHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null() && (__hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__hash(nd) == hash || __constrain_hash_2(__hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__hash(nd), bc) == chash) {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__hash(nd) == hash && (*__hash_table::<HashValueTypeDebugSideTable, UnorderedMapHasherDebugSideTable, UnorderedMapEqualDebugSideTable, PairWasmCodeConst>::key_eq_mut((*this).this_)).call_y(*__hash_node::<HashValueTypeDebugSideTable, PairWasmCodeConst>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrWasmCodeHashValueType,
                    h = __hash_table::<
                        HashValueTypeDebugSideTable,
                        UnorderedMapHasherDebugSideTable,
                        UnorderedMapEqualDebugSideTable,
                        PairWasmCodeConst,
                    >::__construct_node_hash_2::<tuple_1<*const *const WasmCode>, tuple_0, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    HashValueTypeDebugSideTable,
                    UnorderedMapHasherDebugSideTable,
                    UnorderedMapEqualDebugSideTable,
                    PairWasmCodeConst,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeDebugSideTable,
                            UnorderedMapHasherDebugSideTable,
                            UnorderedMapEqualDebugSideTable,
                            PairWasmCodeConst,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeDebugSideTable,
                        UnorderedMapHasherDebugSideTable,
                        UnorderedMapEqualDebugSideTable,
                        PairWasmCodeConst,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeDebugSideTable,
                                    UnorderedMapHasherDebugSideTable,
                                    UnorderedMapEqualDebugSideTable,
                                    PairWasmCodeConst,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeDebugSideTable,
                                        UnorderedMapHasherDebugSideTable,
                                        UnorderedMapEqualDebugSideTable,
                                        PairWasmCodeConst,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeDebugSideTable,
                        UnorderedMapHasherDebugSideTable,
                        UnorderedMapEqualDebugSideTable,
                        PairWasmCodeConst,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayWasmCodeHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrWasmCodeHashValueType::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__ptr(
                            UniquePtrWasmCodeHashValueType::get(&raw const h)
                                as *mut __hash_node_base<
                                    *mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>,
                                >,
                        );
                    // fix up __bucket_list_
                    *UniquePtrArrayWasmCodeHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrWasmCodeHashValueType::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayWasmCodeHashValueType::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__hash((*(UniquePtrWasmCodeHashValueType::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>)).__next), bc)) = __hash_node_base::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::__ptr(UniquePtrWasmCodeHashValueType::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>);
                    }
                } else {
                    (*(UniquePtrWasmCodeHashValueType::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrWasmCodeHashValueType::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>;
                }
                nd = UniquePtrWasmCodeHashValueType::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>;
                // increment size
                let p = __hash_table::<
                    HashValueTypeDebugSideTable,
                    UnorderedMapHasherDebugSideTable,
                    UnorderedMapEqualDebugSideTable,
                    PairWasmCodeConst,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairWasmCodeHashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureU8 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const WasmCode,
        __args2: *mut *const WasmCode,
        __args2_2: *mut UniqueArray<u8>,
    ) -> pair<__hash_iterator<*mut HashNodeU8>, bool> {
        let hash = (*HashTableU8::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableU8::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeU8>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayWasmCodeHashValueType_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeU8>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeU8>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeU8>::__hash(nd) == hash
                            && (*HashTableU8::key_eq_mut((*this).this_)).call_y_ptr(
                                HashNodeU8::__get_value(__hash_node_base::<*mut HashNodeU8>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>, h = HashTableU8::__construct_node_hash_usize_move::<*const WasmCode>((*this).this_, hash, __args2, __args2_2));
                if (*HashTableU8::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableU8::max_load_factor_mut((*this).this_)
                {
                    HashTableU8::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableU8::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableU8::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableU8::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayWasmCodeHashValueType_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeU8>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeU8>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeU8>::__ptr(<unique_ptr_2<
                        HashNodeU8,
                        __hash_node_destructor<allocator<HashNodeU8>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeU8>);
                    // fix up __bucket_list_
                    *UniquePtrArrayWasmCodeHashValueType_2::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(<unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeU8>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayWasmCodeHashValueType_2::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeU8>::__hash((*(<unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeU8>)).__next), bc)) = __hash_node_base::<*mut HashNodeU8>::__ptr(<unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeU8>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeU8>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeU8>;
                }
                nd = <unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeU8>;
                // increment size
                let p = HashTableU8::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeU8>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureVoidPtr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const rt::c_void,
        __args2: *mut *const rt::c_void,
        __args2_2: *mut *mut *const rt::c_void,
    ) -> pair<__hash_iterator<*mut HashNodeVoidPtr>, bool> {
        let hash = (*HashTableVoidPtr::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableVoidPtr::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeVoidPtr>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayPtr::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeVoidPtr>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeVoidPtr>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeVoidPtr>::__hash(nd) == hash
                            && (*HashTableVoidPtr::key_eq_mut((*this).this_)).call_y(
                                *HashNodeVoidPtr::__get_value(__hash_node_base::<*mut HashNodeVoidPtr>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>>, h = HashTableVoidPtr::__construct_node_hash_usize::<*const rt::c_void, *mut *const rt::c_void, *mut *const rt::c_void, *mut *mut *const rt::c_void>((*this).this_, hash, *__args2, *__args2_2));
                if (*HashTableVoidPtr::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableVoidPtr::max_load_factor_mut((*this).this_)
                {
                    HashTableVoidPtr::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableVoidPtr::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableVoidPtr::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableVoidPtr::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayPtr::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeVoidPtr>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeVoidPtr>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeVoidPtr>::__ptr(<unique_ptr_2<
                            HashNodeVoidPtr,
                            __hash_node_destructor<allocator<HashNodeVoidPtr>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeVoidPtr>);
                    // fix up __bucket_list_
                    *UniquePtrArrayPtr::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeVoidPtr>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayPtr::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeVoidPtr>::__hash((*(<unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidPtr>)).__next), bc)) = __hash_node_base::<*mut HashNodeVoidPtr>::__ptr(<unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidPtr>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeVoidPtr>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeVoidPtr>;
                }
                nd = <unique_ptr_2<HashNodeVoidPtr, __hash_node_destructor<allocator<HashNodeVoidPtr>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeVoidPtr>;
                // increment size
                let p = HashTableVoidPtr::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeVoidPtr>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureVoidHashValueTypeBackingStore {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const rt::c_void,
        __args2: *mut pair<*const rt::c_void, weak_ptr<BackingStore>>,
    ) -> pair<__hash_iterator<*mut HashNodeBackingStore>, bool> {
        let hash = (*HashTableBackingStore::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableBackingStore::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeBackingStore>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayPtr_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeBackingStore>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeBackingStore>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeBackingStore>::__hash(nd) == hash
                            && (*HashTableBackingStore::key_eq_mut((*this).this_)).call_y_ptr(
                                HashNodeBackingStore::__get_value(
                                    __hash_node_base::<*mut HashNodeBackingStore>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>, h = HashTableBackingStore::__construct_node_hash_4::<*mut pair<*const rt::c_void, weak_ptr<BackingStore>>, (), false, (), ()>((*this).this_, hash, __args2));
                if (*HashTableBackingStore::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableBackingStore::max_load_factor_mut((*this).this_)
                {
                    HashTableBackingStore::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableBackingStore::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableBackingStore::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableBackingStore::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayPtr_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeBackingStore>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeBackingStore>)).__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeBackingStore>::__ptr(<unique_ptr_2<
                        HashNodeBackingStore,
                        __hash_node_destructor<allocator<HashNodeBackingStore>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeBackingStore>);
                    // fix up __bucket_list_
                    *UniquePtrArrayPtr_2::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeBackingStore>)).__next.is_null() {
                        *UniquePtrArrayPtr_2::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeBackingStore>::__hash((*(<unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeBackingStore>)).__next), bc)) = __hash_node_base::<*mut HashNodeBackingStore>::__ptr(<unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeBackingStore>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeBackingStore>)).__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeBackingStore,
                        __hash_node_destructor<allocator<HashNodeBackingStore>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeBackingStore>;
                }
                nd = <unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeBackingStore>;
                // increment size
                let p = HashTableBackingStore::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeBackingStore>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureVoidHashValueTypeUsize_2 {
    #[inline]
    pub unsafe fn call_void(
        this: *const Self,
        __key: *const *const rt::c_void,
        __args2: *mut pair<*const rt::c_void, usize>,
    ) -> pair<__hash_iterator<*mut HashNodeUsizeVoid>, bool> {
        let hash = (*HashTableUsizeVoid::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableUsizeVoid::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizeVoid>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayPtr_3::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUsizeVoid>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizeVoid>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUsizeVoid>::__hash(nd) == hash
                            && (*HashTableUsizeVoid::key_eq_mut((*this).this_)).call_y(
                                *HashNodeUsizeVoid::__get_value(__hash_node_base::<*mut HashNodeUsizeVoid>::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>>, h = HashTableUsizeVoid::__construct_node_hash((*this).this_, hash, *__args2));
                if (*HashTableUsizeVoid::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizeVoid::max_load_factor_mut((*this).this_)
                {
                    HashTableUsizeVoid::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableUsizeVoid::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizeVoid::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizeVoid::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayPtr_3::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeUsizeVoid>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeVoid>)).__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeUsizeVoid>::__ptr(<unique_ptr_2<
                            HashNodeUsizeVoid,
                            __hash_node_destructor<allocator<HashNodeUsizeVoid>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeUsizeVoid>);
                    // fix up __bucket_list_
                    *UniquePtrArrayPtr_3::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeVoid>)).__next.is_null() {
                        *UniquePtrArrayPtr_3::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizeVoid>::__hash((*(<unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeVoid>)).__next), bc)) = __hash_node_base::<*mut HashNodeUsizeVoid>::__ptr(<unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeVoid>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeVoid>)).__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeUsizeVoid>;
                }
                nd = <unique_ptr_2<HashNodeUsizeVoid, __hash_node_destructor<allocator<HashNodeUsizeVoid>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeUsizeVoid>;
                // increment size
                let p = HashTableUsizeVoid::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeUsizeVoid>::with_node(nd), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl HashTableEmplaceUniqueClosureI32TupleI32UnorderedMap {
    #[inline]
    pub unsafe fn call_piecewise_construct_t(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const i32>,
        __args2_3: *mut tuple_0,
    ) -> PairI32HashValueType {
        let hash = (*__hash_table::<
            HashValueTypeI32UnorderedMap,
            UnorderedMapHasherI32UnorderedMapUniquePtr,
            UnorderedMapEqualI32UnorderedMapUniquePtr,
            PairI32ConstI32UnorderedMap,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeI32UnorderedMap,
            UnorderedMapHasherI32UnorderedMapUniquePtr,
            UnorderedMapEqualI32UnorderedMapUniquePtr,
            PairI32ConstI32UnorderedMap,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<
            __hash_node_base<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>,
        >();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd =
                    *UniquePtrArrayI32HashValueTypeAllocator_7::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<
                                    *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                                >::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>::__hash(nd) == hash && (*__hash_table::<HashValueTypeI32UnorderedMap, UnorderedMapHasherI32UnorderedMapUniquePtr, UnorderedMapEqualI32UnorderedMapUniquePtr, PairI32ConstI32UnorderedMap>::key_eq_mut((*this).this_)).call_y(*__hash_node::<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashValueTypeI32UnorderedMap,
                    h = __hash_table::<
                        HashValueTypeI32UnorderedMap,
                        UnorderedMapHasherI32UnorderedMapUniquePtr,
                        UnorderedMapEqualI32UnorderedMapUniquePtr,
                        PairI32ConstI32UnorderedMap,
                    >::__construct_node_hash_2::<tuple_1<*const i32>, tuple_0, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    HashValueTypeI32UnorderedMap,
                    UnorderedMapHasherI32UnorderedMapUniquePtr,
                    UnorderedMapEqualI32UnorderedMapUniquePtr,
                    PairI32ConstI32UnorderedMap,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeI32UnorderedMap,
                            UnorderedMapHasherI32UnorderedMapUniquePtr,
                            UnorderedMapEqualI32UnorderedMapUniquePtr,
                            PairI32ConstI32UnorderedMap,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeI32UnorderedMap,
                        UnorderedMapHasherI32UnorderedMapUniquePtr,
                        UnorderedMapEqualI32UnorderedMapUniquePtr,
                        PairI32ConstI32UnorderedMap,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeI32UnorderedMap,
                                    UnorderedMapHasherI32UnorderedMapUniquePtr,
                                    UnorderedMapEqualI32UnorderedMapUniquePtr,
                                    PairI32ConstI32UnorderedMap,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeI32UnorderedMap,
                                        UnorderedMapHasherI32UnorderedMapUniquePtr,
                                        UnorderedMapEqualI32UnorderedMapUniquePtr,
                                        PairI32ConstI32UnorderedMap,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeI32UnorderedMap,
                        UnorderedMapHasherI32UnorderedMapUniquePtr,
                        UnorderedMapEqualI32UnorderedMapUniquePtr,
                        PairI32ConstI32UnorderedMap,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayI32HashValueTypeAllocator_7::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashValueTypeI32UnorderedMap::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<
                        *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                    >::__ptr(UniquePtrI32HashValueTypeI32UnorderedMap::get(
                        &raw const h,
                    )
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeAllocator_7::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrI32HashValueTypeI32UnorderedMap::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashValueTypeAllocator_7::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<
                                    *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                                >::__hash(
                                    (*(UniquePtrI32HashValueTypeI32UnorderedMap::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >::__ptr(
                            UniquePtrI32HashValueTypeI32UnorderedMap::get(&raw const h)
                            as *mut __hash_node_base<
                                *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                            >
                        );
                    }
                } else {
                    (*(UniquePtrI32HashValueTypeI32UnorderedMap::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32HashValueTypeI32UnorderedMap::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                        >;
                }
                nd = UniquePtrI32HashValueTypeI32UnorderedMap::release(&raw mut h)
                    as *mut __hash_node_base<
                        *mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>,
                    >;
                // increment size
                let p = __hash_table::<
                    HashValueTypeI32UnorderedMap,
                    UnorderedMapHasherI32UnorderedMapUniquePtr,
                    UnorderedMapEqualI32UnorderedMapUniquePtr,
                    PairI32ConstI32UnorderedMap,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>::with_node(
                nd,
            ),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerBarrier {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, weak_ptr<V8DebuggerBarrier>>,
    ) -> pair<__hash_iterator<*mut HashNodeV8DebuggerBarrier>, bool> {
        let hash = (*HashTableV8DebuggerBarrier::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableV8DebuggerBarrier::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeV8DebuggerBarrier>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashValueTypeAllocator_13::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeV8DebuggerBarrier>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeV8DebuggerBarrier>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeV8DebuggerBarrier>::__hash(nd) == hash
                            && (*HashTableV8DebuggerBarrier::key_eq_mut((*this).this_)).call_y_pair(
                                HashNodeV8DebuggerBarrier::__get_value(__hash_node_base::<
                                    *mut HashNodeV8DebuggerBarrier,
                                >::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeV8DebuggerBarrier, __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>>, h = HashTableV8DebuggerBarrier::__construct_node_hash_4::<*mut pair<i32, weak_ptr<V8DebuggerBarrier>>, (), false, (), ()>((*this).this_, hash, __args2));
                if (*HashTableV8DebuggerBarrier::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableV8DebuggerBarrier::max_load_factor_mut((*this).this_)
                {
                    HashTableV8DebuggerBarrier::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableV8DebuggerBarrier::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableV8DebuggerBarrier::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableV8DebuggerBarrier::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayI32HashValueTypeAllocator_13::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeV8DebuggerBarrier>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeV8DebuggerBarrier,
                        __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeV8DebuggerBarrier>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeV8DebuggerBarrier>::__ptr(<unique_ptr_2<
                        HashNodeV8DebuggerBarrier,
                        __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeV8DebuggerBarrier>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeAllocator_13::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeV8DebuggerBarrier,
                        __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeV8DebuggerBarrier>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashValueTypeAllocator_13::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeV8DebuggerBarrier>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeV8DebuggerBarrier,
                                        __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeV8DebuggerBarrier>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeV8DebuggerBarrier>::__ptr(<unique_ptr_2<
                            HashNodeV8DebuggerBarrier,
                            __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeV8DebuggerBarrier>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeV8DebuggerBarrier,
                        __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeV8DebuggerBarrier>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeV8DebuggerBarrier,
                        __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeV8DebuggerBarrier>;
                }
                nd = <unique_ptr_2<
                    HashNodeV8DebuggerBarrier,
                    __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeV8DebuggerBarrier>;
                // increment size
                let p = HashTableV8DebuggerBarrier::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeV8DebuggerBarrier>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureUsizeI32 {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        __key: *const i32,
        __args2: *mut i32,
        __args2_2: *mut usize,
    ) -> pair<__hash_iterator<*mut HashNodeUsizeI32>, bool> {
        let hash = (*HashTableUsizeI32::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableUsizeI32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizeI32>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashValueTypeAllocator_14::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUsizeI32>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizeI32>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUsizeI32>::__hash(nd) == hash
                            && (*HashTableUsizeI32::key_eq_mut((*this).this_)).call_y(
                                *HashNodeUsizeI32::__get_value(__hash_node_base::<*mut HashNodeUsizeI32>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>, h = HashTableUsizeI32::__construct_node_hash_usize::<i32, usize, *mut i32, usize>((*this).this_, hash, *__args2, *__args2_2));
                if (*HashTableUsizeI32::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizeI32::max_load_factor_mut((*this).this_)
                {
                    HashTableUsizeI32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableUsizeI32::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizeI32::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizeI32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayI32HashValueTypeAllocator_14::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeUsizeI32>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeUsizeI32>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeUsizeI32>::__ptr(<unique_ptr_2<
                            HashNodeUsizeI32,
                            __hash_node_destructor<allocator<HashNodeUsizeI32>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeUsizeI32>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeAllocator_14::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(<unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeUsizeI32>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashValueTypeAllocator_14::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeUsizeI32>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeUsizeI32,
                                        __hash_node_destructor<allocator<HashNodeUsizeI32>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeUsizeI32>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeUsizeI32>::__ptr(<unique_ptr_2<
                            HashNodeUsizeI32,
                            __hash_node_destructor<allocator<HashNodeUsizeI32>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeUsizeI32>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeUsizeI32>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeUsizeI32>;
                }
                nd = <unique_ptr_2<HashNodeUsizeI32, __hash_node_destructor<allocator<HashNodeUsizeI32>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeUsizeI32>;
                // increment size
                let p = HashTableUsizeI32::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeUsizeI32>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeOpIndex {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>,
    ) -> pair<__hash_iterator<*mut HashNodeOpIndexDoublyThreadedList>, bool> {
        let hash = (*HashTableOpIndexDoublyThreadedList::hash_function_mut((*this).this_)).call_x_i32(*__key);
        let mut bc = HashTableOpIndexDoublyThreadedList::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeOpIndexDoublyThreadedList>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashValueTypeZoneAllocator::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeOpIndexDoublyThreadedList>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeOpIndexDoublyThreadedList>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeOpIndexDoublyThreadedList>::__hash(nd) == hash
                            && (*HashTableOpIndexDoublyThreadedList::key_eq_mut((*this).this_)).call_y_pair(
                                HashNodeOpIndexDoublyThreadedList::__get_value(__hash_node_base::<
                                    *mut HashNodeOpIndexDoublyThreadedList,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeOpIndexDoublyThreadedList, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>>, h = HashTableOpIndexDoublyThreadedList::__construct_node_hash_pair((*this).this_, hash, __args2));
                if (*HashTableOpIndexDoublyThreadedList::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableOpIndexDoublyThreadedList::max_load_factor_mut((*this).this_)
                {
                    HashTableOpIndexDoublyThreadedList::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableOpIndexDoublyThreadedList::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableOpIndexDoublyThreadedList::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableOpIndexDoublyThreadedList::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayI32HashValueTypeZoneAllocator::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeOpIndexDoublyThreadedList>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*<unique_ptr_2<
                        HashNodeOpIndexDoublyThreadedList,
                        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeOpIndexDoublyThreadedList>::__ptr(<unique_ptr_2<
                        HashNodeOpIndexDoublyThreadedList,
                        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeOpIndexDoublyThreadedList>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeZoneAllocator::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeOpIndexDoublyThreadedList,
                        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayI32HashValueTypeZoneAllocator::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeOpIndexDoublyThreadedList>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeOpIndexDoublyThreadedList,
                                        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeOpIndexDoublyThreadedList>::__ptr(<unique_ptr_2<
                            HashNodeOpIndexDoublyThreadedList,
                            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeOpIndexDoublyThreadedList>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeOpIndexDoublyThreadedList,
                        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeOpIndexDoublyThreadedList,
                        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeOpIndexDoublyThreadedList>;
                }
                nd = <unique_ptr_2<
                    HashNodeOpIndexDoublyThreadedList,
                    __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeOpIndexDoublyThreadedList>;
                // increment size
                let p = HashTableOpIndexDoublyThreadedList::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeOpIndexDoublyThreadedList>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureConstant {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *mut i32,
        __args2_2: *mut Constant,
    ) -> pair<__hash_iterator<*mut HashNodeConstant>, bool> {
        let hash = (*HashTableConstant::hash_function_mut((*this).this_)).call_x_i32(*__key);
        let mut bc = HashTableConstant::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeConstant>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashValueTypeZoneAllocator_2::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeConstant>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeConstant>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeConstant>::__hash(nd) == hash
                            && (*HashTableConstant::key_eq_mut((*this).this_)).call_y_pair(
                                HashNodeConstant::__get_value(__hash_node_base::<*mut HashNodeConstant>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>, h = HashTableConstant::__construct_node_hash_i32((*this).this_, hash, __args2, __args2_2));
                if (*HashTableConstant::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableConstant::max_load_factor_mut((*this).this_)
                {
                    HashTableConstant::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableConstant::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableConstant::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableConstant::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayI32HashValueTypeZoneAllocator_2::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeConstant>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*<unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeConstant>::__ptr(<unique_ptr_2<
                            HashNodeConstant,
                            __hash_node_destructor<ZoneAllocator<HashNodeConstant>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeConstant>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeZoneAllocator_2::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*<unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayI32HashValueTypeZoneAllocator_2::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeConstant>::__hash((*<unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::arrow(&raw const h)).base.__next), bc)) = __hash_node_base::<*mut HashNodeConstant>::__ptr(<unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeConstant>);
                    }
                } else {
                    (*<unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeConstant>;
                }
                nd = <unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeConstant>;
                // increment size
                let p = HashTableConstant::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeConstant>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, V8DebuggerId>,
    ) -> pair<__hash_iterator<*mut HashNodeV8DebuggerId>, bool> {
        let hash = (*HashTableV8DebuggerId::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableV8DebuggerId::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeV8DebuggerId>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashValueTypeAllocator_22::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeV8DebuggerId>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeV8DebuggerId>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeV8DebuggerId>::__hash(nd) == hash
                            && (*HashTableV8DebuggerId::key_eq_mut((*this).this_)).call_y_pair(
                                HashNodeV8DebuggerId::__get_value(
                                    __hash_node_base::<*mut HashNodeV8DebuggerId>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>, h = HashTableV8DebuggerId::__construct_node_hash_pair::<*mut pair<i32, V8DebuggerId>>((*this).this_, hash, __args2));
                if (*HashTableV8DebuggerId::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableV8DebuggerId::max_load_factor_mut((*this).this_)
                {
                    HashTableV8DebuggerId::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableV8DebuggerId::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableV8DebuggerId::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableV8DebuggerId::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayI32HashValueTypeAllocator_22::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeV8DebuggerId>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>)).__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeV8DebuggerId>::__ptr(<unique_ptr_2<
                        HashNodeV8DebuggerId,
                        __hash_node_destructor<allocator<HashNodeV8DebuggerId>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeV8DebuggerId>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeAllocator_22::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(<unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>)).__next.is_null() {
                        *UniquePtrArrayI32HashValueTypeAllocator_22::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeV8DebuggerId>::__hash((*(<unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>)).__next), bc)) = __hash_node_base::<*mut HashNodeV8DebuggerId>::__ptr(<unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>)).__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeV8DebuggerId,
                        __hash_node_destructor<allocator<HashNodeV8DebuggerId>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeV8DebuggerId>;
                }
                nd = <unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>;
                // increment size
                let p = HashTableV8DebuggerId::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeV8DebuggerId>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureIsizeTuple {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const isize,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const isize>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeIsizeHashValueType>, bool> {
        let hash = (*HashTableNodeIsizeZoneAllocator::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableNodeIsizeZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeIsizeHashValueType>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayIsizeHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeNodeIsizeHashValueType>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeNodeIsizeHashValueType>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeNodeIsizeHashValueType>::__hash(nd) == hash
                            && (*HashTableNodeIsizeZoneAllocator::key_eq_mut((*this).this_)).call_y(
                                *HashNodeNodeIsizeHashValueType::__get_value(__hash_node_base::<
                                    *mut HashNodeNodeIsizeHashValueType,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeNodeIsizeHashValueType, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>>, h = HashTableNodeIsizeZoneAllocator::__construct_node_hash_piecewise_construct_t::<tuple_1<*const isize>, ()>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableNodeIsizeZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodeIsizeZoneAllocator::max_load_factor_mut((*this).this_)
                {
                    HashTableNodeIsizeZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodeIsizeZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNodeIsizeZoneAllocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodeIsizeZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayIsizeHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeNodeIsizeHashValueType>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*<unique_ptr_2<
                        HashNodeNodeIsizeHashValueType,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeNodeIsizeHashValueType>::__ptr(<unique_ptr_2<
                        HashNodeNodeIsizeHashValueType,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeNodeIsizeHashValueType>);
                    // fix up __bucket_list_
                    *UniquePtrArrayIsizeHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeNodeIsizeHashValueType,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayIsizeHashValueType::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeNodeIsizeHashValueType>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeNodeIsizeHashValueType,
                                        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeNodeIsizeHashValueType>::__ptr(<unique_ptr_2<
                            HashNodeNodeIsizeHashValueType,
                            __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeNodeIsizeHashValueType>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeNodeIsizeHashValueType,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeNodeIsizeHashValueType,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNodeIsizeHashValueType>;
                }
                nd = <unique_ptr_2<
                    HashNodeNodeIsizeHashValueType,
                    __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizeHashValueType>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeNodeIsizeHashValueType>;
                // increment size
                let p = HashTableNodeIsizeZoneAllocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeNodeIsizeHashValueType>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureI32PairTuple {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const pair<i32, i8>,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const pair<i32, i8>>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeI32Pair>, bool> {
        let hash = (*HashTableNodeI32Pair::hash_function_mut((*this).this_)).call_x_i32_pair(__key);
        let mut bc = HashTableNodeI32Pair::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeI32Pair>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32PairZoneAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeNodeI32Pair>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeI32Pair>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeNodeI32Pair>::__hash(nd) == hash
                            && (*HashTableNodeI32Pair::key_eq_mut((*this).this_)).call_y(
                                *HashNodeNodeI32Pair::__get_value(
                                    __hash_node_base::<*mut HashNodeNodeI32Pair>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>, h = HashTableNodeI32Pair::__construct_node_hash_piecewise_construct_t::<tuple_1<*const pair<i32, i8>>, ()>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableNodeI32Pair::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodeI32Pair::max_load_factor_mut((*this).this_)
                {
                    HashTableNodeI32Pair::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodeI32Pair::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNodeI32Pair::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodeI32Pair::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayI32PairZoneAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeNodeI32Pair>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*<unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>>::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeNodeI32Pair>::__ptr(<unique_ptr_2<
                            HashNodeNodeI32Pair,
                            __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeNodeI32Pair>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32PairZoneAllocator::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>>::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayI32PairZoneAllocator::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeI32Pair>::__hash((*<unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>>::arrow(&raw const h)).base.__next), bc)) = __hash_node_base::<*mut HashNodeNodeI32Pair>::__ptr(<unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNodeI32Pair>);
                    }
                } else {
                    (*<unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>>::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeNodeI32Pair,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNodeI32Pair>;
                }
                nd = <unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeNodeI32Pair>;
                // increment size
                let p = HashTableNodeI32Pair::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeNodeI32Pair>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureI32PairMove {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const pair<i32, i32>,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1_2<*mut pair<i32, i32>>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32Pair>, bool> {
        let hash = (*HashTableI32I32Pair::hash_function_mut((*this).this_)).call_x_i32_pair(__key);
        let mut bc = HashTableI32I32Pair::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32Pair>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32PairAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32I32Pair>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32Pair>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32I32Pair>::__hash(nd) == hash
                            && (*HashTableI32I32Pair::key_eq_mut((*this).this_)).call_y(
                                *HashNodeI32I32Pair::__get_value(
                                    __hash_node_base::<*mut HashNodeI32I32Pair>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>, h = HashTableI32I32Pair::__construct_node_hash_tuple_tuple::<tuple_1_2<*mut pair<i32, i32>>, ()>((*this).this_, hash, *__args2, *__args2_2, *__args2_3));
                if (*HashTableI32I32Pair::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32Pair::max_load_factor_mut((*this).this_)
                {
                    HashTableI32I32Pair::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32Pair::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32Pair::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32Pair::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayI32PairAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32I32Pair>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32Pair>)).__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeI32I32Pair>::__ptr(<unique_ptr_2<
                            HashNodeI32I32Pair,
                            __hash_node_destructor<allocator<HashNodeI32I32Pair>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeI32I32Pair>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32PairAllocator::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32Pair>)).__next.is_null() {
                        *UniquePtrArrayI32PairAllocator::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32Pair>::__hash((*(<unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32Pair>)).__next), bc)) = __hash_node_base::<*mut HashNodeI32I32Pair>::__ptr(<unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32Pair>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32Pair>)).__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeI32I32Pair>;
                }
                nd = <unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeI32I32Pair>;
                // increment size
                let p = HashTableI32I32Pair::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeI32I32Pair>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureIsizePair {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const pair<isize, i8>,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const pair<isize, i8>>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeIsizePair>, bool> {
        let hash = (*HashTableNodeIsizePair::hash_function_mut((*this).this_)).call_x_isize(__key);
        let mut bc = HashTableNodeIsizePair::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeIsizePair>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayIsizePair::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeNodeIsizePair>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeIsizePair>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeNodeIsizePair>::__hash(nd) == hash
                            && (*HashTableNodeIsizePair::key_eq_mut((*this).this_)).call_y(
                                HashNodeNodeIsizePair::__get_value(
                                    __hash_node_base::<*mut HashNodeNodeIsizePair>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>>, h = HashTableNodeIsizePair::__construct_node_hash_piecewise_construct_t::<tuple_1<*const pair<isize, i8>>, ()>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableNodeIsizePair::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodeIsizePair::max_load_factor_mut((*this).this_)
                {
                    HashTableNodeIsizePair::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodeIsizePair::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNodeIsizePair::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodeIsizePair::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayIsizePair::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeNodeIsizePair>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*<unique_ptr_2<
                        HashNodeNodeIsizePair,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeNodeIsizePair>::__ptr(<unique_ptr_2<
                        HashNodeNodeIsizePair,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeNodeIsizePair>);
                    // fix up __bucket_list_
                    *UniquePtrArrayIsizePair::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeNodeIsizePair,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayIsizePair::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeNodeIsizePair>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeNodeIsizePair,
                                        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeNodeIsizePair>::__ptr(<unique_ptr_2<
                            HashNodeNodeIsizePair,
                            __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeNodeIsizePair>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeNodeIsizePair,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeNodeIsizePair,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNodeIsizePair>;
                }
                nd = <unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeNodeIsizePair>;
                // increment size
                let p = HashTableNodeIsizePair::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeNodeIsizePair>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureValueNodeTuple {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const TupleValueNode,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const TupleValueNode>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeValueNode>, bool> {
        let hash = (*HashTableNodeValueNode::hash_function_mut((*this).this_)).call_x_value_node(__key);
        let mut bc = HashTableNodeValueNode::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeValueNode>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayTuple::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeNodeValueNode>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeValueNode>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeNodeValueNode>::__hash(nd) == hash
                            && (*HashTableNodeValueNode::key_eq_mut((*this).this_)).call_y(
                                HashNodeNodeValueNode::__get_value(
                                    __hash_node_base::<*mut HashNodeNodeValueNode>::__upcast(nd),
                                ),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>, h = HashTableNodeValueNode::__construct_node_hash_piecewise_construct_t::<tuple_1<*const TupleValueNode>, ()>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableNodeValueNode::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodeValueNode::max_load_factor_mut((*this).this_)
                {
                    HashTableNodeValueNode::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodeValueNode::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNodeValueNode::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodeValueNode::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayTuple::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeNodeValueNode>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*<unique_ptr_2<
                        HashNodeNodeValueNode,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeNodeValueNode>::__ptr(<unique_ptr_2<
                        HashNodeNodeValueNode,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeNodeValueNode>);
                    // fix up __bucket_list_
                    *UniquePtrArrayTuple::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeNodeValueNode,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayTuple::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeNodeValueNode>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeNodeValueNode,
                                        __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeNodeValueNode>::__ptr(<unique_ptr_2<
                            HashNodeNodeValueNode,
                            __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeNodeValueNode>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeNodeValueNode,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeNodeValueNode,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNodeValueNode>;
                }
                nd = <unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeNodeValueNode>;
                // increment size
                let p = HashTableNodeValueNode::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeNodeValueNode>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureU32HashValueTypeU32 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const u32,
        __args2: *mut pair<u32, u32>,
    ) -> pair<__hash_iterator<*mut HashNodeU32U32>, bool> {
        let hash = (*HashTableU32U32::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableU32U32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeU32U32>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd =
                    *UniquePtrArrayU32HashValueTypeAllocator_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeU32U32>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeU32U32>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeU32U32>::__hash(nd) == hash
                            && (*HashTableU32U32::key_eq_mut((*this).this_)).call_y(
                                *HashNodeU32U32::__get_value(__hash_node_base::<*mut HashNodeU32U32>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>, h = HashTableU32U32::__construct_node_hash_pair::<pair<u32, u32>>((*this).this_, hash, *__args2));
                if (*HashTableU32U32::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableU32U32::max_load_factor_mut((*this).this_)
                {
                    HashTableU32U32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableU32U32::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableU32U32::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableU32U32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayU32HashValueTypeAllocator_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeU32U32>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeU32U32>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeU32U32>::__ptr(<unique_ptr_2<
                            HashNodeU32U32,
                            __hash_node_destructor<allocator<HashNodeU32U32>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeU32U32>);
                    // fix up __bucket_list_
                    *UniquePtrArrayU32HashValueTypeAllocator_4::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(<unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeU32U32>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayU32HashValueTypeAllocator_4::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeU32U32>::__hash((*(<unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeU32U32>)).__next), bc)) = __hash_node_base::<*mut HashNodeU32U32>::__ptr(<unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeU32U32>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeU32U32>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeU32U32>;
                }
                nd = <unique_ptr_2<HashNodeU32U32, __hash_node_destructor<allocator<HashNodeU32U32>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeU32U32>;
                // increment size
                let p = HashTableU32U32::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeU32U32>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureFixedUInt16Array {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const u32,
        __args2: *const u32,
        __args2_2: *mut Handle<FixedUInt16Array>,
    ) -> pair<__hash_iterator<*mut HashNodeFixedUInt16Array>, bool> {
        let hash = (*HashTableFixedUInt16Array::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableFixedUInt16Array::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeFixedUInt16Array>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayU32HashValueTypeZoneAllocator_2::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeFixedUInt16Array>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeFixedUInt16Array>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeFixedUInt16Array>::__hash(nd) == hash
                            && (*HashTableFixedUInt16Array::key_eq_mut((*this).this_)).call_y(
                                *HashNodeFixedUInt16Array::__get_value(
                                    __hash_node_base::<*mut HashNodeFixedUInt16Array>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeFixedUInt16Array, __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>>, h = HashTableFixedUInt16Array::__construct_node_hash_usize::<Handle<FixedUInt16Array>, Handle<FixedUInt16Array>>((*this).this_, hash, __args2, __args2_2));
                if (*HashTableFixedUInt16Array::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableFixedUInt16Array::max_load_factor_mut((*this).this_)
                {
                    HashTableFixedUInt16Array::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableFixedUInt16Array::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableFixedUInt16Array::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableFixedUInt16Array::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayU32HashValueTypeZoneAllocator_2::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeFixedUInt16Array>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*<unique_ptr_2<
                        HashNodeFixedUInt16Array,
                        __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeFixedUInt16Array>::__ptr(<unique_ptr_2<
                        HashNodeFixedUInt16Array,
                        __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeFixedUInt16Array>);
                    // fix up __bucket_list_
                    *UniquePtrArrayU32HashValueTypeZoneAllocator_2::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeFixedUInt16Array,
                        __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayU32HashValueTypeZoneAllocator_2::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeFixedUInt16Array>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeFixedUInt16Array,
                                        __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeFixedUInt16Array>::__ptr(<unique_ptr_2<
                            HashNodeFixedUInt16Array,
                            __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeFixedUInt16Array>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeFixedUInt16Array,
                        __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeFixedUInt16Array,
                        __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeFixedUInt16Array>;
                }
                nd = <unique_ptr_2<
                    HashNodeFixedUInt16Array,
                    __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeFixedUInt16Array>;
                // increment size
                let p = HashTableFixedUInt16Array::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeFixedUInt16Array>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureU32TupleCharacterRange {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const u32>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeCharacterRange>, bool> {
        let hash = (*HashTableCharacterRange::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableCharacterRange::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeCharacterRange>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayU32HashValueTypeZoneAllocator_3::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeCharacterRange>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeCharacterRange>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeCharacterRange>::__hash(nd) == hash
                            && (*HashTableCharacterRange::key_eq_mut((*this).this_)).call_y(
                                *HashNodeCharacterRange::__get_value(
                                    __hash_node_base::<*mut HashNodeCharacterRange>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeCharacterRange, __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>>, h = HashTableCharacterRange::__construct_node_hash_piecewise_construct_t::<tuple_1<*const u32>, ()>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableCharacterRange::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableCharacterRange::max_load_factor_mut((*this).this_)
                {
                    HashTableCharacterRange::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableCharacterRange::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableCharacterRange::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableCharacterRange::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayU32HashValueTypeZoneAllocator_3::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeCharacterRange>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*<unique_ptr_2<
                        HashNodeCharacterRange,
                        __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeCharacterRange>::__ptr(<unique_ptr_2<
                        HashNodeCharacterRange,
                        __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeCharacterRange>);
                    // fix up __bucket_list_
                    *UniquePtrArrayU32HashValueTypeZoneAllocator_3::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeCharacterRange,
                        __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayU32HashValueTypeZoneAllocator_3::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeCharacterRange>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeCharacterRange,
                                        __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeCharacterRange>::__ptr(<unique_ptr_2<
                            HashNodeCharacterRange,
                            __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeCharacterRange>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeCharacterRange,
                        __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeCharacterRange,
                        __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeCharacterRange>;
                }
                nd = <unique_ptr_2<HashNodeCharacterRange, __hash_node_destructor<ZoneAllocator<HashNodeCharacterRange>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeCharacterRange>;
                // increment size
                let p = HashTableCharacterRange::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeCharacterRange>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureU32HashValueTypeVariableTrackerState {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const u32,
        __args2: *mut pair<u32, VariableTrackerState>,
    ) -> pair<__hash_iterator<*mut HashNodeVariableTrackerState>, bool> {
        let hash = (*HashTableVariableTrackerState::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableVariableTrackerState::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeVariableTrackerState>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayU32HashValueTypeZoneAllocator_4::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd) == hash
                            && (*HashTableVariableTrackerState::key_eq_mut((*this).this_)).call_y_u32(
                                HashNodeVariableTrackerState::__get_value(__hash_node_base::<
                                    *mut HashNodeVariableTrackerState,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>>, h = HashTableVariableTrackerState::__construct_node_hash_u32((*this).this_, hash, __args2));
                if (*HashTableVariableTrackerState::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableVariableTrackerState::max_load_factor_mut((*this).this_)
                {
                    HashTableVariableTrackerState::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableVariableTrackerState::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableVariableTrackerState::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableVariableTrackerState::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayU32HashValueTypeZoneAllocator_4::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeVariableTrackerState>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*<unique_ptr_2<
                        HashNodeVariableTrackerState,
                        __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeVariableTrackerState>::__ptr(<unique_ptr_2<
                        HashNodeVariableTrackerState,
                        __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeVariableTrackerState>);
                    // fix up __bucket_list_
                    *UniquePtrArrayU32HashValueTypeZoneAllocator_4::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeVariableTrackerState,
                        __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayU32HashValueTypeZoneAllocator_4::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeVariableTrackerState,
                                        __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeVariableTrackerState>::__ptr(<unique_ptr_2<
                            HashNodeVariableTrackerState,
                            __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeVariableTrackerState>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeVariableTrackerState,
                        __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeVariableTrackerState,
                        __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeVariableTrackerState>;
                }
                nd = <unique_ptr_2<
                    HashNodeVariableTrackerState,
                    __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeVariableTrackerState>;
                // increment size
                let p = HashTableVariableTrackerState::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeVariableTrackerState>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureU32HashValueTypeVirtualObject {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const u32,
        __args2: *mut pair<u32, *mut VirtualObject>,
    ) -> pair<__hash_iterator<*mut HashNodeVirtualObjectU32>, bool> {
        let hash = (*HashTableVirtualObjectU32::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableVirtualObjectU32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeVirtualObjectU32>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayU32HashValueTypeZoneAllocator_5::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeVirtualObjectU32>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeVirtualObjectU32>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeVirtualObjectU32>::__hash(nd) == hash
                            && (*HashTableVirtualObjectU32::key_eq_mut((*this).this_)).call_y(
                                *HashNodeVirtualObjectU32::__get_value(
                                    __hash_node_base::<*mut HashNodeVirtualObjectU32>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>>, h = HashTableVirtualObjectU32::__construct_node_hash_u32((*this).this_, hash, __args2));
                if (*HashTableVirtualObjectU32::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableVirtualObjectU32::max_load_factor_mut((*this).this_)
                {
                    HashTableVirtualObjectU32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableVirtualObjectU32::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableVirtualObjectU32::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableVirtualObjectU32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayU32HashValueTypeZoneAllocator_5::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeVirtualObjectU32>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*<unique_ptr_2<
                        HashNodeVirtualObjectU32,
                        __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeVirtualObjectU32>::__ptr(<unique_ptr_2<
                        HashNodeVirtualObjectU32,
                        __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeVirtualObjectU32>);
                    // fix up __bucket_list_
                    *UniquePtrArrayU32HashValueTypeZoneAllocator_5::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeVirtualObjectU32,
                        __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayU32HashValueTypeZoneAllocator_5::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeVirtualObjectU32>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeVirtualObjectU32,
                                        __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeVirtualObjectU32>::__ptr(<unique_ptr_2<
                            HashNodeVirtualObjectU32,
                            __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeVirtualObjectU32>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeVirtualObjectU32,
                        __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeVirtualObjectU32,
                        __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeVirtualObjectU32>;
                }
                nd = <unique_ptr_2<
                    HashNodeVirtualObjectU32,
                    __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeVirtualObjectU32>;
                // increment size
                let p = HashTableVirtualObjectU32::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeVirtualObjectU32>::with_node(nd), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl HashTableEmplaceUniqueClosureUsizeTupleI8 {
    #[inline]
    pub unsafe fn call_piecewise_construct_t(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const usize>,
        __args2_3: *mut tuple_0,
    ) -> PairUsizeHashValueType {
        let hash = (*__hash_table::<
            HashValueTypeI8,
            UnorderedMapHasherI8Array,
            UnorderedMapEqualI8Array,
            PairUsizeConstI8,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeI8,
            UnorderedMapHasherI8Array,
            UnorderedMapEqualI8Array,
            PairUsizeConstI8,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayUsizeHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__hash(nd) == hash
                            && (*__hash_table::<
                                HashValueTypeI8,
                                UnorderedMapHasherI8Array,
                                UnorderedMapEqualI8Array,
                                PairUsizeConstI8,
                            >::key_eq_mut((*this).this_))
                            .call_y(
                                *__hash_node::<HashValueTypeI8, PairUsizeConstI8>::__get_value(__hash_node_base::<
                                    *mut __hash_node<HashValueTypeI8, PairUsizeConstI8>,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrUsizeHashValueTypeI8,
                    h = __hash_table::<
                        HashValueTypeI8,
                        UnorderedMapHasherI8Array,
                        UnorderedMapEqualI8Array,
                        PairUsizeConstI8,
                    >::__construct_node_hash_2::<tuple_1<*const usize>, tuple_0, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    HashValueTypeI8,
                    UnorderedMapHasherI8Array,
                    UnorderedMapEqualI8Array,
                    PairUsizeConstI8,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeI8,
                            UnorderedMapHasherI8Array,
                            UnorderedMapEqualI8Array,
                            PairUsizeConstI8,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeI8,
                        UnorderedMapHasherI8Array,
                        UnorderedMapEqualI8Array,
                        PairUsizeConstI8,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeI8,
                                    UnorderedMapHasherI8Array,
                                    UnorderedMapEqualI8Array,
                                    PairUsizeConstI8,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeI8,
                                        UnorderedMapHasherI8Array,
                                        UnorderedMapEqualI8Array,
                                        PairUsizeConstI8,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeI8,
                        UnorderedMapHasherI8Array,
                        UnorderedMapEqualI8Array,
                        PairUsizeConstI8,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayUsizeHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__ptr(
                        UniquePtrUsizeHashValueTypeI8::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayUsizeHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayUsizeHashValueType_4::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__hash(
                                    (*(UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__ptr(
                            UniquePtrUsizeHashValueTypeI8::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>,
                        );
                    }
                } else {
                    (*(UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrUsizeHashValueTypeI8::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>;
                }
                nd = UniquePtrUsizeHashValueTypeI8::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>;
                // increment size
                let p = __hash_table::<
                    HashValueTypeI8,
                    UnorderedMapHasherI8Array,
                    UnorderedMapEqualI8Array,
                    PairUsizeConstI8,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairUsizeHashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureUsizeHashValueTypeI8 {
    #[inline]
    pub unsafe fn call_usize_pair(
        this: *const Self,
        __key: *const usize,
        __args2: *mut PairUsizeConstI8,
    ) -> PairUsizeHashValueType {
        let hash = (*__hash_table::<
            HashValueTypeI8,
            UnorderedMapHasherI8Array,
            UnorderedMapEqualI8Array,
            PairUsizeConstI8,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeI8,
            UnorderedMapHasherI8Array,
            UnorderedMapEqualI8Array,
            PairUsizeConstI8,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayUsizeHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__hash(nd) == hash
                            && (*__hash_table::<
                                HashValueTypeI8,
                                UnorderedMapHasherI8Array,
                                UnorderedMapEqualI8Array,
                                PairUsizeConstI8,
                            >::key_eq_mut((*this).this_))
                            .call_y(
                                *__hash_node::<HashValueTypeI8, PairUsizeConstI8>::__get_value(__hash_node_base::<
                                    *mut __hash_node<HashValueTypeI8, PairUsizeConstI8>,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrUsizeHashValueTypeI8,
                    h = __hash_table::<
                        HashValueTypeI8,
                        UnorderedMapHasherI8Array,
                        UnorderedMapEqualI8Array,
                        PairUsizeConstI8,
                    >::__construct_node_hash_pair_2((*this).this_, hash, __args2)
                );
                if (*__hash_table::<
                    HashValueTypeI8,
                    UnorderedMapHasherI8Array,
                    UnorderedMapEqualI8Array,
                    PairUsizeConstI8,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeI8,
                            UnorderedMapHasherI8Array,
                            UnorderedMapEqualI8Array,
                            PairUsizeConstI8,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeI8,
                        UnorderedMapHasherI8Array,
                        UnorderedMapEqualI8Array,
                        PairUsizeConstI8,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeI8,
                                    UnorderedMapHasherI8Array,
                                    UnorderedMapEqualI8Array,
                                    PairUsizeConstI8,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeI8,
                                        UnorderedMapHasherI8Array,
                                        UnorderedMapEqualI8Array,
                                        PairUsizeConstI8,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeI8,
                        UnorderedMapHasherI8Array,
                        UnorderedMapEqualI8Array,
                        PairUsizeConstI8,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayUsizeHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__ptr(
                        UniquePtrUsizeHashValueTypeI8::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayUsizeHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayUsizeHashValueType_4::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__hash(
                                    (*(UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::__ptr(
                            UniquePtrUsizeHashValueTypeI8::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>,
                        );
                    }
                } else {
                    (*(UniquePtrUsizeHashValueTypeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrUsizeHashValueTypeI8::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>;
                }
                nd = UniquePtrUsizeHashValueTypeI8::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>;
                // increment size
                let p = __hash_table::<
                    HashValueTypeI8,
                    UnorderedMapHasherI8Array,
                    UnorderedMapEqualI8Array,
                    PairUsizeConstI8,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairUsizeHashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureU32Usize {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
        __args2_2: *mut u32,
    ) -> pair<__hash_iterator<*mut HashNodeU32Usize>, bool> {
        let hash = (*HashTableU32ContextHash::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableU32ContextHash::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeU32Usize>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayUsizeHashValueType_8::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeU32Usize>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeU32Usize>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeU32Usize>::__hash(nd) == hash
                            && (*HashTableU32ContextHash::key_eq_mut((*this).this_)).call_y(
                                *HashNodeU32Usize::__get_value(__hash_node_base::<*mut HashNodeU32Usize>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>, h = HashTableU32ContextHash::__construct_node_hash_usize::<usize, u32, *mut usize, u32>((*this).this_, hash, *__args2, *__args2_2));
                if (*HashTableU32ContextHash::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableU32ContextHash::max_load_factor_mut((*this).this_)
                {
                    HashTableU32ContextHash::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableU32ContextHash::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableU32ContextHash::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableU32ContextHash::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayUsizeHashValueType_8::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeU32Usize>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeU32Usize>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeU32Usize>::__ptr(<unique_ptr_2<
                            HashNodeU32Usize,
                            __hash_node_destructor<allocator<HashNodeU32Usize>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeU32Usize>);
                    // fix up __bucket_list_
                    *UniquePtrArrayUsizeHashValueType_8::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeU32Usize>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayUsizeHashValueType_8::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeU32Usize>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeU32Usize,
                                        __hash_node_destructor<allocator<HashNodeU32Usize>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeU32Usize>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeU32Usize>::__ptr(<unique_ptr_2<
                            HashNodeU32Usize,
                            __hash_node_destructor<allocator<HashNodeU32Usize>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeU32Usize>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeU32Usize>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeU32Usize>;
                }
                nd = <unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeU32Usize>;
                // increment size
                let p = HashTableU32ContextHash::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeU32Usize>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureVoidUsize {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *const usize,
        __args2_2: *const *mut rt::c_void,
    ) -> pair<__hash_iterator<*mut HashNodeVoidUsize>, bool> {
        let hash = (*HashTableVoidUsize::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableVoidUsize::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeVoidUsize>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayUsizeHashValueType_12::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeVoidUsize>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeVoidUsize>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeVoidUsize>::__hash(nd) == hash
                            && (*HashTableVoidUsize::key_eq_mut((*this).this_)).call_y(
                                *HashNodeVoidUsize::__get_value(__hash_node_base::<*mut HashNodeVoidUsize>::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>, h = HashTableVoidUsize::__construct_node_hash_usize::<usize, *mut rt::c_void, *const usize, *const *mut rt::c_void>((*this).this_, hash, *__args2, *__args2_2));
                if (*HashTableVoidUsize::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableVoidUsize::max_load_factor_mut((*this).this_)
                {
                    HashTableVoidUsize::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableVoidUsize::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableVoidUsize::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableVoidUsize::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayUsizeHashValueType_12::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeVoidUsize>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidUsize>)).__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeVoidUsize>::__ptr(<unique_ptr_2<
                            HashNodeVoidUsize,
                            __hash_node_destructor<allocator<HashNodeVoidUsize>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeVoidUsize>);
                    // fix up __bucket_list_
                    *UniquePtrArrayUsizeHashValueType_12::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidUsize>)).__next.is_null() {
                        *UniquePtrArrayUsizeHashValueType_12::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeVoidUsize>::__hash((*(<unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidUsize>)).__next), bc)) = __hash_node_base::<*mut HashNodeVoidUsize>::__ptr(<unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidUsize>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidUsize>)).__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeVoidUsize>;
                }
                nd = <unique_ptr_2<HashNodeVoidUsize, __hash_node_destructor<allocator<HashNodeVoidUsize>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeVoidUsize>;
                // increment size
                let p = HashTableVoidUsize::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeVoidUsize>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureThreadId {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const ThreadId,
        __args2: *mut pair<ThreadId, *mut PerIsolateThreadData>,
    ) -> pair<__hash_iterator<*mut HashNodePerIsolateThreadData>, bool> {
        let hash = (*HashTablePerIsolateThreadData::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTablePerIsolateThreadData::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodePerIsolateThreadData>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayThreadId::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(nd) == hash
                            && (*HashTablePerIsolateThreadData::key_eq_mut((*this).this_)).call_y(
                                *HashNodePerIsolateThreadData::__get_value(__hash_node_base::<
                                    *mut HashNodePerIsolateThreadData,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodePerIsolateThreadData, __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>>, h = HashTablePerIsolateThreadData::__construct_node_hash_pair::<pair<ThreadId, *mut PerIsolateThreadData>>((*this).this_, hash, *__args2));
                if (*HashTablePerIsolateThreadData::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTablePerIsolateThreadData::max_load_factor_mut((*this).this_)
                {
                    HashTablePerIsolateThreadData::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTablePerIsolateThreadData::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTablePerIsolateThreadData::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTablePerIsolateThreadData::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayThreadId::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodePerIsolateThreadData>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodePerIsolateThreadData,
                        __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodePerIsolateThreadData>::__ptr(<unique_ptr_2<
                        HashNodePerIsolateThreadData,
                        __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>);
                    // fix up __bucket_list_
                    *UniquePtrArrayThreadId::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodePerIsolateThreadData,
                        __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayThreadId::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodePerIsolateThreadData,
                                        __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodePerIsolateThreadData>::__ptr(<unique_ptr_2<
                            HashNodePerIsolateThreadData,
                            __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodePerIsolateThreadData,
                        __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodePerIsolateThreadData,
                        __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>;
                }
                nd = <unique_ptr_2<
                    HashNodePerIsolateThreadData,
                    __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>;
                // increment size
                let p = HashTablePerIsolateThreadData::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodePerIsolateThreadData>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectUniquePtr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut BasePage,
        __args2: *mut *mut BasePage,
        __args2_2: *mut unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>,
    ) -> PairBasePageHashIterator {
        let hash = (*__hash_table::<
            HashValueTypeHeapObject,
            UnorderedMapHasherHeapObjectUnorderedSet,
            UnorderedMapEqualHeapObjectUnorderedSet,
            PairBasePageConst,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeHeapObject,
            UnorderedMapHasherHeapObjectUnorderedSet,
            UnorderedMapEqualHeapObjectUnorderedSet,
            PairBasePageConst,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            std::ptr::null_mut::<__hash_node_base<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayBasePage::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null() && (__hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__hash(nd) == hash || __constrain_hash_2(__hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__hash(nd), bc) == chash) {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__hash(nd) == hash && (*__hash_table::<HashValueTypeHeapObject, UnorderedMapHasherHeapObjectUnorderedSet, UnorderedMapEqualHeapObjectUnorderedSet, PairBasePageConst>::key_eq_mut((*this).this_)).call_y(*__hash_node::<HashValueTypeHeapObject, PairBasePageConst>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrBasePageHashValueType,
                    h = __hash_table::<
                        HashValueTypeHeapObject,
                        UnorderedMapHasherHeapObjectUnorderedSet,
                        UnorderedMapEqualHeapObjectUnorderedSet,
                        PairBasePageConst,
                    >::__construct_node_hash_usize_move::<*mut BasePage>(
                        (*this).this_, hash, __args2, __args2_2
                    )
                );
                if (*__hash_table::<
                    HashValueTypeHeapObject,
                    UnorderedMapHasherHeapObjectUnorderedSet,
                    UnorderedMapEqualHeapObjectUnorderedSet,
                    PairBasePageConst,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeHeapObject,
                            UnorderedMapHasherHeapObjectUnorderedSet,
                            UnorderedMapEqualHeapObjectUnorderedSet,
                            PairBasePageConst,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeHeapObject,
                        UnorderedMapHasherHeapObjectUnorderedSet,
                        UnorderedMapEqualHeapObjectUnorderedSet,
                        PairBasePageConst,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeHeapObject,
                                    UnorderedMapHasherHeapObjectUnorderedSet,
                                    UnorderedMapEqualHeapObjectUnorderedSet,
                                    PairBasePageConst,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeHeapObject,
                                        UnorderedMapHasherHeapObjectUnorderedSet,
                                        UnorderedMapEqualHeapObjectUnorderedSet,
                                        PairBasePageConst,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeHeapObject,
                        UnorderedMapHasherHeapObjectUnorderedSet,
                        UnorderedMapEqualHeapObjectUnorderedSet,
                        PairBasePageConst,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayBasePage::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrBasePageHashValueType::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__ptr(
                            UniquePtrBasePageHashValueType::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>,
                        );
                    // fix up __bucket_list_
                    *UniquePtrArrayBasePage::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrBasePageHashValueType::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayBasePage::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__hash((*(UniquePtrBasePageHashValueType::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>)).__next), bc)) = __hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__ptr(UniquePtrBasePageHashValueType::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>);
                    }
                } else {
                    (*(UniquePtrBasePageHashValueType::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrBasePageHashValueType::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>;
                }
                nd = UniquePtrBasePageHashValueType::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>;
                // increment size
                let p = __hash_table::<
                    HashValueTypeHeapObject,
                    UnorderedMapHasherHeapObjectUnorderedSet,
                    UnorderedMapEqualHeapObjectUnorderedSet,
                    PairBasePageConst,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairBasePageHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureCallProbability {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Builtin,
        __args2: *const Builtin,
        __args2_2: *mut CallProbability,
    ) -> pair<__hash_iterator<*mut HashNodeCallProbability>, bool> {
        let hash = (*HashTableCallProbability::hash_function_mut((*this).this_)).call_x_builtin(*__key);
        let mut bc = HashTableCallProbability::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeCallProbability>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayBuiltin_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeCallProbability>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeCallProbability>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeCallProbability>::__hash(nd) == hash
                            && (*HashTableCallProbability::key_eq_mut((*this).this_)).call_y(
                                *HashNodeCallProbability::__get_value(
                                    __hash_node_base::<*mut HashNodeCallProbability>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeCallProbability, __hash_node_destructor<allocator<HashNodeCallProbability>>>, h = HashTableCallProbability::__construct_node_hash_usize::<Builtin, CallProbability, *const Builtin, *mut CallProbability>((*this).this_, hash, *__args2, *__args2_2));
                if (*HashTableCallProbability::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableCallProbability::max_load_factor_mut((*this).this_)
                {
                    HashTableCallProbability::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableCallProbability::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableCallProbability::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableCallProbability::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayBuiltin_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn =
                        __hash_node_base::<*mut HashNodeCallProbability>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeCallProbability, __hash_node_destructor<allocator<HashNodeCallProbability>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeCallProbability>)).__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeCallProbability>::__ptr(<unique_ptr_2<
                        HashNodeCallProbability,
                        __hash_node_destructor<allocator<HashNodeCallProbability>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeCallProbability>);
                    // fix up __bucket_list_
                    *UniquePtrArrayBuiltin_4::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeCallProbability,
                        __hash_node_destructor<allocator<HashNodeCallProbability>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeCallProbability>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayBuiltin_4::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeCallProbability>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeCallProbability,
                                        __hash_node_destructor<allocator<HashNodeCallProbability>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeCallProbability>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeCallProbability>::__ptr(<unique_ptr_2<
                            HashNodeCallProbability,
                            __hash_node_destructor<allocator<HashNodeCallProbability>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeCallProbability>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeCallProbability, __hash_node_destructor<allocator<HashNodeCallProbability>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeCallProbability>)).__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeCallProbability,
                        __hash_node_destructor<allocator<HashNodeCallProbability>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeCallProbability>;
                }
                nd = <unique_ptr_2<HashNodeCallProbability, __hash_node_destructor<allocator<HashNodeCallProbability>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeCallProbability>;
                // increment size
                let p = HashTableCallProbability::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeCallProbability>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCodeEntryAndPosition {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const CodeEntryAndPosition,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1_2<*mut CodeEntryAndPosition>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeProfileNode>, bool> {
        let hash = (*HashTableProfileNode::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableProfileNode::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeProfileNode>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayCodeEntryAndPosition::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeProfileNode>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeProfileNode>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeProfileNode>::__hash(nd) == hash
                            && (*HashTableProfileNode::key_eq_mut((*this).this_)).call_y(
                                HashNodeProfileNode::__get_value(
                                    __hash_node_base::<*mut HashNodeProfileNode>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>, h = HashTableProfileNode::__construct_node_hash_tuple_tuple::<tuple_1_2<*mut CodeEntryAndPosition>, ()>((*this).this_, hash, *__args2, *__args2_2, *__args2_3));
                if (*HashTableProfileNode::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableProfileNode::max_load_factor_mut((*this).this_)
                {
                    HashTableProfileNode::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableProfileNode::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableProfileNode::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableProfileNode::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayCodeEntryAndPosition::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeProfileNode>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeProfileNode>)).__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeProfileNode>::__ptr(<unique_ptr_2<
                            HashNodeProfileNode,
                            __hash_node_destructor<allocator<HashNodeProfileNode>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeProfileNode>);
                    // fix up __bucket_list_
                    *UniquePtrArrayCodeEntryAndPosition::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeProfileNode>)).__next.is_null() {
                        *UniquePtrArrayCodeEntryAndPosition::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeProfileNode>::__hash((*(<unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeProfileNode>)).__next), bc)) = __hash_node_base::<*mut HashNodeProfileNode>::__ptr(<unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeProfileNode>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeProfileNode>)).__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeProfileNode,
                        __hash_node_destructor<allocator<HashNodeProfileNode>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeProfileNode>;
                }
                nd =
                    <unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>>::release(
                        &raw mut h,
                    ) as *mut __hash_node_base<*mut HashNodeProfileNode>;
                // increment size
                let p = HashTableProfileNode::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeProfileNode>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTuple {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Handle<HeapObject>,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const Handle<HeapObject>>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeUsizeHeapObject>, bool> {
        let hash = (*HashTableUsizeHeapObject::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableUsizeHeapObject::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizeHeapObject>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayHeapObjectHandle::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUsizeHeapObject>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizeHeapObject>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUsizeHeapObject>::__hash(nd) == hash
                            && (*HashTableUsizeHeapObject::key_eq_mut((*this).this_)).call_y(
                                *HashNodeUsizeHeapObject::__get_value(
                                    __hash_node_base::<*mut HashNodeUsizeHeapObject>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>>, h = HashTableUsizeHeapObject::__construct_node_hash_tuple_tuple::<tuple_1<*const Handle<HeapObject>>, ()>((*this).this_, hash, *__args2, *__args2_2, *__args2_3));
                if (*HashTableUsizeHeapObject::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizeHeapObject::max_load_factor_mut((*this).this_)
                {
                    HashTableUsizeHeapObject::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableUsizeHeapObject::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizeHeapObject::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizeHeapObject::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayHeapObjectHandle::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn =
                        __hash_node_base::<*mut HashNodeUsizeHeapObject>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeHeapObject>)).__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeUsizeHeapObject>::__ptr(<unique_ptr_2<
                        HashNodeUsizeHeapObject,
                        __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeUsizeHeapObject>);
                    // fix up __bucket_list_
                    *UniquePtrArrayHeapObjectHandle::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeUsizeHeapObject,
                        __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeHeapObject>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayHeapObjectHandle::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeUsizeHeapObject>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeUsizeHeapObject,
                                        __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeUsizeHeapObject>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeUsizeHeapObject>::__ptr(<unique_ptr_2<
                            HashNodeUsizeHeapObject,
                            __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeUsizeHeapObject>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeHeapObject>)).__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeUsizeHeapObject,
                        __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeHeapObject>;
                }
                nd = <unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeUsizeHeapObject>;
                // increment size
                let p = HashTableUsizeHeapObject::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeUsizeHeapObject>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureModuleHandle {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Handle<Module>,
        __args2: *mut pair<Handle<Module>, *mut UnorderedStringSet>,
    ) -> pair<__hash_iterator<*mut HashNodeUnorderedStringSet>, bool> {
        let hash = (*HashTableUnorderedStringSet::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableUnorderedStringSet::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUnorderedStringSet>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayModuleHandle::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUnorderedStringSet>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeUnorderedStringSet>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUnorderedStringSet>::__hash(nd) == hash
                            && (*HashTableUnorderedStringSet::key_eq_mut((*this).this_)).call_y(
                                *HashNodeUnorderedStringSet::__get_value(__hash_node_base::<
                                    *mut HashNodeUnorderedStringSet,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeUnorderedStringSet, __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>>, h = HashTableUnorderedStringSet::__construct_node_hash_move((*this).this_, hash, __args2));
                if (*HashTableUnorderedStringSet::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUnorderedStringSet::max_load_factor_mut((*this).this_)
                {
                    HashTableUnorderedStringSet::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableUnorderedStringSet::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUnorderedStringSet::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUnorderedStringSet::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayModuleHandle::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeUnorderedStringSet>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*<unique_ptr_2<
                        HashNodeUnorderedStringSet,
                        __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeUnorderedStringSet>::__ptr(<unique_ptr_2<
                        HashNodeUnorderedStringSet,
                        __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeUnorderedStringSet>);
                    // fix up __bucket_list_
                    *UniquePtrArrayModuleHandle::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeUnorderedStringSet,
                        __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayModuleHandle::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeUnorderedStringSet>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeUnorderedStringSet,
                                        __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeUnorderedStringSet>::__ptr(<unique_ptr_2<
                            HashNodeUnorderedStringSet,
                            __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeUnorderedStringSet>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeUnorderedStringSet,
                        __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeUnorderedStringSet,
                        __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUnorderedStringSet>;
                }
                nd = <unique_ptr_2<
                    HashNodeUnorderedStringSet,
                    __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeUnorderedStringSet>;
                // increment size
                let p = HashTableUnorderedStringSet::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeUnorderedStringSet>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStringHashValueType {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Handle<String>,
        __args2: *mut pair<Handle<String>, Handle<Cell>>,
    ) -> pair<__hash_iterator<*mut HashNodeObjectString>, bool> {
        let hash = (*HashTableObjectString::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableObjectString::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeObjectString>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayString::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeObjectString>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeObjectString>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeObjectString>::__hash(nd) == hash
                            && (*HashTableObjectString::key_eq_mut((*this).this_)).call_y(
                                *HashNodeObjectString::__get_value(
                                    __hash_node_base::<*mut HashNodeObjectString>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>, h = HashTableObjectString::__construct_node_hash_string((*this).this_, hash, __args2));
                if (*HashTableObjectString::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableObjectString::max_load_factor_mut((*this).this_)
                {
                    HashTableObjectString::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableObjectString::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableObjectString::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableObjectString::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayString::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeObjectString>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*<unique_ptr_2<
                        HashNodeObjectString,
                        __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeObjectString>::__ptr(<unique_ptr_2<
                        HashNodeObjectString,
                        __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeObjectString>);
                    // fix up __bucket_list_
                    *UniquePtrArrayString::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeObjectString,
                        __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayString::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeObjectString>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeObjectString,
                                        __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeObjectString>::__ptr(<unique_ptr_2<
                            HashNodeObjectString,
                            __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeObjectString>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeObjectString,
                        __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeObjectString,
                        __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeObjectString>;
                }
                nd = <unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeObjectString>;
                // increment size
                let p = HashTableObjectString::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeObjectString>::with_node(nd), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl HashTableEmplaceUniqueClosureMemoryChunkTuple {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut MemoryChunk,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const *mut MemoryChunk>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeUsizePair>, bool> {
        let hash = (*HashTableUsizePair::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableUsizePair::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizePair>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayMemoryChunkHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUsizePair>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizePair>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUsizePair>::__hash(nd) == hash
                            && (*HashTableUsizePair::key_eq_mut((*this).this_)).call_y_ptr(
                                HashNodeUsizePair::__get_value(__hash_node_base::<*mut HashNodeUsizePair>::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>, h = HashTableUsizePair::__construct_node_hash_2::<tuple_1<*const *mut MemoryChunk>, tuple_0, *const *mut MemoryChunk>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableUsizePair::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizePair::max_load_factor_mut((*this).this_)
                {
                    HashTableUsizePair::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableUsizePair::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizePair::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizePair::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayMemoryChunkHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeUsizePair>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizePair>)).__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeUsizePair>::__ptr(<unique_ptr_2<
                            HashNodeUsizePair,
                            __hash_node_destructor<allocator<HashNodeUsizePair>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeUsizePair>);
                    // fix up __bucket_list_
                    *UniquePtrArrayMemoryChunkHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(<unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizePair>)).__next.is_null() {
                        *UniquePtrArrayMemoryChunkHashValueType::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizePair>::__hash((*(<unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizePair>)).__next), bc)) = __hash_node_base::<*mut HashNodeUsizePair>::__ptr(<unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizePair>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizePair>)).__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeUsizePair>;
                }
                nd = <unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeUsizePair>;
                // increment size
                let p = HashTableUsizePair::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeUsizePair>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureMutablePageMove {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut MutablePage,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1_2<*mut *mut MutablePage>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeIsize>, bool> {
        let hash = (*HashTableIsizeMutablePage::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableIsizeMutablePage::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeIsize>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayMutablePage::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeIsize>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeIsize>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeIsize>::__hash(nd) == hash
                            && (*HashTableIsizeMutablePage::key_eq_mut((*this).this_)).call_y(
                                *HashNodeIsize::__get_value(__hash_node_base::<*mut HashNodeIsize>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>, h = HashTableIsizeMutablePage::__construct_node_hash_tuple_tuple::<tuple_1_2<*mut *mut MutablePage>, ()>((*this).this_, hash, *__args2, *__args2_2, *__args2_3));
                if (*HashTableIsizeMutablePage::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableIsizeMutablePage::max_load_factor_mut((*this).this_)
                {
                    HashTableIsizeMutablePage::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableIsizeMutablePage::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableIsizeMutablePage::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableIsizeMutablePage::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayMutablePage::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeIsize>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeIsize>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeIsize>::__ptr(<unique_ptr_2<
                            HashNodeIsize,
                            __hash_node_destructor<allocator<HashNodeIsize>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeIsize>);
                    // fix up __bucket_list_
                    *UniquePtrArrayMutablePage::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeIsize>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayMutablePage::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeIsize>::__hash((*(<unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeIsize>)).__next), bc)) = __hash_node_base::<*mut HashNodeIsize>::__ptr(<unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeIsize>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeIsize>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::get(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeIsize>;
                }
                nd = <unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeIsize>;
                // increment size
                let p = HashTableIsizeMutablePage::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeIsize>::with_node(nd), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl HashTableEmplaceUniqueClosureMutablePageTuple {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut MutablePage,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const *mut MutablePage>,
        __args2_3: *mut tuple_0,
    ) -> PairMutablePageHashValueType {
        let hash = (*__hash_table::<
            HashValueTypeTypedSlots,
            UnorderedMapHasherTypedSlots,
            UnorderedMapEqualTypedSlots,
            PairMutablePage,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeTypedSlots,
            UnorderedMapHasherTypedSlots,
            UnorderedMapEqualTypedSlots,
            PairMutablePage,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            std::ptr::null_mut::<__hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayMutablePage_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__hash(
                                    nd,
                                ),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__hash(nd) == hash && (*__hash_table::<HashValueTypeTypedSlots, UnorderedMapHasherTypedSlots, UnorderedMapEqualTypedSlots, PairMutablePage>::key_eq_mut((*this).this_)).call_y(*__hash_node::<HashValueTypeTypedSlots, PairMutablePage>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrMutablePage,
                    h = __hash_table::<
                        HashValueTypeTypedSlots,
                        UnorderedMapHasherTypedSlots,
                        UnorderedMapEqualTypedSlots,
                        PairMutablePage,
                    >::__construct_node_hash_2::<tuple_1<*const *mut MutablePage>, tuple_0, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    HashValueTypeTypedSlots,
                    UnorderedMapHasherTypedSlots,
                    UnorderedMapEqualTypedSlots,
                    PairMutablePage,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeTypedSlots,
                            UnorderedMapHasherTypedSlots,
                            UnorderedMapEqualTypedSlots,
                            PairMutablePage,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeTypedSlots,
                        UnorderedMapHasherTypedSlots,
                        UnorderedMapEqualTypedSlots,
                        PairMutablePage,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeTypedSlots,
                                    UnorderedMapHasherTypedSlots,
                                    UnorderedMapEqualTypedSlots,
                                    PairMutablePage,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeTypedSlots,
                                        UnorderedMapHasherTypedSlots,
                                        UnorderedMapEqualTypedSlots,
                                        PairMutablePage,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeTypedSlots,
                        UnorderedMapHasherTypedSlots,
                        UnorderedMapEqualTypedSlots,
                        PairMutablePage,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayMutablePage_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrMutablePage::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__ptr(
                            UniquePtrMutablePage::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>,
                        );
                    // fix up __bucket_list_
                    *UniquePtrArrayMutablePage_2::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrMutablePage::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayMutablePage_2::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__hash(
                                    (*(UniquePtrMutablePage::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::__ptr(
                            UniquePtrMutablePage::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>,
                        );
                    }
                } else {
                    (*(UniquePtrMutablePage::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrMutablePage::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>;
                }
                nd = UniquePtrMutablePage::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>;
                // increment size
                let p = __hash_table::<
                    HashValueTypeTypedSlots,
                    UnorderedMapHasherTypedSlots,
                    UnorderedMapEqualTypedSlots,
                    PairMutablePage,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairMutablePageHashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureModuleTypeIndex {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const FunctionSig,
        __args2: *const FunctionSig,
        __args2_2: *mut ModuleTypeIndex,
    ) -> pair<__hash_iterator<*mut HashNodeModuleTypeIndex>, bool> {
        let hash = (*HashTableModuleTypeIndex::hash_function_mut((*this).this_)).call_x_function_sig(__key);
        let mut bc = HashTableModuleTypeIndex::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeModuleTypeIndex>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayFunctionSig::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeModuleTypeIndex>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeModuleTypeIndex>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeModuleTypeIndex>::__hash(nd) == hash
                            && (*HashTableModuleTypeIndex::key_eq_mut((*this).this_)).call_y_pair_2(
                                HashNodeModuleTypeIndex::__get_value(
                                    __hash_node_base::<*mut HashNodeModuleTypeIndex>::__upcast(nd),
                                ),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>, h = HashTableModuleTypeIndex::__construct_node_hash_function_sig((*this).this_, hash, __args2, __args2_2));
                if (*HashTableModuleTypeIndex::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableModuleTypeIndex::max_load_factor_mut((*this).this_)
                {
                    HashTableModuleTypeIndex::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableModuleTypeIndex::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableModuleTypeIndex::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableModuleTypeIndex::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayFunctionSig::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn =
                        __hash_node_base::<*mut HashNodeModuleTypeIndex>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*<unique_ptr_2<
                        HashNodeModuleTypeIndex,
                        __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeModuleTypeIndex>::__ptr(<unique_ptr_2<
                        HashNodeModuleTypeIndex,
                        __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeModuleTypeIndex>);
                    // fix up __bucket_list_
                    *UniquePtrArrayFunctionSig::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeModuleTypeIndex,
                        __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayFunctionSig::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeModuleTypeIndex>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeModuleTypeIndex,
                                        __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeModuleTypeIndex>::__ptr(<unique_ptr_2<
                            HashNodeModuleTypeIndex,
                            __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeModuleTypeIndex>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeModuleTypeIndex,
                        __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeModuleTypeIndex,
                        __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeModuleTypeIndex>;
                }
                nd = <unique_ptr_2<
                    HashNodeModuleTypeIndex,
                    __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeModuleTypeIndex>;
                // increment size
                let p = HashTableModuleTypeIndex::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeModuleTypeIndex>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureEphemeronHashTable {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Tagged<EphemeronHashTable>,
        __args2: *mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
    ) -> pair<__hash_iterator<*mut HashNodeI32FlatHashSet>, bool> {
        let hash = (*HashTableI32FlatHashSet::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableI32FlatHashSet::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32FlatHashSet>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayEphemeronHashTable::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(nd) == hash
                            && (*HashTableI32FlatHashSet::key_eq_mut((*this).this_)).call_y(
                                HashNodeI32FlatHashSet::__get_value(
                                    __hash_node_base::<*mut HashNodeI32FlatHashSet>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>, h = HashTableI32FlatHashSet::__construct_node_hash_4::<*mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>, i32, true, Hash<i32>, equal_to<i32>>((*this).this_, hash, __args2));
                if (*HashTableI32FlatHashSet::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32FlatHashSet::max_load_factor_mut((*this).this_)
                {
                    HashTableI32FlatHashSet::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32FlatHashSet::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32FlatHashSet::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32FlatHashSet::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayEphemeronHashTable::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32FlatHashSet>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>)).__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32FlatHashSet>::__ptr(<unique_ptr_2<
                        HashNodeI32FlatHashSet,
                        __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>);
                    // fix up __bucket_list_
                    *UniquePtrArrayEphemeronHashTable::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeI32FlatHashSet,
                        __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayEphemeronHashTable::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeI32FlatHashSet,
                                        __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeI32FlatHashSet>::__ptr(<unique_ptr_2<
                            HashNodeI32FlatHashSet,
                            __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>)).__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeI32FlatHashSet,
                        __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>;
                }
                nd = <unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>;
                // increment size
                let p = HashTableI32FlatHashSet::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeI32FlatHashSet>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureI32FlatHashSet {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Tagged<EphemeronHashTable>,
        __args2: *mut Tagged<EphemeronHashTable>,
        __args2_2: *mut FlatHashSetI32Allocator,
    ) -> pair<__hash_iterator<*mut HashNodeI32FlatHashSet>, bool> {
        let hash = (*HashTableI32FlatHashSet::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableI32FlatHashSet::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32FlatHashSet>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayEphemeronHashTable::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(nd) == hash
                            && (*HashTableI32FlatHashSet::key_eq_mut((*this).this_)).call_y(
                                HashNodeI32FlatHashSet::__get_value(
                                    __hash_node_base::<*mut HashNodeI32FlatHashSet>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>, h = HashTableI32FlatHashSet::__construct_node_hash_usize_move::<Tagged<EphemeronHashTable>>((*this).this_, hash, __args2, __args2_2));
                if (*HashTableI32FlatHashSet::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32FlatHashSet::max_load_factor_mut((*this).this_)
                {
                    HashTableI32FlatHashSet::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32FlatHashSet::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32FlatHashSet::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32FlatHashSet::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayEphemeronHashTable::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32FlatHashSet>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>)).__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32FlatHashSet>::__ptr(<unique_ptr_2<
                        HashNodeI32FlatHashSet,
                        __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>);
                    // fix up __bucket_list_
                    *UniquePtrArrayEphemeronHashTable::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeI32FlatHashSet,
                        __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayEphemeronHashTable::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeI32FlatHashSet,
                                        __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeI32FlatHashSet>::__ptr(<unique_ptr_2<
                            HashNodeI32FlatHashSet,
                            __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>)).__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeI32FlatHashSet,
                        __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>;
                }
                nd = <unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>;
                // increment size
                let p = HashTableI32FlatHashSet::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeI32FlatHashSet>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectHashValueType {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const TaggedHeapObject,
        __args2: *mut pair<TaggedHeapObject, Tagged<Map>>,
    ) -> pair<__hash_iterator<*mut HashNodeMap>, bool> {
        let hash = (*HashTableMap::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableMap::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeMap>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayHeapObjectTagged_3::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeMap>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeMap>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeMap>::__hash(nd) == hash
                            && (*HashTableMap::key_eq_mut((*this).this_)).call_y(
                                *HashNodeMap::__get_value(__hash_node_base::<*mut HashNodeMap>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>, h = HashTableMap::__construct_node_hash((*this).this_, hash, *__args2));
                if (*HashTableMap::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableMap::max_load_factor_mut((*this).this_)
                {
                    HashTableMap::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableMap::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableMap::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableMap::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayHeapObjectTagged_3::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeMap>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeMap>)).__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeMap>::__ptr(<unique_ptr_2<
                        HashNodeMap,
                        __hash_node_destructor<allocator<HashNodeMap>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeMap>);
                    // fix up __bucket_list_
                    *UniquePtrArrayHeapObjectTagged_3::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::arrow(
                        &raw const h,
                    ) as *mut __hash_node_base<*mut HashNodeMap>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayHeapObjectTagged_3::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeMap>::__hash((*(<unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeMap>)).__next), bc)) = __hash_node_base::<*mut HashNodeMap>::__ptr(<unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeMap>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeMap>)).__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeMap>;
                }
                nd = <unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeMap>;
                // increment size
                let p = HashTableMap::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeMap>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureMap {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Tagged<Map>,
        __args2: *mut pair<Tagged<Map>, JSObjectFieldStats>,
    ) -> pair<__hash_iterator<*mut HashNodeJSObjectFieldStats>, bool> {
        let hash = (*HashTableJSObjectFieldStats::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableJSObjectFieldStats::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeJSObjectFieldStats>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayMap::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeJSObjectFieldStats>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeJSObjectFieldStats>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeJSObjectFieldStats>::__hash(nd) == hash
                            && (*HashTableJSObjectFieldStats::key_eq_mut((*this).this_)).call_y(
                                *HashNodeJSObjectFieldStats::__get_value(__hash_node_base::<
                                    *mut HashNodeJSObjectFieldStats,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeJSObjectFieldStats, __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>>, h = HashTableJSObjectFieldStats::__construct_node_hash_pair::<pair<Tagged<Map>, JSObjectFieldStats>>((*this).this_, hash, *__args2));
                if (*HashTableJSObjectFieldStats::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableJSObjectFieldStats::max_load_factor_mut((*this).this_)
                {
                    HashTableJSObjectFieldStats::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableJSObjectFieldStats::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableJSObjectFieldStats::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableJSObjectFieldStats::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayMap::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeJSObjectFieldStats>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeJSObjectFieldStats,
                        __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeJSObjectFieldStats>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeJSObjectFieldStats>::__ptr(<unique_ptr_2<
                        HashNodeJSObjectFieldStats,
                        __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeJSObjectFieldStats>);
                    // fix up __bucket_list_
                    *UniquePtrArrayMap::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeJSObjectFieldStats,
                        __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeJSObjectFieldStats>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayMap::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeJSObjectFieldStats>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeJSObjectFieldStats,
                                        __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeJSObjectFieldStats>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeJSObjectFieldStats>::__ptr(<unique_ptr_2<
                            HashNodeJSObjectFieldStats,
                            __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeJSObjectFieldStats>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeJSObjectFieldStats,
                        __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeJSObjectFieldStats>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeJSObjectFieldStats,
                        __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeJSObjectFieldStats>;
                }
                nd = <unique_ptr_2<
                    HashNodeJSObjectFieldStats,
                    __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeJSObjectFieldStats>;
                // increment size
                let p = HashTableJSObjectFieldStats::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeJSObjectFieldStats>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureFeedbackSource {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const FeedbackSource,
        __args2: *mut pair<FeedbackSource, *const ProcessedFeedback>,
    ) -> pair<__hash_iterator<*mut HashNodeProcessedFeedback>, bool> {
        let hash = (*HashTableProcessedFeedback::hash_function_mut((*this).this_)).call_x(__key);
        let mut bc = HashTableProcessedFeedback::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeProcessedFeedback>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayFeedbackSource::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(nd) == hash
                            && (*HashTableProcessedFeedback::key_eq_mut((*this).this_)).call_y(
                                HashNodeProcessedFeedback::__get_value(__hash_node_base::<
                                    *mut HashNodeProcessedFeedback,
                                >::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeProcessedFeedback, __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>>, h = HashTableProcessedFeedback::__construct_node_hash_2((*this).this_, hash, __args2));
                if (*HashTableProcessedFeedback::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableProcessedFeedback::max_load_factor_mut((*this).this_)
                {
                    HashTableProcessedFeedback::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableProcessedFeedback::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableProcessedFeedback::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableProcessedFeedback::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayFeedbackSource::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeProcessedFeedback>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*<unique_ptr_2<
                        HashNodeProcessedFeedback,
                        __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeProcessedFeedback>::__ptr(<unique_ptr_2<
                        HashNodeProcessedFeedback,
                        __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeProcessedFeedback>);
                    // fix up __bucket_list_
                    *UniquePtrArrayFeedbackSource::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeProcessedFeedback,
                        __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayFeedbackSource::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeProcessedFeedback,
                                        __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeProcessedFeedback>::__ptr(<unique_ptr_2<
                            HashNodeProcessedFeedback,
                            __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeProcessedFeedback>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeProcessedFeedback,
                        __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeProcessedFeedback,
                        __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeProcessedFeedback>;
                }
                nd = <unique_ptr_2<
                    HashNodeProcessedFeedback,
                    __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeProcessedFeedback>;
                // increment size
                let p = HashTableProcessedFeedback::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeProcessedFeedback>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureNodeVector {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut Node,
        __args2: *mut *mut Node,
        __args2_2: *mut NodeVector,
    ) -> pair<__hash_iterator<*mut HashNodeNodeVector>, bool> {
        let hash = (*HashTableNodeVector::hash_function_mut((*this).this_)).call_x_ptr::<Node>(*__key);
        let mut bc = HashTableNodeVector::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeVector>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayNodeHashValueType_3::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeNodeVector>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeVector>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeNodeVector>::__hash(nd) == hash
                            && (*HashTableNodeVector::key_eq_mut((*this).this_)).call_y_ptr(
                                HashNodeNodeVector::__get_value(__hash_node_base::<*mut HashNodeNodeVector>::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>, h = HashTableNodeVector::__construct_node_hash_ref((*this).this_, hash, __args2, __args2_2));
                if (*HashTableNodeVector::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodeVector::max_load_factor_mut((*this).this_)
                {
                    HashTableNodeVector::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodeVector::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNodeVector::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodeVector::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayNodeHashValueType_3::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeNodeVector>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*<unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>>::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeNodeVector>::__ptr(<unique_ptr_2<
                            HashNodeNodeVector,
                            __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeNodeVector>);
                    // fix up __bucket_list_
                    *UniquePtrArrayNodeHashValueType_3::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>>::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayNodeHashValueType_3::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeVector>::__hash((*<unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>>::arrow(&raw const h)).base.__next), bc)) = __hash_node_base::<*mut HashNodeNodeVector>::__ptr(<unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNodeVector>);
                    }
                } else {
                    (*<unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>>::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeNodeVector,
                        __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNodeVector>;
                }
                nd = <unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeNodeVector>;
                // increment size
                let p = HashTableNodeVector::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeNodeVector>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosurePropertyAccessTarget {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const PropertyAccessTarget,
        __args2: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
    ) -> pair<__hash_iterator<*mut HashNodePropertyAccessInfo>, bool> {
        let hash = (*HashTablePropertyAccessInfo::hash_function_mut((*this).this_)).call_x(__key);
        let mut bc = HashTablePropertyAccessInfo::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodePropertyAccessInfo>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayPropertyAccessTarget::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(nd) == hash
                            && (*HashTablePropertyAccessInfo::key_eq_mut((*this).this_)).call_y(
                                HashNodePropertyAccessInfo::__get_value(__hash_node_base::<
                                    *mut HashNodePropertyAccessInfo,
                                >::__upcast(nd)),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodePropertyAccessInfo, __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>>, h = HashTablePropertyAccessInfo::__construct_node_hash_pair((*this).this_, hash, __args2));
                if (*HashTablePropertyAccessInfo::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTablePropertyAccessInfo::max_load_factor_mut((*this).this_)
                {
                    HashTablePropertyAccessInfo::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTablePropertyAccessInfo::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTablePropertyAccessInfo::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTablePropertyAccessInfo::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayPropertyAccessTarget::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodePropertyAccessInfo>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*<unique_ptr_2<
                        HashNodePropertyAccessInfo,
                        __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodePropertyAccessInfo>::__ptr(<unique_ptr_2<
                        HashNodePropertyAccessInfo,
                        __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>);
                    // fix up __bucket_list_
                    *UniquePtrArrayPropertyAccessTarget::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<
                        HashNodePropertyAccessInfo,
                        __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayPropertyAccessTarget::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodePropertyAccessInfo,
                                        __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodePropertyAccessInfo>::__ptr(<unique_ptr_2<
                            HashNodePropertyAccessInfo,
                            __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodePropertyAccessInfo,
                        __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodePropertyAccessInfo,
                        __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>;
                }
                nd = <unique_ptr_2<
                    HashNodePropertyAccessInfo,
                    __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>;
                // increment size
                let p = HashTablePropertyAccessInfo::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodePropertyAccessInfo>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureRpoNumber {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const RpoNumber,
        __args2: *mut pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
    ) -> pair<__hash_iterator<*mut HashNodeGapJumpRecordRecord>, bool> {
        let hash = (*HashTableGapJumpRecordRecord::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableGapJumpRecordRecord::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeGapJumpRecordRecord>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayRpoNumber::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__hash(nd) == hash
                            && (*HashTableGapJumpRecordRecord::key_eq_mut((*this).this_)).call_y(
                                HashNodeGapJumpRecordRecord::__get_value(__hash_node_base::<
                                    *mut HashNodeGapJumpRecordRecord,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeGapJumpRecordRecord, __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>>, h = HashTableGapJumpRecordRecord::__construct_node_hash_pair((*this).this_, hash, __args2));
                if (*HashTableGapJumpRecordRecord::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableGapJumpRecordRecord::max_load_factor_mut((*this).this_)
                {
                    HashTableGapJumpRecordRecord::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableGapJumpRecordRecord::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableGapJumpRecordRecord::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableGapJumpRecordRecord::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayRpoNumber::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*<unique_ptr_2<
                        HashNodeGapJumpRecordRecord,
                        __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__ptr(<unique_ptr_2<
                        HashNodeGapJumpRecordRecord,
                        __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeGapJumpRecordRecord>);
                    // fix up __bucket_list_
                    *UniquePtrArrayRpoNumber::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeGapJumpRecordRecord,
                        __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayRpoNumber::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeGapJumpRecordRecord,
                                        __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__ptr(<unique_ptr_2<
                            HashNodeGapJumpRecordRecord,
                            __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeGapJumpRecordRecord>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeGapJumpRecordRecord,
                        __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeGapJumpRecordRecord,
                        __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeGapJumpRecordRecord>;
                }
                nd = <unique_ptr_2<
                    HashNodeGapJumpRecordRecord,
                    __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeGapJumpRecordRecord>;
                // increment size
                let p = HashTableGapJumpRecordRecord::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeGapJumpRecordRecord>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureOpIndexHashValueType {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *mut pair<OpIndex, BaseData>,
    ) -> pair<__hash_iterator<*mut HashNodeBaseData>, bool> {
        let hash = (*HashTableBaseData::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableBaseData::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeBaseData>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayOpIndexHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeBaseData>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeBaseData>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeBaseData>::__hash(nd) == hash
                            && (*HashTableBaseData::key_eq_mut((*this).this_)).call_y(
                                HashNodeBaseData::__get_value(__hash_node_base::<*mut HashNodeBaseData>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>, h = HashTableBaseData::__construct_node_hash_pair((*this).this_, hash, __args2));
                if (*HashTableBaseData::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableBaseData::max_load_factor_mut((*this).this_)
                {
                    HashTableBaseData::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableBaseData::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableBaseData::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableBaseData::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayOpIndexHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeBaseData>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*<unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeBaseData>::__ptr(<unique_ptr_2<
                            HashNodeBaseData,
                            __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeBaseData>);
                    // fix up __bucket_list_
                    *UniquePtrArrayOpIndexHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayOpIndexHashValueType_4::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeBaseData>::__hash((*<unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::arrow(&raw const h)).base.__next), bc)) = __hash_node_base::<*mut HashNodeBaseData>::__ptr(<unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeBaseData>);
                    }
                } else {
                    (*<unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeBaseData>;
                }
                nd = <unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeBaseData>;
                // increment size
                let p = HashTableBaseData::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeBaseData>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureWasmMemoryAddress {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const WasmMemoryAddress,
        __args2: *mut pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
    ) -> pair<__hash_iterator<*mut HashNodeOpIndexSnapshotTableKey>, bool> {
        let hash = (*HashTableOpIndexSnapshotTableKey::hash_function_mut((*this).this_)).call_x_2(__key);
        let mut bc = HashTableOpIndexSnapshotTableKey::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayWasmMemoryAddress::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(nd) == hash
                            && (*HashTableOpIndexSnapshotTableKey::key_eq_mut((*this).this_)).call_y(
                                HashNodeOpIndexSnapshotTableKey::__get_value(__hash_node_base::<
                                    *mut HashNodeOpIndexSnapshotTableKey,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeOpIndexSnapshotTableKey, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>>, h = HashTableOpIndexSnapshotTableKey::__construct_node_hash_2((*this).this_, hash, __args2));
                if (*HashTableOpIndexSnapshotTableKey::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableOpIndexSnapshotTableKey::max_load_factor_mut((*this).this_)
                {
                    HashTableOpIndexSnapshotTableKey::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableOpIndexSnapshotTableKey::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableOpIndexSnapshotTableKey::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableOpIndexSnapshotTableKey::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayWasmMemoryAddress::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*<unique_ptr_2<
                        HashNodeOpIndexSnapshotTableKey,
                        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__ptr(<unique_ptr_2<
                        HashNodeOpIndexSnapshotTableKey,
                        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>);
                    // fix up __bucket_list_
                    *UniquePtrArrayWasmMemoryAddress::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeOpIndexSnapshotTableKey,
                        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayWasmMemoryAddress::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeOpIndexSnapshotTableKey,
                                        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__ptr(<unique_ptr_2<
                            HashNodeOpIndexSnapshotTableKey,
                            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeOpIndexSnapshotTableKey,
                        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeOpIndexSnapshotTableKey,
                        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>;
                }
                nd = <unique_ptr_2<
                    HashNodeOpIndexSnapshotTableKey,
                    __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>;
                // increment size
                let p = HashTableOpIndexSnapshotTableKey::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeOpIndexSnapshotTableKey>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureInlinedAllocationHashValueType {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut InlinedAllocation,
        __args2: *mut pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>,
    ) -> pair<__hash_iterator<*mut HashNodeInlinedAllocation>, bool> {
        let hash = (*HashTableInlinedAllocationZoneUnorderedSet::hash_function_mut((*this).this_))
            .call_x_ptr::<InlinedAllocation>(*__key);
        let mut bc = HashTableInlinedAllocationZoneUnorderedSet::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeInlinedAllocation>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayInlinedAllocationHashValueType::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(nd) == hash
                            && (*HashTableInlinedAllocationZoneUnorderedSet::key_eq_mut((*this).this_)).call_y(
                                *HashNodeInlinedAllocation::__get_value(__hash_node_base::<
                                    *mut HashNodeInlinedAllocation,
                                >::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeInlinedAllocation, __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>>, h = HashTableInlinedAllocationZoneUnorderedSet::__construct_node_hash_move((*this).this_, hash, __args2));
                if (*HashTableInlinedAllocationZoneUnorderedSet::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableInlinedAllocationZoneUnorderedSet::max_load_factor_mut((*this).this_)
                {
                    HashTableInlinedAllocationZoneUnorderedSet::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableInlinedAllocationZoneUnorderedSet::size_mut((*this).this_)).wrapping_add(1)
                                    as f32
                                    / *HashTableInlinedAllocationZoneUnorderedSet::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableInlinedAllocationZoneUnorderedSet::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayInlinedAllocationHashValueType::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeInlinedAllocation>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*<unique_ptr_2<
                        HashNodeInlinedAllocation,
                        __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeInlinedAllocation>::__ptr(<unique_ptr_2<
                        HashNodeInlinedAllocation,
                        __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeInlinedAllocation>);
                    // fix up __bucket_list_
                    *UniquePtrArrayInlinedAllocationHashValueType::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*<unique_ptr_2<
                        HashNodeInlinedAllocation,
                        __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next
                    .is_null()
                    {
                        *UniquePtrArrayInlinedAllocationHashValueType::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(
                                    (*<unique_ptr_2<
                                        HashNodeInlinedAllocation,
                                        __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>,
                                    >>::arrow(&raw const h))
                                    .base
                                    .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeInlinedAllocation>::__ptr(<unique_ptr_2<
                            HashNodeInlinedAllocation,
                            __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeInlinedAllocation>);
                    }
                } else {
                    (*<unique_ptr_2<
                        HashNodeInlinedAllocation,
                        __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>,
                    >>::arrow(&raw const h))
                    .base
                    .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeInlinedAllocation,
                        __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeInlinedAllocation>;
                }
                nd = <unique_ptr_2<
                    HashNodeInlinedAllocation,
                    __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeInlinedAllocation>;
                // increment size
                let p = HashTableInlinedAllocationZoneUnorderedSet::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeInlinedAllocation>::with_node(nd), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl HashTableEmplaceUniqueClosureBytecode {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Bytecode,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const Bytecode>,
        __args2_3: *mut tuple_0,
    ) -> PairBytecodeHashValueType {
        let hash = (*__hash_table::<
            HashValueTypeBytecodeSequenceNode,
            UnorderedMapHasherBytecodeSequenceNode,
            UnorderedMapEqualBytecodeSequenceNode,
            PairBytecodeConst,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeBytecodeSequenceNode,
            UnorderedMapHasherBytecodeSequenceNode,
            UnorderedMapEqualBytecodeSequenceNode,
            PairBytecodeConst,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<
            __hash_node_base<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>,
        >();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayBytecode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while
                        !nd.is_null()
                            && (__hash_node_base::<
                                *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                            >::__hash(nd)
                                == hash
                                || __constrain_hash_2(
                                    __hash_node_base::<
                                        *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                                    >::__hash(nd),
                                    bc,
                                ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__hash(nd) == hash && (*__hash_table::<HashValueTypeBytecodeSequenceNode, UnorderedMapHasherBytecodeSequenceNode, UnorderedMapEqualBytecodeSequenceNode, PairBytecodeConst>::key_eq_mut((*this).this_)).call_y(*__hash_node::<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrBytecode,
                    h = __hash_table::<
                        HashValueTypeBytecodeSequenceNode,
                        UnorderedMapHasherBytecodeSequenceNode,
                        UnorderedMapEqualBytecodeSequenceNode,
                        PairBytecodeConst,
                    >::__construct_node_hash_2::<tuple_1<*const Bytecode>, tuple_0, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    HashValueTypeBytecodeSequenceNode,
                    UnorderedMapHasherBytecodeSequenceNode,
                    UnorderedMapEqualBytecodeSequenceNode,
                    PairBytecodeConst,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeBytecodeSequenceNode,
                            UnorderedMapHasherBytecodeSequenceNode,
                            UnorderedMapEqualBytecodeSequenceNode,
                            PairBytecodeConst,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeBytecodeSequenceNode,
                        UnorderedMapHasherBytecodeSequenceNode,
                        UnorderedMapEqualBytecodeSequenceNode,
                        PairBytecodeConst,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeBytecodeSequenceNode,
                                    UnorderedMapHasherBytecodeSequenceNode,
                                    UnorderedMapEqualBytecodeSequenceNode,
                                    PairBytecodeConst,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeBytecodeSequenceNode,
                                        UnorderedMapHasherBytecodeSequenceNode,
                                        UnorderedMapEqualBytecodeSequenceNode,
                                        PairBytecodeConst,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeBytecodeSequenceNode,
                        UnorderedMapHasherBytecodeSequenceNode,
                        UnorderedMapEqualBytecodeSequenceNode,
                        PairBytecodeConst,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayBytecode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrBytecode::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<
                        *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                    >::__ptr(UniquePtrBytecode::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                        >);
                    // fix up __bucket_list_
                    *UniquePtrArrayBytecode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrBytecode::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                        >))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayBytecode::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__hash((*(UniquePtrBytecode::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>)).__next), bc)) = __hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__ptr(UniquePtrBytecode::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>);
                    }
                } else {
                    (*(UniquePtrBytecode::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrBytecode::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                        >;
                }
                nd = UniquePtrBytecode::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>;
                // increment size
                let p = __hash_table::<
                    HashValueTypeBytecodeSequenceNode,
                    UnorderedMapHasherBytecodeSequenceNode,
                    UnorderedMapEqualBytecodeSequenceNode,
                    PairBytecodeConst,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairBytecodeHashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::with_node(nd),
            inserted,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl HashTableEmplaceUniqueClosureImportWrapperCacheKey {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const ImportWrapperCacheKey,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const ImportWrapperCacheKey>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>, bool> {
        let hash =
            (*HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::hash_function_mut((*this).this_)).call_x(__key);
        let mut bc = HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            std::ptr::null_mut::<__hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayImportWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__hash(
                                    nd,
                                ),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__hash(nd)
                            == hash
                            && (*HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::key_eq_mut((*this).this_))
                                .call_y_pair_2(
                                HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey::__get_value(__hash_node_base::<
                                    *mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                                >::__upcast(
                                    nd
                                )),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>>, h = HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::__construct_node_hash_2::<tuple_1<*const ImportWrapperCacheKey>, tuple_0, *const ImportWrapperCacheKey>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::size_mut((*this).this_)).wrapping_add(1)
                    as f32
                    > bc as f32
                        * *HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::max_load_factor_mut((*this).this_)
                {
                    HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::size_mut((*this).this_))
                                    .wrapping_add(1) as f32
                                    / *HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::max_load_factor_mut(
                                        (*this).this_,
                                    ),
                            ),
                        )),
                    );
                    bc = HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayImportWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__ptr(
                            <unique_ptr_2<
                                HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                                __hash_node_destructor<
                                    allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
                                >,
                            >>::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
                        );
                    // fix up __bucket_list_
                    *UniquePtrArrayImportWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayImportWrapperCacheKey::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                                        __hash_node_destructor<
                                            allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
                                        >,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__ptr(
                            <unique_ptr_2<
                                HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                                __hash_node_destructor<
                                    allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
                                >,
                            >>::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
                        );
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>;
                }
                nd = <unique_ptr_2<
                    HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                    __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>;
                // increment size
                let p = HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(
            __hash_iterator::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureNativeModuleHashValueType {
    #[inline]
    pub unsafe fn call_native_module(
        this: *const Self,
        __key: *const *mut NativeModule,
        __args2: *mut PairNativeModulePtr,
    ) -> PairNativeModuleHashIteratorHashValueType {
        let hash = (*__hash_table::<
            HashValueTypeNativeModuleInfo,
            UnorderedMapHasherNativeModuleInfo,
            UnorderedMapEqualNativeModuleInfo,
            PairNativeModulePtr,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            HashValueTypeNativeModuleInfo,
            UnorderedMapHasherNativeModuleInfo,
            UnorderedMapEqualNativeModuleInfo,
            PairNativeModulePtr,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<
            __hash_node_base<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>,
        >();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayNativeModuleHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null() && (__hash_node_base::<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>::__hash(nd) == hash || __constrain_hash_2(__hash_node_base::<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>::__hash(nd), bc) == chash) {
                        if __hash_node_base::<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>::__hash(nd) == hash && (*__hash_table::<HashValueTypeNativeModuleInfo, UnorderedMapHasherNativeModuleInfo, UnorderedMapEqualNativeModuleInfo, PairNativeModulePtr>::key_eq_mut((*this).this_)).call_y(*__hash_node::<HashValueTypeNativeModuleInfo, PairNativeModulePtr>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrNativeModuleHashValueTypeNativeModuleInfo,
                    h = __hash_table::<
                        HashValueTypeNativeModuleInfo,
                        UnorderedMapHasherNativeModuleInfo,
                        UnorderedMapEqualNativeModuleInfo,
                        PairNativeModulePtr,
                    >::__construct_node_hash_pair_2((*this).this_, hash, __args2)
                );
                if (*__hash_table::<
                    HashValueTypeNativeModuleInfo,
                    UnorderedMapHasherNativeModuleInfo,
                    UnorderedMapEqualNativeModuleInfo,
                    PairNativeModulePtr,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            HashValueTypeNativeModuleInfo,
                            UnorderedMapHasherNativeModuleInfo,
                            UnorderedMapEqualNativeModuleInfo,
                            PairNativeModulePtr,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        HashValueTypeNativeModuleInfo,
                        UnorderedMapHasherNativeModuleInfo,
                        UnorderedMapEqualNativeModuleInfo,
                        PairNativeModulePtr,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    HashValueTypeNativeModuleInfo,
                                    UnorderedMapHasherNativeModuleInfo,
                                    UnorderedMapEqualNativeModuleInfo,
                                    PairNativeModulePtr,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        HashValueTypeNativeModuleInfo,
                                        UnorderedMapHasherNativeModuleInfo,
                                        UnorderedMapEqualNativeModuleInfo,
                                        PairNativeModulePtr,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        HashValueTypeNativeModuleInfo,
                        UnorderedMapHasherNativeModuleInfo,
                        UnorderedMapEqualNativeModuleInfo,
                        PairNativeModulePtr,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayNativeModuleHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn =
                        __hash_node_base::<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>::__ptr(
                            &raw mut (*(*this).this_).__first_node,
                        );
                    (*(UniquePtrNativeModuleHashValueTypeNativeModuleInfo::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<
                        *mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>,
                    >::__ptr(
                        UniquePtrNativeModuleHashValueTypeNativeModuleInfo::get(
                        &raw const h,
                    )
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayNativeModuleHashValueType::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(UniquePtrNativeModuleHashValueTypeNativeModuleInfo::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayNativeModuleHashValueType::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>::__hash((*(UniquePtrNativeModuleHashValueTypeNativeModuleInfo::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>)).__next), bc)) = __hash_node_base::<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>::__ptr(UniquePtrNativeModuleHashValueTypeNativeModuleInfo::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>);
                    }
                } else {
                    (*(UniquePtrNativeModuleHashValueTypeNativeModuleInfo::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrNativeModuleHashValueTypeNativeModuleInfo::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>;
                }
                nd = UniquePtrNativeModuleHashValueTypeNativeModuleInfo::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>;
                // increment size
                let p = __hash_table::<
                    HashValueTypeNativeModuleInfo,
                    UnorderedMapHasherNativeModuleInfo,
                    UnorderedMapEqualNativeModuleInfo,
                    PairNativeModulePtr,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairNativeModuleHashIteratorHashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>::with_node(nd),
            inserted,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const StackEntryWrapperCacheKey,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const StackEntryWrapperCacheKey>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>, bool> {
        let hash = (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::hash_function_mut((*this).this_))
            .call_x(__key);
        let mut bc = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            std::ptr::null_mut::<__hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null() && (__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(nd) == hash || __constrain_hash_2(__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(nd), bc) == chash) {
                        if __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(nd) == hash && (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::key_eq_mut((*this).this_)).call_y(HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__get_value(__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>>, h = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__construct_node_hash_2::<tuple_1<*const StackEntryWrapperCacheKey>, tuple_0, *const StackEntryWrapperCacheKey>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::size_mut((*this).this_))
                    .wrapping_add(1) as f32
                    > bc as f32
                        * *HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::max_load_factor_mut(
                            (*this).this_,
                        )
                {
                    HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::size_mut((*this).this_))
                                    .wrapping_add(1) as f32
                                    / *HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::max_load_factor_mut(
                                        (*this).this_,
                                    ),
                            ),
                        )),
                    );
                    bc = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__ptr(
                            <unique_ptr_2<
                                HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                                __hash_node_destructor<
                                    allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>,
                                >,
                            >>::get(&raw const h)
                                as *mut __hash_node_base<
                                    *mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                                >,
                        );
                    // fix up __bucket_list_
                    *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(<unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash((*(<unique_ptr_2<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>)).__next), bc)) = __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__ptr(<unique_ptr_2<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>;
                }
                nd = <unique_ptr_2<
                    HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                    __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>;
                // increment size
                let p = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(
            __hash_iterator::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureStackFrame {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const CachedStackFrameKey,
        __args2: *mut CachedStackFrameKey,
        __args2_2: *mut shared_ptr<StackFrame>,
    ) -> pair<__hash_iterator<*mut HashNodeStackFrame>, bool> {
        let hash = (*HashTableStackFrame::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableStackFrame::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeStackFrame>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayCachedStackFrameKey::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeStackFrame>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeStackFrame>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeStackFrame>::__hash(nd) == hash
                            && (*HashTableStackFrame::key_eq_mut((*this).this_)).call_y(
                                HashNodeStackFrame::__get_value(__hash_node_base::<*mut HashNodeStackFrame>::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>, h = HashTableStackFrame::__construct_node_hash_usize_shared_ptr((*this).this_, hash, __args2, __args2_2));
                if (*HashTableStackFrame::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStackFrame::max_load_factor_mut((*this).this_)
                {
                    HashTableStackFrame::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableStackFrame::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStackFrame::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStackFrame::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayCachedStackFrameKey::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeStackFrame>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeStackFrame>)).__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeStackFrame>::__ptr(<unique_ptr_2<
                            HashNodeStackFrame,
                            __hash_node_destructor<allocator<HashNodeStackFrame>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeStackFrame>);
                    // fix up __bucket_list_
                    *UniquePtrArrayCachedStackFrameKey::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeStackFrame>)).__next.is_null() {
                        *UniquePtrArrayCachedStackFrameKey::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeStackFrame>::__hash((*(<unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeStackFrame>)).__next), bc)) = __hash_node_base::<*mut HashNodeStackFrame>::__ptr(<unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeStackFrame>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeStackFrame>)).__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeStackFrame>;
                }
                nd = <unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeStackFrame>;
                // increment size
                let p = HashTableStackFrame::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeStackFrame>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureBuiltinRef {
    #[inline]
    pub unsafe fn call_builtin_ref(
        this: *const Self,
        __key: *const Builtin,
        __args2: *mut Builtin,
    ) -> PairI32HashNodeHashIterator {
        let hash = (*(HashTableI32I32::hash_function_mut((*this).this_) as *const __hash_impl_2<Builtin>)).call(*__key);
        let mut bc = HashTableI32I32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<i32, i32>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(nd) == hash
                            && (*HashTableI32I32::key_eq_mut((*this).this_)).call(
                                *__hash_node::<i32, i32>::__get_value(
                                    __hash_node_base::<*mut __hash_node<i32, i32>>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashNode,
                    h = HashTableI32I32::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableI32I32::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32::max_load_factor_mut((*this).this_)
                {
                    HashTableI32I32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayI32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<i32, i32>>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<i32, i32>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut __hash_node<i32, i32>>::__ptr(UniquePtrI32HashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<i32, i32>>);
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrI32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<i32, i32>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashNode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<i32, i32>>::__hash(
                                    (*(UniquePtrI32HashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<i32, i32>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<i32, i32>>::__ptr(UniquePtrI32HashNode::get(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node<i32, i32>>);
                    }
                } else {
                    (*(UniquePtrI32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<i32, i32>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrI32HashNode::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<i32, i32>>;
                }
                nd = UniquePtrI32HashNode::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<i32, i32>>;
                // increment size
                let p = HashTableI32I32::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashNodeHashIterator::with_u1(__hash_iterator::<*mut __hash_node<i32, i32>>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCodeEntry {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut CodeEntry,
        __args2: *const *mut CodeEntry,
    ) -> PairCodeEntryHashIterator {
        let hash =
            (*<__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::hash_function_mut((*this).this_))
                .call(*__key);
        let mut bc = <__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayCodeEntry::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__hash(nd) == hash
                            && (*<__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::key_eq_mut(
                                (*this).this_,
                            ))
                            .call(
                                *__hash_node::<*mut CodeEntry, *mut CodeEntry>::__get_value(__hash_node_base::<
                                    *mut __hash_node<*mut CodeEntry, *mut CodeEntry>,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrCodeEntry,
                    h = <__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::__construct_node_hash(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*<__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::size_mut((*this).this_))
                    .wrapping_add(1) as f32
                    > bc as f32
                        * *<__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::max_load_factor_mut(
                            (*this).this_,
                        )
                {
                    <__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::__rehash_unique((*this).this_, 2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2((*<__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::size_mut((*this).this_)).wrapping_add(1) as f32 / *<__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::max_load_factor_mut((*this).this_)))));
                    bc = <__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayCodeEntry::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrCodeEntry::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__ptr(
                        UniquePtrCodeEntry::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayCodeEntry::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrCodeEntry::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayCodeEntry::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__hash(
                                    (*(UniquePtrCodeEntry::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__ptr(
                            UniquePtrCodeEntry::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>,
                        );
                    }
                } else {
                    (*(UniquePtrCodeEntry::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrCodeEntry::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>;
                }
                nd = UniquePtrCodeEntry::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>;
                // increment size
                let p = <__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>>::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairCodeEntryHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectHandle {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Handle<HeapObject>,
        __args2: *const Handle<HeapObject>,
    ) -> pair<HashIteratorHeapObject, bool> {
        let hash = (*HashTableHeapObjectHandle::hash_function_mut((*this).this_)).call(*__key);
        let mut bc = HashTableHeapObjectHandle::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseHeapObject>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::<
                    __bucket_list_deallocator<allocator<*mut HashNodeBaseHeapObject>>,
                    *mut HashNodeBaseHeapObject,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseHeapObject::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseHeapObject::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseHeapObject::__hash(nd) == hash
                            && (*HashTableHeapObjectHandle::key_eq_mut((*this).this_)).call(
                                *__hash_node::<Handle<HeapObject>, Handle<HeapObject>>::__get_value(
                                    HashNodeBaseHeapObject::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrHeapObjectHandle,
                    h = HashTableHeapObjectHandle::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableHeapObjectHandle::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableHeapObjectHandle::max_load_factor_mut((*this).this_)
                {
                    HashTableHeapObjectHandle::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableHeapObjectHandle::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableHeapObjectHandle::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableHeapObjectHandle::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::<
                    __bucket_list_deallocator<allocator<*mut HashNodeBaseHeapObject>>,
                    *mut HashNodeBaseHeapObject,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseHeapObject::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrHeapObjectHandle::arrow(&raw const h) as *mut HashNodeBaseHeapObject)).__next =
                        (*pn).__next;
                    (*pn).__next = HashNodeBaseHeapObject::__ptr(
                        UniquePtrHeapObjectHandle::get(&raw const h) as *mut HashNodeBaseHeapObject
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::<
                        __bucket_list_deallocator<allocator<*mut HashNodeBaseHeapObject>>,
                        *mut HashNodeBaseHeapObject,
                    >::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrHeapObjectHandle::arrow(&raw const h) as *mut HashNodeBaseHeapObject))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::<
                            __bucket_list_deallocator<allocator<*mut HashNodeBaseHeapObject>>,
                            *mut HashNodeBaseHeapObject,
                        >::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseHeapObject::__hash(
                                    (*(UniquePtrHeapObjectHandle::arrow(&raw const h) as *mut HashNodeBaseHeapObject))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseHeapObject::__ptr(
                            UniquePtrHeapObjectHandle::get(&raw const h) as *mut HashNodeBaseHeapObject
                        );
                    }
                } else {
                    (*(UniquePtrHeapObjectHandle::arrow(&raw const h) as *mut HashNodeBaseHeapObject)).__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectHandle::get(&raw const h) as *mut HashNodeBaseHeapObject;
                }
                nd = UniquePtrHeapObjectHandle::release(&raw mut h) as *mut HashNodeBaseHeapObject;
                // increment size
                let p = HashTableHeapObjectHandle::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorHeapObject::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStringHandleHash {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Handle<String>,
        __args2: *const Handle<String>,
    ) -> pair<HashIteratorString, bool> {
        let hash = (*HashTableStringHandleHash::hash_function_mut((*this).this_)).call(*__key);
        let mut bc = HashTableStringHandleHash::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseString>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::<
                    BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseString>>,
                    *mut HashNodeBaseString,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseString::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseString::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseString::__hash(nd) == hash
                            && (*HashTableStringHandleHash::key_eq_mut((*this).this_)).call(
                                *__hash_node::<Handle<String>, Handle<String>>::__get_value(
                                    HashNodeBaseString::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStringHandle,
                    h = HashTableStringHandleHash::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableStringHandleHash::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStringHandleHash::max_load_factor_mut((*this).this_)
                {
                    HashTableStringHandleHash::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableStringHandleHash::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStringHandleHash::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStringHandleHash::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::<
                    BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseString>>,
                    *mut HashNodeBaseString,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseString::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrStringHandle::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        HashNodeBaseString::__ptr(UniquePtrStringHandle::get(&raw const h) as *mut HashNodeBaseString);
                    // fix up __bucket_list_
                    *UniquePtrArray::<
                        BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseString>>,
                        *mut HashNodeBaseString,
                    >::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrStringHandle::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArray::<
                            BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseString>>,
                            *mut HashNodeBaseString,
                        >::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseString::__hash((*UniquePtrStringHandle::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = HashNodeBaseString::__ptr(
                            UniquePtrStringHandle::get(&raw const h) as *mut HashNodeBaseString
                        );
                    }
                } else {
                    (*UniquePtrStringHandle::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrStringHandle::get(&raw const h) as *mut HashNodeBaseString;
                }
                nd = UniquePtrStringHandle::release(&raw mut h) as *mut HashNodeBaseString;
                // increment size
                let p = HashTableStringHandleHash::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorString::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStringStringHandleHash {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Handle<String>,
        __args2: *const Handle<String>,
    ) -> pair<HashIteratorString, bool> {
        let hash = (*HashTableStringStringHandleHash::hash_function_mut((*this).this_))
            .call(DirectHandle::<String>::from_handle(*__key));
        let mut bc = HashTableStringStringHandleHash::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseString>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::<
                    BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseString>>,
                    *mut HashNodeBaseString,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseString::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseString::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseString::__hash(nd) == hash
                            && (*HashTableStringStringHandleHash::key_eq_mut((*this).this_)).call(
                                DirectHandle::<String>::from_handle(
                                    *__hash_node::<Handle<String>, Handle<String>>::__get_value(
                                        HashNodeBaseString::__upcast(nd),
                                    ),
                                ),
                                DirectHandle::<String>::from_handle(*__key),
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStringHandle,
                    h = HashTableStringStringHandleHash::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableStringStringHandleHash::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStringStringHandleHash::max_load_factor_mut((*this).this_)
                {
                    HashTableStringStringHandleHash::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableStringStringHandleHash::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStringStringHandleHash::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStringStringHandleHash::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::<
                    BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseString>>,
                    *mut HashNodeBaseString,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseString::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrStringHandle::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        HashNodeBaseString::__ptr(UniquePtrStringHandle::get(&raw const h) as *mut HashNodeBaseString);
                    // fix up __bucket_list_
                    *UniquePtrArray::<
                        BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseString>>,
                        *mut HashNodeBaseString,
                    >::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrStringHandle::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArray::<
                            BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseString>>,
                            *mut HashNodeBaseString,
                        >::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseString::__hash((*UniquePtrStringHandle::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = HashNodeBaseString::__ptr(
                            UniquePtrStringHandle::get(&raw const h) as *mut HashNodeBaseString
                        );
                    }
                } else {
                    (*UniquePtrStringHandle::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrStringHandle::get(&raw const h) as *mut HashNodeBaseString;
                }
                nd = UniquePtrStringHandle::release(&raw mut h) as *mut HashNodeBaseString;
                // increment size
                let p = HashTableStringStringHandleHash::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorString::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const TaggedHeapObject,
        __args2: *const TaggedHeapObject,
    ) -> PairHeapObjectHashIterator {
        let hash = (*<__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>>::hash_function_mut(
            (*this).this_,
        ))
        .call(TaggedObject::from_tagged_impl((*__key).base));
        let mut bc =
            <__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>>::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd) == hash
                            && (*<__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>>::key_eq_mut(
                                (*this).this_,
                            ))
                            .call(
                                *__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(__hash_node_base::<
                                    *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(UniquePtrHeapObjectTagged, h = <__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>>::__construct_node_hash((*this).this_, hash, *__args2));
                if (*<__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>>::size_mut((*this).this_)).wrapping_add(1) as f32 > bc as f32 * *<__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>>::max_load_factor_mut((*this).this_) {
                    <__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>>::__rehash_unique((*this).this_, 2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2((*<__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>>::size_mut((*this).this_)).wrapping_add(1) as f32 / *<__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>>::max_load_factor_mut((*this).this_)))));
                    bc = <__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>>::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__ptr(
                        UniquePtrHeapObjectTagged::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayHeapObject::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(
                                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__ptr(
                            UniquePtrHeapObjectTagged::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
                        );
                    }
                } else {
                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectTagged::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>;
                }
                nd = UniquePtrHeapObjectTagged::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>;
                // increment size
                let p =
                    <__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>>::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairHeapObjectHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const TaggedHeapObject,
        __args2: *const TaggedHeapObject,
    ) -> PairHeapObjectHashIterator {
        let hash = (*<__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::hash_function_mut((*this).this_))
            .call(TaggedObject::from_tagged_impl((*__key).base));
        let mut bc = <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd) == hash && (*<__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::key_eq_mut((*this).this_)).call(TaggedObject::from_tagged_impl((*__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(__hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__upcast(nd))).base), TaggedObject::from_tagged_impl((*__key).base)) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrHeapObjectTagged,
                    h = <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::__construct_node_hash(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*<__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::size_mut((*this).this_))
                    .wrapping_add(1) as f32
                    > bc as f32
                        * *<__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::max_load_factor_mut(
                            (*this).this_,
                        )
                {
                    <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::__rehash_unique(
                        (*this).this_,
                        2usize
                            .wrapping_mul(bc)
                            .wrapping_add(!__is_hash_power2_2(bc) as usize)
                            .max(rt::f32_to_usize(ceil_2(
                            (*<__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                / *<__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::max_load_factor_mut(
                                    (*this).this_,
                                ),
                        ))),
                    );
                    bc = <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__ptr(
                        UniquePtrHeapObjectTagged::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayHeapObject::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(
                                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__ptr(
                            UniquePtrHeapObjectTagged::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
                        );
                    }
                } else {
                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectTagged::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>;
                }
                nd = UniquePtrHeapObjectTagged::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>;
                // increment size
                let p = <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairHeapObjectHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTaggedRef {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const TaggedHeapObject,
        __args2: *mut TaggedHeapObject,
    ) -> PairHeapObjectHashIterator {
        let hash = (*<__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::hash_function_mut((*this).this_))
            .call(TaggedObject::from_tagged_impl((*__key).base));
        let mut bc = <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd) == hash && (*<__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::key_eq_mut((*this).this_)).call(TaggedObject::from_tagged_impl((*__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(__hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__upcast(nd))).base), TaggedObject::from_tagged_impl((*__key).base)) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrHeapObjectTagged,
                    h = <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::__construct_node_hash(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*<__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::size_mut((*this).this_))
                    .wrapping_add(1) as f32
                    > bc as f32
                        * *<__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::max_load_factor_mut(
                            (*this).this_,
                        )
                {
                    <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::__rehash_unique(
                        (*this).this_,
                        2usize
                            .wrapping_mul(bc)
                            .wrapping_add(!__is_hash_power2_2(bc) as usize)
                            .max(rt::f32_to_usize(ceil_2(
                            (*<__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                / *<__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::max_load_factor_mut(
                                    (*this).this_,
                                ),
                        ))),
                    );
                    bc = <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__ptr(
                        UniquePtrHeapObjectTagged::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayHeapObject::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(
                                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__ptr(
                            UniquePtrHeapObjectTagged::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>,
                        );
                    }
                } else {
                    (*(UniquePtrHeapObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectTagged::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>;
                }
                nd = UniquePtrHeapObjectTagged::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>;
                // increment size
                let p = <__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>>::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairHeapObjectHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureObject {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const TaggedObject,
        __args2: *mut TaggedObject,
    ) -> PairObjectHashIterator {
        let hash =
            (*<__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>>::hash_function_mut((*this).this_))
                .call(*__key);
        let mut bc = <__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>>::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__hash(nd) == hash
                            && (*<__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>>::key_eq_mut(
                                (*this).this_,
                            ))
                            .call(
                                *__hash_node::<TaggedObject, TaggedObject>::__get_value(__hash_node_base::<
                                    *mut __hash_node<TaggedObject, TaggedObject>,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrObjectTagged,
                    h = <__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>>::__construct_node_hash(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*<__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>>::size_mut((*this).this_))
                    .wrapping_add(1) as f32
                    > bc as f32
                        * *<__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>>::max_load_factor_mut(
                            (*this).this_,
                        )
                {
                    <__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>>::__rehash_unique((*this).this_, 2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2((*<__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>>::size_mut((*this).this_)).wrapping_add(1) as f32 / *<__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>>::max_load_factor_mut((*this).this_)))));
                    bc =
                        <__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>>::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__ptr(
                        UniquePtrObjectTagged::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayObject::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayObject::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__hash(
                                    (*(UniquePtrObjectTagged::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__ptr(
                            UniquePtrObjectTagged::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>,
                        );
                    }
                } else {
                    (*(UniquePtrObjectTagged::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrObjectTagged::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>;
                }
                nd = UniquePtrObjectTagged::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>;
                // increment size
                let p = <__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>>::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairObjectHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<TaggedObject, TaggedObject>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureSourceTextModule {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Tagged<SourceTextModule>,
        __args2: *const Tagged<SourceTextModule>,
    ) -> pair<HashIteratorSourceTextModule, bool> {
        let hash = (*HashTableSourceTextModule::hash_function_mut((*this).this_))
            .call(<Tagged<Module>>::from_tagged::<SourceTextModule>(*__key));
        let mut bc = HashTableSourceTextModule::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseSourceTextModule>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::<
                    BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseSourceTextModule>>,
                    *mut HashNodeBaseSourceTextModule,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseSourceTextModule::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseSourceTextModule::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseSourceTextModule::__hash(nd) == hash
                            && (*HashTableSourceTextModule::key_eq_mut((*this).this_)).call(
                                *__hash_node::<Tagged<SourceTextModule>, Tagged<SourceTextModule>>::__get_value(
                                    HashNodeBaseSourceTextModule::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrSourceTextModuleTagged,
                    h = HashTableSourceTextModule::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableSourceTextModule::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableSourceTextModule::max_load_factor_mut((*this).this_)
                {
                    HashTableSourceTextModule::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableSourceTextModule::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableSourceTextModule::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableSourceTextModule::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::<
                    BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseSourceTextModule>>,
                    *mut HashNodeBaseSourceTextModule,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseSourceTextModule::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrSourceTextModuleTagged::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseSourceTextModule::__ptr(UniquePtrSourceTextModuleTagged::get(
                        &raw const h,
                    )
                        as *mut HashNodeBaseSourceTextModule);
                    // fix up __bucket_list_
                    *UniquePtrArray::<
                        BucketListDeallocatorHashNodePtrHashNodeBasePtr<
                            ZoneAllocator<*mut HashNodeBaseSourceTextModule>,
                        >,
                        *mut HashNodeBaseSourceTextModule,
                    >::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrSourceTextModuleTagged::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArray::<
                            BucketListDeallocatorHashNodePtrHashNodeBasePtr<
                                ZoneAllocator<*mut HashNodeBaseSourceTextModule>,
                            >,
                            *mut HashNodeBaseSourceTextModule,
                        >::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseSourceTextModule::__hash(
                                    (*UniquePtrSourceTextModuleTagged::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseSourceTextModule::__ptr(
                            UniquePtrSourceTextModuleTagged::get(&raw const h) as *mut HashNodeBaseSourceTextModule
                        );
                    }
                } else {
                    (*UniquePtrSourceTextModuleTagged::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrSourceTextModuleTagged::get(&raw const h) as *mut HashNodeBaseSourceTextModule;
                }
                nd = UniquePtrSourceTextModuleTagged::release(&raw mut h) as *mut HashNodeBaseSourceTextModule;
                // increment size
                let p = HashTableSourceTextModule::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorSourceTextModule::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureNodeNodeHashCode {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut Node,
        __args2: *const *mut Node,
    ) -> PairNodeHashNodeHashIterator {
        let hash = (*HashTableZoneAllocator::<*mut Node, NodeHashCode, NodeEquals, *mut Node>::hash_function_mut(
            (*this).this_,
        ))
        .call(*__key);
        let mut bc =
            HashTableZoneAllocator::<*mut Node, NodeHashCode, NodeEquals, *mut Node>::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<*mut Node, *mut Node>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayNodeHashNodeZoneAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(nd) == hash
                            && (*HashTableZoneAllocator::<*mut Node, NodeHashCode, NodeEquals, *mut Node>::key_eq_mut(
                                (*this).this_,
                            ))
                            .call(
                                *__hash_node::<*mut Node, *mut Node>::__get_value(__hash_node_base::<
                                    *mut __hash_node<*mut Node, *mut Node>,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrNodeHashNodeZoneAllocator,
                    h = HashTableZoneAllocator::<*mut Node, NodeHashCode, NodeEquals, *mut Node>::__construct_node_hash(
                        (*this).this_,
                        hash,
                        __args2
                    )
                );
                if (*HashTableZoneAllocator::<*mut Node, NodeHashCode, NodeEquals, *mut Node>::size_mut((*this).this_))
                    .wrapping_add(1) as f32
                    > bc as f32
                        * *HashTableZoneAllocator::<*mut Node, NodeHashCode, NodeEquals, *mut Node>::max_load_factor_mut(
                            (*this).this_,
                        )
                {
                    HashTableZoneAllocator::<*mut Node, NodeHashCode, NodeEquals, *mut Node>::__rehash_unique((*this).this_, 2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2((*HashTableZoneAllocator::<*mut Node, NodeHashCode, NodeEquals, *mut Node>::size_mut((*this).this_)).wrapping_add(1) as f32 / *HashTableZoneAllocator::<*mut Node, NodeHashCode, NodeEquals, *mut Node>::max_load_factor_mut((*this).this_)))));
                    bc = HashTableZoneAllocator::<*mut Node, NodeHashCode, NodeEquals, *mut Node>::bucket_count(
                        (*this).this_,
                    );
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayNodeHashNodeZoneAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*UniquePtrNodeHashNodeZoneAllocator::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__ptr(
                        UniquePtrNodeHashNodeZoneAllocator::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<*mut Node, *mut Node>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayNodeHashNodeZoneAllocator::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*UniquePtrNodeHashNodeZoneAllocator::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayNodeHashNodeZoneAllocator::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(
                                    (*UniquePtrNodeHashNodeZoneAllocator::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__ptr(
                            UniquePtrNodeHashNodeZoneAllocator::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<*mut Node, *mut Node>>,
                        );
                    }
                } else {
                    (*UniquePtrNodeHashNodeZoneAllocator::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrNodeHashNodeZoneAllocator::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut Node, *mut Node>>;
                }
                nd = UniquePtrNodeHashNodeZoneAllocator::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<*mut Node, *mut Node>>;
                // increment size
                let p =
                    HashTableZoneAllocator::<*mut Node, NodeHashCode, NodeEquals, *mut Node>::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairNodeHashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<*mut Node, *mut Node>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureOpIndexZoneAllocator {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *const OpIndex,
    ) -> PairOpIndexHashNodeHashIterator {
        let hash = (*HashTableOpIndexOpIndexZoneAllocator::hash_function_mut((*this).this_)).call(*__key);
        let mut bc = HashTableOpIndexOpIndexZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<OpIndex, OpIndex>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayOpIndexHashNodeZoneAllocator::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(nd) == hash
                            && (*HashTableOpIndexOpIndexZoneAllocator::key_eq_mut((*this).this_)).call(
                                *__hash_node::<OpIndex, OpIndex>::__get_value(__hash_node_base::<
                                    *mut __hash_node<OpIndex, OpIndex>,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrOpIndexHashNodeZoneAllocator,
                    h = HashTableOpIndexOpIndexZoneAllocator::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableOpIndexOpIndexZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableOpIndexOpIndexZoneAllocator::max_load_factor_mut((*this).this_)
                {
                    HashTableOpIndexOpIndexZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableOpIndexOpIndexZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableOpIndexOpIndexZoneAllocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableOpIndexOpIndexZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayOpIndexHashNodeZoneAllocator::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*UniquePtrOpIndexHashNodeZoneAllocator::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__ptr(
                        UniquePtrOpIndexHashNodeZoneAllocator::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayOpIndexHashNodeZoneAllocator::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrOpIndexHashNodeZoneAllocator::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArrayOpIndexHashNodeZoneAllocator::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(
                                    (*UniquePtrOpIndexHashNodeZoneAllocator::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__ptr(
                            UniquePtrOpIndexHashNodeZoneAllocator::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>,
                        );
                    }
                } else {
                    (*UniquePtrOpIndexHashNodeZoneAllocator::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrOpIndexHashNodeZoneAllocator::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>;
                }
                nd = UniquePtrOpIndexHashNodeZoneAllocator::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>;
                // increment size
                let p = HashTableOpIndexOpIndexZoneAllocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairOpIndexHashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<OpIndex, OpIndex>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureString16 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const String16,
        __args2: *const String16,
    ) -> PairString16HashNodeHashIterator {
        let hash =
            (*<__hash_table<String16, HashString16, equal_to<String16>>>::hash_function_mut((*this).this_)).call(__key);
        let mut bc = <__hash_table<String16, HashString16, equal_to<String16>>>::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<String16, String16>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayString16HashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<String16, String16>>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<String16, String16>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<String16, String16>>::__hash(nd) == hash
                            && (*<__hash_table<String16, HashString16, equal_to<String16>>>::key_eq_mut((*this).this_))
                                .call_2(
                                    __hash_node::<String16, String16>::__get_value(__hash_node_base::<
                                        *mut __hash_node<String16, String16>,
                                    >::__upcast(
                                        nd
                                    )),
                                    __key,
                                )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrString16HashNode,
                    h = <__hash_table<String16, HashString16, equal_to<String16>>>::__construct_node_hash_4::<
                        *const String16,
                        (),
                        false,
                        (),
                        (),
                    >((*this).this_, hash, __args2)
                );
                if (*<__hash_table<String16, HashString16, equal_to<String16>>>::size_mut((*this).this_))
                    .wrapping_add(1) as f32
                    > bc as f32
                        * *<__hash_table<String16, HashString16, equal_to<String16>>>::max_load_factor_mut(
                            (*this).this_,
                        )
                {
                    <__hash_table<String16, HashString16, equal_to<String16>>>::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*<__hash_table<String16, HashString16, equal_to<String16>>>::size_mut((*this).this_))
                                    .wrapping_add(1) as f32
                                    / *<__hash_table<String16, HashString16, equal_to<String16>>>::max_load_factor_mut(
                                        (*this).this_,
                                    ),
                            ),
                        )),
                    );
                    bc = <__hash_table<String16, HashString16, equal_to<String16>>>::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayString16HashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<String16, String16>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrString16HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<String16, String16>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<String16, String16>>::__ptr(
                        UniquePtrString16HashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<String16, String16>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayString16HashNode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrString16HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<String16, String16>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayString16HashNode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<String16, String16>>::__hash(
                                    (*(UniquePtrString16HashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<String16, String16>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<String16, String16>>::__ptr(
                            UniquePtrString16HashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<String16, String16>>,
                        );
                    }
                } else {
                    (*(UniquePtrString16HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<String16, String16>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrString16HashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<String16, String16>>;
                }
                nd = UniquePtrString16HashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<String16, String16>>;
                // increment size
                let p = <__hash_table<String16, HashString16, equal_to<String16>>>::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairString16HashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<String16, String16>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableCpuProfiler {
    #[inline]
    pub unsafe fn __rehash_multi(this: *mut Self, __n: usize) { Self::__rehash::<false>(this, __n); }

    /// Prepare the container for an insertion of the value __cp_val with the hash
    /// __cp_hash. This does a lookup into the container to see if __cp_value is
    /// already present, and performs a rehash if necessary. Returns a pointer to the
    /// last occurrence of __cp_val in the map.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_multi_prepare(
        this: *mut Self,
        __cp_hash: usize,
        __cp_val: *mut pair<*mut isolate::Isolate, *mut CpuProfiler>,
    ) -> *mut __hash_node_base<*mut HashNodeCpuProfiler> {
        let mut bc = Self::bucket_count(this);
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_multi(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
            bc = Self::bucket_count(this);
        }
        let chash = __constrain_hash_2(__cp_hash, bc);
        let mut pn = *UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash);
        if !pn.is_null() {
            let mut found = false;
            while !(*pn).__next.is_null()
                && __constrain_hash_2(__hash_node_base::<*mut HashNodeCpuProfiler>::__hash((*pn).__next), bc) == chash
            {
                //      __found    key_eq()     action
                //      false       false       loop
                //      true        true        loop
                //      false       true        set __found to true
                //      true        false       break
                if found
                    != (__hash_node_base::<*mut HashNodeCpuProfiler>::__hash((*pn).__next) == __cp_hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeCpuProfiler::__get_value(__hash_node_base::<*mut HashNodeCpuProfiler>::__upcast(
                                (*pn).__next,
                            )),
                            *__cp_val,
                        ))
                {
                    if !found {
                        found = true;
                    } else {
                        break;
                    }
                }
                pn = (*pn).__next;
            }
        }
        pn
    }

    /// Insert the node __cp into the container after __pn (which is the last node in
    /// the bucket that compares equal to __cp). Rehashing, and checking for
    /// uniqueness has already been performed (in __node_insert_multi_prepare), so
    /// all we need to do is update the bucket and size(). Assumes that __cp->__hash
    /// is up-to-date.
    pub unsafe fn __node_insert_multi_perform(
        this: *mut Self,
        __cp: *mut HashNodeCpuProfiler,
        mut __pn: *mut __hash_node_base<*mut HashNodeCpuProfiler>,
    ) {
        let bc = Self::bucket_count(this);
        let chash = __constrain_hash_2((*__cp).__hash, bc);
        if __pn.is_null() {
            __pn = __hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(&raw mut (*this).__first_node);
            (*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next = (*__pn).__next;
            (*__pn).__next = __hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(
                __cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>,
            );
            // fix up __bucket_list_
            *UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash) = __pn;
            if !(*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next.is_null() {
                *UniquePtrArrayIsolateHashValueType_2::index(
                    &raw const (*this).__bucket_list,
                    __constrain_hash_2(
                        __hash_node_base::<*mut HashNodeCpuProfiler>::__hash(
                            (*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next,
                        ),
                        bc,
                    ),
                ) = __hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(
                    __cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>,
                );
            }
        } else {
            (*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next = (*__pn).__next;
            (*__pn).__next = __hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(
                __cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>,
            );
            if !(*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next.is_null() {
                let nhash = __constrain_hash_2(
                    __hash_node_base::<*mut HashNodeCpuProfiler>::__hash(
                        (*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next,
                    ),
                    bc,
                );
                if nhash != chash {
                    *UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, nhash) =
                        __hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(
                            __cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>,
                        );
                }
            }
        }
        let p = Self::size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn __node_insert_multi(
        this: *mut Self,
        __cp: *mut HashNodeCpuProfiler,
    ) -> __hash_iterator<*mut HashNodeCpuProfiler> {
        (*__cp).__hash = (*Self::hash_function_mut(this)).call(*HashNodeCpuProfiler::__get_value(__cp));
        let pn = Self::__node_insert_multi_prepare(
            this,
            __hash_node_base::<*mut HashNodeCpuProfiler>::__hash(
                __cp as *const __hash_node_base<*mut HashNodeCpuProfiler>,
            ),
            HashNodeCpuProfiler::__get_value(__cp),
        );
        Self::__node_insert_multi_perform(this, __cp, pn);
        __hash_iterator::with_node(__hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(
            __cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>,
        ))
    }

    pub unsafe fn __emplace_multi(
        this: *mut Self,
        __args: *mut isolate::Isolate,
        __args_2: *mut CpuProfiler,
    ) -> __hash_iterator<*mut HashNodeCpuProfiler> {
        rt::scoped!(unique_ptr_2<HashNodeCpuProfiler, __hash_node_destructor<allocator<HashNodeCpuProfiler>>>, h = Self::__construct_node_ref(this, __args, __args_2));
        let r = Self::__node_insert_multi(
            this,
            <unique_ptr_2<HashNodeCpuProfiler, __hash_node_destructor<allocator<HashNodeCpuProfiler>>>>::get(
                &raw const h,
            ),
        );
        <unique_ptr_2<HashNodeCpuProfiler, __hash_node_destructor<allocator<HashNodeCpuProfiler>>>>::release(
            &raw mut h,
        );
        r
    }

    pub unsafe fn __do_rehash_no_unique_keys(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc =
            __bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut HashNodeCpuProfiler>>>::__alloc_mut(
                UniquePtrArrayIsolateHashValueType_2::get_deleter_mut(&raw mut (*this).__bucket_list),
            );
        UniquePtrArrayIsolateHashValueType_2::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            if __bucket_count > 0 {
                allocator_traits::<allocator<*mut __hash_node_base<*mut HashNodeCpuProfiler>>>::allocate::<
                    *mut __hash_node_base<*mut HashNodeCpuProfiler>,
                >(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base<*mut HashNodeCpuProfiler>>()
            },
        );
        *__bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut HashNodeCpuProfiler>>>::size_mut(
            UniquePtrArrayIsolateHashValueType_2::get_deleter_mut(&raw mut (*this).__bucket_list),
        ) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, __i) =
                std::ptr::null_mut::<__hash_node_base<*mut HashNodeCpuProfiler>>();
        }
        let mut pp = __hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(&raw mut (*this).__first_node);
        let mut cp = (*pp).__next;
        if cp.is_null() {
            return;
        }
        let mut chash = __constrain_hash_2(__hash_node_base::<*mut HashNodeCpuProfiler>::__hash(cp), __bucket_count);
        *UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next;
        while !cp.is_null() {
            chash = __constrain_hash_2(__hash_node_base::<*mut HashNodeCpuProfiler>::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash)).is_null()
            {
                *UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let mut np = cp;
                while !(*np).__next.is_null()
                    && (*Self::key_eq_mut(this)).call(
                        *HashNodeCpuProfiler::__get_value(__hash_node_base::<*mut HashNodeCpuProfiler>::__upcast(cp)),
                        *HashNodeCpuProfiler::__get_value(__hash_node_base::<*mut HashNodeCpuProfiler>::__upcast(
                            (*np).__next,
                        )),
                    )
                {
                    np = (*np).__next;
                }
                (*pp).__next = (*np).__next;
                (*np).__next =
                    (**UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash)).__next;
                (**UniquePtrArrayIsolateHashValueType_2::index(&raw const (*this).__bucket_list, chash)).__next = cp;
            }
            cp = (*pp).__next;
        }
    }

    pub unsafe fn __equal_range_multi(
        this: *mut Self,
        __k: *const *mut isolate::Isolate,
    ) -> pair<__hash_iterator<*mut HashNodeCpuProfiler>, __hash_iterator<*mut HashNodeCpuProfiler>> {
        let i = Self::find_mut(this, __k);
        let mut j = i;
        if ne::<__hash_value_type<*mut isolate::Isolate, *mut CpuProfiler>, pair<*mut isolate::Isolate, *mut CpuProfiler>>(
            i,
            Self::end_mut(this),
        ) {
            let e = Self::end_mut(this);
            loop {
                __hash_iterator::<*mut HashNodeCpuProfiler>::inc(&raw mut j);
                if !(ne::<
                    __hash_value_type<*mut isolate::Isolate, *mut CpuProfiler>,
                    pair<*mut isolate::Isolate, *mut CpuProfiler>,
                >(j, e)
                    && (*Self::key_eq_mut(this)).call_y(*j.deref(), *__k))
                {
                    break;
                }
            }
        }
        pair::with_u1(i, j)
    }
}

impl HashTableI32Map {
    #[inline]
    pub unsafe fn __deallocate_node_i32(this: *mut Self, __nd: *mut HashNodeI32Map) {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::<allocator<HashNodeI32Map>>::destroy_i32_hash_value_type(
            *alloc_,
            HashNodeI32Map::__get_value(__nd),
        );
        __destroy_at::<HashNodeI32Map, (), (), 0>(__nd);
        allocator_traits::<allocator<HashNodeI32Map>>::deallocate::<HashNodeI32Map>(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_i32(this: *mut Self, mut __np: *mut __hash_node_base<*mut HashNodeI32Map>) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_i32(this, __hash_node_base::<*mut HashNodeI32Map>::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_i32_map(this: *mut Self) {
        Self::__deallocate_node_list_i32(this, (*this).__first_node.__next);
        UniquePtrArrayI32HashValueTypeAllocator_2::destroy_2(&raw mut (*this).__bucket_list);
    }
}

impl HashTableCallProbabilities {
    #[inline]
    pub unsafe fn __deallocate_node_builtin(this: *mut Self, __nd: *mut HashNodeCallProbabilities) {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::<allocator<HashNodeCallProbabilities>>::destroy_builtin(
            *alloc_,
            HashNodeCallProbabilities::__get_value(__nd),
        );
        __destroy_at::<HashNodeCallProbabilities, (), (), 0>(__nd);
        allocator_traits::<allocator<HashNodeCallProbabilities>>::deallocate::<HashNodeCallProbabilities>(
            alloc_, __nd, 1,
        );
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_builtin(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut HashNodeCallProbabilities>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_builtin(this, __hash_node_base::<*mut HashNodeCallProbabilities>::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_call_probabilities(this: *mut Self) {
        Self::__deallocate_node_list_builtin(this, (*this).__first_node.__next);
        UniquePtrArrayBuiltin_2::destroy_2(&raw mut (*this).__bucket_list);
    }
}

impl HashTableI32FlatHashSet {
    #[inline]
    pub unsafe fn __deallocate_node_ephemeron_hash_table(this: *mut Self, __nd: *mut HashNodeI32FlatHashSet) {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::<allocator<HashNodeI32FlatHashSet>>::destroy_ephemeron_hash_table(
            *alloc_,
            HashNodeI32FlatHashSet::__get_value(__nd),
        );
        __destroy_at::<HashNodeI32FlatHashSet, (), (), 0>(__nd);
        allocator_traits::<allocator<HashNodeI32FlatHashSet>>::deallocate::<HashNodeI32FlatHashSet>(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_ephemeron_hash_table(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut HashNodeI32FlatHashSet>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_ephemeron_hash_table(
                this,
                __hash_node_base::<*mut HashNodeI32FlatHashSet>::__upcast(__np),
            );
            __np = next;
        }
    }

    pub unsafe fn destroy_i32_flat_hash_set(this: *mut Self) {
        Self::__deallocate_node_list_ephemeron_hash_table(this, (*this).__first_node.__next);
        UniquePtrArrayEphemeronHashTable::destroy_2(&raw mut (*this).__bucket_list);
    }

    pub unsafe fn clear_ephemeron_hash_table(this: *mut Self) {
        if *Self::size_mut(this) > 0 {
            Self::__deallocate_node_list_ephemeron_hash_table(this, (*this).__first_node.__next);
            (*this).__first_node.__next = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32FlatHashSet>>();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrArrayEphemeronHashTable::index(&raw const (*this).__bucket_list, __i) =
                    std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32FlatHashSet>>();
            }
            *Self::size_mut(this) = 0;
        }
    }

    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
    ) -> *mut __hash_node_base<*mut HashNodeI32FlatHashSet> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayEphemeronHashTable::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodeI32FlatHashSet::__get_value(
                                __hash_node_base::<*mut HashNodeI32FlatHashSet>::__upcast(ndptr),
                            ),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32FlatHashSet>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeI32FlatHashSet,
    ) -> pair<__hash_iterator<*mut HashNodeI32FlatHashSet>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(HashNodeI32FlatHashSet::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeI32FlatHashSet>,
            ),
            HashNodeI32FlatHashSet::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeI32FlatHashSet>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeI32FlatHashSet>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeI32FlatHashSet>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const Tagged<EphemeronHashTable>,
    ) -> __hash_iterator<*mut HashNodeI32FlatHashSet> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayEphemeronHashTable::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeI32FlatHashSet>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            HashNodeI32FlatHashSet::__get_value(
                                __hash_node_base::<*mut HashNodeI32FlatHashSet>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
    ) -> unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::with_p_move(allocator_traits::<allocator<HashNodeI32FlatHashSet>>::allocate::<HashNodeI32FlatHashSet>(na, 1), __hash_node_destructor::<allocator<HashNodeI32FlatHashSet>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ref::<
            __hash_value_type<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
            pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
            *mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
            i32,
            true,
            Hash<i32>,
            equal_to<i32>,
        >(
            <unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*<unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call(HashNodeI32FlatHashSet::__get_value(<unique_ptr_2<
            HashNodeI32FlatHashSet,
            __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_i32_flat_hash_set(
        this: *mut Self,
        __args: *mut Tagged<EphemeronHashTable>,
        __args_2: *mut FlatHashSetI32Allocator,
    ) -> unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::with_p_move(allocator_traits::<allocator<HashNodeI32FlatHashSet>>::allocate::<HashNodeI32FlatHashSet>(na, 1), __hash_node_destructor::<allocator<HashNodeI32FlatHashSet>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            __hash_value_type<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
            Tagged<EphemeronHashTable>,
            FlatHashSetI32Allocator,
            allocator<HashNodeI32FlatHashSet>,
            Tagged<EphemeronHashTable>,
            *mut FlatHashSetI32Allocator,
            allocator<HashNodeI32FlatHashSet>,
            *mut Tagged<EphemeronHashTable>,
            FlatHashSetI32Allocator,
        >(
            <unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            *__args,
            __args_2,
        );
        (*<unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call(HashNodeI32FlatHashSet::__get_value(<unique_ptr_2<
            HashNodeI32FlatHashSet,
            __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl
    __hash_table<
        HashValueTypeWeakScriptHandle,
        UnorderedMapHasherWeakScriptHandle,
        UnorderedMapEqualWeakScriptHandle,
        PairNativeModuleConstWeakScriptHandle,
    >
{
    #[inline]
    pub unsafe fn __deallocate_node_native_module(
        this: *mut Self,
        __nd: *mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>,
    ) {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::<allocator<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>>::destroy_pair_4::<*mut NativeModule, WeakScriptHandle>(*alloc_, __hash_node::<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>::__get_value(__nd));
        __destroy_at::<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>, (), (), 0>(
            __nd,
        );
        allocator_traits::<allocator<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>>::deallocate::<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_native_module(
        this: *mut Self,
        mut __np: *mut __hash_node_base<
            *mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>,
        >,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_native_module(
                this,
                __hash_node_base::<
                    *mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>,
                >::__upcast(__np),
            );
            __np = next;
        }
    }

    pub unsafe fn destroy_weak_script_handle(this: *mut Self) {
        Self::__deallocate_node_list_native_module(this, (*this).__first_node.__next);
        UniquePtrArrayNativeModuleHashValueType_2::destroy_2(&raw mut (*this).__bucket_list);
    }
}

impl HashTableTraceStateObserver {
    #[inline]
    pub unsafe fn __assign_value_trace_state_observer(
        this: *mut Self,
        __lhs: *mut *mut TraceStateObserver,
        __rhs: *mut TraceStateObserver,
    ) {
        *__lhs = __rhs;
    }

    pub unsafe fn assign(this: *mut Self, __other: *const Self) -> *mut Self {
        if this as *const Self == __other {
            return this;
        }
        HashPtr::<*mut TraceStateObserver>::assign(Self::hash_function_mut(this), *Self::hash_function(__other));
        equal_to::<*mut TraceStateObserver>::assign(Self::key_eq_mut(this), *Self::key_eq(__other));
        *Self::max_load_factor_mut(this) = Self::max_load_factor(__other);
        if Self::size(__other) == 0 {
            Self::clear(this);
            return this;
        }
        let bucket_count = Self::bucket_count(__other);
        if bucket_count != Self::bucket_count(this) {
            let bucket_list_del = UniquePtrArrayTraceStateObserver::get_deleter_mut(&raw mut (*this).__bucket_list);
            UniquePtrArrayTraceStateObserver::reset_with_ptr(
                &raw mut (*this).__bucket_list,
                AllocatorTraitsTraceStateObserver::allocate::<
                    *mut __hash_node_base<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>,
                >(BucketListDeallocatorTraceStateObserver::__alloc_mut(bucket_list_del), bucket_count),
            );
            *BucketListDeallocatorTraceStateObserver::size_mut(bucket_list_del) = bucket_count;
        }
        fill_n_hash_node::<*mut TraceStateObserver, *mut TraceStateObserver>(
            UniquePtrArrayTraceStateObserver::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        if (*this).__first_node.__next.is_null() {
            Self::__copy_construct(this, (*__other).__first_node.__next);
            (*this).__size = Self::size(__other);
            return this;
        }
        let mut other_iter = (*__other).__first_node.__next;
        let mut own_iter =
            __hash_node_base::<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>::__ptr(
                &raw mut (*this).__first_node,
            );
        let next = __hash_node_base::<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>::__upcast(
            (*own_iter).__next,
        );
        Self::__assign_value_trace_state_observer(
            this,
            __hash_node::<*mut TraceStateObserver, *mut TraceStateObserver>::__get_value(next),
            *__hash_node::<*mut TraceStateObserver, *mut TraceStateObserver>::__get_value(__hash_node_base::<
                *mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>,
            >::__upcast(
                other_iter
            )),
        );
        (*next).__hash =
            __hash_node_base::<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>::__hash(other_iter);
        let mut current_chash = __constrain_hash_2(
            __hash_node_base::<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>::__hash(
                (*own_iter).__next,
            ),
            bucket_count,
        );
        *UniquePtrArrayTraceStateObserver::index(&raw const (*this).__bucket_list, current_chash) = own_iter;
        other_iter = (*other_iter).__next;
        own_iter = (*own_iter).__next;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !(*own_iter).__next.is_null() {
            let next_2 =
                __hash_node_base::<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>::__upcast(
                    (*own_iter).__next,
                );
            Self::__assign_value_trace_state_observer(
                this,
                __hash_node::<*mut TraceStateObserver, *mut TraceStateObserver>::__get_value(next_2),
                *__hash_node::<*mut TraceStateObserver, *mut TraceStateObserver>::__get_value(__hash_node_base::<
                    *mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>,
                >::__upcast(
                    other_iter
                )),
            );
            (*next_2).__hash =
                __hash_node_base::<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>::__hash(
                    other_iter,
                );
            let new_chash = __constrain_hash_2((*next_2).__hash, bucket_count);
            if new_chash != current_chash {
                *UniquePtrArrayTraceStateObserver::index(&raw const (*this).__bucket_list, new_chash) = own_iter;
                current_chash = new_chash;
            }
            other_iter = (*other_iter).__next;
            own_iter = (*own_iter).__next;
        }
        // At this point we either have consumed the whole incoming hash table, or we don't have any more nodes to reuse in
        // the destination. Either continue with constructing new nodes, or deallocate the left over nodes.
        if !(*own_iter).__next.is_null() {
            Self::__deallocate_node_list(this, (*own_iter).__next);
            (*own_iter).__next = std::ptr::null_mut::<
                __hash_node_base<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>,
            >();
        } else {
            Self::__copy_construct_with_own_iter(this, other_iter, own_iter, current_chash);
        }
        (*this).__size = Self::size(__other);
        this
    }
}

impl __hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals> {
    pub unsafe fn __move_assign(this: *mut Self, __u: *mut Self, p2: false_type) {
        Self::clear(this);
        UniquePtrArrayCodeEntry::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            UniquePtrArrayCodeEntry::release(&raw mut (*__u).__bucket_list),
        );
        *BucketListDeallocatorCodeEntry::size_mut(UniquePtrArrayCodeEntry::get_deleter_mut(
            &raw mut (*this).__bucket_list,
        )) = *BucketListDeallocatorCodeEntry::size_mut(UniquePtrArrayCodeEntry::get_deleter_mut(
            &raw mut (*__u).__bucket_list,
        ));
        *BucketListDeallocatorCodeEntry::size_mut(UniquePtrArrayCodeEntry::get_deleter_mut(
            &raw mut (*__u).__bucket_list,
        )) = 0;
        Self::__move_assign_alloc(this, __u);
        *Self::size_mut(this) = *Self::size_mut(__u);
        *Self::max_load_factor_mut(this) = *Self::max_load_factor_mut(__u);
        (*this).__first_node.__next = (*__u).__first_node.__next;
        if *Self::size_mut(this) > 0 {
            *UniquePtrArrayCodeEntry::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(
                    __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__hash(
                        (*this).__first_node.__next,
                    ),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__ptr(
                &raw mut (*this).__first_node,
            );
            (*__u).__first_node.__next =
                std::ptr::null_mut::<__hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>>();
            *Self::size_mut(__u) = 0;
        }
    }

    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut *mut CodeEntry,
    ) -> *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayCodeEntry::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__hash(ndptr) == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<*mut CodeEntry, *mut CodeEntry>::__get_value(__hash_node_base::<
                                *mut __hash_node<*mut CodeEntry, *mut CodeEntry>,
                            >::__upcast(
                                ndptr
                            )),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<*mut CodeEntry, *mut CodeEntry>,
    ) -> PairCodeEntryHashIterator {
        (*__nd).__hash =
            (*Self::hash_function_mut(this)).call(*__hash_node::<*mut CodeEntry, *mut CodeEntry>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>,
            ),
            __hash_node::<*mut CodeEntry, *mut CodeEntry>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>,
            );
            inserted = true;
        }
        PairCodeEntryHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const *mut CodeEntry,
    ) -> __hash_iterator<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayCodeEntry::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__hash(nd) == hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<*mut CodeEntry, *mut CodeEntry>::__get_value(__hash_node_base::<
                                *mut __hash_node<*mut CodeEntry, *mut CodeEntry>,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: *mut CodeEntry) -> UniquePtrCodeEntry {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrCodeEntry::with_p_move(
            allocator_traits::<allocator<__hash_node<*mut CodeEntry, *mut CodeEntry>>>::allocate::<
                __hash_node<*mut CodeEntry, *mut CodeEntry>,
            >(na, 1),
            __hash_node_destructor::<allocator<__hash_node<*mut CodeEntry, *mut CodeEntry>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            *mut CodeEntry,
            *mut CodeEntry,
            allocator<__hash_node<*mut CodeEntry, *mut CodeEntry>>,
            allocator<__hash_node<*mut CodeEntry, *mut CodeEntry>>,
        >(UniquePtrCodeEntry::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*UniquePtrCodeEntry::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrCodeEntry::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(*__hash_node::<*mut CodeEntry, *mut CodeEntry>::__get_value(
                UniquePtrCodeEntry::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableScript {
    pub unsafe fn clear_string16(this: *mut Self) {
        if *Self::size_mut(this) > 0 {
            Self::__deallocate_node_list_hash_value_type_3(this, (*this).__first_node.__next);
            (*this).__first_node.__next = std::ptr::null_mut::<__hash_node_base<*mut HashNodeScript>>();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrArrayString16HashValueType_2::index(&raw const (*this).__bucket_list, __i) =
                    std::ptr::null_mut::<__hash_node_base<*mut HashNodeScript>>();
            }
            *Self::size_mut(this) = 0;
        }
    }
}

impl
    HashTableZoneAllocator<
        *const CompilationDependency,
        CompilationDependencyHash,
        CompilationDependencyEqual,
        *const CompilationDependency,
    >
{
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut *const CompilationDependency,
    ) -> *mut __hash_node_base<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayCompilationDependency::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while
                    !ndptr.is_null()
                        && (__hash_node_base::<
                            *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                        >::__hash(ndptr)
                            == __hash
                            || __constrain_hash_2(
                                __hash_node_base::<
                                    *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                                >::__hash(ndptr),
                                bc,
                            ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>::__hash(ndptr) == __hash && CompilationDependencyEqual::call(Self::key_eq_mut(this), *__hash_node::<*const CompilationDependency, *const CompilationDependency>::__get_value(__hash_node_base::<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>::__upcast(ndptr)), *__value) {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<
            __hash_node_base<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>,
        >()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
    ) -> PairCompilationDependencyHashIterator {
        (*__nd).__hash = CompilationDependencyHash::call(
            Self::hash_function_mut(this),
            *__hash_node::<*const CompilationDependency, *const CompilationDependency>::__get_value(__nd),
        );
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>::__hash(
                __nd as *const __hash_node_base<
                    *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                >,
            ),
            __hash_node::<*const CompilationDependency, *const CompilationDependency>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<
                *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
            >::__ptr(
                __nd as *mut __hash_node_base<
                    *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
                >,
            );
            inserted = true;
        }
        PairCompilationDependencyHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>::with_node(
                existing_node,
            ),
            inserted,
        )
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *const *const CompilationDependency,
    ) -> UniquePtrCompilationDependency {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            UniquePtrCompilationDependency::with_p_move(
                allocator_traits::<
                    ZoneAllocator<__hash_node<*const CompilationDependency, *const CompilationDependency>>,
                >::allocate::<__hash_node<*const CompilationDependency, *const CompilationDependency>>(
                    na, 1
                ),
                __hash_node_destructor::<
                    ZoneAllocator<__hash_node<*const CompilationDependency, *const CompilationDependency>>,
                >::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            *const CompilationDependency,
            *const CompilationDependency,
            *mut ZoneAllocator<__hash_node<*const CompilationDependency, *const CompilationDependency>>,
            ZoneAllocator<__hash_node<*const CompilationDependency, *const CompilationDependency>>,
        >(UniquePtrCompilationDependency::deref(&raw const h), /* hash = */ 0, na, *__args);
        (*UniquePtrCompilationDependency::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrCompilationDependency::arrow(&raw const h)).__hash = CompilationDependencyHash::call(
            Self::hash_function_mut(this),
            *__hash_node::<*const CompilationDependency, *const CompilationDependency>::__get_value(
                UniquePtrCompilationDependency::arrow(&raw const h),
            ),
        );
        core::mem::forget(_h);
        h
    }
}

impl HashTableOperation {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut *const Operation,
    ) -> *mut __hash_node_base<*mut __hash_node<*const Operation, *const Operation>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayOperation::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__hash(ndptr)
                        == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<*const Operation, *const Operation>::__get_value(__hash_node_base::<
                                *mut __hash_node<*const Operation, *const Operation>,
                            >::__upcast(
                                ndptr
                            )),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<*const Operation, *const Operation>>>()
    }

    pub unsafe fn find(
        this: *const Self,
        __k: *const *const Operation,
    ) -> __hash_const_iterator<*mut __hash_node<*const Operation, *const Operation>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_3::<Operation>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayOperation::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__hash(nd)
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*const Operation, *const Operation>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node::<*const Operation, *const Operation>::__get_value(__hash_node_base::<
                                *mut __hash_node<*const Operation, *const Operation>,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: *mut *const Operation) -> UniquePtrOperation {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrOperation::with_p_move(
            allocator_traits::<ZoneAllocator<__hash_node<*const Operation, *const Operation>>>::allocate::<
                __hash_node<*const Operation, *const Operation>,
            >(na, 1),
            __hash_node_destructor::<ZoneAllocator<__hash_node<*const Operation, *const Operation>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            *const Operation,
            *const Operation,
            *mut ZoneAllocator<__hash_node<*const Operation, *const Operation>>,
            ZoneAllocator<__hash_node<*const Operation, *const Operation>>,
        >(UniquePtrOperation::deref(&raw const h), /* hash = */ 0, na, *__args);
        (*UniquePtrOperation::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrOperation::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call_3::<Operation>(
            *__hash_node::<*const Operation, *const Operation>::__get_value(UniquePtrOperation::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }
}

impl HashTableNodeIsizeZoneAllocator {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<isize, *mut Node>,
    ) -> *mut __hash_node_base<*mut HashNodeNodeIsizeHashValueType> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayIsizeHashValueType::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeNodeIsizeHashValueType>::__hash(ndptr) == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut HashNodeNodeIsizeHashValueType>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut HashNodeNodeIsizeHashValueType>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeNodeIsizeHashValueType::__get_value(__hash_node_base::<
                                *mut HashNodeNodeIsizeHashValueType,
                            >::__upcast(ndptr)),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeIsizeHashValueType>>()
    }
}

impl HashTableNodeI32Pair {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<pair<i32, i8>, *mut Node>,
    ) -> *mut __hash_node_base<*mut HashNodeNodeI32Pair> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayI32PairZoneAllocator::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeNodeI32Pair>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeI32Pair>::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeNodeI32Pair>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeNodeI32Pair::__get_value(__hash_node_base::<*mut HashNodeNodeI32Pair>::__upcast(
                                ndptr,
                            )),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeI32Pair>>()
    }

    pub unsafe fn __node_insert_unique_i32_pair(
        this: *mut Self,
        __nd: *mut HashNodeNodeI32Pair,
    ) -> pair<__hash_iterator<*mut HashNodeNodeI32Pair>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call_i32_i8(HashNodeNodeI32Pair::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeNodeI32Pair>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeNodeI32Pair>,
            ),
            HashNodeNodeI32Pair::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeNodeI32Pair>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeNodeI32Pair>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeNodeI32Pair>::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node_i32_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const pair<i32, i8>>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>>::with_p_move(allocator_traits::<ZoneAllocator<HashNodeNodeI32Pair>>::allocate::<HashNodeNodeI32Pair>(na, 1), __hash_node_destructor::<ZoneAllocator<HashNodeNodeI32Pair>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            pair<i32, i8>,
            *mut Node,
            *mut ZoneAllocator<HashNodeNodeI32Pair>,
            tuple_1<*const pair<i32, i8>>,
            tuple_0,
            (),
        >(
            <unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeNodeI32Pair, __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call_i32_i8(HashNodeNodeI32Pair::__get_value(<unique_ptr_2<
            HashNodeNodeI32Pair,
            __hash_node_destructor<ZoneAllocator<HashNodeNodeI32Pair>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableI32I32Pair {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<pair<i32, i32>, i32>,
    ) -> *mut __hash_node_base<*mut HashNodeI32I32Pair> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayI32PairAllocator::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeI32I32Pair>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeI32I32Pair>::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeI32I32Pair>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeI32I32Pair::__get_value(__hash_node_base::<*mut HashNodeI32I32Pair>::__upcast(
                                ndptr,
                            )),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32Pair>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeI32I32Pair,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32Pair>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call_i32_i32(HashNodeI32I32Pair::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeI32I32Pair>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeI32I32Pair>,
            ),
            HashNodeI32I32Pair::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeI32I32Pair>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeI32I32Pair>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeI32I32Pair>::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut pair<i32, i32>>,
        __args_3: tuple_0,
    ) -> unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::with_p_move(
                allocator_traits::<allocator<HashNodeI32I32Pair>>::allocate::<HashNodeI32I32Pair>(na, 1),
                __hash_node_destructor::<allocator<HashNodeI32I32Pair>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            pair<i32, i32>,
            i32,
            allocator<HashNodeI32I32Pair>,
            tuple_1_2<*mut pair<i32, i32>>,
            tuple_0,
            (),
        >(
            <unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            __args,
            __args_2,
            __args_3,
        );
        (*<unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeI32I32Pair, __hash_node_destructor<allocator<HashNodeI32I32Pair>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call_i32_i32(HashNodeI32I32Pair::__get_value(<unique_ptr_2<
            HashNodeI32I32Pair,
            __hash_node_destructor<allocator<HashNodeI32I32Pair>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableNodeIsizePair {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<pair<isize, i8>, *mut Node>,
    ) -> *mut __hash_node_base<*mut HashNodeNodeIsizePair> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayIsizePair::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeNodeIsizePair>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeIsizePair>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeNodeIsizePair>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodeNodeIsizePair::__get_value(
                                __hash_node_base::<*mut HashNodeNodeIsizePair>::__upcast(ndptr),
                            ),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeIsizePair>>()
    }

    pub unsafe fn __node_insert_unique_isize(
        this: *mut Self,
        __nd: *mut HashNodeNodeIsizePair,
    ) -> pair<__hash_iterator<*mut HashNodeNodeIsizePair>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call_isize(HashNodeNodeIsizePair::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeNodeIsizePair>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeNodeIsizePair>,
            ),
            HashNodeNodeIsizePair::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeNodeIsizePair>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeNodeIsizePair>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeNodeIsizePair>::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node_isize(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const pair<isize, i8>>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>>>::with_p_move(allocator_traits::<ZoneAllocator<HashNodeNodeIsizePair>>::allocate::<HashNodeNodeIsizePair>(na, 1), __hash_node_destructor::<ZoneAllocator<HashNodeNodeIsizePair>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            pair<isize, i8>,
            *mut Node,
            *mut ZoneAllocator<HashNodeNodeIsizePair>,
            tuple_1<*const pair<isize, i8>>,
            tuple_0,
            (),
        >(
            <unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeNodeIsizePair, __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call_isize(HashNodeNodeIsizePair::__get_value(<unique_ptr_2<
            HashNodeNodeIsizePair,
            __hash_node_destructor<ZoneAllocator<HashNodeNodeIsizePair>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableVariableTrackerState {
    pub unsafe fn __node_insert_unique_prepare_u32(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<u32, VariableTrackerState>,
    ) -> *mut __hash_node_base<*mut HashNodeVariableTrackerState> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr =
                *UniquePtrArrayU32HashValueTypeZoneAllocator_4::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call_u32(
                            HashNodeVariableTrackerState::__get_value(__hash_node_base::<
                                *mut HashNodeVariableTrackerState,
                            >::__upcast(ndptr)),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeVariableTrackerState>>()
    }

    pub unsafe fn find_mut_u32(this: *mut Self, __k: *const u32) -> __hash_iterator<*mut HashNodeVariableTrackerState> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayU32HashValueTypeZoneAllocator_4::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y_u32(
                            HashNodeVariableTrackerState::__get_value(__hash_node_base::<
                                *mut HashNodeVariableTrackerState,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn find(this: *const Self, __k: *const u32) -> __hash_const_iterator<*mut HashNodeVariableTrackerState> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayU32HashValueTypeZoneAllocator_4::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_u32(
                            HashNodeVariableTrackerState::__get_value(__hash_node_base::<
                                *mut HashNodeVariableTrackerState,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node_u32(
        this: *mut Self,
        __args: *mut pair<u32, VariableTrackerState>,
    ) -> unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>>
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeVariableTrackerState,
            __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeVariableTrackerState>>::allocate::<HashNodeVariableTrackerState>(
                na, 1,
            ),
            __hash_node_destructor::<ZoneAllocator<HashNodeVariableTrackerState>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type::<
            u32,
            VariableTrackerState,
            *mut ZoneAllocator<HashNodeVariableTrackerState>,
            *mut pair<u32, VariableTrackerState>,
            ZoneAllocator<HashNodeVariableTrackerState>,
        >(
            <unique_ptr_2<
                HashNodeVariableTrackerState,
                __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
            >>::deref(&raw const h),
            /* hash = */ 0,
            na,
            __args,
        );
        (*<unique_ptr_2<
            HashNodeVariableTrackerState,
            __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodeVariableTrackerState,
            __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
        >>::arrow(&raw const h))
        .__hash = (*Self::hash_function_mut(this)).call_pair(HashNodeVariableTrackerState::__get_value(<unique_ptr_2<
            HashNodeVariableTrackerState,
            __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_u32(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<u32, VariableTrackerState>,
    ) -> unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>>
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeVariableTrackerState,
            __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeVariableTrackerState>>::allocate::<HashNodeVariableTrackerState>(
                na, 1,
            ),
            __hash_node_destructor::<ZoneAllocator<HashNodeVariableTrackerState>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_hash_value_type::<
            u32,
            VariableTrackerState,
            *mut ZoneAllocator<HashNodeVariableTrackerState>,
            *mut pair<u32, VariableTrackerState>,
            ZoneAllocator<HashNodeVariableTrackerState>,
        >(
            <unique_ptr_2<
                HashNodeVariableTrackerState,
                __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
            >>::deref(&raw const h),
            /* hash = */ __hash,
            na,
            __args,
        );
        (*<unique_ptr_2<
            HashNodeVariableTrackerState,
            __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableU32JSDispatchHandle {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<JSDispatchHandle, u32>,
    ) -> *mut __hash_node_base<*mut HashNodeU32JSDispatchHandle> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayJSDispatchHandle::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeU32JSDispatchHandle>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeU32JSDispatchHandle>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeU32JSDispatchHandle>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeU32JSDispatchHandle::__get_value(__hash_node_base::<
                                *mut HashNodeU32JSDispatchHandle,
                            >::__upcast(ndptr)),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeU32JSDispatchHandle>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeU32JSDispatchHandle,
    ) -> pair<__hash_iterator<*mut HashNodeU32JSDispatchHandle>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(HashNodeU32JSDispatchHandle::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeU32JSDispatchHandle>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeU32JSDispatchHandle>,
            ),
            HashNodeU32JSDispatchHandle::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeU32JSDispatchHandle>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeU32JSDispatchHandle>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeU32JSDispatchHandle>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const JSDispatchHandle,
    ) -> __hash_iterator<*mut HashNodeU32JSDispatchHandle> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayJSDispatchHandle::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeU32JSDispatchHandle>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeU32JSDispatchHandle>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeU32JSDispatchHandle>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            *HashNodeU32JSDispatchHandle::__get_value(__hash_node_base::<
                                *mut HashNodeU32JSDispatchHandle,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const JSDispatchHandle>,
        __args_3: tuple_0,
    ) -> unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeU32JSDispatchHandle,
            __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeU32JSDispatchHandle>>::allocate::<HashNodeU32JSDispatchHandle>(na, 1),
            __hash_node_destructor::<allocator<HashNodeU32JSDispatchHandle>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<JSDispatchHandle, u32, allocator<HashNodeU32JSDispatchHandle>, tuple_1<*const JSDispatchHandle>, tuple_0, ()>(<unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>>::deref(&raw const h), /* hash = */ 0, *na, __args, __args_2, __args_3);
        (*<unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>>::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(HashNodeU32JSDispatchHandle::__get_value(<unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_js_dispatch_handle(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const JSDispatchHandle>,
        __args_3: tuple_1_2<*mut u32>,
    ) -> unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeU32JSDispatchHandle,
            __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeU32JSDispatchHandle>>::allocate::<HashNodeU32JSDispatchHandle>(na, 1),
            __hash_node_destructor::<allocator<HashNodeU32JSDispatchHandle>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_hash_value_type::<JSDispatchHandle, u32, tuple_1<*const JSDispatchHandle>, *const JSDispatchHandle>(<unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>>::deref(&raw const h), /* hash = */ 0, *na, __args, __args_2, __args_3);
        (*<unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>>::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(HashNodeU32JSDispatchHandle::__get_value(<unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_u32(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const JSDispatchHandle>,
        __args_3: tuple_1_2<*mut u32>,
    ) -> unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeU32JSDispatchHandle,
            __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeU32JSDispatchHandle>>::allocate::<HashNodeU32JSDispatchHandle>(na, 1),
            __hash_node_destructor::<allocator<HashNodeU32JSDispatchHandle>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_ptr::<JSDispatchHandle, u32, tuple_1<*const JSDispatchHandle>, *const JSDispatchHandle>(<unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>>::deref(&raw const h), /* hash = */ __hash, *na, __args, __args_2, __args_3);
        (*<unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTablePerIsolateThreadData {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<ThreadId, *mut PerIsolateThreadData>,
    ) -> *mut __hash_node_base<*mut HashNodePerIsolateThreadData> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayThreadId::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodePerIsolateThreadData::__get_value(__hash_node_base::<
                                *mut HashNodePerIsolateThreadData,
                            >::__upcast(ndptr)),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodePerIsolateThreadData>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodePerIsolateThreadData,
    ) -> pair<__hash_iterator<*mut HashNodePerIsolateThreadData>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(*HashNodePerIsolateThreadData::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(
                __nd as *const __hash_node_base<*mut HashNodePerIsolateThreadData>,
            ),
            HashNodePerIsolateThreadData::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodePerIsolateThreadData>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodePerIsolateThreadData>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const ThreadId,
    ) -> __hash_iterator<*mut HashNodePerIsolateThreadData> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayThreadId::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            *HashNodePerIsolateThreadData::__get_value(__hash_node_base::<
                                *mut HashNodePerIsolateThreadData,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: pair<ThreadId, *mut PerIsolateThreadData>,
    ) -> unique_ptr_2<HashNodePerIsolateThreadData, __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>>
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodePerIsolateThreadData,
            __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodePerIsolateThreadData>>::allocate::<HashNodePerIsolateThreadData>(
                na, 1,
            ),
            __hash_node_destructor::<allocator<HashNodePerIsolateThreadData>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type::<ThreadId, *mut PerIsolateThreadData, allocator<HashNodePerIsolateThreadData>, pair<ThreadId, *mut PerIsolateThreadData>, allocator<HashNodePerIsolateThreadData>>(<unique_ptr_2<HashNodePerIsolateThreadData, __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>>>::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*<unique_ptr_2<
            HashNodePerIsolateThreadData,
            __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodePerIsolateThreadData,
            __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
        >>::arrow(&raw const h))
        .__hash = (*Self::hash_function_mut(this)).call(*HashNodePerIsolateThreadData::__get_value(<unique_ptr_2<
            HashNodePerIsolateThreadData,
            __hash_node_destructor<allocator<HashNodePerIsolateThreadData>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableProfileNode {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<CodeEntryAndPosition, *mut ProfileNode>,
    ) -> *mut __hash_node_base<*mut HashNodeProfileNode> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayCodeEntryAndPosition::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeProfileNode>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeProfileNode>::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeProfileNode>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodeProfileNode::__get_value(__hash_node_base::<*mut HashNodeProfileNode>::__upcast(
                                ndptr,
                            )),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeProfileNode>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeProfileNode,
    ) -> pair<__hash_iterator<*mut HashNodeProfileNode>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(HashNodeProfileNode::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeProfileNode>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeProfileNode>,
            ),
            HashNodeProfileNode::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeProfileNode>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeProfileNode>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeProfileNode>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const CodeEntryAndPosition,
    ) -> __hash_iterator<*mut HashNodeProfileNode> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayCodeEntryAndPosition::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeProfileNode>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeProfileNode>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeProfileNode>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            HashNodeProfileNode::__get_value(__hash_node_base::<*mut HashNodeProfileNode>::__upcast(
                                nd,
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut CodeEntryAndPosition>,
        __args_3: tuple_0,
    ) -> unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>>::with_p_move(
                allocator_traits::<allocator<HashNodeProfileNode>>::allocate::<HashNodeProfileNode>(na, 1),
                __hash_node_destructor::<allocator<HashNodeProfileNode>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            CodeEntryAndPosition,
            *mut ProfileNode,
            allocator<HashNodeProfileNode>,
            tuple_1_2<*mut CodeEntryAndPosition>,
            tuple_0,
            (),
        >(
            <unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            __args,
            __args_2,
            __args_3,
        );
        (*<unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeProfileNode, __hash_node_destructor<allocator<HashNodeProfileNode>>>>::arrow(
            &raw const h,
        ))
        .__hash =
            (*Self::hash_function_mut(this)).call(HashNodeProfileNode::__get_value(<unique_ptr_2<
                HashNodeProfileNode,
                __hash_node_destructor<allocator<HashNodeProfileNode>>,
            >>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableUsizeHeapObject {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<Handle<HeapObject>, usize>,
    ) -> *mut __hash_node_base<*mut HashNodeUsizeHeapObject> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayHeapObjectHandle::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeUsizeHeapObject>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizeHeapObject>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeUsizeHeapObject>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeUsizeHeapObject::__get_value(
                                __hash_node_base::<*mut HashNodeUsizeHeapObject>::__upcast(ndptr),
                            ),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizeHeapObject>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeUsizeHeapObject,
    ) -> pair<__hash_iterator<*mut HashNodeUsizeHeapObject>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(*HashNodeUsizeHeapObject::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeUsizeHeapObject>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeUsizeHeapObject>,
            ),
            HashNodeUsizeHeapObject::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeUsizeHeapObject>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeUsizeHeapObject>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeUsizeHeapObject>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const Handle<HeapObject>,
    ) -> __hash_iterator<*mut HashNodeUsizeHeapObject> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayHeapObjectHandle::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeUsizeHeapObject>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizeHeapObject>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeUsizeHeapObject>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            *HashNodeUsizeHeapObject::__get_value(
                                __hash_node_base::<*mut HashNodeUsizeHeapObject>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const Handle<HeapObject>>,
        __args_3: tuple_0,
    ) -> unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>>>::with_p_move(allocator_traits::<allocator<HashNodeUsizeHeapObject>>::allocate::<HashNodeUsizeHeapObject>(na, 1), __hash_node_destructor::<allocator<HashNodeUsizeHeapObject>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            Handle<HeapObject>,
            usize,
            allocator<HashNodeUsizeHeapObject>,
            tuple_1<*const Handle<HeapObject>>,
            tuple_0,
            (),
        >(
            <unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            __args,
            __args_2,
            __args_3,
        );
        (*<unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeUsizeHeapObject, __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call(*HashNodeUsizeHeapObject::__get_value(<unique_ptr_2<
            HashNodeUsizeHeapObject,
            __hash_node_destructor<allocator<HashNodeUsizeHeapObject>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableUnorderedStringSet {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<Handle<Module>, *mut UnorderedStringSet>,
    ) -> *mut __hash_node_base<*mut HashNodeUnorderedStringSet> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayModuleHandle::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeUnorderedStringSet>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeUnorderedStringSet>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeUnorderedStringSet>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeUnorderedStringSet::__get_value(
                                __hash_node_base::<*mut HashNodeUnorderedStringSet>::__upcast(ndptr),
                            ),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeUnorderedStringSet>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeUnorderedStringSet,
    ) -> pair<__hash_iterator<*mut HashNodeUnorderedStringSet>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(*HashNodeUnorderedStringSet::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeUnorderedStringSet>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeUnorderedStringSet>,
            ),
            HashNodeUnorderedStringSet::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeUnorderedStringSet>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeUnorderedStringSet>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeUnorderedStringSet>::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut pair<Handle<Module>, *mut UnorderedStringSet>,
    ) -> unique_ptr_2<HashNodeUnorderedStringSet, __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>>
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeUnorderedStringSet,
            __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeUnorderedStringSet>>::allocate::<HashNodeUnorderedStringSet>(
                na, 1,
            ),
            __hash_node_destructor::<ZoneAllocator<HashNodeUnorderedStringSet>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<__hash_value_type<Handle<Module>, *mut UnorderedStringSet>, pair<Handle<Module>, *mut UnorderedStringSet>, *mut ZoneAllocator<HashNodeUnorderedStringSet>, ZoneAllocator<HashNodeUnorderedStringSet>>(<unique_ptr_2<HashNodeUnorderedStringSet, __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>>>::deref(&raw const h), /* hash = */ 0, na, *__args);
        (*<unique_ptr_2<
            HashNodeUnorderedStringSet,
            __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodeUnorderedStringSet,
            __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
        >>::arrow(&raw const h))
        .__hash = (*Self::hash_function_mut(this)).call(*HashNodeUnorderedStringSet::__get_value(<unique_ptr_2<
            HashNodeUnorderedStringSet,
            __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableObjectString {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<Handle<String>, Handle<Object>>,
    ) -> *mut __hash_node_base<*mut HashNodeObjectString> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayString::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeObjectString>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeObjectString>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeObjectString>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeObjectString::__get_value(
                                __hash_node_base::<*mut HashNodeObjectString>::__upcast(ndptr),
                            ),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeObjectString>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeObjectString,
    ) -> pair<__hash_iterator<*mut HashNodeObjectString>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(*HashNodeObjectString::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeObjectString>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeObjectString>,
            ),
            HashNodeObjectString::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeObjectString>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeObjectString>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeObjectString>::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut pair<Handle<String>, Handle<Cell>>,
    ) -> unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>>::with_p_move(allocator_traits::<ZoneAllocator<HashNodeObjectString>>::allocate::<HashNodeObjectString>(na, 1), __hash_node_destructor::<ZoneAllocator<HashNodeObjectString>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_string_hash_value_type_i32(
            <unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            na,
            *__args,
        );
        (*<unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call(*HashNodeObjectString::__get_value(<unique_ptr_2<
            HashNodeObjectString,
            __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_string(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<Handle<String>, Handle<Cell>>,
    ) -> unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>>::with_p_move(allocator_traits::<ZoneAllocator<HashNodeObjectString>>::allocate::<HashNodeObjectString>(na, 1), __hash_node_destructor::<ZoneAllocator<HashNodeObjectString>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_string_hash_value_type_usize(
            <unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>>::deref(
                &raw const h,
            ),
            /* hash = */ __hash,
            na,
            *__args,
        );
        (*<unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableStringUnorderedMap {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<InstanceType, UnorderedMapI32String>,
    ) -> *mut __hash_node_base<*mut HashNodeStringUnorderedMap> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayInstanceType::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeStringUnorderedMap>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeStringUnorderedMap>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeStringUnorderedMap>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodeStringUnorderedMap::__get_value(
                                __hash_node_base::<*mut HashNodeStringUnorderedMap>::__upcast(ndptr),
                            ),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeStringUnorderedMap>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeStringUnorderedMap,
    ) -> pair<__hash_iterator<*mut HashNodeStringUnorderedMap>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(HashNodeStringUnorderedMap::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeStringUnorderedMap>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeStringUnorderedMap>,
            ),
            HashNodeStringUnorderedMap::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeStringUnorderedMap>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeStringUnorderedMap>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeStringUnorderedMap>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const InstanceType,
    ) -> __hash_iterator<*mut HashNodeStringUnorderedMap> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayInstanceType::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeStringUnorderedMap>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeStringUnorderedMap>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeStringUnorderedMap>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            HashNodeStringUnorderedMap::__get_value(
                                __hash_node_base::<*mut HashNodeStringUnorderedMap>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }
}

impl HashTableModuleTypeIndex {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<FunctionSig, ModuleTypeIndex>,
    ) -> *mut __hash_node_base<*mut HashNodeModuleTypeIndex> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayFunctionSig::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeModuleTypeIndex>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeModuleTypeIndex>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeModuleTypeIndex>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call_pair_2(
                            HashNodeModuleTypeIndex::__get_value(
                                __hash_node_base::<*mut HashNodeModuleTypeIndex>::__upcast(ndptr),
                            ),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeModuleTypeIndex>>()
    }

    pub unsafe fn __node_insert_unique_function_sig(
        this: *mut Self,
        __nd: *mut HashNodeModuleTypeIndex,
    ) -> pair<__hash_iterator<*mut HashNodeModuleTypeIndex>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call_function_sig(HashNodeModuleTypeIndex::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeModuleTypeIndex>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeModuleTypeIndex>,
            ),
            HashNodeModuleTypeIndex::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeModuleTypeIndex>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeModuleTypeIndex>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeModuleTypeIndex>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(this: *mut Self, __k: *const FunctionSig) -> __hash_iterator<*mut HashNodeModuleTypeIndex> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x_function_sig(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayFunctionSig::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeModuleTypeIndex>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeModuleTypeIndex>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeModuleTypeIndex>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y_pair_2(
                            HashNodeModuleTypeIndex::__get_value(
                                __hash_node_base::<*mut HashNodeModuleTypeIndex>::__upcast(nd),
                            ),
                            __k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node_module_type_index(
        this: *mut Self,
        __args: *const FunctionSig,
        __args_2: *mut ModuleTypeIndex,
    ) -> unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeModuleTypeIndex,
            __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeModuleTypeIndex>>::allocate::<HashNodeModuleTypeIndex>(na, 1),
            __hash_node_destructor::<ZoneAllocator<HashNodeModuleTypeIndex>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<__hash_value_type<FunctionSig, ModuleTypeIndex>, FunctionSig, ModuleTypeIndex, *mut ZoneAllocator<HashNodeModuleTypeIndex>, *const FunctionSig, ModuleTypeIndex, ZoneAllocator<HashNodeModuleTypeIndex>, *const FunctionSig, *mut ModuleTypeIndex>(<unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>>::deref(&raw const h), /* hash = */ 0, na, __args, *__args_2);
        (*<unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>>::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call_function_sig(HashNodeModuleTypeIndex::__get_value(<unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_function_sig(
        this: *mut Self,
        __hash: usize,
        __args: *const FunctionSig,
        __args_2: *mut ModuleTypeIndex,
    ) -> unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeModuleTypeIndex,
            __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeModuleTypeIndex>>::allocate::<HashNodeModuleTypeIndex>(na, 1),
            __hash_node_destructor::<ZoneAllocator<HashNodeModuleTypeIndex>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize::<FunctionSig, ModuleTypeIndex, *mut ZoneAllocator<HashNodeModuleTypeIndex>, *const FunctionSig, ModuleTypeIndex, ZoneAllocator<HashNodeModuleTypeIndex>, *const FunctionSig, *mut ModuleTypeIndex>(<unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>>::deref(&raw const h), /* hash = */ __hash, na, __args, *__args_2);
        (*<unique_ptr_2<HashNodeModuleTypeIndex, __hash_node_destructor<ZoneAllocator<HashNodeModuleTypeIndex>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableMap {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<TaggedHeapObject, Tagged<Map>>,
    ) -> *mut __hash_node_base<*mut HashNodeMap> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayHeapObjectTagged_3::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeMap>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeMap>::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeMap>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeMap::__get_value(__hash_node_base::<*mut HashNodeMap>::__upcast(ndptr)),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeMap>>()
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: pair<TaggedHeapObject, Tagged<Map>>,
    ) -> unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::with_p_move(
            allocator_traits::<allocator<HashNodeMap>>::allocate::<HashNodeMap>(na, 1),
            __hash_node_destructor::<allocator<HashNodeMap>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            __hash_value_type<TaggedHeapObject, Tagged<Map>>,
            pair<TaggedHeapObject, Tagged<Map>>,
            allocator<HashNodeMap>,
            allocator<HashNodeMap>,
        >(
            <unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*<unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::get_deleter(&raw mut h))
            .__value_constructed = true;
        (*<unique_ptr_2<HashNodeMap, __hash_node_destructor<allocator<HashNodeMap>>>>::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(*HashNodeMap::__get_value(<unique_ptr_2<
                HashNodeMap,
                __hash_node_destructor<allocator<HashNodeMap>>,
            >>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableJSObjectFieldStats {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<Tagged<Map>, JSObjectFieldStats>,
    ) -> *mut __hash_node_base<*mut HashNodeJSObjectFieldStats> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayMap::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeJSObjectFieldStats>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeJSObjectFieldStats>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeJSObjectFieldStats>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *HashNodeJSObjectFieldStats::__get_value(
                                __hash_node_base::<*mut HashNodeJSObjectFieldStats>::__upcast(ndptr),
                            ),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeJSObjectFieldStats>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeJSObjectFieldStats,
    ) -> pair<__hash_iterator<*mut HashNodeJSObjectFieldStats>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(*HashNodeJSObjectFieldStats::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeJSObjectFieldStats>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeJSObjectFieldStats>,
            ),
            HashNodeJSObjectFieldStats::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeJSObjectFieldStats>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeJSObjectFieldStats>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeJSObjectFieldStats>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const Tagged<Map>,
    ) -> __hash_iterator<*mut HashNodeJSObjectFieldStats> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayMap::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeJSObjectFieldStats>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeJSObjectFieldStats>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeJSObjectFieldStats>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            *HashNodeJSObjectFieldStats::__get_value(
                                __hash_node_base::<*mut HashNodeJSObjectFieldStats>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: pair<Tagged<Map>, JSObjectFieldStats>,
    ) -> unique_ptr_2<HashNodeJSObjectFieldStats, __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeJSObjectFieldStats,
            __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeJSObjectFieldStats>>::allocate::<HashNodeJSObjectFieldStats>(na, 1),
            __hash_node_destructor::<allocator<HashNodeJSObjectFieldStats>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type::<Tagged<Map>, JSObjectFieldStats, allocator<HashNodeJSObjectFieldStats>, pair<Tagged<Map>, JSObjectFieldStats>, allocator<HashNodeJSObjectFieldStats>>(<unique_ptr_2<HashNodeJSObjectFieldStats, __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>>>::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*<unique_ptr_2<HashNodeJSObjectFieldStats, __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeJSObjectFieldStats, __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>>>::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(*HashNodeJSObjectFieldStats::__get_value(<unique_ptr_2<HashNodeJSObjectFieldStats, __hash_node_destructor<allocator<HashNodeJSObjectFieldStats>>>>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableProcessedFeedback {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<FeedbackSource, *const ProcessedFeedback>,
    ) -> *mut __hash_node_base<*mut HashNodeProcessedFeedback> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayFeedbackSource::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodeProcessedFeedback::__get_value(
                                __hash_node_base::<*mut HashNodeProcessedFeedback>::__upcast(ndptr),
                            ),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeProcessedFeedback>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeProcessedFeedback,
    ) -> pair<__hash_iterator<*mut HashNodeProcessedFeedback>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(HashNodeProcessedFeedback::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeProcessedFeedback>,
            ),
            HashNodeProcessedFeedback::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeProcessedFeedback>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeProcessedFeedback>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeProcessedFeedback>::with_node(existing_node), inserted)
    }

    pub unsafe fn find(
        this: *const Self,
        __k: *const FeedbackSource,
    ) -> __hash_const_iterator<*mut HashNodeProcessedFeedback> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayFeedbackSource::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y(
                            HashNodeProcessedFeedback::__get_value(
                                __hash_node_base::<*mut HashNodeProcessedFeedback>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut pair<FeedbackSource, *const ProcessedFeedback>,
    ) -> unique_ptr_2<HashNodeProcessedFeedback, __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeProcessedFeedback,
            __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeProcessedFeedback>>::allocate::<HashNodeProcessedFeedback>(na, 1),
            __hash_node_destructor::<ZoneAllocator<HashNodeProcessedFeedback>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node_2::<__hash_value_type<FeedbackSource, *const ProcessedFeedback>, pair<FeedbackSource, *const ProcessedFeedback>, *mut ZoneAllocator<HashNodeProcessedFeedback>, ZoneAllocator<HashNodeProcessedFeedback>>(<unique_ptr_2<HashNodeProcessedFeedback, __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>>>::deref(&raw const h), /* hash = */ 0, na, __args);
        (*<unique_ptr_2<HashNodeProcessedFeedback, __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeProcessedFeedback, __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>>>::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(HashNodeProcessedFeedback::__get_value(<unique_ptr_2<HashNodeProcessedFeedback, __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>>>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableNodeVector {
    pub unsafe fn __node_insert_unique_prepare_node(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<*mut Node, NodeVector>,
    ) -> *mut __hash_node_base<*mut HashNodeNodeVector> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayNodeHashValueType_3::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeNodeVector>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeVector>::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeNodeVector>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call_ptr(
                            HashNodeNodeVector::__get_value(__hash_node_base::<*mut HashNodeNodeVector>::__upcast(
                                ndptr,
                            )),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeVector>>()
    }

    pub unsafe fn find_mut_node(this: *mut Self, __k: *const *mut Node) -> __hash_iterator<*mut HashNodeNodeVector> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x_ptr::<Node>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayNodeHashValueType_3::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeNodeVector>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeVector>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeNodeVector>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y_ptr(
                            HashNodeNodeVector::__get_value(__hash_node_base::<*mut HashNodeNodeVector>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node_node_vector(
        this: *mut Self,
        __args: *mut *mut Node,
        __args_2: *mut NodeVector,
    ) -> unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>>::with_p_move(
                allocator_traits::<ZoneAllocator<HashNodeNodeVector>>::allocate::<HashNodeNodeVector>(na, 1),
                __hash_node_destructor::<ZoneAllocator<HashNodeNodeVector>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            __hash_value_type<*mut Node, NodeVector>,
            *mut Node,
            NodeVector,
            *mut ZoneAllocator<HashNodeNodeVector>,
            *mut Node,
            *mut NodeVector,
            ZoneAllocator<HashNodeNodeVector>,
            *mut *mut Node,
            NodeVector,
        >(
            <unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            na,
            *__args,
            __args_2,
        );
        (*<unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeNodeVector, __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call_ptr_2::<Node>(HashNodeNodeVector::__get_value(<unique_ptr_2<
            HashNodeNodeVector,
            __hash_node_destructor<ZoneAllocator<HashNodeNodeVector>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTablePropertyAccessInfo {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
    ) -> *mut __hash_node_base<*mut HashNodePropertyAccessInfo> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayPropertyAccessTarget::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodePropertyAccessInfo::__get_value(
                                __hash_node_base::<*mut HashNodePropertyAccessInfo>::__upcast(ndptr),
                            ),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodePropertyAccessInfo>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodePropertyAccessInfo,
    ) -> pair<__hash_iterator<*mut HashNodePropertyAccessInfo>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(HashNodePropertyAccessInfo::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(
                __nd as *const __hash_node_base<*mut HashNodePropertyAccessInfo>,
            ),
            HashNodePropertyAccessInfo::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodePropertyAccessInfo>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodePropertyAccessInfo>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const PropertyAccessTarget,
    ) -> __hash_iterator<*mut HashNodePropertyAccessInfo> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayPropertyAccessTarget::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            HashNodePropertyAccessInfo::__get_value(
                                __hash_node_base::<*mut HashNodePropertyAccessInfo>::__upcast(nd),
                            ),
                            __k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
    ) -> unique_ptr_2<HashNodePropertyAccessInfo, __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>>
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodePropertyAccessInfo,
            __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodePropertyAccessInfo>>::allocate::<HashNodePropertyAccessInfo>(
                na, 1,
            ),
            __hash_node_destructor::<ZoneAllocator<HashNodePropertyAccessInfo>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_zone_allocator::<PropertyAccessTarget, PropertyAccessInfo>(<unique_ptr_2<HashNodePropertyAccessInfo, __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>>>::deref(&raw const h), /* hash = */ 0, na, __args);
        (*<unique_ptr_2<
            HashNodePropertyAccessInfo,
            __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodePropertyAccessInfo,
            __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
        >>::arrow(&raw const h))
        .__hash = (*Self::hash_function_mut(this)).call(HashNodePropertyAccessInfo::__get_value(<unique_ptr_2<
            HashNodePropertyAccessInfo,
            __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableGapJumpRecordRecord {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
    ) -> *mut __hash_node_base<*mut HashNodeGapJumpRecordRecord> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayRpoNumber::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodeGapJumpRecordRecord::__get_value(__hash_node_base::<
                                *mut HashNodeGapJumpRecordRecord,
                            >::__upcast(ndptr)),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeGapJumpRecordRecord>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeGapJumpRecordRecord,
    ) -> pair<__hash_iterator<*mut HashNodeGapJumpRecordRecord>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(HashNodeGapJumpRecordRecord::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeGapJumpRecordRecord>,
            ),
            HashNodeGapJumpRecordRecord::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeGapJumpRecordRecord>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeGapJumpRecordRecord>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const RpoNumber,
    ) -> __hash_iterator<*mut HashNodeGapJumpRecordRecord> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayRpoNumber::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeGapJumpRecordRecord>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            HashNodeGapJumpRecordRecord::__get_value(__hash_node_base::<
                                *mut HashNodeGapJumpRecordRecord,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
    ) -> unique_ptr_2<HashNodeGapJumpRecordRecord, __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>>
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeGapJumpRecordRecord,
            __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeGapJumpRecordRecord>>::allocate::<HashNodeGapJumpRecordRecord>(
                na, 1,
            ),
            __hash_node_destructor::<ZoneAllocator<HashNodeGapJumpRecordRecord>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_zone_allocator::<RpoNumber, ZoneVector<GapJumpRecordRecord>>(
            <unique_ptr_2<
                HashNodeGapJumpRecordRecord,
                __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
            >>::deref(&raw const h),
            /* hash = */ 0,
            na,
            __args,
        );
        (*<unique_ptr_2<
            HashNodeGapJumpRecordRecord,
            __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodeGapJumpRecordRecord,
            __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
        >>::arrow(&raw const h))
        .__hash = (*Self::hash_function_mut(this)).call(HashNodeGapJumpRecordRecord::__get_value(<unique_ptr_2<
            HashNodeGapJumpRecordRecord,
            __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableOpIndexSnapshotTableKey {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
    ) -> *mut __hash_node_base<*mut HashNodeOpIndexSnapshotTableKey> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayWasmMemoryAddress::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(ndptr) == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodeOpIndexSnapshotTableKey::__get_value(__hash_node_base::<
                                *mut HashNodeOpIndexSnapshotTableKey,
                            >::__upcast(ndptr)),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>>()
    }

    pub unsafe fn __node_insert_unique_wasm_memory_address(
        this: *mut Self,
        __nd: *mut HashNodeOpIndexSnapshotTableKey,
    ) -> pair<__hash_iterator<*mut HashNodeOpIndexSnapshotTableKey>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this))
            .call_wasm_memory_address(HashNodeOpIndexSnapshotTableKey::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>,
            ),
            HashNodeOpIndexSnapshotTableKey::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeOpIndexSnapshotTableKey>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const WasmMemoryAddress,
    ) -> __hash_iterator<*mut HashNodeOpIndexSnapshotTableKey> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x_2(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayWasmMemoryAddress::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            HashNodeOpIndexSnapshotTableKey::__get_value(__hash_node_base::<
                                *mut HashNodeOpIndexSnapshotTableKey,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node_wasm_memory_address(
        this: *mut Self,
        __args: *mut pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
    ) -> unique_ptr_2<
        HashNodeOpIndexSnapshotTableKey,
        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
    > {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeOpIndexSnapshotTableKey,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>::allocate::<
                HashNodeOpIndexSnapshotTableKey,
            >(na, 1),
            __hash_node_destructor::<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node_2::<
            __hash_value_type<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
            pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
            *mut ZoneAllocator<HashNodeOpIndexSnapshotTableKey>,
            ZoneAllocator<HashNodeOpIndexSnapshotTableKey>,
        >(
            <unique_ptr_2<
                HashNodeOpIndexSnapshotTableKey,
                __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
            >>::deref(&raw const h),
            /* hash = */ 0,
            na,
            __args,
        );
        (*<unique_ptr_2<
            HashNodeOpIndexSnapshotTableKey,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodeOpIndexSnapshotTableKey,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
        >>::arrow(&raw const h))
        .__hash = (*Self::hash_function_mut(this)).call_wasm_memory_address(
            HashNodeOpIndexSnapshotTableKey::__get_value(<unique_ptr_2<
                HashNodeOpIndexSnapshotTableKey,
                __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>,
            >>::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }
}

impl
    __hash_table<
        HashValueTypeBytecodeSequenceNode,
        UnorderedMapHasherBytecodeSequenceNode,
        UnorderedMapEqualBytecodeSequenceNode,
        PairBytecodeConst,
    >
{
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut PairBytecodeConst,
    ) -> *mut __hash_node_base<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayBytecode::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null() && (__hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__hash(ndptr) == __hash || __constrain_hash_2(__hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__hash(ndptr), bc) == chash) {
                    if __hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__hash(ndptr) == __hash && (*Self::key_eq_mut(this)).call(*__hash_node::<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__upcast(ndptr)), *__value) {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
    ) -> PairBytecodeHashValueType {
        (*__nd).__hash = (*Self::hash_function_mut(this))
            .call(*__hash_node::<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>,
            ),
            __hash_node::<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node =
                __hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__ptr(
                    __nd as *mut __hash_node_base<
                        *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                    >,
                );
            inserted = true;
        }
        PairBytecodeHashValueType::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::with_node(
                existing_node,
            ),
            inserted,
        )
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const Bytecode,
    ) -> __hash_iterator<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayBytecode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null() && (__hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__hash(nd) == hash || __constrain_hash_2(__hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__hash(nd), bc) == chash) {
                    if __hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__hash(nd) == hash && (*Self::key_eq_mut(this)).call_y(*__hash_node::<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__upcast(nd)), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn find(
        this: *const Self,
        __k: *const Bytecode,
    ) -> __hash_const_iterator<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayBytecode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while
                    !nd.is_null()
                        && (hash == __hash_node_base::<
                            *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                        >::__hash(nd)
                            || __constrain_hash_2(
                                __hash_node_base::<
                                    *mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
                                >::__hash(nd),
                                bc,
                            ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__hash(nd) == hash && (*Self::key_eq(this)).call_y(*__hash_node::<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>::__upcast(nd)), *__k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const Bytecode>,
        __args_3: *mut tuple_0,
    ) -> UniquePtrBytecode {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrBytecode::with_p_move(
            allocator_traits::<allocator<__hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>>::allocate::<
                __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>,
            >(na, 1),
            __hash_node_destructor::<allocator<__hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>>::new(
                na, false,
            ),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            Bytecode,
            unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>>,
            allocator<__hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>,
            tuple_1<*const Bytecode>,
            tuple_0,
            (),
        >(UniquePtrBytecode::deref(&raw const h), /* hash = */ 0, *na, *__args, *__args_2, *__args_3);
        (*UniquePtrBytecode::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrBytecode::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(*__hash_node::<
            HashValueTypeBytecodeSequenceNode,
            PairBytecodeConst,
        >::__get_value(
            UniquePtrBytecode::arrow(&raw const h),
        ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    ) -> *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(
                        ndptr,
                    ) == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(
                                ndptr,
                            ),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(ndptr)
                        == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__get_value(__hash_node_base::<
                                *mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                            >::__upcast(
                                ndptr
                            )),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    ) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this))
            .call(HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>,
            ),
            HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>,
            );
            inserted = true;
        }
        pair::with_u1(
            __hash_iterator::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const StackEntryWrapperCacheKey,
    ) -> __hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayStackEntryWrapperCacheKey::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(nd)
                        == hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(
                                nd,
                            ),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>::__hash(nd)
                        == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__get_value(__hash_node_base::<
                                *mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const StackEntryWrapperCacheKey>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
    > {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
            __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>::allocate::<
                HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
            >(na, 1),
            __hash_node_destructor::<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>::new(
                na, false,
            ),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            StackEntryWrapperCacheKey,
            weak_ptr<WasmWrapperHandle>,
            allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>,
            tuple_1<*const StackEntryWrapperCacheKey>,
            tuple_0,
            *const StackEntryWrapperCacheKey,
        >(
            <unique_ptr_2<
                HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
            >>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<
            HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
            __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
            __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
        >>::arrow(&raw const h))
        .__hash = (*Self::hash_function_mut(this)).call(
            HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__get_value(<unique_ptr_2<
                HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>,
            >>::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }
}

impl HashTableStackFrame {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<CachedStackFrameKey, weak_ptr<StackFrame>>,
    ) -> *mut __hash_node_base<*mut HashNodeStackFrame> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayCachedStackFrameKey::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeStackFrame>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeStackFrame>::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeStackFrame>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            HashNodeStackFrame::__get_value(__hash_node_base::<*mut HashNodeStackFrame>::__upcast(
                                ndptr,
                            )),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeStackFrame>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeStackFrame,
    ) -> pair<__hash_iterator<*mut HashNodeStackFrame>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(HashNodeStackFrame::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeStackFrame>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeStackFrame>,
            ),
            HashNodeStackFrame::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeStackFrame>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeStackFrame>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeStackFrame>::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const CachedStackFrameKey,
    ) -> __hash_iterator<*mut HashNodeStackFrame> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayCachedStackFrameKey::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeStackFrame>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeStackFrame>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeStackFrame>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            HashNodeStackFrame::__get_value(__hash_node_base::<*mut HashNodeStackFrame>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut CachedStackFrameKey,
        __args_2: *mut shared_ptr<StackFrame>,
    ) -> unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::with_p_move(
                allocator_traits::<allocator<HashNodeStackFrame>>::allocate::<HashNodeStackFrame>(na, 1),
                __hash_node_destructor::<allocator<HashNodeStackFrame>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            __hash_value_type<CachedStackFrameKey, weak_ptr<StackFrame>>,
            CachedStackFrameKey,
            weak_ptr<StackFrame>,
            allocator<HashNodeStackFrame>,
            CachedStackFrameKey,
            shared_ptr<StackFrame>,
            allocator<HashNodeStackFrame>,
            *mut CachedStackFrameKey,
            *mut shared_ptr<StackFrame>,
        >(
            <unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
        );
        (*<unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeStackFrame, __hash_node_destructor<allocator<HashNodeStackFrame>>>>::arrow(
            &raw const h,
        ))
        .__hash =
            (*Self::hash_function_mut(this)).call(HashNodeStackFrame::__get_value(<unique_ptr_2<
                HashNodeStackFrame,
                __hash_node_destructor<allocator<HashNodeStackFrame>>,
            >>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut string,
    ) -> *mut __hash_node_base<*mut __hash_node<string, string>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayStringHashNode::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut __hash_node<string, string>>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut __hash_node<string, string>>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut __hash_node<string, string>>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            __hash_node::<string, string>::__get_value(__hash_node_base::<
                                *mut __hash_node<string, string>,
                            >::__upcast(ndptr)),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<string, string>>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<string, string>,
    ) -> PairStringHashNodeHashIterator {
        (*__nd).__hash = (*(Self::hash_function_mut(this) as *const __string_hash))
            .call(__hash_node::<string, string>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<string, string>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<string, string>>,
            ),
            __hash_node::<string, string>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<string, string>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<string, string>>,
            );
            inserted = true;
        }
        PairStringHashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<string, string>>::with_node(existing_node),
            inserted,
        )
    }
}

impl HashTableHeapObjectHandle {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut Handle<HeapObject>,
    ) -> *mut HashNodeBaseHeapObject {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArray::<
                __bucket_list_deallocator<allocator<*mut HashNodeBaseHeapObject>>,
                *mut HashNodeBaseHeapObject,
            >::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (HashNodeBaseHeapObject::__hash(ndptr) == __hash
                        || __constrain_hash_2(HashNodeBaseHeapObject::__hash(ndptr), bc) == chash)
                {
                    if HashNodeBaseHeapObject::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<Handle<HeapObject>, Handle<HeapObject>>::__get_value(
                                HashNodeBaseHeapObject::__upcast(ndptr),
                            ),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<HashNodeBaseHeapObject>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<Handle<HeapObject>, Handle<HeapObject>>,
    ) -> pair<HashIteratorHeapObject, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this))
            .call(*__hash_node::<Handle<HeapObject>, Handle<HeapObject>>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            HashNodeBaseHeapObject::__hash(__nd as *const HashNodeBaseHeapObject),
            __hash_node::<Handle<HeapObject>, Handle<HeapObject>>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = HashNodeBaseHeapObject::__ptr(__nd as *mut HashNodeBaseHeapObject);
            inserted = true;
        }
        pair::with_u1(HashIteratorHeapObject::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: Handle<HeapObject>) -> UniquePtrHeapObjectHandle {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrHeapObjectHandle::with_p_move(
            allocator_traits::<AllocatorHeapObjectHandle>::allocate::<
                __hash_node<Handle<HeapObject>, Handle<HeapObject>>,
            >(na, 1),
            __hash_node_destructor::<AllocatorHeapObjectHandle>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            Handle<HeapObject>,
            Handle<HeapObject>,
            AllocatorHeapObjectHandle,
            AllocatorHeapObjectHandle,
        >(UniquePtrHeapObjectHandle::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*UniquePtrHeapObjectHandle::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrHeapObjectHandle::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(*__hash_node::<Handle<HeapObject>, Handle<HeapObject>>::__get_value(
                UniquePtrHeapObjectHandle::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableModule {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut Handle<Module>,
    ) -> *mut HashNodeBaseModule {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArray::<
                BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseModule>>,
                *mut HashNodeBaseModule,
            >::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (HashNodeBaseModule::__hash(ndptr) == __hash
                        || __constrain_hash_2(HashNodeBaseModule::__hash(ndptr), bc) == chash)
                {
                    if HashNodeBaseModule::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            DirectHandle::<Module>::from_handle(
                                *__hash_node::<Handle<Module>, Handle<Module>>::__get_value(
                                    HashNodeBaseModule::__upcast(ndptr),
                                ),
                            ),
                            DirectHandle::<Module>::from_handle(*__value),
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<HashNodeBaseModule>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<Handle<Module>, Handle<Module>>,
    ) -> pair<HashIteratorModule, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(DirectHandle::<Module>::from_handle(*__hash_node::<
            Handle<Module>,
            Handle<Module>,
        >::__get_value(
            __nd
        )));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            HashNodeBaseModule::__hash(__nd as *const HashNodeBaseModule),
            __hash_node::<Handle<Module>, Handle<Module>>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = HashNodeBaseModule::__ptr(__nd as *mut HashNodeBaseModule);
            inserted = true;
        }
        pair::with_u1(HashIteratorModule::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: *const Handle<Module>) -> UniquePtrModuleZoneAllocator {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrModuleZoneAllocator::with_p_move(
            allocator_traits::<ZoneAllocatorModule>::allocate::<__hash_node<Handle<Module>, Handle<Module>>>(na, 1),
            __hash_node_destructor::<ZoneAllocatorModule>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<Handle<Module>, Handle<Module>, *mut ZoneAllocatorModule, ZoneAllocatorModule>(
            UniquePtrModuleZoneAllocator::deref(&raw const h),
            /* hash = */ 0,
            na,
            *__args,
        );
        (*UniquePtrModuleZoneAllocator::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrModuleZoneAllocator::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(DirectHandle::<Module>::from_handle(*__hash_node::<
                Handle<Module>,
                Handle<Module>,
            >::__get_value(
                UniquePtrModuleZoneAllocator::arrow(&raw const h),
            )));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_module(
        this: *mut Self,
        __args: *mut Handle<Module>,
    ) -> UniquePtrModuleZoneAllocator {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrModuleZoneAllocator::with_p_move(
            allocator_traits::<ZoneAllocatorModule>::allocate::<__hash_node<Handle<Module>, Handle<Module>>>(na, 1),
            __hash_node_destructor::<ZoneAllocatorModule>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<Handle<Module>, Handle<Module>, *mut ZoneAllocatorModule, ZoneAllocatorModule>(
            UniquePtrModuleZoneAllocator::deref(&raw const h),
            /* hash = */ 0,
            na,
            *__args,
        );
        (*UniquePtrModuleZoneAllocator::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrModuleZoneAllocator::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(DirectHandle::<Module>::from_handle(*__hash_node::<
                Handle<Module>,
                Handle<Module>,
            >::__get_value(
                UniquePtrModuleZoneAllocator::arrow(&raw const h),
            )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableStringHandleHash {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut Handle<String>,
    ) -> *mut HashNodeBaseString {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArray::<
                BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseString>>,
                *mut HashNodeBaseString,
            >::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (HashNodeBaseString::__hash(ndptr) == __hash
                        || __constrain_hash_2(HashNodeBaseString::__hash(ndptr), bc) == chash)
                {
                    if HashNodeBaseString::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<Handle<String>, Handle<String>>::__get_value(HashNodeBaseString::__upcast(
                                ndptr,
                            )),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<HashNodeBaseString>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<Handle<String>, Handle<String>>,
    ) -> pair<HashIteratorString, bool> {
        (*__nd).__hash =
            (*Self::hash_function_mut(this)).call(*__hash_node::<Handle<String>, Handle<String>>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            HashNodeBaseString::__hash(__nd as *const HashNodeBaseString),
            __hash_node::<Handle<String>, Handle<String>>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = HashNodeBaseString::__ptr(__nd as *mut HashNodeBaseString);
            inserted = true;
        }
        pair::with_u1(HashIteratorString::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(this: *mut Self, __k: *const Handle<String>) -> HashIteratorString {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::<
                BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseString>>,
                *mut HashNodeBaseString,
            >::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseString::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseString::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseString::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<Handle<String>, Handle<String>>::__get_value(HashNodeBaseString::__upcast(
                                nd,
                            )),
                            *__k,
                        )
                    {
                        return HashIteratorString::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: *const Handle<String>) -> UniquePtrStringHandle {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrStringHandle::with_p_move(
            allocator_traits::<ZoneAllocatorStringHashNode>::allocate::<__hash_node<Handle<String>, Handle<String>>>(
                na, 1,
            ),
            __hash_node_destructor::<ZoneAllocatorStringHashNode>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            Handle<String>,
            Handle<String>,
            *mut ZoneAllocatorStringHashNode,
            ZoneAllocatorStringHashNode,
        >(UniquePtrStringHandle::deref(&raw const h), /* hash = */ 0, na, *__args);
        (*UniquePtrStringHandle::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrStringHandle::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(*__hash_node::<Handle<String>, Handle<String>>::__get_value(
                UniquePtrStringHandle::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableStringStringHandleHash {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut Handle<String>,
    ) -> *mut HashNodeBaseString {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArray::<
                BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseString>>,
                *mut HashNodeBaseString,
            >::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (HashNodeBaseString::__hash(ndptr) == __hash
                        || __constrain_hash_2(HashNodeBaseString::__hash(ndptr), bc) == chash)
                {
                    if HashNodeBaseString::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            DirectHandle::<String>::from_handle(
                                *__hash_node::<Handle<String>, Handle<String>>::__get_value(
                                    HashNodeBaseString::__upcast(ndptr),
                                ),
                            ),
                            DirectHandle::<String>::from_handle(*__value),
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<HashNodeBaseString>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<Handle<String>, Handle<String>>,
    ) -> pair<HashIteratorString, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(DirectHandle::<String>::from_handle(*__hash_node::<
            Handle<String>,
            Handle<String>,
        >::__get_value(
            __nd
        )));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            HashNodeBaseString::__hash(__nd as *const HashNodeBaseString),
            __hash_node::<Handle<String>, Handle<String>>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = HashNodeBaseString::__ptr(__nd as *mut HashNodeBaseString);
            inserted = true;
        }
        pair::with_u1(HashIteratorString::with_node(existing_node), inserted)
    }

    pub unsafe fn find(this: *const Self, __k: *const Handle<String>) -> HashConstIteratorString {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(DirectHandle::<String>::from_handle(*__k));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::<
                BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseString>>,
                *mut HashNodeBaseString,
            >::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseString::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseString::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseString::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            DirectHandle::<String>::from_handle(
                                *__hash_node::<Handle<String>, Handle<String>>::__get_value(
                                    HashNodeBaseString::__upcast(nd),
                                ),
                            ),
                            DirectHandle::<String>::from_handle(*__k),
                        )
                    {
                        return HashConstIteratorString::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: *const Handle<String>) -> UniquePtrStringHandle {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrStringHandle::with_p_move(
            allocator_traits::<ZoneAllocatorStringHashNode>::allocate::<__hash_node<Handle<String>, Handle<String>>>(
                na, 1,
            ),
            __hash_node_destructor::<ZoneAllocatorStringHashNode>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            Handle<String>,
            Handle<String>,
            *mut ZoneAllocatorStringHashNode,
            ZoneAllocatorStringHashNode,
        >(UniquePtrStringHandle::deref(&raw const h), /* hash = */ 0, na, *__args);
        (*UniquePtrStringHandle::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrStringHandle::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(DirectHandle::<
            String,
        >::from_handle(
            *__hash_node::<Handle<String>, Handle<String>>::__get_value(UniquePtrStringHandle::arrow(&raw const h)),
        ));
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>> {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut TaggedHeapObject,
    ) -> *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayHeapObject::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(ndptr)
                        == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(__hash_node_base::<
                                *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
                            >::__upcast(
                                ndptr
                            )),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>>()
    }

    pub unsafe fn find(
        this: *const Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_const_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(TaggedObject::from_tagged_impl((*__k).base));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayHeapObject::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd)
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(__hash_node_base::<
                                *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe> {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut TaggedHeapObject,
    ) -> *mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayHeapObject::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(ndptr)
                        == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            TaggedObject::from_tagged_impl(
                                (*__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(__hash_node_base::<
                                    *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
                                >::__upcast(
                                    ndptr
                                )))
                                .base,
                            ),
                            TaggedObject::from_tagged_impl((*__value).base),
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>>()
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call(TaggedObject::from_tagged_impl((*__k).base));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayHeapObject::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd) == hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            TaggedObject::from_tagged_impl(
                                (*__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(__hash_node_base::<
                                    *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
                                >::__upcast(
                                    nd
                                )))
                                .base,
                            ),
                            TaggedObject::from_tagged_impl((*__k).base),
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn find(
        this: *const Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_const_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(TaggedObject::from_tagged_impl((*__k).base));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayHeapObject::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd)
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            TaggedObject::from_tagged_impl(
                                (*__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(__hash_node_base::<
                                    *mut __hash_node<TaggedHeapObject, TaggedHeapObject>,
                                >::__upcast(
                                    nd
                                )))
                                .base,
                            ),
                            TaggedObject::from_tagged_impl((*__k).base),
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>> {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut TaggedObject,
    ) -> *mut __hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayObject::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__hash(ndptr) == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<TaggedObject, TaggedObject>::__get_value(__hash_node_base::<
                                *mut __hash_node<TaggedObject, TaggedObject>,
                            >::__upcast(
                                ndptr
                            )),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<TaggedObject, TaggedObject>,
    ) -> PairObjectHashIterator {
        (*__nd).__hash =
            (*Self::hash_function_mut(this)).call(*__hash_node::<TaggedObject, TaggedObject>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>,
            ),
            __hash_node::<TaggedObject, TaggedObject>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>,
            );
            inserted = true;
        }
        PairObjectHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<TaggedObject, TaggedObject>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const TaggedObject,
    ) -> __hash_iterator<*mut __hash_node<TaggedObject, TaggedObject>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayObject::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__hash(nd) == hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<TaggedObject, TaggedObject>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<TaggedObject, TaggedObject>::__get_value(__hash_node_base::<
                                *mut __hash_node<TaggedObject, TaggedObject>,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: TaggedObject) -> UniquePtrObjectTagged {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrObjectTagged::with_p_move(
            allocator_traits::<allocator<__hash_node<TaggedObject, TaggedObject>>>::allocate::<
                __hash_node<TaggedObject, TaggedObject>,
            >(na, 1),
            __hash_node_destructor::<allocator<__hash_node<TaggedObject, TaggedObject>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            TaggedObject,
            TaggedObject,
            allocator<__hash_node<TaggedObject, TaggedObject>>,
            allocator<__hash_node<TaggedObject, TaggedObject>>,
        >(UniquePtrObjectTagged::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*UniquePtrObjectTagged::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrObjectTagged::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(*__hash_node::<TaggedObject, TaggedObject>::__get_value(
                UniquePtrObjectTagged::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableSourceTextModule {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut Tagged<SourceTextModule>,
    ) -> *mut HashNodeBaseSourceTextModule {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArray::<
                BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseSourceTextModule>>,
                *mut HashNodeBaseSourceTextModule,
            >::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (HashNodeBaseSourceTextModule::__hash(ndptr) == __hash
                        || __constrain_hash_2(HashNodeBaseSourceTextModule::__hash(ndptr), bc) == chash)
                {
                    if HashNodeBaseSourceTextModule::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<Tagged<SourceTextModule>, Tagged<SourceTextModule>>::__get_value(
                                HashNodeBaseSourceTextModule::__upcast(ndptr),
                            ),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<HashNodeBaseSourceTextModule>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>,
    ) -> pair<HashIteratorSourceTextModule, bool> {
        (*__nd).__hash =
            (*Self::hash_function_mut(this)).call(<Tagged<Module>>::from_tagged::<SourceTextModule>(*__hash_node::<
                Tagged<SourceTextModule>,
                Tagged<SourceTextModule>,
            >::__get_value(
                __nd
            )));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            HashNodeBaseSourceTextModule::__hash(__nd as *const HashNodeBaseSourceTextModule),
            __hash_node::<Tagged<SourceTextModule>, Tagged<SourceTextModule>>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = HashNodeBaseSourceTextModule::__ptr(__nd as *mut HashNodeBaseSourceTextModule);
            inserted = true;
        }
        pair::with_u1(HashIteratorSourceTextModule::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *const Tagged<SourceTextModule>,
    ) -> UniquePtrSourceTextModuleTagged {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrSourceTextModuleTagged::with_p_move(
            allocator_traits::<ZoneAllocatorSourceTextModuleHashNode>::allocate::<
                __hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>,
            >(na, 1),
            __hash_node_destructor::<ZoneAllocatorSourceTextModuleHashNode>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            Tagged<SourceTextModule>,
            Tagged<SourceTextModule>,
            *mut ZoneAllocatorSourceTextModuleHashNode,
            ZoneAllocatorSourceTextModuleHashNode,
        >(UniquePtrSourceTextModuleTagged::deref(&raw const h), /* hash = */ 0, na, *__args);
        (*UniquePtrSourceTextModuleTagged::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrSourceTextModuleTagged::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(<Tagged<Module>>::from_tagged::<SourceTextModule>(*__hash_node::<
                Tagged<SourceTextModule>,
                Tagged<SourceTextModule>,
            >::__get_value(
                UniquePtrSourceTextModuleTagged::arrow(&raw const h),
            )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableZoneAllocator<*mut Node, NodeHashCode, NodeEquals, *mut Node> {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut *mut Node,
    ) -> *mut __hash_node_base<*mut __hash_node<*mut Node, *mut Node>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayNodeHashNodeZoneAllocator::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(ndptr) == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<*mut Node, *mut Node>::__get_value(__hash_node_base::<
                                *mut __hash_node<*mut Node, *mut Node>,
                            >::__upcast(
                                ndptr
                            )),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<*mut Node, *mut Node>>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<*mut Node, *mut Node>,
    ) -> PairNodeHashNodeHashIterator {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(*__hash_node::<*mut Node, *mut Node>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<*mut Node, *mut Node>>,
            ),
            __hash_node::<*mut Node, *mut Node>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<*mut Node, *mut Node>>,
            );
            inserted = true;
        }
        PairNodeHashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<*mut Node, *mut Node>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const *mut Node,
    ) -> __hash_iterator<*mut __hash_node<*mut Node, *mut Node>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayNodeHashNodeZoneAllocator::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(nd) == hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<*mut Node, *mut Node>::__get_value(__hash_node_base::<
                                *mut __hash_node<*mut Node, *mut Node>,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: *const *mut Node) -> UniquePtrNodeHashNodeZoneAllocator {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrNodeHashNodeZoneAllocator::with_p_move(
            allocator_traits::<ZoneAllocator<__hash_node<*mut Node, *mut Node>>>::allocate::<
                __hash_node<*mut Node, *mut Node>,
            >(na, 1),
            __hash_node_destructor::<ZoneAllocator<__hash_node<*mut Node, *mut Node>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            *mut Node,
            *mut Node,
            *mut ZoneAllocator<__hash_node<*mut Node, *mut Node>>,
            ZoneAllocator<__hash_node<*mut Node, *mut Node>>,
        >(UniquePtrNodeHashNodeZoneAllocator::deref(&raw const h), /* hash = */ 0, na, *__args);
        (*UniquePtrNodeHashNodeZoneAllocator::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrNodeHashNodeZoneAllocator::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(
            *__hash_node::<*mut Node, *mut Node>::__get_value(UniquePtrNodeHashNodeZoneAllocator::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }
}

impl HashTableOpIndexOpIndexZoneAllocator {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut OpIndex,
    ) -> *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayOpIndexHashNodeZoneAllocator::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(ndptr) == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<OpIndex, OpIndex>::__get_value(__hash_node_base::<
                                *mut __hash_node<OpIndex, OpIndex>,
                            >::__upcast(
                                ndptr
                            )),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<OpIndex, OpIndex>>>()
    }

    pub unsafe fn __node_insert_unique_op_index(
        this: *mut Self,
        __nd: *mut __hash_node<OpIndex, OpIndex>,
    ) -> PairOpIndexHashNodeHashIterator {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(*__hash_node::<OpIndex, OpIndex>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>,
            ),
            __hash_node::<OpIndex, OpIndex>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>,
            );
            inserted = true;
        }
        PairOpIndexHashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<OpIndex, OpIndex>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn __node_handle_merge_unique(this: *mut Self, __source: *mut Self) {
        let mut it = Self::begin_mut(__source);
        while ne::<OpIndex, OpIndex>(it, Self::end_mut(__source)) {
            let src_ptr = __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__upcast(it.__node);
            let hash = (*Self::hash_function_mut(this)).call(*__hash_node::<OpIndex, OpIndex>::__get_value(src_ptr));
            let existing_node =
                Self::__node_insert_unique_prepare(this, hash, __hash_node::<OpIndex, OpIndex>::__get_value(src_ptr));
            let prev_iter = __hash_iterator::<*mut __hash_node<OpIndex, OpIndex>>::post_inc(&raw mut it, 0);
            if existing_node.is_null() {
                UniquePtrOpIndexHashNodeZoneAllocator::release(
                    &mut rt::scoped(Self::remove(
                        __source,
                        __hash_const_iterator::<*mut __hash_node<OpIndex, OpIndex>>::from___hash_node(prev_iter),
                    ))
                    .0,
                );
                (*src_ptr).__hash = hash;
                Self::__node_insert_unique_perform(this, src_ptr);
            }
        }
    }

    pub unsafe fn find(
        this: *const Self,
        __k: *const OpIndex,
    ) -> __hash_const_iterator<*mut __hash_node<OpIndex, OpIndex>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayOpIndexHashNodeZoneAllocator::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut __hash_node<OpIndex, OpIndex>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node::<OpIndex, OpIndex>::__get_value(__hash_node_base::<
                                *mut __hash_node<OpIndex, OpIndex>,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: *const OpIndex) -> UniquePtrOpIndexHashNodeZoneAllocator {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrOpIndexHashNodeZoneAllocator::with_p_move(
            allocator_traits::<ZoneAllocator<__hash_node<OpIndex, OpIndex>>>::allocate::<__hash_node<OpIndex, OpIndex>>(
                na, 1,
            ),
            __hash_node_destructor::<ZoneAllocator<__hash_node<OpIndex, OpIndex>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            OpIndex,
            OpIndex,
            *mut ZoneAllocator<__hash_node<OpIndex, OpIndex>>,
            ZoneAllocator<__hash_node<OpIndex, OpIndex>>,
        >(UniquePtrOpIndexHashNodeZoneAllocator::deref(&raw const h), /* hash = */ 0, na, *__args);
        (*UniquePtrOpIndexHashNodeZoneAllocator::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrOpIndexHashNodeZoneAllocator::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(
            *__hash_node::<OpIndex, OpIndex>::__get_value(UniquePtrOpIndexHashNodeZoneAllocator::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>> {
    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<*const MemoryChunk, *const MemoryChunk>,
    ) -> PairMemoryChunkHashIterator {
        (*__nd).__hash = (*Self::hash_function_mut(this))
            .call(*__hash_node::<*const MemoryChunk, *const MemoryChunk>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>,
            ),
            __hash_node::<*const MemoryChunk, *const MemoryChunk>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>,
            );
            inserted = true;
        }
        PairMemoryChunkHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const *const MemoryChunk,
    ) -> __hash_iterator<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayMemoryChunkHashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__hash(nd)
                        == hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<*const MemoryChunk, *const MemoryChunk>::__get_value(__hash_node_base::<
                                *mut __hash_node<*const MemoryChunk, *const MemoryChunk>,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn find(
        this: *const Self,
        __k: *const *const MemoryChunk,
    ) -> __hash_const_iterator<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayMemoryChunkHashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash
                        == __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__hash(nd)
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node::<*const MemoryChunk, *const MemoryChunk>::__get_value(__hash_node_base::<
                                *mut __hash_node<*const MemoryChunk, *const MemoryChunk>,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: *const MemoryChunk) -> UniquePtrMemoryChunkHashNode {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrMemoryChunkHashNode::with_p_move(
            allocator_traits::<allocator<__hash_node<*const MemoryChunk, *const MemoryChunk>>>::allocate::<
                __hash_node<*const MemoryChunk, *const MemoryChunk>,
            >(na, 1),
            __hash_node_destructor::<allocator<__hash_node<*const MemoryChunk, *const MemoryChunk>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            *const MemoryChunk,
            *const MemoryChunk,
            allocator<__hash_node<*const MemoryChunk, *const MemoryChunk>>,
            allocator<__hash_node<*const MemoryChunk, *const MemoryChunk>>,
        >(UniquePtrMemoryChunkHashNode::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*UniquePtrMemoryChunkHashNode::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrMemoryChunkHashNode::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(*__hash_node::<*const MemoryChunk, *const MemoryChunk>::__get_value(
                UniquePtrMemoryChunkHashNode::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableU32ContextHash {
    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeU32Usize,
    ) -> pair<__hash_iterator<*mut HashNodeU32Usize>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(*HashNodeU32Usize::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeU32Usize>::__hash(__nd as *const __hash_node_base<*mut HashNodeU32Usize>),
            HashNodeU32Usize::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node =
                __hash_node_base::<*mut HashNodeU32Usize>::__ptr(__nd as *mut __hash_node_base<*mut HashNodeU32Usize>);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeU32Usize>::with_node(existing_node), inserted)
    }

    pub unsafe fn find(this: *const Self, __k: *const usize) -> __hash_const_iterator<*mut HashNodeU32Usize> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayUsizeHashValueType_8::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeU32Usize>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeU32Usize>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeU32Usize>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y(
                            *HashNodeU32Usize::__get_value(__hash_node_base::<*mut HashNodeU32Usize>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: usize,
        __args_2: u32,
    ) -> unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>>::with_p_move(
            allocator_traits::<allocator<HashNodeU32Usize>>::allocate::<HashNodeU32Usize>(na, 1),
            __hash_node_destructor::<allocator<HashNodeU32Usize>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            __hash_value_type<usize, u32>,
            usize,
            u32,
            allocator<HashNodeU32Usize>,
            usize,
            u32,
            allocator<HashNodeU32Usize>,
            *mut usize,
            u32,
        >(
            <unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
            __args_2,
        );
        (*<unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeU32Usize, __hash_node_destructor<allocator<HashNodeU32Usize>>>>::arrow(&raw const h))
            .__hash =
            (*Self::hash_function_mut(this)).call(*HashNodeU32Usize::__get_value(<unique_ptr_2<
                HashNodeU32Usize,
                __hash_node_destructor<allocator<HashNodeU32Usize>>,
            >>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl
    __hash_table<
        HashValueTypeHeapObject,
        UnorderedMapHasherHeapObjectUnorderedSet,
        UnorderedMapEqualHeapObjectUnorderedSet,
        PairBasePageConst,
    >
{
    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>,
    ) -> PairBasePageHashIterator {
        (*__nd).__hash = (*Self::hash_function_mut(this))
            .call(*__hash_node::<HashValueTypeHeapObject, PairBasePageConst>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>,
            ),
            __hash_node::<HashValueTypeHeapObject, PairBasePageConst>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>,
            );
            inserted = true;
        }
        PairBasePageHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const *mut BasePage,
    ) -> __hash_iterator<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayBasePage::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__hash(nd)
                        == hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__hash(
                                nd,
                            ),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__hash(nd) == hash && (*Self::key_eq_mut(this)).call_y(*__hash_node::<HashValueTypeHeapObject, PairBasePageConst>::__get_value(__hash_node_base::<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>::__upcast(nd)), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut *mut BasePage,
        __args_2: *mut unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>,
    ) -> UniquePtrBasePageHashValueType {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrBasePageHashValueType::with_p_move(
            allocator_traits::<allocator<__hash_node<HashValueTypeHeapObject, PairBasePageConst>>>::allocate::<
                __hash_node<HashValueTypeHeapObject, PairBasePageConst>,
            >(na, 1),
            __hash_node_destructor::<allocator<__hash_node<HashValueTypeHeapObject, PairBasePageConst>>>::new(
                na, false,
            ),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            HashValueTypeHeapObject,
            *mut BasePage,
            unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>,
            allocator<__hash_node<HashValueTypeHeapObject, PairBasePageConst>>,
            *mut BasePage,
            *mut unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>,
            allocator<__hash_node<HashValueTypeHeapObject, PairBasePageConst>>,
            *mut *mut BasePage,
            unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>,
        >(UniquePtrBasePageHashValueType::deref(&raw const h), /* hash = */ 0, *na, *__args, __args_2);
        (*UniquePtrBasePageHashValueType::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrBasePageHashValueType::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(
            *__hash_node::<HashValueTypeHeapObject, PairBasePageConst>::__get_value(
                UniquePtrBasePageHashValueType::arrow(&raw const h),
            ),
        );
        core::mem::forget(_h);
        h
    }
}

impl HashTableUsizePair {
    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeUsizePair,
    ) -> pair<__hash_iterator<*mut HashNodeUsizePair>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(HashNodeUsizePair::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare_ptr(
            this,
            __hash_node_base::<*mut HashNodeUsizePair>::__hash(__nd as *const __hash_node_base<*mut HashNodeUsizePair>),
            HashNodeUsizePair::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeUsizePair>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeUsizePair>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeUsizePair>::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const *mut MemoryChunk>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::with_p_move(
                allocator_traits::<allocator<HashNodeUsizePair>>::allocate::<HashNodeUsizePair>(na, 1),
                __hash_node_destructor::<allocator<HashNodeUsizePair>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            *mut MemoryChunk,
            VectorUsizePairUsize,
            allocator<HashNodeUsizePair>,
            tuple_1<*const *mut MemoryChunk>,
            tuple_0,
            *const *mut MemoryChunk,
        >(
            <unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeUsizePair, __hash_node_destructor<allocator<HashNodeUsizePair>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call(HashNodeUsizePair::__get_value(<unique_ptr_2<
            HashNodeUsizePair,
            __hash_node_destructor<allocator<HashNodeUsizePair>>,
        >>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey {
    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    ) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>, bool> {
        (*__nd).__hash = (*Self::hash_function_mut(this))
            .call(HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare_pair_2(
            this,
            __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
            ),
            HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
            );
            inserted = true;
        }
        pair::with_u1(
            __hash_iterator::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const ImportWrapperCacheKey,
    ) -> __hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayImportWrapperCacheKey::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__hash(nd)
                        == hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>::__hash(nd)
                        == hash
                        && (*Self::key_eq_mut(this)).call_y_pair_2(
                            HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey::__get_value(__hash_node_base::<
                                *mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                            >::__upcast(
                                nd
                            )),
                            __k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const ImportWrapperCacheKey>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
        __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
    > {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
            __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>::allocate::<
                HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
            >(na, 1),
            __hash_node_destructor::<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            ImportWrapperCacheKey,
            weak_ptr<WasmWrapperHandle>,
            allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>,
            tuple_1<*const ImportWrapperCacheKey>,
            tuple_0,
            *const ImportWrapperCacheKey,
        >(
            <unique_ptr_2<
                HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
            >>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<
            HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
            __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
            __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
        >>::arrow(&raw const h))
        .__hash = (*Self::hash_function_mut(this)).call(
            HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey::__get_value(<unique_ptr_2<
                HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                __hash_node_destructor<allocator<HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>>,
            >>::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<String16, HashString16, equal_to<String16>> {
    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<String16, String16>,
    ) -> PairString16HashNodeHashIterator {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call(__hash_node::<String16, String16>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare_ref(
            this,
            __hash_node_base::<*mut __hash_node<String16, String16>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<String16, String16>>,
            ),
            __hash_node::<String16, String16>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<String16, String16>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<String16, String16>>,
            );
            inserted = true;
        }
        PairString16HashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<String16, String16>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const String16,
    ) -> __hash_iterator<*mut __hash_node<String16, String16>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayString16HashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<String16, String16>>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut __hash_node<String16, String16>>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut __hash_node<String16, String16>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_2(
                            __hash_node::<String16, String16>::__get_value(__hash_node_base::<
                                *mut __hash_node<String16, String16>,
                            >::__upcast(nd)),
                            __k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn find(
        this: *const Self,
        __k: *const String16,
    ) -> __hash_const_iterator<*mut __hash_node<String16, String16>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayString16HashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut __hash_node<String16, String16>>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut __hash_node<String16, String16>>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut __hash_node<String16, String16>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_2(
                            __hash_node::<String16, String16>::__get_value(__hash_node_base::<
                                *mut __hash_node<String16, String16>,
                            >::__upcast(nd)),
                            __k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: *const String16) -> UniquePtrString16HashNode {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrString16HashNode::with_p_move(
            allocator_traits::<allocator<__hash_node<String16, String16>>>::allocate::<__hash_node<String16, String16>>(
                na, 1,
            ),
            __hash_node_destructor::<allocator<__hash_node<String16, String16>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ref::<String16, String16, *const String16, (), false, (), ()>(
            UniquePtrString16HashNode::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*UniquePtrString16HashNode::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrString16HashNode::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call(__hash_node::<String16, String16>::__get_value(UniquePtrString16HashNode::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTablePackNode {
    pub unsafe fn __node_handle_merge_unique(this: *mut Self, __source: *mut Self) {
        let mut it = Self::begin_mut(__source);
        while ne::<__hash_value_type<OpIndex, *mut PackNode>, pair<OpIndex, *mut PackNode>>(it, Self::end_mut(__source))
        {
            let src_ptr = __hash_node_base::<*mut HashNodePackNode>::__upcast(it.__node);
            let hash = (*Self::hash_function_mut(this)).call(*HashNodePackNode::__get_value(src_ptr));
            let existing_node = Self::__node_insert_unique_prepare(this, hash, HashNodePackNode::__get_value(src_ptr));
            let prev_iter = __hash_iterator::<*mut HashNodePackNode>::post_inc(&raw mut it, 0);
            if existing_node.is_null() {
                <unique_ptr_2<HashNodePackNode, __hash_node_destructor<ZoneAllocator<HashNodePackNode>>>>::release(
                    &mut rt::scoped(Self::remove(
                        __source,
                        __hash_const_iterator::<*mut HashNodePackNode>::from___hash_node(prev_iter),
                    ))
                    .0,
                );
                (*src_ptr).__hash = hash;
                Self::__node_insert_unique_perform(this, src_ptr);
            }
        }
    }

    pub unsafe fn find_mut_op_index(this: *mut Self, __k: *const OpIndex) -> __hash_iterator<*mut HashNodePackNode> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayOpIndexHashValueType_3::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodePackNode>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodePackNode>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodePackNode>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y_op_index(
                            *HashNodePackNode::__get_value(__hash_node_base::<*mut HashNodePackNode>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }
}

impl HashTableOpIndexDoublyThreadedList {
    pub unsafe fn find_mut_i32(
        this: *mut Self,
        __k: *const i32,
    ) -> __hash_iterator<*mut HashNodeOpIndexDoublyThreadedList> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x_i32(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayI32HashValueTypeZoneAllocator::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeOpIndexDoublyThreadedList>::__hash(nd) == hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut HashNodeOpIndexDoublyThreadedList>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut HashNodeOpIndexDoublyThreadedList>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y_pair(
                            HashNodeOpIndexDoublyThreadedList::__get_value(__hash_node_base::<
                                *mut HashNodeOpIndexDoublyThreadedList,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __construct_node_i32(
        this: *mut Self,
        __args: *mut pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>,
    ) -> unique_ptr_2<
        HashNodeOpIndexDoublyThreadedList,
        __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
    > {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeOpIndexDoublyThreadedList,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>::allocate::<
                HashNodeOpIndexDoublyThreadedList,
            >(na, 1),
            __hash_node_destructor::<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_zone_allocator::<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>(
            <unique_ptr_2<
                HashNodeOpIndexDoublyThreadedList,
                __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
            >>::deref(&raw const h),
            /* hash = */ 0,
            na,
            __args,
        );
        (*<unique_ptr_2<
            HashNodeOpIndexDoublyThreadedList,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodeOpIndexDoublyThreadedList,
            __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
        >>::arrow(&raw const h))
        .__hash =
            (*Self::hash_function_mut(this)).call_i32_2(HashNodeOpIndexDoublyThreadedList::__get_value(<unique_ptr_2<
                HashNodeOpIndexDoublyThreadedList,
                __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>,
            >>::arrow(
                &raw const h
            )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableFunctionTypeFeedback {
    pub unsafe fn find_mut_u32(this: *mut Self, __k: *const u32) -> __hash_iterator<*mut HashNodeFunctionTypeFeedback> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayU32HashValueTypeAllocator_8::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeFunctionTypeFeedback>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeFunctionTypeFeedback>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeFunctionTypeFeedback>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y_u32(
                            HashNodeFunctionTypeFeedback::__get_value(__hash_node_base::<
                                *mut HashNodeFunctionTypeFeedback,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }
}

impl HashTableU32Builtin {
    pub unsafe fn find_mut_builtin_hash_value_type(
        this: *mut Self,
        __k: *const Builtin,
    ) -> __hash_iterator<*mut HashNodeU32Builtin> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x_builtin(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayBuiltin_3::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeU32Builtin>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeU32Builtin>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeU32Builtin>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            *HashNodeU32Builtin::__get_value(__hash_node_base::<*mut HashNodeU32Builtin>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }
}

impl HashTableStrHeapObject {
    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_iterator<*mut HashNodeStrHeapObject> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayHeapObjectTagged::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeStrHeapObject>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeStrHeapObject>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeStrHeapObject>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            *HashNodeStrHeapObject::__get_value(
                                __hash_node_base::<*mut HashNodeStrHeapObject>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }
}

impl HashTableUsizeUsize {
    pub unsafe fn find_mut(this: *mut Self, __k: *const usize) -> __hash_iterator<*mut __hash_node<usize, usize>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*(Self::hash_function_mut(this) as *const __hash_impl<usize>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayUsizeHashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<usize, usize>>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut __hash_node<usize, usize>>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut __hash_node<usize, usize>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<usize, usize>::__get_value(
                                __hash_node_base::<*mut __hash_node<usize, usize>>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }
}

impl HashTableNodeNodeZoneAllocator {
    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const *mut Node,
    ) -> __hash_iterator<*mut __hash_node<*mut Node, *mut Node>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*Self::hash_function_mut(this)).call_3::<Node>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayNodeHashNodeZoneAllocator::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(nd) == hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<*mut Node, *mut Node>::__get_value(__hash_node_base::<
                                *mut __hash_node<*mut Node, *mut Node>,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn find(
        this: *const Self,
        __k: *const *mut Node,
    ) -> __hash_const_iterator<*mut __hash_node<*mut Node, *mut Node>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_3::<Node>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayNodeHashNodeZoneAllocator::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(nd)
                        || __constrain_hash_2(
                            __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*mut Node, *mut Node>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node::<*mut Node, *mut Node>::__get_value(__hash_node_base::<
                                *mut __hash_node<*mut Node, *mut Node>,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn erase(
        this: *mut Self,
        __p: __hash_const_iterator<*mut __hash_node<*mut Node, *mut Node>>,
    ) -> __hash_iterator<*mut __hash_node<*mut Node, *mut Node>> {
        let np = __p.__node;
        rt::check!(ne_hash_const_iterator::<*mut Node, *mut Node>(__p, __hash_const_iterator::<*mut __hash_node<*mut Node, *mut Node>>::from___hash_node(Self::end_mut(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator::<*mut __hash_node<*mut Node, *mut Node>>::with_node(np);
        __hash_iterator::<*mut __hash_node<*mut Node, *mut Node>>::inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut UniquePtrNodeHashNodeZoneAllocator;
        r
    }

    pub unsafe fn __erase_unique(this: *mut Self, __k: *const *mut Node) -> usize {
        let i = Self::find_mut(this, __k);
        if eq::<*mut Node, *mut Node>(i, Self::end_mut(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator::<*mut __hash_node<*mut Node, *mut Node>>::from___hash_node(i));
        1
    }
}

impl HashTableConstant {
    pub unsafe fn find(this: *const Self, __k: *const i32) -> __hash_const_iterator<*mut HashNodeConstant> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_i32(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayI32HashValueTypeZoneAllocator_2::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeConstant>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeConstant>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeConstant>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_pair(
                            HashNodeConstant::__get_value(__hash_node_base::<*mut HashNodeConstant>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node_constant(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut Constant,
    ) -> unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::with_p_move(
                allocator_traits::<ZoneAllocator<HashNodeConstant>>::allocate::<HashNodeConstant>(na, 1),
                __hash_node_destructor::<ZoneAllocator<HashNodeConstant>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            __hash_value_type<i32, Constant>,
            i32,
            Constant,
            *mut ZoneAllocator<HashNodeConstant>,
            i32,
            Constant,
            ZoneAllocator<HashNodeConstant>,
            *mut i32,
            *mut Constant,
        >(
            <unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            na,
            *__args,
            *__args_2,
        );
        (*<unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call_i32_2(HashNodeConstant::__get_value(<unique_ptr_2<
            HashNodeConstant,
            __hash_node_destructor<ZoneAllocator<HashNodeConstant>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_i32(
        this: *mut Self,
        __hash: usize,
        __args: *mut i32,
        __args_2: *mut Constant,
    ) -> unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::with_p_move(
                allocator_traits::<ZoneAllocator<HashNodeConstant>>::allocate::<HashNodeConstant>(na, 1),
                __hash_node_destructor::<ZoneAllocator<HashNodeConstant>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize::<
            i32,
            Constant,
            *mut ZoneAllocator<HashNodeConstant>,
            i32,
            Constant,
            ZoneAllocator<HashNodeConstant>,
            *mut i32,
            *mut Constant,
        >(
            <unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::deref(
                &raw const h,
            ),
            /* hash = */ __hash,
            na,
            *__args,
            *__args_2,
        );
        (*<unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableHeapObjectTagged {
    pub unsafe fn find(
        this: *const Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_const_iterator<*mut HashNodeHeapObject> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayHeapObjectTagged_2::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeHeapObject>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeHeapObject>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeHeapObject>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y(
                            *HashNodeHeapObject::__get_value(__hash_node_base::<*mut HashNodeHeapObject>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableValueType {
    pub unsafe fn find(this: *const Self, __k: *const OpIndex) -> __hash_const_iterator<*mut HashNodeValueType> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayOpIndexHashValueType_5::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeValueType>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeValueType>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeValueType>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_op_index(
                            *HashNodeValueType::__get_value(__hash_node_base::<*mut HashNodeValueType>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableInlinedAllocationZoneUnorderedSet {
    pub unsafe fn find(
        this: *const Self,
        __k: *const *mut InlinedAllocation,
    ) -> __hash_const_iterator<*mut HashNodeInlinedAllocation> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_ptr::<InlinedAllocation>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayInlinedAllocationHashValueType::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y(
                            *HashNodeInlinedAllocation::__get_value(
                                __hash_node_base::<*mut HashNodeInlinedAllocation>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node_inlined_allocation(
        this: *mut Self,
        __args: *mut pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>,
    ) -> unique_ptr_2<HashNodeInlinedAllocation, __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeInlinedAllocation,
            __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeInlinedAllocation>>::allocate::<HashNodeInlinedAllocation>(na, 1),
            __hash_node_destructor::<ZoneAllocator<HashNodeInlinedAllocation>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<__hash_value_type<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>, pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>, *mut ZoneAllocator<HashNodeInlinedAllocation>, ZoneAllocator<HashNodeInlinedAllocation>>(<unique_ptr_2<HashNodeInlinedAllocation, __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>>>::deref(&raw const h), /* hash = */ 0, na, *__args);
        (*<unique_ptr_2<HashNodeInlinedAllocation, __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeInlinedAllocation, __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>>>::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call_ptr::<InlinedAllocation>(*HashNodeInlinedAllocation::__get_value(<unique_ptr_2<HashNodeInlinedAllocation, __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>>>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableU8 {
    pub unsafe fn __construct_node_u8(
        this: *mut Self,
        __args: *mut *const WasmCode,
        __args_2: *mut UniqueArray<u8>,
    ) -> unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::with_p_move(
            allocator_traits::<allocator<HashNodeU8>>::allocate::<HashNodeU8>(na, 1),
            __hash_node_destructor::<allocator<HashNodeU8>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            __hash_value_type<*const WasmCode, UniqueArray<u8>>,
            *const WasmCode,
            UniqueArray<u8>,
            allocator<HashNodeU8>,
            *const WasmCode,
            *mut UniqueArray<u8>,
            allocator<HashNodeU8>,
            *mut *const WasmCode,
            UniqueArray<u8>,
        >(
            <unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            __args_2,
        );
        (*<unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::get_deleter(&raw mut h))
            .__value_constructed = true;
        (*<unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>>>::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call_ptr(HashNodeU8::__get_value(<unique_ptr_2<
                HashNodeU8,
                __hash_node_destructor<allocator<HashNodeU8>>,
            >>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableBackingStore {
    pub unsafe fn __construct_node_void(
        this: *mut Self,
        __args: *mut pair<*const rt::c_void, weak_ptr<BackingStore>>,
    ) -> unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>>::with_p_move(
                allocator_traits::<allocator<HashNodeBackingStore>>::allocate::<HashNodeBackingStore>(na, 1),
                __hash_node_destructor::<allocator<HashNodeBackingStore>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ref::<
            __hash_value_type<*const rt::c_void, weak_ptr<BackingStore>>,
            pair<*const rt::c_void, weak_ptr<BackingStore>>,
            *mut pair<*const rt::c_void, weak_ptr<BackingStore>>,
            (),
            false,
            (),
            (),
        >(
            <unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*<unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeBackingStore, __hash_node_destructor<allocator<HashNodeBackingStore>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call_ptr(HashNodeBackingStore::__get_value(<unique_ptr_2<
            HashNodeBackingStore,
            __hash_node_destructor<allocator<HashNodeBackingStore>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableV8DebuggerBarrier {
    pub unsafe fn __construct_node_i32_hash_value_type_v8_debugger_barrier(
        this: *mut Self,
        __args: *mut pair<i32, weak_ptr<V8DebuggerBarrier>>,
    ) -> unique_ptr_2<HashNodeV8DebuggerBarrier, __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeV8DebuggerBarrier,
            __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeV8DebuggerBarrier>>::allocate::<HashNodeV8DebuggerBarrier>(na, 1),
            __hash_node_destructor::<allocator<HashNodeV8DebuggerBarrier>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ref::<__hash_value_type<i32, weak_ptr<V8DebuggerBarrier>>, pair<i32, weak_ptr<V8DebuggerBarrier>>, *mut pair<i32, weak_ptr<V8DebuggerBarrier>>, (), false, (), ()>(<unique_ptr_2<HashNodeV8DebuggerBarrier, __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>>>::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*<unique_ptr_2<HashNodeV8DebuggerBarrier, __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeV8DebuggerBarrier, __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>>>::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(HashNodeV8DebuggerBarrier::__get_value(<unique_ptr_2<HashNodeV8DebuggerBarrier, __hash_node_destructor<allocator<HashNodeV8DebuggerBarrier>>>>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableI32SmallVector {
    pub unsafe fn __construct_node_i32_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>>::with_p_move(allocator_traits::<allocator<HashNodeI32SmallVector>>::allocate::<HashNodeI32SmallVector>(na, 1), __hash_node_destructor::<allocator<HashNodeI32SmallVector>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type_i32(
            <unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call(HashNodeI32SmallVector::__get_value(<unique_ptr_2<
            HashNodeI32SmallVector,
            __hash_node_destructor<allocator<HashNodeI32SmallVector>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_tuple_i32(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>>::with_p_move(allocator_traits::<allocator<HashNodeI32SmallVector>>::allocate::<HashNodeI32SmallVector>(na, 1), __hash_node_destructor::<allocator<HashNodeI32SmallVector>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_i32_hash_value_type_usize(
            <unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>>::deref(
                &raw const h,
            ),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableScriptData {
    pub unsafe fn __construct_node_i32_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut i32>,
        __args_3: *mut TupleScript,
    ) -> unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::with_p_move(
                allocator_traits::<allocator<HashNodeScriptData>>::allocate::<HashNodeScriptData>(na, 1),
                __hash_node_destructor::<allocator<HashNodeScriptData>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            i32,
            AllocationTrackerScriptData,
            allocator<HashNodeScriptData>,
            tuple_1_2<*mut i32>,
            *mut TupleScript,
            (),
        >(
            <unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            __args_3,
        );
        (*<unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::arrow(
            &raw const h,
        ))
        .__hash =
            (*Self::hash_function_mut(this)).call(HashNodeScriptData::__get_value(<unique_ptr_2<
                HashNodeScriptData,
                __hash_node_destructor<allocator<HashNodeScriptData>>,
            >>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_script(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut i32>,
        __args_3: *mut TupleScript,
    ) -> unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::with_p_move(
                allocator_traits::<allocator<HashNodeScriptData>>::allocate::<HashNodeScriptData>(na, 1),
                __hash_node_destructor::<allocator<HashNodeScriptData>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_5::<
            HashNodeScriptData,
            usize,
            allocator<HashNodeScriptData>,
            piecewise_construct_t,
            tuple_1_2<*mut i32>,
            *mut TupleScript,
            (),
        >(
            <unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::deref(
                &raw const h,
            ),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            __args_3,
        );
        (*<unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableV8DebuggerId {
    pub unsafe fn __construct_node_i32_hash_value_type_v8_debugger_id(
        this: *mut Self,
        __args: *mut pair<i32, V8DebuggerId>,
    ) -> unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::with_p_move(
                allocator_traits::<allocator<HashNodeV8DebuggerId>>::allocate::<HashNodeV8DebuggerId>(na, 1),
                __hash_node_destructor::<allocator<HashNodeV8DebuggerId>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type::<
            i32,
            V8DebuggerId,
            allocator<HashNodeV8DebuggerId>,
            *mut pair<i32, V8DebuggerId>,
            allocator<HashNodeV8DebuggerId>,
        >(
            <unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*<unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeV8DebuggerId, __hash_node_destructor<allocator<HashNodeV8DebuggerId>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call(HashNodeV8DebuggerId::__get_value(<unique_ptr_2<
            HashNodeV8DebuggerId,
            __hash_node_destructor<allocator<HashNodeV8DebuggerId>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableFixedUInt16Array {
    pub unsafe fn __construct_node_fixed_uint16_array(
        this: *mut Self,
        __args: *const u32,
        __args_2: *mut Handle<FixedUInt16Array>,
    ) -> unique_ptr_2<HashNodeFixedUInt16Array, __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeFixedUInt16Array,
            __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeFixedUInt16Array>>::allocate::<HashNodeFixedUInt16Array>(na, 1),
            __hash_node_destructor::<ZoneAllocator<HashNodeFixedUInt16Array>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<__hash_value_type<u32, Handle<FixedUInt16Array>>, u32, Handle<FixedUInt16Array>, *mut ZoneAllocator<HashNodeFixedUInt16Array>, u32, Handle<FixedUInt16Array>, ZoneAllocator<HashNodeFixedUInt16Array>, *const u32, *mut Handle<FixedUInt16Array>>(<unique_ptr_2<HashNodeFixedUInt16Array, __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>>>::deref(&raw const h), /* hash = */ 0, na, *__args, *__args_2);
        (*<unique_ptr_2<HashNodeFixedUInt16Array, __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeFixedUInt16Array, __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>>>::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(*HashNodeFixedUInt16Array::__get_value(<unique_ptr_2<HashNodeFixedUInt16Array, __hash_node_destructor<ZoneAllocator<HashNodeFixedUInt16Array>>>>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableVirtualObjectU32 {
    pub unsafe fn __construct_node_u32(
        this: *mut Self,
        __args: *mut pair<u32, *mut VirtualObject>,
    ) -> unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeVirtualObjectU32,
            __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeVirtualObjectU32>>::allocate::<HashNodeVirtualObjectU32>(na, 1),
            __hash_node_destructor::<ZoneAllocator<HashNodeVirtualObjectU32>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type::<u32, *mut VirtualObject, *mut ZoneAllocator<HashNodeVirtualObjectU32>, pair<u32, *mut VirtualObject>, ZoneAllocator<HashNodeVirtualObjectU32>>(<unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>>>::deref(&raw const h), /* hash = */ 0, na, *__args);
        (*<unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        (*<unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>>>::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(*HashNodeVirtualObjectU32::__get_value(<unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>>>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_u32(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<u32, *mut VirtualObject>,
    ) -> unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeVirtualObjectU32,
            __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeVirtualObjectU32>>::allocate::<HashNodeVirtualObjectU32>(na, 1),
            __hash_node_destructor::<ZoneAllocator<HashNodeVirtualObjectU32>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_hash_value_type::<u32, *mut VirtualObject, *mut ZoneAllocator<HashNodeVirtualObjectU32>, pair<u32, *mut VirtualObject>, ZoneAllocator<HashNodeVirtualObjectU32>>(<unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>>>::deref(&raw const h), /* hash = */ __hash, na, *__args);
        (*<unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableIsizeMutablePage {
    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut *mut MutablePage>,
        __args_3: tuple_0,
    ) -> unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::with_p_move(
            allocator_traits::<allocator<HashNodeIsize>>::allocate::<HashNodeIsize>(na, 1),
            __hash_node_destructor::<allocator<HashNodeIsize>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            *mut MutablePage,
            isize,
            allocator<HashNodeIsize>,
            tuple_1_2<*mut *mut MutablePage>,
            tuple_0,
            (),
        >(
            <unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
            __args_2,
            __args_3,
        );
        (*<unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::get_deleter(&raw mut h))
            .__value_constructed = true;
        (*<unique_ptr_2<HashNodeIsize, __hash_node_destructor<allocator<HashNodeIsize>>>>::arrow(&raw const h))
            .__hash =
            (*Self::hash_function_mut(this)).call(*HashNodeIsize::__get_value(<unique_ptr_2<
                HashNodeIsize,
                __hash_node_destructor<allocator<HashNodeIsize>>,
            >>::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<HashValueTypeTypedSlots, UnorderedMapHasherTypedSlots, UnorderedMapEqualTypedSlots, PairMutablePage> {
    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const *mut MutablePage>,
        __args_3: *mut tuple_0,
    ) -> UniquePtrMutablePage {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrMutablePage::with_p_move(
            allocator_traits::<allocator<__hash_node<HashValueTypeTypedSlots, PairMutablePage>>>::allocate::<
                __hash_node<HashValueTypeTypedSlots, PairMutablePage>,
            >(na, 1),
            __hash_node_destructor::<allocator<__hash_node<HashValueTypeTypedSlots, PairMutablePage>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            *mut MutablePage,
            unique_ptr<TypedSlots, default_delete<TypedSlots>>,
            allocator<__hash_node<HashValueTypeTypedSlots, PairMutablePage>>,
            tuple_1<*const *mut MutablePage>,
            tuple_0,
            (),
        >(UniquePtrMutablePage::deref(&raw const h), /* hash = */ 0, *na, *__args, *__args_2, *__args_3);
        (*UniquePtrMutablePage::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrMutablePage::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this)).call(*__hash_node::<
            HashValueTypeTypedSlots,
            PairMutablePage,
        >::__get_value(
            UniquePtrMutablePage::arrow(&raw const h),
        ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableBaseData {
    pub unsafe fn __construct_node_op_index(
        this: *mut Self,
        __args: *mut pair<OpIndex, BaseData>,
    ) -> unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::with_p_move(
                allocator_traits::<ZoneAllocator<HashNodeBaseData>>::allocate::<HashNodeBaseData>(na, 1),
                __hash_node_destructor::<ZoneAllocator<HashNodeBaseData>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_zone_allocator::<OpIndex, BaseData>(
            <unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::deref(
                &raw const h,
            ),
            /* hash = */ 0,
            na,
            __args,
        );
        (*<unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>>>::arrow(
            &raw const h,
        ))
        .__hash = (*Self::hash_function_mut(this)).call_pair(HashNodeBaseData::__get_value(<unique_ptr_2<
            HashNodeBaseData,
            __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle {
    pub unsafe fn __construct_node_wasm_wrapper_handle(
        this: *mut Self,
        __args: *mut shared_ptr<WasmWrapperHandle>,
    ) -> UniquePtrWasmWrapperHandle {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrWasmWrapperHandle::with_p_move(
            allocator_traits::<AllocatorWasmWrapperHandle>::allocate::<
                __hash_node<shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>>,
            >(na, 1),
            __hash_node_destructor::<AllocatorWasmWrapperHandle>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ref::<
            shared_ptr<WasmWrapperHandle>,
            shared_ptr<WasmWrapperHandle>,
            *mut shared_ptr<WasmWrapperHandle>,
            (),
            false,
            (),
            (),
        >(UniquePtrWasmWrapperHandle::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*UniquePtrWasmWrapperHandle::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrWasmWrapperHandle::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(*__hash_node::<
                shared_ptr<WasmWrapperHandle>,
                shared_ptr<WasmWrapperHandle>,
            >::__get_value(UniquePtrWasmWrapperHandle::arrow(
                &raw const h,
            )));
        core::mem::forget(_h);
        h
    }
}

impl HashTableCodeToLogPerModule {
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        rt::check!(memory::eq::<HashNodeCodeToLogPerModule>(*Self::__node_alloc_mut(this), *Self::__node_alloc_mut(__u)), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:2089: libc++ Hardening assertion __node_traits::propagate_on_container_swap::value || this->__node_alloc() == __u.__node_alloc() failed: unordered container::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr()));
        let npp = UniquePtrArrayNativeModuleHashValueType_4::release(&raw mut (*this).__bucket_list);
        UniquePtrArrayNativeModuleHashValueType_4::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            UniquePtrArrayNativeModuleHashValueType_4::release(&raw mut (*__u).__bucket_list),
        );
        UniquePtrArrayNativeModuleHashValueType_4::reset_with_ptr(&raw mut (*__u).__bucket_list, npp);
        swap_mut::<usize>(
            __bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut HashNodeCodeToLogPerModule>>>::size_mut(
                UniquePtrArrayNativeModuleHashValueType_4::get_deleter_mut(&raw mut (*this).__bucket_list),
            ),
            __bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut HashNodeCodeToLogPerModule>>>::size_mut(
                UniquePtrArrayNativeModuleHashValueType_4::get_deleter_mut(&raw mut (*__u).__bucket_list),
            ),
        );
        swap_mut::<*mut __hash_node_base<*mut HashNodeCodeToLogPerModule>>(
            &raw mut (*this).__first_node.__next,
            &raw mut (*__u).__first_node.__next,
        );
        swap_mut::<usize>(&raw mut (*this).__size, &raw mut (*__u).__size);
        swap(
            &raw mut (*this).__bucket_list as *mut UnorderedMapHasherCodeToLogPerModule,
            &raw mut (*__u).__bucket_list as *mut UnorderedMapHasherCodeToLogPerModule,
        );
        swap_mut::<f32>(&raw mut (*this).__max_load_factor, &raw mut (*__u).__max_load_factor);
        swap_unordered_map_equal(
            &raw mut (*this).__bucket_list as *mut UnorderedMapEqualCodeToLogPerModule,
            &raw mut (*__u).__bucket_list as *mut UnorderedMapEqualCodeToLogPerModule,
        );
        if *Self::size_mut(this) > 0 {
            *UniquePtrArrayNativeModuleHashValueType_4::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(
                    __hash_node_base::<*mut HashNodeCodeToLogPerModule>::__hash((*this).__first_node.__next),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base::<*mut HashNodeCodeToLogPerModule>::__ptr(&raw mut (*this).__first_node);
        }
        if *Self::size_mut(__u) > 0 {
            *UniquePtrArrayNativeModuleHashValueType_4::index(
                &raw const (*__u).__bucket_list,
                __constrain_hash_2(
                    __hash_node_base::<*mut HashNodeCodeToLogPerModule>::__hash((*__u).__first_node.__next),
                    Self::bucket_count(__u),
                ),
            ) = __hash_node_base::<*mut HashNodeCodeToLogPerModule>::__ptr(&raw mut (*__u).__first_node);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/hash_table.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
