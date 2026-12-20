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

use crate::include::v8_maybe;
use crate::include::v8_maybe::Dtor;
use crate::lib::{functional, hash_table, utility};
use crate::lib::functional::{Call, HashPtr, __hash_impl, __hash_impl_2, equal_to};
use crate::lib::hash_table::{
    AssignMove, CallWithValue, Clear, ConstructNodeHash, ConstructNodeHashWasmCode, ConstructNodeWasmCode,
    HashTableEmplaceUniqueClosure, HashTableEmplaceUniqueClosureTuple, HashTableEmplaceUniqueClosure_2,
    HashTableStringBasicStringString, TryKeyExtraction, TryKeyExtractionBlock, TryKeyExtractionPiecewiseConstructT,
    TryKeyExtractionPiecewiseConstructTIsize, __hash_const_iterator, __hash_iterator, __hash_node,
    __hash_node_destructor, __hash_table,
};
use crate::lib::memory::{
    ConstructAt, ConstructAtSimd128ReplaceLaneOp, UniquePtrArray_2, allocator, default_delete, pointer_traits,
    shared_ptr, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::{HashBasicString, __string_hash, string};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_arg, tuple_0, tuple_1, tuple_1_2};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::{
    CallWithKeyWasmCode, PIECEWISE_CONSTRUCT_STATIC, PairI32ConstI32Vector, PairU32ConstU32, PairU32ConstUsize,
    PairUsizeConstI8, PairUsizeConstUsize, TryKeyExtractionImplEmplaceUniqueClosureClosureWithArg1,
    TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode, __priority_tag_0, __priority_tag_1, pair,
    piecewise_construct_t,
};
use crate::lib::vector::{VectorI32PairI32, VectorUsizePairUsize, vector};
use crate::opaque::__hash_value_type;
use crate::src::base::{hashing, small_map};
use crate::src::base::hashing::{HashValueWithCStr, HashValueWithId, hash};
use crate::src::base::logging::EqString;
use crate::src::base::small_map::{Begin, End, Inc, Inc_2, New, Size};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::common::globals::BranchHint;
use crate::src::heap::memory_pool::Ctor;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetI32Allocator;
use std::marker::PhantomData;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::CcTest;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::BindingInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::Action;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{Counter, ModuleGlobalHash};
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTaskRunner;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::CallReaction;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
#[cfg(feature = "testing")]
use crate::tools::wasm::module_inspector::InstructionStatisticsEntry;
#[cfg(feature = "torque_base")]
use crate::lib::set::SetSourcePosition;
#[cfg(feature = "torque_base")]
use crate::lib::utility::PairStringBasicStringDeclarable;
#[cfg(feature = "torque_base")]
use crate::lib::vector::TypeVector;
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{Expression, Identifier};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Callable, Declarable, Value};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, Index, LocalLabel, LocalValue};
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{ClassType, Field, Type};
#[cfg(feature = "unittests")]
use crate::lib::utility::PairStringBasicStringCrashKeyStoreEntry;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::CrashKeyStoreEntry;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Protocol;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
#[cfg(feature = "v8")]
use crate::include::v8_value;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::lib::hash_table::{
    ConstructNode, ConstructNodeHashCompilationDependency, HashNodeNativeContextTagInfo, HashTableNativeContextTagInfo,
    HashTableZoneAllocator,
};
#[cfg(feature = "v8")]
use crate::lib::map::MapV8InspectorSessionImpl;
#[cfg(feature = "v8")]
use crate::lib::memory::UniquePtrScript;
#[cfg(feature = "v8")]
use crate::lib::unordered_set::UnorderedSetHeapObject;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairAsyncCompileJobConst, PairBasePageConst, PairBasicBlockConstGeneratorSplitEdge, PairBasicBlockConstNodeBase,
    PairBytecodeConst, PairI32ConstI32UnorderedMap, PairI32ConstSampler, PairI32ConstV8ConsoleMessageStorage,
    PairIsolateConstIsolateInfo, PairMutablePage, PairNativeModuleConstWasmCode, PairNativeModuleConstWeakScriptHandle,
    PairNativeModulePtr, PairPageMemoryRegionConst, PairSamplingHeapProfilerSampleConst, PairString16ConstI32,
    PairString16ConstValue, PairStringBasicStringFlag, PairWasmCodeConst,
};
#[cfg(feature = "v8")]
use crate::lib::vector::ProfileStackTrace;
#[cfg(feature = "v8")]
use crate::src::ast::scopes::Scope;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::{HashStrongAlias, JSDispatchHandle};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::signature::FunctionSig;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis;
#[cfg(feature = "v8")]
use crate::src::compiler::access_info::PropertyAccessInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{Constant, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector::{
    CachedStateValues, FrameStateInput, FrameStateInputEqual, FrameStateInputHash,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::jump_threading::{GapJumpRecordRecord, RpoNumberHash};
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::VariableTrackerState;
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSourceEqual, FeedbackSourceHash};
#[cfg(feature = "v8")]
use crate::src::compiler::js_heap_broker::{PropertyAccessTarget, PropertyAccessTargetEqual, PropertyAccessTargetHash};
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::processed_feedback::ProcessedFeedback;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_finder::LoopFinderLoopInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_unrolling_reducer::IterationCount;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{LoadOp, Simd128ReplaceLaneOp};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTableKey, SnapshotTableKeyOpIndex_2, Variable};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::turbolev_graph_builder::GeneratorSplitEdge;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{BaseData, OffsetListTraits, WasmMemoryAddress};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{PackNode, ShufflePackNode};
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::TupleValueNode;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::{Isolate, PerIsolateThreadData, ThreadDataTableHasher};
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl::Flag;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{Handle, HandleEqualTo, HandleHash};
#[cfg(feature = "v8")]
use crate::src::heap::base_page::{BasePage, HashBasePage};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::ContextHash;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::{HashMemoryChunk_2, MemoryChunk};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::JSObjectFieldStats;
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::TypedSlots;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::InjectedScript;
#[cfg(feature = "v8")]
use crate::src::inspector::inspected_context::InspectedContext;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::{HashString16, String16};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::V8ConsoleMessageStorage;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger::{CachedStackFrameKey, CachedStackFrameKeyEqual, CachedStackFrameKeyHash};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::libsampler::sampler::Sampler;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, NodeBase, ValueNode, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStore;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_primitive_array::FixedUInt16Array;
#[cfg(feature = "v8")]
use crate::src::objects::hash_table::EphemeronHashTable;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::module::{Module, ModuleHandleEqual, ModuleHandleHash};
#[cfg(feature = "v8")]
use crate::src::objects::objects::{KeyEqualSafe, Object, ObjectHasher};
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{StringHandleEqual, StringHandleHash, UnorderedStringSet};
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::AllocationTrackerScriptData;
#[cfg(feature = "v8")]
use crate::src::profiler::cpu_profiler::CpuProfiler;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::NativeContextTagInfo;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CodeEntryAndPosition, ProfileNode, ProfileNodeEquals, ProfileNodeHasher};
#[cfg(feature = "v8")]
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfilerSample;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::CharacterRange;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecode_peephole::BytecodeSequenceNode;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::Bytecode;
#[cfg(feature = "v8")]
use crate::src::snapshot::references::SerializerReference;
#[cfg(feature = "v8")]
use crate::src::snapshot::sort_builtins::{CallProbability, Cluster};
#[cfg(feature = "v8")]
use crate::src::tasks::cancelable_task::Cancelable;
#[cfg(feature = "v8")]
use crate::src::wasm::branch_hint_map::BranchHintMap;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::AsyncCompileJob;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::{DebugSideTable, PerIsolateDebugData};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::{
    CodeToLogPerModule, IsolateInfo, NativeModuleInfo, WasmGCForegroundTask, WeakScriptHandle,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, ImportWrapperCacheKeyHash};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::FunctionTypeFeedback;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{NodeVector, ZoneUnorderedSetInlinedAllocation, ZoneVector};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TaskRunner;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::optional;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::{HashStringView, string_view};
#[cfg(not(feature = "libv8.so"))]
use crate::src::torque::declarable;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::script::ScriptType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher<_Key, _Cp, _Hash, _Pred> {
    pub _empty: u8,
    pub _of: PhantomData<(_Key, _Cp, _Hash, _Pred)>,
}

#[cfg(feature = "v8")]
pub type UnorderedMapHasherIterationCount = __unordered_map_hasher<
    *const Block,
    pair<*const Block, IterationCount>,
    hash<*const Block>,
    equal_to<*const Block>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherLoopInfo = __unordered_map_hasher<
    *const Block,
    pair<*const Block, LoopFinderLoopInfo>,
    hash<*const Block>,
    equal_to<*const Block>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherSimd128ReplaceLaneOp = __unordered_map_hasher<
    *const LoadOp,
    pair<*const LoadOp, *const Simd128ReplaceLaneOp>,
    hash<*const LoadOp>,
    equal_to<*const LoadOp>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherOpIndexSimd128ReplaceLaneOp = __unordered_map_hasher<
    *const Simd128ReplaceLaneOp,
    pair<*const Simd128ReplaceLaneOp, OpIndex>,
    hash<*const Simd128ReplaceLaneOp>,
    equal_to<*const Simd128ReplaceLaneOp>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBasicBlockBasicBlock = __unordered_map_hasher<
    *const BasicBlock,
    pair<*const BasicBlock, *const BasicBlock>,
    HashPtr<*const BasicBlock>,
    equal_to<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherNodeBase = __unordered_map_hasher<
    *const BasicBlock,
    PairBasicBlockConstNodeBase,
    HashPtr<*const BasicBlock>,
    equal_to<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherGeneratorSplitEdge = __unordered_map_hasher<
    *const BasicBlock,
    PairBasicBlockConstGeneratorSplitEdge,
    HashPtr<*const BasicBlock>,
    equal_to<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBlock = __unordered_map_hasher<
    *const BasicBlock,
    pair<*const BasicBlock, *mut Block>,
    hash<*const BasicBlock>,
    equal_to<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32DeoptFrame = __unordered_map_hasher<
    *const DeoptFrame,
    pair<*const DeoptFrame, i32>,
    HashPtr<*const DeoptFrame>,
    equal_to<*const DeoptFrame>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBasicBlockNodeBase = __unordered_map_hasher<
    *const NodeBase,
    pair<*const NodeBase, *const BasicBlock>,
    HashPtr<*const NodeBase>,
    equal_to<*const NodeBase>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherOpIndexNodeBase = __unordered_map_hasher<
    *const NodeBase,
    pair<*const NodeBase, OpIndex>,
    hash<*const NodeBase>,
    equal_to<*const NodeBase>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32VirtualObject = __unordered_map_hasher<
    *const VirtualObject,
    pair<*const VirtualObject, i32>,
    HashPtr<*const VirtualObject>,
    equal_to<*const VirtualObject>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherInstanceTypeTree = __unordered_map_hasher<
    *const ClassType,
    pair<*const ClassType, *mut InstanceTypeTree>,
    HashPtr<*const ClassType>,
    equal_to<*const ClassType>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherUsizeDeclarable = __unordered_map_hasher<
    *const Declarable,
    pair<*const Declarable, usize>,
    HashPtr<*const Declarable>,
    equal_to<*const Declarable>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherIdentifier = __unordered_map_hasher<
    *const Expression,
    pair<*const Expression, *const Identifier>,
    HashPtr<*const Expression>,
    equal_to<*const Expression>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherSourcePosition = __unordered_map_hasher<
    *const Field,
    pair<*const Field, SetSourcePosition>,
    HashPtr<*const Field>,
    equal_to<*const Field>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherUsizeField =
    __unordered_map_hasher<*const Field, pair<*const Field, usize>, HashPtr<*const Field>, equal_to<*const Field>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherUsizeValue =
    __unordered_map_hasher<*const Value, pair<*const Value, usize>, HashPtr<*const Value>, equal_to<*const Value>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherDebugSideTable =
    __unordered_map_hasher<*const WasmCode, PairWasmCodeConst, HashPtr<*const WasmCode>, equal_to<*const WasmCode>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherU8 = __unordered_map_hasher<
    *const WasmCode,
    pair<*const WasmCode, UniqueArray<u8>>,
    HashPtr<*const WasmCode>,
    equal_to<*const WasmCode>,
>;

pub type UnorderedMapHasherVoidPtr = __unordered_map_hasher<
    *const rt::c_void,
    pair<*const rt::c_void, *mut *const rt::c_void>,
    HashPtr<*const rt::c_void>,
    equal_to<*const rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBackingStore = __unordered_map_hasher<
    *const rt::c_void,
    pair<*const rt::c_void, weak_ptr<BackingStore>>,
    HashPtr<*const rt::c_void>,
    equal_to<*const rt::c_void>,
>;

pub type UnorderedMapHasherUsizeVoid = __unordered_map_hasher<
    *const rt::c_void,
    pair<*const rt::c_void, usize>,
    HashPtr<*const rt::c_void>,
    equal_to<*const rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherPageMemoryRegion = __unordered_map_hasher<
    *mut PageMemoryRegion,
    PairPageMemoryRegionConst,
    HashPtr<*mut PageMemoryRegion>,
    equal_to<*mut PageMemoryRegion>,
>;

pub type UnorderedMapHasherI32I32 = __unordered_map_hasher<i32, pair<i32, i32>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32Map =
    __unordered_map_hasher<i32, pair<i32, MapV8InspectorSessionImpl>, functional::hash<i32>, equal_to<i32>>;

pub type UnorderedMapHasherBuiltin =
    __unordered_map_hasher<i32, pair<i32, SetI32Allocator>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherWasmWrapperHandleSharedPtr =
    __unordered_map_hasher<i32, pair<i32, shared_ptr<WasmWrapperHandle>>, functional::hash<i32>, equal_to<i32>>;

impl<_Key: Copy, T: Copy> __unordered_map_hasher<_Key, pair<_Key, T>, functional::hash<_Key>, equal_to<_Key>> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        functional::hash::assign_move(
            this as *mut functional::hash<_Key>,
            functional::hash::<_Key> { _empty: 0, _of: PhantomData },
        );
        this
    }

    #[inline]
    pub unsafe fn call_pair(self, __x: pair<_Key, T>) -> usize
    where
        __hash_impl<_Key>: Call<_Key>,
    {
        <__hash_impl<_Key> as Call<_Key>>::call(__hash_impl::<_Key> { _empty: 0, _of: PhantomData }, __x.first)
    }

    #[inline]
    pub unsafe fn call(self, __x: *const pair<_Key, T>) -> usize
    where
        __hash_impl<_Key>: Call<_Key>,
    {
        <__hash_impl<_Key> as Call<_Key>>::call(__hash_impl::<_Key> { _empty: 0, _of: PhantomData }, (*__x).first)
    }

    #[inline]
    pub unsafe fn call_pair_2(self, __x: pair<_Key, T>) -> usize
    where
        __hash_impl_2<_Key>: Call<_Key>,
    {
        <__hash_impl_2<_Key> as Call<_Key>>::call(__hash_impl_2::<_Key> { _empty: 0, _of: PhantomData }, __x.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: _Key) -> usize
    where
        __hash_impl<_Key>: Call<_Key>,
    {
        <__hash_impl<_Key> as Call<_Key>>::call(__hash_impl::<_Key> { _empty: 0, _of: PhantomData }, __x)
    }

    #[inline]
    pub unsafe fn call_value_2(self, __x: _Key) -> usize
    where
        __hash_impl_2<_Key>: Call<_Key>,
    {
        <__hash_impl_2<_Key> as Call<_Key>>::call(__hash_impl_2::<_Key> { _empty: 0, _of: PhantomData }, __x)
    }
}

#[cfg(feature = "v8")]
pub type UnorderedMapHasherInjectedScript =
    __unordered_map_hasher<i32, pair<i32, shared_ptr<InjectedScript>>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherInspectedContext =
    __unordered_map_hasher<i32, pair<i32, shared_ptr<InspectedContext>>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32UnorderedMapUniquePtr =
    __unordered_map_hasher<i32, PairI32ConstI32UnorderedMap, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherV8ConsoleMessageStorage =
    __unordered_map_hasher<i32, PairI32ConstV8ConsoleMessageStorage, functional::hash<i32>, equal_to<i32>>;

pub type UnorderedMapHasherI32VectorI32 =
    __unordered_map_hasher<i32, PairI32ConstI32Vector, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherProfileStackTrace =
    __unordered_map_hasher<i32, pair<i32, ProfileStackTrace>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherSampler =
    __unordered_map_hasher<i32, PairI32ConstSampler, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherAsyncStackTraceI32 =
    __unordered_map_hasher<i32, pair<i32, weak_ptr<AsyncStackTrace>>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherV8DebuggerBarrier =
    __unordered_map_hasher<i32, pair<i32, weak_ptr<V8DebuggerBarrier>>, functional::hash<i32>, equal_to<i32>>;

pub type UnorderedMapHasherUsizeI32 =
    __unordered_map_hasher<i32, pair<i32, usize>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherValueGlobal =
    __unordered_map_hasher<i32, pair<i32, Global<v8_value::Value>>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherOpIndexDoublyThreadedList = __unordered_map_hasher<
    i32,
    pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>,
    hash<i32>,
    equal_to<i32>,
>;

pub type UnorderedMapHasherI32SmallVector =
    __unordered_map_hasher<i32, pair<i32, SmallVector<i32, 32>>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherScriptData =
    __unordered_map_hasher<i32, pair<i32, AllocationTrackerScriptData>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherObject =
    __unordered_map_hasher<i32, pair<i32, Handle<Object>>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherScopeInfoHandle =
    __unordered_map_hasher<i32, pair<i32, Handle<ScopeInfo>>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherScopeInfoTagged =
    __unordered_map_hasher<i32, pair<i32, Tagged<ScopeInfo>>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherConstant = __unordered_map_hasher<i32, pair<i32, Constant>, hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherScheduleGraphNode =
    __unordered_map_hasher<i32, pair<i32, *mut ScheduleGraphNode>, hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherNodeI32 = __unordered_map_hasher<i32, pair<i32, *mut Node>, hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherValueNode =
    __unordered_map_hasher<i32, pair<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>, hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherVariable = __unordered_map_hasher<i32, pair<i32, Variable>, hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherString16 =
    __unordered_map_hasher<i32, pair<i32, String16>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherV8DebuggerId =
    __unordered_map_hasher<i32, pair<i32, V8DebuggerId>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherNodeIsize =
    __unordered_map_hasher<isize, pair<isize, *mut Node>, hash<isize>, equal_to<isize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI8I32 =
    __unordered_map_hasher<pair<i32, i8>, pair<pair<i32, i8>, *mut Node>, hash<pair<i32, i8>>, equal_to<pair<i32, i8>>>;

pub type UnorderedMapHasherI32I32Pair =
    __unordered_map_hasher<pair<i32, i32>, pair<pair<i32, i32>, i32>, hash<pair<i32, i32>>, equal_to<pair<i32, i32>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI8Isize = __unordered_map_hasher<
    pair<isize, i8>,
    pair<pair<isize, i8>, *mut Node>,
    hash<pair<isize, i8>>,
    equal_to<pair<isize, i8>>,
>;

#[cfg(feature = "cctest")]
pub type UnorderedMapHasherI8CharTraitsCcTest =
    __unordered_map_hasher<string, pair<string, *mut CcTest>, HashBasicString, equal_to<string>>;

pub type UnorderedMapHasherI8CharTraitsBool =
    __unordered_map_hasher<string, pair<string, bool>, HashBasicString, equal_to<string>>;

pub type UnorderedMapHasherI8CharTraitsF64 =
    __unordered_map_hasher<string, pair<string, f64>, HashBasicString, equal_to<string>>;

pub type UnorderedMapHasherI8CharTraitsI32 =
    __unordered_map_hasher<string, pair<string, i32>, HashBasicString, equal_to<string>>;

#[cfg(feature = "redline")]
pub type UnorderedMapHasherI8CharTraitsAction =
    __unordered_map_hasher<string, pair<string, Action>, HashBasicString, equal_to<string>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherI8CharTraitsLocalLabel =
    __unordered_map_hasher<string, pair<string, optional<*mut Binding<LocalLabel>>>, HashBasicString, equal_to<string>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherI8CharTraitsLocalValue =
    __unordered_map_hasher<string, pair<string, optional<*mut Binding<LocalValue>>>, HashBasicString, equal_to<string>>;

pub type UnorderedMapHasherI8CharTraitsString =
    __unordered_map_hasher<string, pair<string, string>, HashBasicString, equal_to<string>>;

#[cfg(feature = "unittests")]
pub type UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry =
    __unordered_map_hasher<string, PairStringBasicStringCrashKeyStoreEntry, HashBasicString, equal_to<string>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI8CharTraitsFlag =
    __unordered_map_hasher<string, PairStringBasicStringFlag, HashBasicString, equal_to<string>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherI8CharTraitsDeclarable =
    __unordered_map_hasher<string, PairStringBasicStringDeclarable, HashBasicString, equal_to<string>>;

#[cfg(feature = "testing")]
pub type UnorderedMapHasherI8CharTraitsTestSuite =
    __unordered_map_hasher<string, pair<string, *mut TestSuite>, HashBasicString, equal_to<string>>;

pub type UnorderedMapHasherI8CharTraitsUsize =
    __unordered_map_hasher<string, pair<string, usize>, HashBasicString, equal_to<string>>;

#[cfg(feature = "shell")]
pub type UnorderedMapHasherI8CharTraitsCounter =
    __unordered_map_hasher<string, pair<string, *mut Counter>, HashBasicString, equal_to<string>>;

#[cfg(feature = "builtins")]
pub type UnorderedMapHasherI8CharTraitsProfileDataFromFileInternal =
    __unordered_map_hasher<string, pair<string, ProfileDataFromFileInternal>, HashBasicString, equal_to<string>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI8CharTraitsInstanceType =
    __unordered_map_hasher<string, pair<string, InstanceType>, HashBasicString, equal_to<string>>;

#[cfg(feature = "unittests")]
pub type UnorderedMapHasherI8CharTraitsCachedKey =
    __unordered_map_hasher<string, pair<string, CachedKey>, HashBasicString, equal_to<string>>;

#[cfg(feature = "redline")]
pub type UnorderedMapHasherI8CharTraitsStringView =
    __unordered_map_hasher<string_view, pair<string_view, BindingInfo>, HashStringView, equal_to<string_view>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32ValueNode = __unordered_map_hasher<
    TupleValueNode,
    pair<TupleValueNode, *mut maglev_ir::Node>,
    hash<TupleValueNode>,
    equal_to<TupleValueNode>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherTypeType =
    __unordered_map_hasher<TypeVector, pair<TypeVector, *const Type>, hash<TypeVector>, equal_to<TypeVector>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherTypeCallable =
    __unordered_map_hasher<TypeVector, pair<TypeVector, *mut Callable>, hash<TypeVector>, equal_to<TypeVector>>;

pub type UnorderedMapHasherI32U32 = __unordered_map_hasher<u32, pair<u32, i32>, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherI32U32_2 = __unordered_map_hasher<u32, pair<u32, i32>, hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherU32Vector =
    __unordered_map_hasher<u32, PairU32ConstU32, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherUsizeVectorU32 =
    __unordered_map_hasher<u32, PairU32ConstUsize, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherU32U32 = __unordered_map_hasher<u32, pair<u32, u32>, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherUsizePtr =
    __unordered_map_hasher<u32, pair<u32, *mut usize>, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherBranchHint =
    __unordered_map_hasher<u32, pair<u32, BranchHint>, functional::hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherFixedUInt16Array =
    __unordered_map_hasher<u32, pair<u32, Handle<FixedUInt16Array>>, hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCharacterRange =
    __unordered_map_hasher<u32, pair<u32, *mut ZoneList<CharacterRange>>, hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherVariableTrackerState =
    __unordered_map_hasher<u32, pair<u32, VariableTrackerState>, hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherVirtualObjectU32 =
    __unordered_map_hasher<u32, pair<u32, *mut escape_analysis::VirtualObject>, hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBranchHintMap =
    __unordered_map_hasher<u32, pair<u32, BranchHintMap>, functional::hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherFunctionTypeFeedback =
    __unordered_map_hasher<u32, pair<u32, FunctionTypeFeedback>, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherStr =
    __unordered_map_hasher<usize, pair<usize, *const u8>, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapHasherU16 =
    __unordered_map_hasher<usize, pair<usize, *const u16>, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapHasherStringBasicString =
    __unordered_map_hasher<usize, pair<usize, string>, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapHasherI8Array =
    __unordered_map_hasher<usize, PairUsizeConstI8, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapHasherUsizeVectorUsize =
    __unordered_map_hasher<usize, PairUsizeConstUsize, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherAsyncStackTraceUsize =
    __unordered_map_hasher<usize, pair<usize, weak_ptr<AsyncStackTrace>>, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "testing")]
pub type UnorderedMapHasherCallReaction =
    __unordered_map_hasher<usize, pair<usize, CallReaction>, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapHasherU32Usize =
    __unordered_map_hasher<usize, pair<usize, u32>, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherU32ContextHash =
    __unordered_map_hasher<usize, pair<usize, u32>, ContextHash, equal_to<usize>>;

pub type UnorderedMapHasherUsizeUsize =
    __unordered_map_hasher<usize, pair<usize, usize>, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherContext =
    __unordered_map_hasher<usize, pair<usize, Global<Context>>, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCancelable =
    __unordered_map_hasher<usize, pair<usize, *mut Cancelable>, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapHasherVoidUsize =
    __unordered_map_hasher<usize, pair<usize, *mut rt::c_void>, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "shell")]
pub type UnorderedMapHasherDelayedTaskRunner = __unordered_map_hasher<
    *mut TaskRunner,
    pair<*mut TaskRunner, weak_ptr<DelayedTaskRunner>>,
    HashPtr<*mut TaskRunner>,
    equal_to<*mut TaskRunner>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherU32JSDispatchHandle =
    __unordered_map_hasher<JSDispatchHandle, pair<JSDispatchHandle, u32>, HashStrongAlias, equal_to<JSDispatchHandle>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherPerIsolateThreadData = __unordered_map_hasher<
    ThreadId,
    pair<ThreadId, *mut PerIsolateThreadData>,
    ThreadDataTableHasher,
    equal_to<ThreadId>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherHeapObjectUnorderedSet =
    __unordered_map_hasher<*mut BasePage, PairBasePageConst, HashBasePage, equal_to<*mut BasePage>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32UnorderedMap =
    __unordered_map_hasher<Builtin, pair<Builtin, UnorderedMapBuiltin>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCallProbabilities =
    __unordered_map_hasher<Builtin, pair<Builtin, CallProbabilities>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherU32Builtin =
    __unordered_map_hasher<Builtin, pair<i32, u32>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCallProbability =
    __unordered_map_hasher<Builtin, pair<Builtin, CallProbability>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCluster =
    __unordered_map_hasher<Builtin, pair<Builtin, *mut Cluster>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherProfileNode = __unordered_map_hasher<
    CodeEntryAndPosition,
    pair<CodeEntryAndPosition, *mut ProfileNode>,
    ProfileNodeHasher,
    ProfileNodeEquals,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherHeapObjectHandle = __unordered_map_hasher<
    Handle<HeapObject>,
    pair<Handle<HeapObject>, usize>,
    HandleHash<HeapObject>,
    HandleEqualTo<HeapObject>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherModuleHandle = __unordered_map_hasher<
    Handle<Module>,
    pair<Handle<Module>, *mut UnorderedStringSet>,
    ModuleHandleHash,
    ModuleHandleEqual,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherString =
    __unordered_map_hasher<Handle<String>, pair<Handle<String>, Handle<Object>>, StringHandleHash, StringHandleEqual>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherStringUnorderedMap = __unordered_map_hasher<
    InstanceType,
    pair<InstanceType, UnorderedMapI32String>,
    functional::hash<InstanceType>,
    equal_to<u16>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherIsolateInfo =
    __unordered_map_hasher<*mut Isolate, PairIsolateConstIsolateInfo, HashPtr<*mut Isolate>, equal_to<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCpuProfiler = __unordered_map_hasher<
    *mut Isolate,
    pair<*mut Isolate, *mut CpuProfiler>,
    HashPtr<*mut Isolate>,
    equal_to<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherWasmGCForegroundTask = __unordered_map_hasher<
    *mut Isolate,
    pair<*mut Isolate, *mut WasmGCForegroundTask>,
    HashPtr<*mut Isolate>,
    equal_to<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherPerIsolateDebugData = __unordered_map_hasher<
    *mut Isolate,
    pair<*mut Isolate, PerIsolateDebugData>,
    HashPtr<*mut Isolate>,
    equal_to<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherUsizePair = __unordered_map_hasher<
    *mut MemoryChunk,
    pair<*mut MemoryChunk, VectorUsizePairUsize>,
    HashMemoryChunk_2,
    equal_to<*mut MemoryChunk>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherIsize = __unordered_map_hasher<
    *mut MutablePage,
    pair<*mut MutablePage, isize>,
    HashMutablePage,
    equal_to<*mut MutablePage>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherTypedSlots =
    __unordered_map_hasher<*mut MutablePage, PairMutablePage, HashMutablePage, equal_to<*mut MutablePage>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherSamplingHeapProfilerSample = __unordered_map_hasher<
    *mut SamplingHeapProfilerSample,
    PairSamplingHeapProfilerSampleConst,
    HashPtr<*mut SamplingHeapProfilerSample>,
    equal_to<*mut SamplingHeapProfilerSample>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32Scope =
    __unordered_map_hasher<*mut Scope, pair<*mut Scope, i32>, HashPtr<*mut Scope>, equal_to<*mut Scope>>;

#[cfg(feature = "unittests")]
pub type UnorderedMapHasherI32ScriptType =
    __unordered_map_hasher<ScriptType, pair<ScriptType, i32>, functional::hash<ScriptType>, equal_to<ScriptType>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherFunctionSig =
    __unordered_map_hasher<FunctionSig, pair<FunctionSig, ModuleTypeIndex>, hash<FunctionSig>, equal_to<FunctionSig>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherEphemeronHashTable = __unordered_map_hasher<
    Tagged<EphemeronHashTable>,
    pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
    ObjectHasher,
    equal_to<Tagged<EphemeronHashTable>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherHeapObjectTaggedStr =
    __unordered_map_hasher<TaggedHeapObject, pair<TaggedHeapObject, *const i8>, ObjectHasher, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherHeapObjectTaggedHeapObject =
    __unordered_map_hasher<TaggedHeapObject, pair<TaggedHeapObject, TaggedHeapObject>, ObjectHasher, KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherHeapObjectTaggedMap = __unordered_map_hasher<
    TaggedHeapObject,
    pair<TaggedHeapObject, Tagged<Map>>,
    ObjectHasher,
    equal_to<TaggedHeapObject>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo = __unordered_map_hasher<
    TaggedHeapObject,
    pair<TaggedHeapObject, NativeContextTagInfo>,
    ObjectHasher,
    equal_to<TaggedHeapObject>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherMap =
    __unordered_map_hasher<Tagged<Map>, pair<Tagged<Map>, JSObjectFieldStats>, ObjectHasher, equal_to<Tagged<Map>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherProcessedFeedback = __unordered_map_hasher<
    FeedbackSource,
    pair<FeedbackSource, *const ProcessedFeedback>,
    FeedbackSourceHash,
    FeedbackSourceEqual,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCachedStateValues = __unordered_map_hasher<
    FrameStateInput,
    pair<FrameStateInput, *mut CachedStateValues>,
    FrameStateInputHash,
    FrameStateInputEqual,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBool =
    __unordered_map_hasher<*mut Node, pair<*mut Node, bool>, hash<*mut Node>, equal_to<*mut Node>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32Node =
    __unordered_map_hasher<*mut Node, pair<*mut Node, i32>, hash<*mut Node>, equal_to<*mut Node>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherNodeVector =
    __unordered_map_hasher<*mut Node, pair<*mut Node, NodeVector>, hash<*mut Node>, equal_to<*mut Node>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherPropertyAccessInfo = __unordered_map_hasher<
    PropertyAccessTarget,
    pair<PropertyAccessTarget, PropertyAccessInfo>,
    PropertyAccessTargetHash,
    PropertyAccessTargetEqual,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherGapJumpRecordRecord = __unordered_map_hasher<
    RpoNumber,
    pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
    RpoNumberHash,
    equal_to<RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherPackNodeZoneVector =
    __unordered_map_hasher<OpIndex, pair<OpIndex, ZoneVector<*mut PackNode>>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherShufflePackNode =
    __unordered_map_hasher<OpIndex, pair<OpIndex, ZoneVector<*mut ShufflePackNode>>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherPackNode =
    __unordered_map_hasher<OpIndex, pair<OpIndex, *mut PackNode>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBaseData =
    __unordered_map_hasher<OpIndex, pair<OpIndex, BaseData>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherValueType =
    __unordered_map_hasher<OpIndex, pair<OpIndex, ValueType>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherOpIndexSnapshotTableKey = __unordered_map_hasher<
    WasmMemoryAddress,
    pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
    hash<WasmMemoryAddress>,
    equal_to<WasmMemoryAddress>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherInlinedAllocation = __unordered_map_hasher<
    *mut InlinedAllocation,
    pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>,
    hash<*mut InlinedAllocation>,
    equal_to<*mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherVirtualObjectValueNode = __unordered_map_hasher<
    *mut ValueNode,
    pair<*mut ValueNode, *mut VirtualObject>,
    HashPtr<*mut ValueNode>,
    equal_to<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBytecodeSequenceNode =
    __unordered_map_hasher<Bytecode, PairBytecodeConst, functional::hash<Bytecode>, equal_to<Bytecode>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherUsizeCallable =
    __unordered_map_hasher<*mut Callable, pair<*mut Callable, usize>, HashPtr<*mut Callable>, equal_to<*mut Callable>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherAsyncCompileJob = __unordered_map_hasher<
    *mut AsyncCompileJob,
    PairAsyncCompileJobConst,
    HashPtr<*mut AsyncCompileJob>,
    equal_to<*mut AsyncCompileJob>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey = __unordered_map_hasher<
    ImportWrapperCacheKey,
    pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    ImportWrapperCacheKeyHash,
    equal_to<ImportWrapperCacheKey>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherNativeModuleInfo = __unordered_map_hasher<
    *mut NativeModule,
    PairNativeModulePtr,
    HashPtr<*mut NativeModule>,
    equal_to<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherWeakScriptHandle = __unordered_map_hasher<
    *mut NativeModule,
    PairNativeModuleConstWeakScriptHandle,
    HashPtr<*mut NativeModule>,
    equal_to<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherWasmCode = __unordered_map_hasher<
    *mut NativeModule,
    PairNativeModuleConstWasmCode,
    HashPtr<*mut NativeModule>,
    equal_to<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCodeToLogPerModule = __unordered_map_hasher<
    *mut NativeModule,
    pair<*mut NativeModule, CodeToLogPerModule>,
    HashPtr<*mut NativeModule>,
    equal_to<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey = __unordered_map_hasher<
    StackEntryWrapperCacheKey,
    pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    StackEntryWrapperCacheKeyHash,
    equal_to<StackEntryWrapperCacheKey>,
>;

#[cfg(feature = "testing")]
pub type UnorderedMapHasherInstructionStatisticsEntry = __unordered_map_hasher<
    WasmOpcode,
    pair<WasmOpcode, InstructionStatisticsEntry>,
    functional::hash<u32>,
    equal_to<u32>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherV8DebuggerScript =
    __unordered_map_hasher<String16, pair<String16, shared_ptr<V8DebuggerScript>>, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherScript =
    __unordered_map_hasher<String16, pair<String16, UniquePtrScript>, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherValueUniquePtr =
    __unordered_map_hasher<String16, PairString16ConstValue, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32UnorderedSet =
    __unordered_map_hasher<String16, pair<String16, UnorderedSetI32EqualTo>, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32VectorString16 =
    __unordered_map_hasher<String16, PairString16ConstI32, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32Pair =
    __unordered_map_hasher<String16, pair<String16, VectorI32PairI32>, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherPropertyPreview =
    __unordered_map_hasher<String16, pair<String16, *mut PropertyPreview>, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherStackFrame = __unordered_map_hasher<
    CachedStackFrameKey,
    pair<CachedStackFrameKey, weak_ptr<StackFrame>>,
    CachedStackFrameKeyHash,
    CachedStackFrameKeyEqual,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32V8DebuggerAgentImpl = __unordered_map_hasher<
    *mut V8DebuggerAgentImpl,
    pair<*mut V8DebuggerAgentImpl, i32>,
    HashPtr<*mut V8DebuggerAgentImpl>,
    equal_to<*mut V8DebuggerAgentImpl>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32V8RuntimeAgentImpl = __unordered_map_hasher<
    *mut V8RuntimeAgentImpl,
    pair<*mut V8RuntimeAgentImpl, i32>,
    HashPtr<*mut V8RuntimeAgentImpl>,
    equal_to<*mut V8RuntimeAgentImpl>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherAsyncStackTraceVoid = __unordered_map_hasher<
    *mut rt::c_void,
    pair<*mut rt::c_void, weak_ptr<AsyncStackTrace>>,
    HashPtr<*mut rt::c_void>,
    equal_to<*mut rt::c_void>,
>;

pub type UnorderedMapHasherUsizeVoid_2 = __unordered_map_hasher<
    *mut rt::c_void,
    pair<*mut rt::c_void, usize>,
    HashPtr<*mut rt::c_void>,
    equal_to<*mut rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherSerializerReference = __unordered_map_hasher<
    *mut rt::c_void,
    pair<*mut rt::c_void, SerializerReference>,
    HashPtr<*mut rt::c_void>,
    equal_to<*mut rt::c_void>,
>;

pub type UnorderedMapHasherVoidVoid = __unordered_map_hasher<
    *mut rt::c_void,
    pair<*mut rt::c_void, *mut rt::c_void>,
    HashPtr<*mut rt::c_void>,
    equal_to<*mut rt::c_void>,
>;

impl<_Key: Copy, T: Copy> AssignMove
    for __unordered_map_hasher<_Key, pair<_Key, T>, functional::hash<_Key>, equal_to<_Key>>
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        __unordered_map_hasher::<_Key, pair<_Key, T>, functional::hash<_Key>, equal_to<_Key>>::assign_move(this, other)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32Pair as AssignMove: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);

impl<_Key: Copy, T: Copy, _Hash: Copy, _Pred: Copy> __unordered_map_hasher<_Key, pair<_Key, T>, _Hash, _Pred> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_value(__h: _Hash) -> Self { Self { _empty: 0, _of: PhantomData } }
}

impl<_Key: Copy, T: Copy> __unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>> {
    #[inline]
    pub unsafe fn call_ptr_2<U: Copy>(self, __x: *const pair<_Key, T>) -> usize
    where
        _Key: HashValueWithCStr<U>,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call_3::<U>((*__x).first)
    }

    #[inline]
    pub unsafe fn call_ptr<U: Copy>(self, __x: pair<_Key, T>) -> usize
    where
        _Key: HashValueWithCStr<U>,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call_3::<U>(__x.first)
    }

    #[inline]
    pub unsafe fn call_pair(self, __x: pair<_Key, T>) -> usize
    where
        _Key: HashValueWithId,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call(self, __x: *const pair<_Key, T>) -> usize
    where
        hash<_Key>: hashing::Call<*const _Key, ()>,
    {
        <hash<_Key> as hashing::Call<*const _Key, ()>>::call(
            hash::<_Key> { _empty: 0, _of: PhantomData },
            &raw const (*__x).first,
        )
    }

    #[inline]
    pub unsafe fn call_pair_2(self, __x: *const pair<_Key, T>) -> usize
    where
        _Key: HashValueWithId,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_value_ptr<U: Copy>(self, __x: _Key) -> usize
    where
        _Key: HashValueWithCStr<U>,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call_3::<U>(__x)
    }

    #[inline]
    pub unsafe fn call_value_2(self, __x: _Key) -> usize
    where
        _Key: HashValueWithId,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call(__x)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: *const _Key) -> usize
    where
        hash<_Key>: hashing::Call<*const _Key, ()>,
    {
        <hash<_Key> as hashing::Call<*const _Key, ()>>::call(hash::<_Key> { _empty: 0, _of: PhantomData }, __x)
    }
}

impl<_Key: Copy, T: Copy> __unordered_map_hasher<_Key, pair<_Key, T>, HashPtr<_Key>, equal_to<_Key>> {
    #[inline]
    pub unsafe fn call_ptr(self, __x: pair<_Key, T>) -> usize {
        HashPtr::<_Key> { _empty: 0, _of: PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call(self, __x: *const pair<_Key, T>) -> usize {
        HashPtr::<_Key> { _empty: 0, _of: PhantomData }.call((*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: _Key) -> usize { HashPtr::<_Key> { _empty: 0, _of: PhantomData }.call(__x) }
}

impl<T: Copy> __unordered_map_hasher<i32, pair<i32, T>, hash<i32>, equal_to<i32>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_i32(self, __x: *const pair<i32, T>) -> usize {
        hash::<i32> { _empty: 0, _of: PhantomData }.call_i32((*__x).first)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_i32_2(self, __x: pair<i32, T>) -> usize {
        hash::<i32> { _empty: 0, _of: PhantomData }.call_i32(__x.first)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_value_i32(self, __x: i32) -> usize { hash::<i32> { _empty: 0, _of: PhantomData }.call_i32(__x) }
}

impl<T: Copy> __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>> {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<string, T>) -> usize {
        __string_hash { _empty: 0 }.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: *const string) -> usize { __string_hash { _empty: 0 }.call(__x) }
}

impl<_Key: Copy, T: Copy, U: Copy, V: Copy>
    __unordered_map_hasher<
        _Key,
        pair<_Key, unordered_map<T, U, V, equal_to<T>>>,
        functional::hash<_Key>,
        equal_to<_Key>,
    >
{
    #[inline]
    pub unsafe fn call_pair_3(self, __x: *const pair<_Key, unordered_map<T, U, V, equal_to<T>>>) -> usize
    where
        __hash_impl<_Key>: Call<_Key>,
    {
        __hash_impl_2::<_Key> { _empty: 0, _of: PhantomData }.call((*__x).first)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __unordered_map_hasher<*mut MutablePage, pair<*mut MutablePage, T>, HashMutablePage, equal_to<*mut MutablePage>>
{
    #[inline]
    pub unsafe fn call(self, __x: pair<*mut MutablePage, T>) -> usize {
        HashBasePage { _empty: 0 }.call(__x.first as *mut BasePage)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: *mut MutablePage) -> usize {
        HashBasePage { _empty: 0 }.call(__x as *mut BasePage)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Pred: Copy> __unordered_map_hasher<TaggedHeapObject, pair<TaggedHeapObject, T>, ObjectHasher, _Pred> {
    #[inline]
    pub unsafe fn call(self, __x: pair<TaggedHeapObject, T>) -> usize {
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(__x.first.base))
    }

    #[inline]
    pub unsafe fn call_value(self, __x: TaggedHeapObject) -> usize {
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(__x.base))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>> {
    #[inline]
    pub unsafe fn call(self, __x: *const pair<String16, T>) -> usize {
        HashString16 { _empty: 0 }.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: *const String16) -> usize { HashString16 { _empty: 0 }.call(__x) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> __unordered_map_hasher<Tagged<T>, pair<Tagged<T>, U>, ObjectHasher, equal_to<Tagged<T>>> {
    #[inline]
    pub unsafe fn call_value(self, __x: Tagged<T>) -> usize {
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(__x.base.base))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const pair<*const Block, T>, ()>
    for __unordered_map_hasher<*const Block, pair<*const Block, T>, hash<*const Block>, equal_to<*const Block>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<*const Block, T>) -> usize {
        __unordered_map_hasher::<*const Block, pair<*const Block, T>, hash<*const Block>, equal_to<*const Block>>::call_ptr_2::<Block>(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherNodeVector as hashing::Call<*const pair<*mut Node, NodeVector>, ()>: call(this: Self, __x: *const pair<*mut Node, NodeVector>) -> usize = Self::call_ptr_2::<Node>);

impl<T: Copy, U: Copy> hashing::Call<pair<*const T, U>, ()>
    for __unordered_map_hasher<*const T, pair<*const T, U>, hash<*const T>, equal_to<*const T>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<*const T, U>) -> usize {
        __unordered_map_hasher::<*const T, pair<*const T, U>, hash<*const T>, equal_to<*const T>>::call_ptr::<T>(
            this, __x,
        )
    }
}

impl<T: Copy, U: Copy> hashing::Call<pair<*mut T, U>, ()>
    for __unordered_map_hasher<*mut T, pair<*mut T, U>, hash<*mut T>, equal_to<*mut T>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<*mut T, U>) -> usize {
        __unordered_map_hasher::<*mut T, pair<*mut T, U>, hash<*mut T>, equal_to<*mut T>>::call_ptr::<T>(this, __x)
    }
}

impl<_Key: Copy, T: Copy> hashing::Call<pair<_Key, T>, ()>
    for __unordered_map_hasher<_Key, pair<_Key, T>, HashPtr<_Key>, equal_to<_Key>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<_Key, T>) -> usize {
        __unordered_map_hasher::<_Key, pair<_Key, T>, HashPtr<_Key>, equal_to<_Key>>::call_ptr(this, __x)
    }
}

impl<T: Copy, U: Copy> hashing::Call<*const pair<*const T, U>, ()>
    for __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<*const T, U>) -> usize {
        __unordered_map_hasher::<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>::call(this, __x)
    }
}

#[cfg(feature = "shell")]
rt::forward!(UnorderedMapHasherDelayedTaskRunner as hashing::Call<*const pair<*mut TaskRunner, weak_ptr<DelayedTaskRunner>>, ()>: call(this: Self, __x: *const pair<*mut TaskRunner, weak_ptr<DelayedTaskRunner>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherPerIsolateDebugData as hashing::Call<*const pair<*mut Isolate, PerIsolateDebugData>, ()>: call(this: Self, __x: *const pair<*mut Isolate, PerIsolateDebugData>) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const pair<*mut NativeModule, T>, ()>
    for __unordered_map_hasher<
        *mut NativeModule,
        pair<*mut NativeModule, T>,
        HashPtr<*mut NativeModule>,
        equal_to<*mut NativeModule>,
    >
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<*mut NativeModule, T>) -> usize {
        __unordered_map_hasher::<
            *mut NativeModule,
            pair<*mut NativeModule, T>,
            HashPtr<*mut NativeModule>,
            equal_to<*mut NativeModule>,
        >::call(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherAsyncStackTraceVoid as hashing::Call<*const pair<*mut rt::c_void, weak_ptr<AsyncStackTrace>>, ()>: call(this: Self, __x: *const pair<*mut rt::c_void, weak_ptr<AsyncStackTrace>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32I32 as hashing::Call<pair<i32, i32>, ()>: call(this: Self, __x: pair<i32, i32>) -> usize = Self::call_pair);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<pair<i32, unique_ptr<T, default_delete<T>>>, ()>
    for __unordered_map_hasher<i32, pair<i32, unique_ptr<T, default_delete<T>>>, functional::hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<i32, unique_ptr<T, default_delete<T>>>) -> usize {
        __unordered_map_hasher::<i32, pair<i32, unique_ptr<T, default_delete<T>>>, functional::hash<i32>, equal_to<i32>>::call_pair(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherUsizeI32 as hashing::Call<pair<i32, usize>, ()>: call(this: Self, __x: pair<i32, usize>) -> usize = Self::call_pair);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<pair<i32, Handle<T>>, ()>
    for __unordered_map_hasher<i32, pair<i32, Handle<T>>, functional::hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<i32, Handle<T>>) -> usize {
        __unordered_map_hasher::<i32, pair<i32, Handle<T>>, functional::hash<i32>, equal_to<i32>>::call_pair(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherScopeInfoTagged as hashing::Call<pair<i32, Tagged<ScopeInfo>>, ()>: call(this: Self, __x: pair<i32, Tagged<ScopeInfo>>) -> usize = Self::call_pair);
#[cfg(feature = "redline")]
rt::forward!(UnorderedMapHasherI32U32 as hashing::Call<pair<u32, i32>, ()>: call(this: Self, __x: pair<u32, i32>) -> usize = Self::call_pair);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32U32 as hashing::Call<pair<u32, u32>, ()>: call(this: Self, __x: pair<u32, u32>) -> usize = Self::call_pair);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherUsizePtr as hashing::Call<pair<u32, *mut usize>, ()>: call(this: Self, __x: pair<u32, *mut usize>) -> usize = Self::call_pair);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBranchHint as hashing::Call<pair<u32, BranchHint>, ()>: call(this: Self, __x: pair<u32, BranchHint>) -> usize = Self::call_pair);

impl<T: Copy> hashing::Call<pair<usize, T>, ()>
    for __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<usize, T>) -> usize {
        __unordered_map_hasher::<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>::call_pair(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32Map as hashing::Call<*const pair<i32, MapV8InspectorSessionImpl>, ()>: call(this: Self, __x: *const pair<i32, MapV8InspectorSessionImpl>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBuiltin as hashing::Call<*const pair<i32, SetI32Allocator>, ()>: call(this: Self, __x: *const pair<i32, SetI32Allocator>) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const pair<i32, shared_ptr<T>>, ()>
    for __unordered_map_hasher<i32, pair<i32, shared_ptr<T>>, functional::hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<i32, shared_ptr<T>>) -> usize {
        __unordered_map_hasher::<i32, pair<i32, shared_ptr<T>>, functional::hash<i32>, equal_to<i32>>::call(this, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const pair<i32, vector<T, allocator<T>>>, ()>
    for __unordered_map_hasher<i32, pair<i32, vector<T, allocator<T>>>, functional::hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<i32, vector<T, allocator<T>>>) -> usize {
        __unordered_map_hasher::<i32, pair<i32, vector<T, allocator<T>>>, functional::hash<i32>, equal_to<i32>>::call(
            this, __x,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const pair<i32, weak_ptr<T>>, ()>
    for __unordered_map_hasher<i32, pair<i32, weak_ptr<T>>, functional::hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<i32, weak_ptr<T>>) -> usize {
        __unordered_map_hasher::<i32, pair<i32, weak_ptr<T>>, functional::hash<i32>, equal_to<i32>>::call(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherValueGlobal as hashing::Call<*const pair<i32, Global<v8_value::Value>>, ()>: call(this: Self, __x: *const pair<i32, Global<v8_value::Value>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32SmallVector as hashing::Call<*const pair<i32, SmallVector<i32, 32>>, ()>: call(this: Self, __x: *const pair<i32, SmallVector<i32, 32>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherScriptData as hashing::Call<*const pair<i32, AllocationTrackerScriptData>, ()>: call(this: Self, __x: *const pair<i32, AllocationTrackerScriptData>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherString16 as hashing::Call<*const pair<i32, String16>, ()>: call(this: Self, __x: *const pair<i32, String16>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherV8DebuggerId as hashing::Call<*const pair<i32, V8DebuggerId>, ()>: call(this: Self, __x: *const pair<i32, V8DebuggerId>) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const pair<u32, T>, ()>
    for __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<u32, T>) -> usize {
        __unordered_map_hasher::<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>::call(this, __x)
    }
}

impl<T: Copy> hashing::Call<*const pair<usize, T>, ()>
    for __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<usize, T>) -> usize {
        __unordered_map_hasher::<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>::call(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherOpIndexDoublyThreadedList as hashing::Call<*const pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>, ()>: call(this: Self, __x: *const pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>) -> usize = Self::call_i32);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherConstant as hashing::Call<*const pair<i32, Constant>, ()>: call(this: Self, __x: *const pair<i32, Constant>) -> usize = Self::call_i32);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<pair<i32, T>, ()> for __unordered_map_hasher<i32, pair<i32, T>, hash<i32>, equal_to<i32>> {
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<i32, T>) -> usize {
        __unordered_map_hasher::<i32, pair<i32, T>, hash<i32>, equal_to<i32>>::call_i32_2(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherNodeIsize as hashing::Call<pair<isize, *mut Node>, ()>: call(this: Self, __x: pair<isize, *mut Node>) -> usize = Self::call_pair);

impl<T: Copy> hashing::Call<pair<u32, T>, ()> for __unordered_map_hasher<u32, pair<u32, T>, hash<u32>, equal_to<u32>> {
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<u32, T>) -> usize {
        __unordered_map_hasher::<u32, pair<u32, T>, hash<u32>, equal_to<u32>>::call_pair(this, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<pair<OpIndex, T>, ()>
    for __unordered_map_hasher<OpIndex, pair<OpIndex, T>, hash<OpIndex>, equal_to<OpIndex>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<OpIndex, T>) -> usize {
        __unordered_map_hasher::<OpIndex, pair<OpIndex, T>, hash<OpIndex>, equal_to<OpIndex>>::call_pair(this, __x)
    }
}

impl<T: Copy, U: Copy, V: Copy> hashing::Call<*const pair<pair<T, U>, V>, ()>
    for __unordered_map_hasher<pair<T, U>, pair<pair<T, U>, V>, hash<pair<T, U>>, equal_to<pair<T, U>>>
where
    hash<pair<T, U>>: hashing::Call<*const pair<T, U>, ()>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<pair<T, U>, V>) -> usize {
        __unordered_map_hasher::<pair<T, U>, pair<pair<T, U>, V>, hash<pair<T, U>>, equal_to<pair<T, U>>>::call(
            this, __x,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32ValueNode as hashing::Call<*const pair<TupleValueNode, *mut maglev_ir::Node>, ()>: call(this: Self, __x: *const pair<TupleValueNode, *mut maglev_ir::Node>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherOpIndexSnapshotTableKey as hashing::Call<*const pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>, ()>: call(this: Self, __x: *const pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>) -> usize = Self::call);

impl<T: Copy> hashing::Call<*const pair<string, T>, ()>
    for __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<string, T>) -> usize {
        __unordered_map_hasher::<string, pair<string, T>, HashBasicString, equal_to<string>>::call(this, __x)
    }
}

#[cfg(feature = "redline")]
rt::forward!(UnorderedMapHasherI8CharTraitsStringView as hashing::Call<*const pair<string_view, BindingInfo>, ()>: call(this: Self, __x: *const pair<string_view, BindingInfo>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherVariableTrackerState as hashing::Call<*const pair<u32, VariableTrackerState>, ()>: call(this: Self, __x: *const pair<u32, VariableTrackerState>) -> usize = Self::call_pair_2);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const pair<OpIndex, T>, ()>
    for __unordered_map_hasher<OpIndex, pair<OpIndex, T>, hash<OpIndex>, equal_to<OpIndex>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<OpIndex, T>) -> usize {
        __unordered_map_hasher::<OpIndex, pair<OpIndex, T>, hash<OpIndex>, equal_to<OpIndex>>::call_pair_2(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32ContextHash as hashing::Call<pair<usize, u32>, ()>: call(this: Self, __x: pair<usize, u32>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32JSDispatchHandle as hashing::Call<*const pair<JSDispatchHandle, u32>, ()>: call(this: Self, __x: *const pair<JSDispatchHandle, u32>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherPerIsolateThreadData as hashing::Call<pair<ThreadId, *mut PerIsolateThreadData>, ()>: call(this: Self, __x: pair<ThreadId, *mut PerIsolateThreadData>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherHeapObjectUnorderedSet as hashing::Call<PairBasePageConst, ()>: call(this: Self, __x: PairBasePageConst) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>, ()>
    for __unordered_map_hasher<
        Builtin,
        pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        functional::hash<i32>,
        equal_to<i32>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __x: *const pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
    ) -> usize {
        __unordered_map_hasher::<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            functional::hash<i32>,
            equal_to<i32>,
        >::call_pair_3(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherStringUnorderedMap as hashing::Call<*const pair<InstanceType, UnorderedMapI32String>, ()>: call(this: Self, __x: *const pair<InstanceType, UnorderedMapI32String>) -> usize = Self::call_pair_3);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32Builtin as hashing::Call<pair<i32, u32>, ()>: call(this: Self, __x: pair<i32, u32>) -> usize = Self::call_pair_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherCallProbability as hashing::Call<pair<Builtin, CallProbability>, ()>: call(this: Self, __x: pair<Builtin, CallProbability>) -> usize = Self::call_pair_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherCluster as hashing::Call<pair<Builtin, *mut Cluster>, ()>: call(this: Self, __x: pair<Builtin, *mut Cluster>) -> usize = Self::call_pair_2);
#[cfg(feature = "unittests")]
rt::forward!(UnorderedMapHasherI32ScriptType as hashing::Call<pair<ScriptType, i32>, ()>: call(this: Self, __x: pair<ScriptType, i32>) -> usize = Self::call_pair_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBytecodeSequenceNode as hashing::Call<PairBytecodeConst, ()>: call(this: Self, __x: PairBytecodeConst) -> usize = Self::call_pair_2);
#[cfg(feature = "testing")]
rt::forward!(UnorderedMapHasherInstructionStatisticsEntry as hashing::Call<pair<WasmOpcode, InstructionStatisticsEntry>, ()>: call(this: Self, __x: pair<WasmOpcode, InstructionStatisticsEntry>) -> usize = Self::call_pair_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherProfileNode as hashing::Call<*const pair<CodeEntryAndPosition, *mut ProfileNode>, ()>: call(this: Self, __x: *const pair<CodeEntryAndPosition, *mut ProfileNode>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherHeapObjectHandle as hashing::Call<pair<Handle<HeapObject>, usize>, ()>: call(this: Self, __x: pair<Handle<HeapObject>, usize>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherModuleHandle as hashing::Call<pair<Handle<Module>, *mut UnorderedStringSet>, ()>: call(this: Self, __x: pair<Handle<Module>, *mut UnorderedStringSet>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherString as hashing::Call<pair<Handle<String>, Handle<Object>>, ()>: call(this: Self, __x: pair<Handle<String>, Handle<Object>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherUsizePair as hashing::Call<*const pair<*mut MemoryChunk, VectorUsizePairUsize>, ()>: call(this: Self, __x: *const pair<*mut MemoryChunk, VectorUsizePairUsize>) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<pair<*mut MutablePage, T>, ()>
    for __unordered_map_hasher<*mut MutablePage, pair<*mut MutablePage, T>, HashMutablePage, equal_to<*mut MutablePage>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<*mut MutablePage, T>) -> usize {
        __unordered_map_hasher::<*mut MutablePage, pair<*mut MutablePage, T>, HashMutablePage, equal_to<*mut MutablePage>>::call(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherFunctionSig as hashing::Call<*const pair<FunctionSig, ModuleTypeIndex>, ()>: call(this: Self, __x: *const pair<FunctionSig, ModuleTypeIndex>) -> usize = Self::call_function_sig);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherEphemeronHashTable as hashing::Call<*const pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>, ()>: call(this: Self, __x: *const pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy, _Pred: Copy> hashing::Call<pair<TaggedHeapObject, T>, ()>
    for __unordered_map_hasher<TaggedHeapObject, pair<TaggedHeapObject, T>, ObjectHasher, _Pred>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<TaggedHeapObject, T>) -> usize {
        __unordered_map_hasher::<TaggedHeapObject, pair<TaggedHeapObject, T>, ObjectHasher, _Pred>::call(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo as hashing::Call<*const pair<TaggedHeapObject, NativeContextTagInfo>, ()>: call(this: Self, __x: *const pair<TaggedHeapObject, NativeContextTagInfo>) -> usize = Self::call_heap_object);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherMap as hashing::Call<pair<Tagged<Map>, JSObjectFieldStats>, ()>: call(this: Self, __x: pair<Tagged<Map>, JSObjectFieldStats>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherProcessedFeedback as hashing::Call<*const pair<FeedbackSource, *const ProcessedFeedback>, ()>: call(this: Self, __x: *const pair<FeedbackSource, *const ProcessedFeedback>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherPropertyAccessInfo as hashing::Call<*const pair<PropertyAccessTarget, PropertyAccessInfo>, ()>: call(this: Self, __x: *const pair<PropertyAccessTarget, PropertyAccessInfo>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherGapJumpRecordRecord as hashing::Call<*const pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>, ()>: call(this: Self, __x: *const pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey as hashing::Call<*const pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>, ()>: call(this: Self, __x: *const pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey as hashing::Call<*const pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>, ()>: call(this: Self, __x: *const pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const pair<String16, T>, ()>
    for __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<String16, T>) -> usize {
        __unordered_map_hasher::<String16, pair<String16, T>, HashString16, equal_to<String16>>::call(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherStackFrame as hashing::Call<*const pair<CachedStackFrameKey, weak_ptr<StackFrame>>, ()>: call(this: Self, __x: *const pair<CachedStackFrameKey, weak_ptr<StackFrame>>) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const Block, ()>
    for __unordered_map_hasher<*const Block, pair<*const Block, T>, hash<*const Block>, equal_to<*const Block>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const Block) -> usize {
        __unordered_map_hasher::<*const Block, pair<*const Block, T>, hash<*const Block>, equal_to<*const Block>>::call_value_ptr::<Block>(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherSimd128ReplaceLaneOp as hashing::Call<*const LoadOp, ()>: call(this: Self, __x: *const LoadOp) -> usize = Self::call_value_ptr::<LoadOp>);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherOpIndexSimd128ReplaceLaneOp as hashing::Call<*const Simd128ReplaceLaneOp, ()>: call(this: Self, __x: *const Simd128ReplaceLaneOp) -> usize = Self::call_value_ptr::<Simd128ReplaceLaneOp>);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBlock as hashing::Call<*const BasicBlock, ()>: call(this: Self, __x: *const BasicBlock) -> usize = Self::call_value_ptr::<BasicBlock>);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherOpIndexNodeBase as hashing::Call<*const NodeBase, ()>: call(this: Self, __x: *const NodeBase) -> usize = Self::call_value_ptr::<NodeBase>);

impl<T: Copy, U: Copy> hashing::Call<*mut T, ()>
    for __unordered_map_hasher<*mut T, pair<*mut T, U>, hash<*mut T>, equal_to<*mut T>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *mut T) -> usize {
        __unordered_map_hasher::<*mut T, pair<*mut T, U>, hash<*mut T>, equal_to<*mut T>>::call_value_ptr::<T>(
            this, __x,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const BasicBlock, ()>
    for __unordered_map_hasher<
        *const BasicBlock,
        pair<*const BasicBlock, T>,
        HashPtr<*const BasicBlock>,
        equal_to<*const BasicBlock>,
    >
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const BasicBlock) -> usize {
        __unordered_map_hasher::<
            *const BasicBlock,
            pair<*const BasicBlock, T>,
            HashPtr<*const BasicBlock>,
            equal_to<*const BasicBlock>,
        >::call_value(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32DeoptFrame as hashing::Call<*const DeoptFrame, ()>: call(this: Self, __x: *const DeoptFrame) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBasicBlockNodeBase as hashing::Call<*const NodeBase, ()>: call(this: Self, __x: *const NodeBase) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32VirtualObject as hashing::Call<*const VirtualObject, ()>: call(this: Self, __x: *const VirtualObject) -> usize = Self::call_value);
#[cfg(feature = "torque_base")]
rt::forward!(UnorderedMapHasherInstanceTypeTree as hashing::Call<*const ClassType, ()>: call(this: Self, __x: *const ClassType) -> usize = Self::call_value);
#[cfg(feature = "torque_base")]
rt::forward!(UnorderedMapHasherUsizeDeclarable as hashing::Call<*const Declarable, ()>: call(this: Self, __x: *const Declarable) -> usize = Self::call_value);
#[cfg(feature = "torque_base")]
rt::forward!(UnorderedMapHasherIdentifier as hashing::Call<*const Expression, ()>: call(this: Self, __x: *const Expression) -> usize = Self::call_value);
#[cfg(feature = "torque_base")]
rt::forward!(UnorderedMapHasherUsizeField as hashing::Call<*const Field, ()>: call(this: Self, __x: *const Field) -> usize = Self::call_value);
#[cfg(feature = "torque_base")]
rt::forward!(UnorderedMapHasherUsizeValue as hashing::Call<*const Value, ()>: call(this: Self, __x: *const Value) -> usize = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const WasmCode, ()>
    for __unordered_map_hasher<
        *const WasmCode,
        pair<*const WasmCode, T>,
        HashPtr<*const WasmCode>,
        equal_to<*const WasmCode>,
    >
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const WasmCode) -> usize {
        __unordered_map_hasher::<
            *const WasmCode,
            pair<*const WasmCode, T>,
            HashPtr<*const WasmCode>,
            equal_to<*const WasmCode>,
        >::call_value(this, __x)
    }
}

impl<T: Copy> hashing::Call<*const rt::c_void, ()>
    for __unordered_map_hasher<
        *const rt::c_void,
        pair<*const rt::c_void, T>,
        HashPtr<*const rt::c_void>,
        equal_to<*const rt::c_void>,
    >
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const rt::c_void) -> usize {
        __unordered_map_hasher::<
            *const rt::c_void,
            pair<*const rt::c_void, T>,
            HashPtr<*const rt::c_void>,
            equal_to<*const rt::c_void>,
        >::call_value(this, __x)
    }
}

impl<T: Copy, U: Copy> hashing::Call<*mut T, ()>
    for __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *mut T) -> usize {
        __unordered_map_hasher::<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>::call_value(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32I32 as hashing::Call<i32, ()>: call(this: Self, __x: i32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32Map as hashing::Call<i32, ()>: call(this: Self, __x: i32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBuiltin as hashing::Call<i32, ()>: call(this: Self, __x: i32) -> usize = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<i32, ()>
    for __unordered_map_hasher<i32, pair<i32, shared_ptr<T>>, functional::hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: i32) -> usize {
        __unordered_map_hasher::<i32, pair<i32, shared_ptr<T>>, functional::hash<i32>, equal_to<i32>>::call_value(
            this, __x,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<i32, ()>
    for __unordered_map_hasher<i32, pair<i32, unique_ptr<T, default_delete<T>>>, functional::hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: i32) -> usize {
        __unordered_map_hasher::<i32, pair<i32, unique_ptr<T, default_delete<T>>>, functional::hash<i32>, equal_to<i32>>::call_value(this, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<i32, ()>
    for __unordered_map_hasher<i32, pair<i32, vector<T, allocator<T>>>, functional::hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: i32) -> usize {
        __unordered_map_hasher::<i32, pair<i32, vector<T, allocator<T>>>, functional::hash<i32>, equal_to<i32>>::call_value(this, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<i32, ()>
    for __unordered_map_hasher<i32, pair<i32, weak_ptr<T>>, functional::hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: i32) -> usize {
        __unordered_map_hasher::<i32, pair<i32, weak_ptr<T>>, functional::hash<i32>, equal_to<i32>>::call_value(
            this, __x,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherUsizeI32 as hashing::Call<i32, ()>: call(this: Self, __x: i32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherValueGlobal as hashing::Call<i32, ()>: call(this: Self, __x: i32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32SmallVector as hashing::Call<i32, ()>: call(this: Self, __x: i32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherScriptData as hashing::Call<i32, ()>: call(this: Self, __x: i32) -> usize = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<i32, ()>
    for __unordered_map_hasher<i32, pair<i32, Handle<T>>, functional::hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: i32) -> usize {
        __unordered_map_hasher::<i32, pair<i32, Handle<T>>, functional::hash<i32>, equal_to<i32>>::call_value(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherScopeInfoTagged as hashing::Call<i32, ()>: call(this: Self, __x: i32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherString16 as hashing::Call<i32, ()>: call(this: Self, __x: i32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherV8DebuggerId as hashing::Call<i32, ()>: call(this: Self, __x: i32) -> usize = Self::call_value);
#[cfg(feature = "redline")]
rt::forward!(UnorderedMapHasherI32U32 as hashing::Call<u32, ()>: call(this: Self, __x: u32) -> usize = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<u32, ()>
    for __unordered_map_hasher<u32, pair<u32, vector<T, allocator<T>>>, functional::hash<u32>, equal_to<u32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: u32) -> usize {
        __unordered_map_hasher::<u32, pair<u32, vector<T, allocator<T>>>, functional::hash<u32>, equal_to<u32>>::call_value(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32U32 as hashing::Call<u32, ()>: call(this: Self, __x: u32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherUsizePtr as hashing::Call<u32, ()>: call(this: Self, __x: u32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBranchHint as hashing::Call<u32, ()>: call(this: Self, __x: u32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBranchHintMap as hashing::Call<u32, ()>: call(this: Self, __x: u32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherFunctionTypeFeedback as hashing::Call<u32, ()>: call(this: Self, __x: u32) -> usize = Self::call_value);

impl<T: Copy> hashing::Call<usize, ()>
    for __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: usize) -> usize {
        __unordered_map_hasher::<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>::call_value(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherOpIndexDoublyThreadedList as hashing::Call<i32, ()>: call(this: Self, __x: i32) -> usize = Self::call_value_i32);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherConstant as hashing::Call<i32, ()>: call(this: Self, __x: i32) -> usize = Self::call_value_i32);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<i32, ()> for __unordered_map_hasher<i32, pair<i32, *mut T>, hash<i32>, equal_to<i32>> {
    #[inline(always)]
    unsafe fn call(this: Self, __x: i32) -> usize {
        __unordered_map_hasher::<i32, pair<i32, *mut T>, hash<i32>, equal_to<i32>>::call_value_i32(this, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> hashing::Call<i32, ()>
    for __unordered_map_hasher<i32, pair<i32, SnapshotTableKey<T, U, V>>, hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: i32) -> usize {
        __unordered_map_hasher::<i32, pair<i32, SnapshotTableKey<T, U, V>>, hash<i32>, equal_to<i32>>::call_value_i32(
            this, __x,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherNodeIsize as hashing::Call<isize, ()>: call(this: Self, __x: isize) -> usize = Self::call_value_2);

impl<T: Copy> hashing::Call<u32, ()> for __unordered_map_hasher<u32, pair<u32, T>, hash<u32>, equal_to<u32>> {
    #[inline(always)]
    unsafe fn call(this: Self, __x: u32) -> usize {
        __unordered_map_hasher::<u32, pair<u32, T>, hash<u32>, equal_to<u32>>::call_value_2(this, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<OpIndex, ()>
    for __unordered_map_hasher<OpIndex, pair<OpIndex, T>, hash<OpIndex>, equal_to<OpIndex>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: OpIndex) -> usize {
        __unordered_map_hasher::<OpIndex, pair<OpIndex, T>, hash<OpIndex>, equal_to<OpIndex>>::call_value_2(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI8I32 as hashing::Call<*const pair<i32, i8>, ()>: call(this: Self, __x: *const pair<i32, i8>) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32I32Pair as hashing::Call<*const pair<i32, i32>, ()>: call(this: Self, __x: *const pair<i32, i32>) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI8Isize as hashing::Call<*const pair<isize, i8>, ()>: call(this: Self, __x: *const pair<isize, i8>) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32ValueNode as hashing::Call<*const TupleValueNode, ()>: call(this: Self, __x: *const TupleValueNode) -> usize = Self::call_value);

#[cfg(feature = "torque_base")]
impl<T: Copy> hashing::Call<*const TypeVector, ()>
    for __unordered_map_hasher<TypeVector, pair<TypeVector, T>, hash<TypeVector>, equal_to<TypeVector>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const TypeVector) -> usize {
        __unordered_map_hasher::<TypeVector, pair<TypeVector, T>, hash<TypeVector>, equal_to<TypeVector>>::call_value(
            this, __x,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherOpIndexSnapshotTableKey as hashing::Call<*const WasmMemoryAddress, ()>: call(this: Self, __x: *const WasmMemoryAddress) -> usize = Self::call_value);

impl<T: Copy> hashing::Call<*const string, ()>
    for __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const string) -> usize {
        __unordered_map_hasher::<string, pair<string, T>, HashBasicString, equal_to<string>>::call_value(this, __x)
    }
}

#[cfg(feature = "redline")]
rt::forward!(UnorderedMapHasherI8CharTraitsStringView as hashing::Call<string_view, ()>: call(this: Self, __x: string_view) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32ContextHash as hashing::Call<usize, ()>: call(this: Self, __x: usize) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32JSDispatchHandle as hashing::Call<*const JSDispatchHandle, ()>: call(this: Self, __x: *const JSDispatchHandle) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherPerIsolateThreadData as hashing::Call<ThreadId, ()>: call(this: Self, __x: ThreadId) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherHeapObjectUnorderedSet as hashing::Call<*mut BasePage, ()>: call(this: Self, __x: *mut BasePage) -> usize = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<Builtin, ()>
    for __unordered_map_hasher<
        Builtin,
        pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        functional::hash<i32>,
        equal_to<i32>,
    >
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: Builtin) -> usize {
        __unordered_map_hasher::<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            functional::hash<i32>,
            equal_to<i32>,
        >::call_value_2(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32Builtin as hashing::Call<Builtin, ()>: call(this: Self, __x: Builtin) -> usize = Self::call_value_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherCallProbability as hashing::Call<Builtin, ()>: call(this: Self, __x: Builtin) -> usize = Self::call_value_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherCluster as hashing::Call<Builtin, ()>: call(this: Self, __x: Builtin) -> usize = Self::call_value_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherStringUnorderedMap as hashing::Call<InstanceType, ()>: call(this: Self, __x: InstanceType) -> usize = Self::call_value_2);
#[cfg(feature = "unittests")]
rt::forward!(UnorderedMapHasherI32ScriptType as hashing::Call<ScriptType, ()>: call(this: Self, __x: ScriptType) -> usize = Self::call_value_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBytecodeSequenceNode as hashing::Call<Bytecode, ()>: call(this: Self, __x: Bytecode) -> usize = Self::call_value_2);
#[cfg(feature = "testing")]
rt::forward!(UnorderedMapHasherInstructionStatisticsEntry as hashing::Call<WasmOpcode, ()>: call(this: Self, __x: WasmOpcode) -> usize = Self::call_value_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherProfileNode as hashing::Call<CodeEntryAndPosition, ()>: call(this: Self, __x: CodeEntryAndPosition) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherHeapObjectHandle as hashing::Call<Handle<HeapObject>, ()>: call(this: Self, __x: Handle<HeapObject>) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherModuleHandle as hashing::Call<Handle<Module>, ()>: call(this: Self, __x: Handle<Module>) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherString as hashing::Call<Handle<String>, ()>: call(this: Self, __x: Handle<String>) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherUsizePair as hashing::Call<*mut MemoryChunk, ()>: call(this: Self, __x: *mut MemoryChunk) -> usize = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*mut MutablePage, ()>
    for __unordered_map_hasher<*mut MutablePage, pair<*mut MutablePage, T>, HashMutablePage, equal_to<*mut MutablePage>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *mut MutablePage) -> usize {
        __unordered_map_hasher::<*mut MutablePage, pair<*mut MutablePage, T>, HashMutablePage, equal_to<*mut MutablePage>>::call_value(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherFunctionSig as hashing::Call<*const FunctionSig, ()>: call(this: Self, __x: *const FunctionSig) -> usize = Self::call_value_function_sig);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> hashing::Call<Tagged<T>, ()>
    for __unordered_map_hasher<Tagged<T>, pair<Tagged<T>, U>, ObjectHasher, equal_to<Tagged<T>>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: Tagged<T>) -> usize {
        __unordered_map_hasher::<Tagged<T>, pair<Tagged<T>, U>, ObjectHasher, equal_to<Tagged<T>>>::call_value(
            this, __x,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Pred: Copy> hashing::Call<TaggedHeapObject, ()>
    for __unordered_map_hasher<TaggedHeapObject, pair<TaggedHeapObject, T>, ObjectHasher, _Pred>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: TaggedHeapObject) -> usize {
        __unordered_map_hasher::<TaggedHeapObject, pair<TaggedHeapObject, T>, ObjectHasher, _Pred>::call_value(
            this, __x,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherProcessedFeedback as hashing::Call<*const FeedbackSource, ()>: call(this: Self, __x: *const FeedbackSource) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherPropertyAccessInfo as hashing::Call<*const PropertyAccessTarget, ()>: call(this: Self, __x: *const PropertyAccessTarget) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherGapJumpRecordRecord as hashing::Call<RpoNumber, ()>: call(this: Self, __x: RpoNumber) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey as hashing::Call<*const ImportWrapperCacheKey, ()>: call(this: Self, __x: *const ImportWrapperCacheKey) -> usize = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> hashing::Call<*const String16, ()>
    for __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const String16) -> usize {
        __unordered_map_hasher::<String16, pair<String16, T>, HashString16, equal_to<String16>>::call_value(this, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherStackFrame as hashing::Call<CachedStackFrameKey, ()>: call(this: Self, __x: CachedStackFrameKey) -> usize = Self::call_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal<_Key, _Cp, _Pred, _Hash> {
    pub _empty: u8,
    pub _of: PhantomData<(_Key, _Cp, _Pred, _Hash)>,
}

#[cfg(feature = "v8")]
pub type UnorderedMapEqualIterationCount =
    __unordered_map_equal<*const Block, pair<*const Block, IterationCount>, equal_to<*const Block>, hash<*const Block>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualLoopInfo = __unordered_map_equal<
    *const Block,
    pair<*const Block, LoopFinderLoopInfo>,
    equal_to<*const Block>,
    hash<*const Block>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualSimd128ReplaceLaneOp = __unordered_map_equal<
    *const LoadOp,
    pair<*const LoadOp, *const Simd128ReplaceLaneOp>,
    equal_to<*const LoadOp>,
    hash<*const LoadOp>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualOpIndexSimd128ReplaceLaneOp = __unordered_map_equal<
    *const Simd128ReplaceLaneOp,
    pair<*const Simd128ReplaceLaneOp, OpIndex>,
    equal_to<*const Simd128ReplaceLaneOp>,
    hash<*const Simd128ReplaceLaneOp>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBasicBlockBasicBlock = __unordered_map_equal<
    *const BasicBlock,
    pair<*const BasicBlock, *const BasicBlock>,
    equal_to<*const BasicBlock>,
    HashPtr<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualNodeBase = __unordered_map_equal<
    *const BasicBlock,
    PairBasicBlockConstNodeBase,
    equal_to<*const BasicBlock>,
    HashPtr<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualGeneratorSplitEdge = __unordered_map_equal<
    *const BasicBlock,
    PairBasicBlockConstGeneratorSplitEdge,
    equal_to<*const BasicBlock>,
    HashPtr<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBlock = __unordered_map_equal<
    *const BasicBlock,
    pair<*const BasicBlock, *mut Block>,
    equal_to<*const BasicBlock>,
    hash<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32DeoptFrame = __unordered_map_equal<
    *const DeoptFrame,
    pair<*const DeoptFrame, i32>,
    equal_to<*const DeoptFrame>,
    HashPtr<*const DeoptFrame>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBasicBlockNodeBase = __unordered_map_equal<
    *const NodeBase,
    pair<*const NodeBase, *const BasicBlock>,
    equal_to<*const NodeBase>,
    HashPtr<*const NodeBase>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualOpIndexNodeBase = __unordered_map_equal<
    *const NodeBase,
    pair<*const NodeBase, OpIndex>,
    equal_to<*const NodeBase>,
    hash<*const NodeBase>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32VirtualObject = __unordered_map_equal<
    *const VirtualObject,
    pair<*const VirtualObject, i32>,
    equal_to<*const VirtualObject>,
    HashPtr<*const VirtualObject>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualInstanceTypeTree = __unordered_map_equal<
    *const ClassType,
    pair<*const ClassType, *mut InstanceTypeTree>,
    equal_to<*const ClassType>,
    HashPtr<*const ClassType>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualUsizeDeclarable = __unordered_map_equal<
    *const Declarable,
    pair<*const Declarable, usize>,
    equal_to<*const Declarable>,
    HashPtr<*const Declarable>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualIdentifier = __unordered_map_equal<
    *const Expression,
    pair<*const Expression, *const Identifier>,
    equal_to<*const Expression>,
    HashPtr<*const Expression>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualSourcePosition = __unordered_map_equal<
    *const Field,
    pair<*const Field, SetSourcePosition>,
    equal_to<*const Field>,
    HashPtr<*const Field>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualUsizeField =
    __unordered_map_equal<*const Field, pair<*const Field, usize>, equal_to<*const Field>, HashPtr<*const Field>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualUsizeValue =
    __unordered_map_equal<*const Value, pair<*const Value, usize>, equal_to<*const Value>, HashPtr<*const Value>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualDebugSideTable =
    __unordered_map_equal<*const WasmCode, PairWasmCodeConst, equal_to<*const WasmCode>, HashPtr<*const WasmCode>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualU8 = __unordered_map_equal<
    *const WasmCode,
    pair<*const WasmCode, UniqueArray<u8>>,
    equal_to<*const WasmCode>,
    HashPtr<*const WasmCode>,
>;

pub type UnorderedMapEqualVoidPtr = __unordered_map_equal<
    *const rt::c_void,
    pair<*const rt::c_void, *mut *const rt::c_void>,
    equal_to<*const rt::c_void>,
    HashPtr<*const rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBackingStore = __unordered_map_equal<
    *const rt::c_void,
    pair<*const rt::c_void, weak_ptr<BackingStore>>,
    equal_to<*const rt::c_void>,
    HashPtr<*const rt::c_void>,
>;

pub type UnorderedMapEqualUsizeVoid = __unordered_map_equal<
    *const rt::c_void,
    pair<*const rt::c_void, usize>,
    equal_to<*const rt::c_void>,
    HashPtr<*const rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualPageMemoryRegion = __unordered_map_equal<
    *mut PageMemoryRegion,
    PairPageMemoryRegionConst,
    equal_to<*mut PageMemoryRegion>,
    HashPtr<*mut PageMemoryRegion>,
>;

pub type UnorderedMapEqualI32I32 = __unordered_map_equal<i32, pair<i32, i32>, equal_to<i32>, functional::hash<i32>>;

impl<_Key: Copy, T: Copy, _Hash: Copy> __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, _Hash> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        equal_to::assign(this as *mut equal_to<_Key>, equal_to::<_Key> { _empty: 0, _of: PhantomData });
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        equal_to::assign_move(this as *mut equal_to<_Key>, equal_to::<_Key> { _empty: 0, _of: PhantomData });
        this
    }

    #[inline]
    pub unsafe fn call_2(self, __x: *const pair<_Key, T>, __y: *const pair<_Key, T>) -> bool
    where
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        <equal_to<_Key> as small_map::Call<_Key, _Key>>::call(
            equal_to::<_Key> { _empty: 0, _of: PhantomData },
            (*__x).first,
            (*__y).first,
        )
    }

    #[inline]
    pub unsafe fn call(self, __x: pair<_Key, T>, __y: pair<_Key, T>) -> bool
    where
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        <equal_to<_Key> as small_map::Call<_Key, _Key>>::call(
            equal_to::<_Key> { _empty: 0, _of: PhantomData },
            __x.first,
            __y.first,
        )
    }

    #[inline]
    pub unsafe fn call_3(self, __x: *const pair<_Key, T>, __y: *const pair<_Key, T>) -> bool
    where
        equal_to<_Key>: small_map::Call<*const _Key, *const _Key>,
    {
        <equal_to<_Key> as small_map::Call<*const _Key, *const _Key>>::call(
            equal_to::<_Key> { _empty: 0, _of: PhantomData },
            &raw const (*__x).first,
            &raw const (*__y).first,
        )
    }

    #[inline]
    pub unsafe fn call_value_3(self, __x: *const pair<_Key, T>, __y: _Key) -> bool
    where
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        <equal_to<_Key> as small_map::Call<_Key, _Key>>::call(
            equal_to::<_Key> { _empty: 0, _of: PhantomData },
            (*__x).first,
            __y,
        )
    }

    #[inline]
    pub unsafe fn call_value(self, __x: pair<_Key, T>, __y: _Key) -> bool
    where
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        <equal_to<_Key> as small_map::Call<_Key, _Key>>::call(
            equal_to::<_Key> { _empty: 0, _of: PhantomData },
            __x.first,
            __y,
        )
    }

    #[inline]
    pub unsafe fn call_value_2(self, __x: *const pair<_Key, T>, __y: *const _Key) -> bool
    where
        equal_to<_Key>: small_map::Call<*const _Key, *const _Key>,
    {
        <equal_to<_Key> as small_map::Call<*const _Key, *const _Key>>::call(
            equal_to::<_Key> { _empty: 0, _of: PhantomData },
            &raw const (*__x).first,
            __y,
        )
    }
}

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32Map =
    __unordered_map_equal<i32, pair<i32, MapV8InspectorSessionImpl>, equal_to<i32>, functional::hash<i32>>;

pub type UnorderedMapEqualBuiltin =
    __unordered_map_equal<i32, pair<i32, SetI32Allocator>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualWasmWrapperHandleSharedPtr =
    __unordered_map_equal<i32, pair<i32, shared_ptr<WasmWrapperHandle>>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualInjectedScript =
    __unordered_map_equal<i32, pair<i32, shared_ptr<InjectedScript>>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualInspectedContext =
    __unordered_map_equal<i32, pair<i32, shared_ptr<InspectedContext>>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32UnorderedMapUniquePtr =
    __unordered_map_equal<i32, PairI32ConstI32UnorderedMap, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualV8ConsoleMessageStorage =
    __unordered_map_equal<i32, PairI32ConstV8ConsoleMessageStorage, equal_to<i32>, functional::hash<i32>>;

pub type UnorderedMapEqualI32VectorI32 =
    __unordered_map_equal<i32, PairI32ConstI32Vector, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualProfileStackTrace =
    __unordered_map_equal<i32, pair<i32, ProfileStackTrace>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualSampler =
    __unordered_map_equal<i32, PairI32ConstSampler, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualAsyncStackTraceI32 =
    __unordered_map_equal<i32, pair<i32, weak_ptr<AsyncStackTrace>>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualV8DebuggerBarrier =
    __unordered_map_equal<i32, pair<i32, weak_ptr<V8DebuggerBarrier>>, equal_to<i32>, functional::hash<i32>>;

pub type UnorderedMapEqualUsizeI32 = __unordered_map_equal<i32, pair<i32, usize>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualValueGlobal =
    __unordered_map_equal<i32, pair<i32, Global<v8_value::Value>>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualOpIndexDoublyThreadedList = __unordered_map_equal<
    i32,
    pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>,
    equal_to<i32>,
    hash<i32>,
>;

pub type UnorderedMapEqualI32SmallVector =
    __unordered_map_equal<i32, pair<i32, SmallVector<i32, 32>>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualScriptData =
    __unordered_map_equal<i32, pair<i32, AllocationTrackerScriptData>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualObject =
    __unordered_map_equal<i32, pair<i32, Handle<Object>>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualScopeInfoHandle =
    __unordered_map_equal<i32, pair<i32, Handle<ScopeInfo>>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualScopeInfoTagged =
    __unordered_map_equal<i32, pair<i32, Tagged<ScopeInfo>>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualConstant = __unordered_map_equal<i32, pair<i32, Constant>, equal_to<i32>, hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualScheduleGraphNode =
    __unordered_map_equal<i32, pair<i32, *mut ScheduleGraphNode>, equal_to<i32>, hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualNodeI32 = __unordered_map_equal<i32, pair<i32, *mut Node>, equal_to<i32>, hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualValueNode =
    __unordered_map_equal<i32, pair<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>, equal_to<i32>, hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualVariable = __unordered_map_equal<i32, pair<i32, Variable>, equal_to<i32>, hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualString16 =
    __unordered_map_equal<i32, pair<i32, String16>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualV8DebuggerId =
    __unordered_map_equal<i32, pair<i32, V8DebuggerId>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualNodeIsize =
    __unordered_map_equal<isize, pair<isize, *mut Node>, equal_to<isize>, hash<isize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI8I32 =
    __unordered_map_equal<pair<i32, i8>, pair<pair<i32, i8>, *mut Node>, equal_to<pair<i32, i8>>, hash<pair<i32, i8>>>;

pub type UnorderedMapEqualI32I32Pair =
    __unordered_map_equal<pair<i32, i32>, pair<pair<i32, i32>, i32>, equal_to<pair<i32, i32>>, hash<pair<i32, i32>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI8Isize = __unordered_map_equal<
    pair<isize, i8>,
    pair<pair<isize, i8>, *mut Node>,
    equal_to<pair<isize, i8>>,
    hash<pair<isize, i8>>,
>;

#[cfg(feature = "cctest")]
pub type UnorderedMapEqualI8CharTraitsCcTest =
    __unordered_map_equal<string, pair<string, *mut CcTest>, equal_to<string>, HashBasicString>;

pub type UnorderedMapEqualI8CharTraitsBool =
    __unordered_map_equal<string, pair<string, bool>, equal_to<string>, HashBasicString>;

pub type UnorderedMapEqualI8CharTraitsF64 =
    __unordered_map_equal<string, pair<string, f64>, equal_to<string>, HashBasicString>;

pub type UnorderedMapEqualI8CharTraitsI32 =
    __unordered_map_equal<string, pair<string, i32>, equal_to<string>, HashBasicString>;

#[cfg(feature = "redline")]
pub type UnorderedMapEqualI8CharTraitsAction =
    __unordered_map_equal<string, pair<string, Action>, equal_to<string>, HashBasicString>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualI8CharTraitsLocalLabel =
    __unordered_map_equal<string, pair<string, optional<*mut Binding<LocalLabel>>>, equal_to<string>, HashBasicString>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualI8CharTraitsLocalValue =
    __unordered_map_equal<string, pair<string, optional<*mut Binding<LocalValue>>>, equal_to<string>, HashBasicString>;

pub type UnorderedMapEqualI8CharTraitsString =
    __unordered_map_equal<string, pair<string, string>, equal_to<string>, HashBasicString>;

#[cfg(feature = "unittests")]
pub type UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry =
    __unordered_map_equal<string, PairStringBasicStringCrashKeyStoreEntry, equal_to<string>, HashBasicString>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI8CharTraitsFlag =
    __unordered_map_equal<string, PairStringBasicStringFlag, equal_to<string>, HashBasicString>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualI8CharTraitsDeclarable =
    __unordered_map_equal<string, PairStringBasicStringDeclarable, equal_to<string>, HashBasicString>;

#[cfg(feature = "testing")]
pub type UnorderedMapEqualI8CharTraitsTestSuite =
    __unordered_map_equal<string, pair<string, *mut TestSuite>, equal_to<string>, HashBasicString>;

pub type UnorderedMapEqualI8CharTraitsUsize =
    __unordered_map_equal<string, pair<string, usize>, equal_to<string>, HashBasicString>;

#[cfg(feature = "shell")]
pub type UnorderedMapEqualI8CharTraitsCounter =
    __unordered_map_equal<string, pair<string, *mut Counter>, equal_to<string>, HashBasicString>;

#[cfg(feature = "builtins")]
pub type UnorderedMapEqualI8CharTraitsProfileDataFromFileInternal =
    __unordered_map_equal<string, pair<string, ProfileDataFromFileInternal>, equal_to<string>, HashBasicString>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI8CharTraitsInstanceType =
    __unordered_map_equal<string, pair<string, InstanceType>, equal_to<string>, HashBasicString>;

#[cfg(feature = "unittests")]
pub type UnorderedMapEqualI8CharTraitsCachedKey =
    __unordered_map_equal<string, pair<string, CachedKey>, equal_to<string>, HashBasicString>;

#[cfg(feature = "redline")]
pub type UnorderedMapEqualI8CharTraitsStringView =
    __unordered_map_equal<string_view, pair<string_view, BindingInfo>, equal_to<string_view>, HashStringView>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32ValueNode = __unordered_map_equal<
    TupleValueNode,
    pair<TupleValueNode, *mut maglev_ir::Node>,
    equal_to<TupleValueNode>,
    hash<TupleValueNode>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualTypeType =
    __unordered_map_equal<TypeVector, pair<TypeVector, *const Type>, equal_to<TypeVector>, hash<TypeVector>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualTypeCallable =
    __unordered_map_equal<TypeVector, pair<TypeVector, *mut Callable>, equal_to<TypeVector>, hash<TypeVector>>;

pub type UnorderedMapEqualI32U32 = __unordered_map_equal<u32, pair<u32, i32>, equal_to<u32>, functional::hash<u32>>;

pub type UnorderedMapEqualI32U32_2 = __unordered_map_equal<u32, pair<u32, i32>, equal_to<u32>, hash<u32>>;

pub type UnorderedMapEqualU32Vector = __unordered_map_equal<u32, PairU32ConstU32, equal_to<u32>, functional::hash<u32>>;

pub type UnorderedMapEqualUsizeVectorU32 =
    __unordered_map_equal<u32, PairU32ConstUsize, equal_to<u32>, functional::hash<u32>>;

pub type UnorderedMapEqualU32U32 = __unordered_map_equal<u32, pair<u32, u32>, equal_to<u32>, functional::hash<u32>>;

pub type UnorderedMapEqualUsizePtr =
    __unordered_map_equal<u32, pair<u32, *mut usize>, equal_to<u32>, functional::hash<u32>>;

pub type UnorderedMapEqualBranchHint =
    __unordered_map_equal<u32, pair<u32, BranchHint>, equal_to<u32>, functional::hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualFixedUInt16Array =
    __unordered_map_equal<u32, pair<u32, Handle<FixedUInt16Array>>, equal_to<u32>, hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCharacterRange =
    __unordered_map_equal<u32, pair<u32, *mut ZoneList<CharacterRange>>, equal_to<u32>, hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualVariableTrackerState =
    __unordered_map_equal<u32, pair<u32, VariableTrackerState>, equal_to<u32>, hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualVirtualObjectU32 =
    __unordered_map_equal<u32, pair<u32, *mut escape_analysis::VirtualObject>, equal_to<u32>, hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBranchHintMap =
    __unordered_map_equal<u32, pair<u32, BranchHintMap>, equal_to<u32>, functional::hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualFunctionTypeFeedback =
    __unordered_map_equal<u32, pair<u32, FunctionTypeFeedback>, equal_to<u32>, functional::hash<u32>>;

pub type UnorderedMapEqualStr =
    __unordered_map_equal<usize, pair<usize, *const u8>, equal_to<usize>, functional::hash<usize>>;

pub type UnorderedMapEqualU16 =
    __unordered_map_equal<usize, pair<usize, *const u16>, equal_to<usize>, functional::hash<usize>>;

pub type UnorderedMapEqualStringBasicString =
    __unordered_map_equal<usize, pair<usize, string>, equal_to<usize>, functional::hash<usize>>;

pub type UnorderedMapEqualI8Array =
    __unordered_map_equal<usize, PairUsizeConstI8, equal_to<usize>, functional::hash<usize>>;

pub type UnorderedMapEqualUsizeVectorUsize =
    __unordered_map_equal<usize, PairUsizeConstUsize, equal_to<usize>, functional::hash<usize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualAsyncStackTraceUsize =
    __unordered_map_equal<usize, pair<usize, weak_ptr<AsyncStackTrace>>, equal_to<usize>, functional::hash<usize>>;

#[cfg(feature = "testing")]
pub type UnorderedMapEqualCallReaction =
    __unordered_map_equal<usize, pair<usize, CallReaction>, equal_to<usize>, functional::hash<usize>>;

pub type UnorderedMapEqualU32Usize =
    __unordered_map_equal<usize, pair<usize, u32>, equal_to<usize>, functional::hash<usize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualU32ContextHash = __unordered_map_equal<usize, pair<usize, u32>, equal_to<usize>, ContextHash>;

pub type UnorderedMapEqualUsizeUsize =
    __unordered_map_equal<usize, pair<usize, usize>, equal_to<usize>, functional::hash<usize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualContext =
    __unordered_map_equal<usize, pair<usize, Global<Context>>, equal_to<usize>, functional::hash<usize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCancelable =
    __unordered_map_equal<usize, pair<usize, *mut Cancelable>, equal_to<usize>, functional::hash<usize>>;

pub type UnorderedMapEqualVoidUsize =
    __unordered_map_equal<usize, pair<usize, *mut rt::c_void>, equal_to<usize>, functional::hash<usize>>;

#[cfg(feature = "shell")]
pub type UnorderedMapEqualModuleGlobal = __unordered_map_equal<
    Global<v8_script::Module>,
    pair<Global<v8_script::Module>, string>,
    equal_to<Global<v8_script::Module>>,
    ModuleGlobalHash,
>;

#[cfg(feature = "shell")]
pub type UnorderedMapEqualDelayedTaskRunner = __unordered_map_equal<
    *mut TaskRunner,
    pair<*mut TaskRunner, weak_ptr<DelayedTaskRunner>>,
    equal_to<*mut TaskRunner>,
    HashPtr<*mut TaskRunner>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualU32JSDispatchHandle =
    __unordered_map_equal<JSDispatchHandle, pair<JSDispatchHandle, u32>, equal_to<JSDispatchHandle>, HashStrongAlias>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualPerIsolateThreadData = __unordered_map_equal<
    ThreadId,
    pair<ThreadId, *mut PerIsolateThreadData>,
    equal_to<ThreadId>,
    ThreadDataTableHasher,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualHeapObjectUnorderedSet =
    __unordered_map_equal<*mut BasePage, PairBasePageConst, equal_to<*mut BasePage>, HashBasePage>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32UnorderedMap =
    __unordered_map_equal<Builtin, pair<Builtin, UnorderedMapBuiltin>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCallProbabilities =
    __unordered_map_equal<Builtin, pair<Builtin, CallProbabilities>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualU32Builtin =
    __unordered_map_equal<Builtin, pair<i32, u32>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCallProbability =
    __unordered_map_equal<Builtin, pair<Builtin, CallProbability>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCluster =
    __unordered_map_equal<Builtin, pair<Builtin, *mut Cluster>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualProfileNode = __unordered_map_equal<
    CodeEntryAndPosition,
    pair<CodeEntryAndPosition, *mut ProfileNode>,
    ProfileNodeEquals,
    ProfileNodeHasher,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualHeapObjectHandle = __unordered_map_equal<
    Handle<HeapObject>,
    pair<Handle<HeapObject>, usize>,
    HandleEqualTo<HeapObject>,
    HandleHash<HeapObject>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualModuleHandle = __unordered_map_equal<
    Handle<Module>,
    pair<Handle<Module>, *mut UnorderedStringSet>,
    ModuleHandleEqual,
    ModuleHandleHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualString =
    __unordered_map_equal<Handle<String>, pair<Handle<String>, Handle<Object>>, StringHandleEqual, StringHandleHash>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualStringUnorderedMap = __unordered_map_equal<
    InstanceType,
    pair<InstanceType, UnorderedMapI32String>,
    equal_to<u16>,
    functional::hash<InstanceType>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualIsolateInfo =
    __unordered_map_equal<*mut Isolate, PairIsolateConstIsolateInfo, equal_to<*mut Isolate>, HashPtr<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCpuProfiler = __unordered_map_equal<
    *mut Isolate,
    pair<*mut Isolate, *mut CpuProfiler>,
    equal_to<*mut Isolate>,
    HashPtr<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualWasmGCForegroundTask = __unordered_map_equal<
    *mut Isolate,
    pair<*mut Isolate, *mut WasmGCForegroundTask>,
    equal_to<*mut Isolate>,
    HashPtr<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualPerIsolateDebugData = __unordered_map_equal<
    *mut Isolate,
    pair<*mut Isolate, PerIsolateDebugData>,
    equal_to<*mut Isolate>,
    HashPtr<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualUsizePair = __unordered_map_equal<
    *mut MemoryChunk,
    pair<*mut MemoryChunk, VectorUsizePairUsize>,
    equal_to<*mut MemoryChunk>,
    HashMemoryChunk_2,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualIsize =
    __unordered_map_equal<*mut MutablePage, pair<*mut MutablePage, isize>, equal_to<*mut MutablePage>, HashMutablePage>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualTypedSlots =
    __unordered_map_equal<*mut MutablePage, PairMutablePage, equal_to<*mut MutablePage>, HashMutablePage>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualSamplingHeapProfilerSample = __unordered_map_equal<
    *mut SamplingHeapProfilerSample,
    PairSamplingHeapProfilerSampleConst,
    equal_to<*mut SamplingHeapProfilerSample>,
    HashPtr<*mut SamplingHeapProfilerSample>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32Scope =
    __unordered_map_equal<*mut Scope, pair<*mut Scope, i32>, equal_to<*mut Scope>, HashPtr<*mut Scope>>;

#[cfg(feature = "unittests")]
pub type UnorderedMapEqualI32ScriptType =
    __unordered_map_equal<ScriptType, pair<ScriptType, i32>, equal_to<ScriptType>, functional::hash<ScriptType>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualFunctionSig =
    __unordered_map_equal<FunctionSig, pair<FunctionSig, ModuleTypeIndex>, equal_to<FunctionSig>, hash<FunctionSig>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualEphemeronHashTable = __unordered_map_equal<
    Tagged<EphemeronHashTable>,
    pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
    equal_to<Tagged<EphemeronHashTable>>,
    ObjectHasher,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualHeapObjectTaggedStr =
    __unordered_map_equal<TaggedHeapObject, pair<TaggedHeapObject, *const i8>, KeyEqualSafe, ObjectHasher>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualHeapObjectTaggedHeapObject =
    __unordered_map_equal<TaggedHeapObject, pair<TaggedHeapObject, TaggedHeapObject>, KeyEqualSafe, ObjectHasher>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualHeapObjectTaggedMap = __unordered_map_equal<
    TaggedHeapObject,
    pair<TaggedHeapObject, Tagged<Map>>,
    equal_to<TaggedHeapObject>,
    ObjectHasher,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo = __unordered_map_equal<
    TaggedHeapObject,
    pair<TaggedHeapObject, NativeContextTagInfo>,
    equal_to<TaggedHeapObject>,
    ObjectHasher,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualMap =
    __unordered_map_equal<Tagged<Map>, pair<Tagged<Map>, JSObjectFieldStats>, equal_to<Tagged<Map>>, ObjectHasher>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualProcessedFeedback = __unordered_map_equal<
    FeedbackSource,
    pair<FeedbackSource, *const ProcessedFeedback>,
    FeedbackSourceEqual,
    FeedbackSourceHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCachedStateValues = __unordered_map_equal<
    FrameStateInput,
    pair<FrameStateInput, *mut CachedStateValues>,
    FrameStateInputEqual,
    FrameStateInputHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBool =
    __unordered_map_equal<*mut Node, pair<*mut Node, bool>, equal_to<*mut Node>, hash<*mut Node>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32Node =
    __unordered_map_equal<*mut Node, pair<*mut Node, i32>, equal_to<*mut Node>, hash<*mut Node>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualNodeVector =
    __unordered_map_equal<*mut Node, pair<*mut Node, NodeVector>, equal_to<*mut Node>, hash<*mut Node>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualPropertyAccessInfo = __unordered_map_equal<
    PropertyAccessTarget,
    pair<PropertyAccessTarget, PropertyAccessInfo>,
    PropertyAccessTargetEqual,
    PropertyAccessTargetHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualGapJumpRecordRecord = __unordered_map_equal<
    RpoNumber,
    pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
    equal_to<RpoNumber>,
    RpoNumberHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualPackNodeZoneVector =
    __unordered_map_equal<OpIndex, pair<OpIndex, ZoneVector<*mut PackNode>>, equal_to<OpIndex>, hash<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualShufflePackNode =
    __unordered_map_equal<OpIndex, pair<OpIndex, ZoneVector<*mut ShufflePackNode>>, equal_to<OpIndex>, hash<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualPackNode =
    __unordered_map_equal<OpIndex, pair<OpIndex, *mut PackNode>, equal_to<OpIndex>, hash<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBaseData =
    __unordered_map_equal<OpIndex, pair<OpIndex, BaseData>, equal_to<OpIndex>, hash<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualValueType =
    __unordered_map_equal<OpIndex, pair<OpIndex, ValueType>, equal_to<OpIndex>, hash<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualOpIndexSnapshotTableKey = __unordered_map_equal<
    WasmMemoryAddress,
    pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
    equal_to<WasmMemoryAddress>,
    hash<WasmMemoryAddress>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualInlinedAllocation = __unordered_map_equal<
    *mut InlinedAllocation,
    pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>,
    equal_to<*mut InlinedAllocation>,
    hash<*mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualVirtualObjectValueNode = __unordered_map_equal<
    *mut ValueNode,
    pair<*mut ValueNode, *mut VirtualObject>,
    equal_to<*mut ValueNode>,
    HashPtr<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBytecodeSequenceNode =
    __unordered_map_equal<Bytecode, PairBytecodeConst, equal_to<Bytecode>, functional::hash<Bytecode>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualUsizeCallable =
    __unordered_map_equal<*mut Callable, pair<*mut Callable, usize>, equal_to<*mut Callable>, HashPtr<*mut Callable>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualAsyncCompileJob = __unordered_map_equal<
    *mut AsyncCompileJob,
    PairAsyncCompileJobConst,
    equal_to<*mut AsyncCompileJob>,
    HashPtr<*mut AsyncCompileJob>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualWasmWrapperHandleWeakPtrImportWrapperCacheKey = __unordered_map_equal<
    ImportWrapperCacheKey,
    pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    equal_to<ImportWrapperCacheKey>,
    ImportWrapperCacheKeyHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualNativeModuleInfo = __unordered_map_equal<
    *mut NativeModule,
    PairNativeModulePtr,
    equal_to<*mut NativeModule>,
    HashPtr<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualWeakScriptHandle = __unordered_map_equal<
    *mut NativeModule,
    PairNativeModuleConstWeakScriptHandle,
    equal_to<*mut NativeModule>,
    HashPtr<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualWasmCode = __unordered_map_equal<
    *mut NativeModule,
    PairNativeModuleConstWasmCode,
    equal_to<*mut NativeModule>,
    HashPtr<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCodeToLogPerModule = __unordered_map_equal<
    *mut NativeModule,
    pair<*mut NativeModule, CodeToLogPerModule>,
    equal_to<*mut NativeModule>,
    HashPtr<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey = __unordered_map_equal<
    StackEntryWrapperCacheKey,
    pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    equal_to<StackEntryWrapperCacheKey>,
    StackEntryWrapperCacheKeyHash,
>;

#[cfg(feature = "testing")]
pub type UnorderedMapEqualInstructionStatisticsEntry = __unordered_map_equal<
    WasmOpcode,
    pair<WasmOpcode, InstructionStatisticsEntry>,
    equal_to<u32>,
    functional::hash<u32>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualV8DebuggerScript =
    __unordered_map_equal<String16, pair<String16, shared_ptr<V8DebuggerScript>>, equal_to<String16>, HashString16>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualScript =
    __unordered_map_equal<String16, pair<String16, UniquePtrScript>, equal_to<String16>, HashString16>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualValueUniquePtr =
    __unordered_map_equal<String16, PairString16ConstValue, equal_to<String16>, HashString16>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32UnorderedSet =
    __unordered_map_equal<String16, pair<String16, UnorderedSetI32EqualTo>, equal_to<String16>, HashString16>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32VectorString16 =
    __unordered_map_equal<String16, PairString16ConstI32, equal_to<String16>, HashString16>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32Pair =
    __unordered_map_equal<String16, pair<String16, VectorI32PairI32>, equal_to<String16>, HashString16>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualPropertyPreview =
    __unordered_map_equal<String16, pair<String16, *mut PropertyPreview>, equal_to<String16>, HashString16>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualStackFrame = __unordered_map_equal<
    CachedStackFrameKey,
    pair<CachedStackFrameKey, weak_ptr<StackFrame>>,
    CachedStackFrameKeyEqual,
    CachedStackFrameKeyHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32V8DebuggerAgentImpl = __unordered_map_equal<
    *mut V8DebuggerAgentImpl,
    pair<*mut V8DebuggerAgentImpl, i32>,
    equal_to<*mut V8DebuggerAgentImpl>,
    HashPtr<*mut V8DebuggerAgentImpl>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32V8RuntimeAgentImpl = __unordered_map_equal<
    *mut V8RuntimeAgentImpl,
    pair<*mut V8RuntimeAgentImpl, i32>,
    equal_to<*mut V8RuntimeAgentImpl>,
    HashPtr<*mut V8RuntimeAgentImpl>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualAsyncStackTraceVoid = __unordered_map_equal<
    *mut rt::c_void,
    pair<*mut rt::c_void, weak_ptr<AsyncStackTrace>>,
    equal_to<*mut rt::c_void>,
    HashPtr<*mut rt::c_void>,
>;

pub type UnorderedMapEqualUsizeVoid_2 = __unordered_map_equal<
    *mut rt::c_void,
    pair<*mut rt::c_void, usize>,
    equal_to<*mut rt::c_void>,
    HashPtr<*mut rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualSerializerReference = __unordered_map_equal<
    *mut rt::c_void,
    pair<*mut rt::c_void, SerializerReference>,
    equal_to<*mut rt::c_void>,
    HashPtr<*mut rt::c_void>,
>;

pub type UnorderedMapEqualVoidVoid = __unordered_map_equal<
    *mut rt::c_void,
    pair<*mut rt::c_void, *mut rt::c_void>,
    equal_to<*mut rt::c_void>,
    HashPtr<*mut rt::c_void>,
>;

impl<_Key: Copy, T: Copy, _Pred: Copy, _Hash: Copy> __unordered_map_equal<_Key, pair<_Key, T>, _Pred, _Hash> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_value(__p: _Pred) -> Self { Self { _empty: 0, _of: PhantomData } }
}

#[cfg(feature = "v8")]
impl<T: Copy> __unordered_map_equal<TaggedHeapObject, pair<TaggedHeapObject, T>, KeyEqualSafe, ObjectHasher> {
    #[inline]
    pub unsafe fn call(self, __x: pair<TaggedHeapObject, T>, __y: pair<TaggedHeapObject, T>) -> bool {
        KeyEqualSafe { _empty: 0 }
            .call(TaggedObject::from_tagged_impl(__x.first.base), TaggedObject::from_tagged_impl(__y.first.base))
    }

    #[inline]
    pub unsafe fn call_value(self, __x: pair<TaggedHeapObject, T>, __y: TaggedHeapObject) -> bool {
        KeyEqualSafe { _empty: 0 }
            .call(TaggedObject::from_tagged_impl(__x.first.base), TaggedObject::from_tagged_impl(__y.base))
    }
}

impl<T: Copy, U: Copy, V: Copy> small_map::Call<*const pair<*const T, U>, *const pair<*const T, U>>
    for __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, V>
where
    equal_to<*const T>: small_map::Call<*const T, *const T>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<*const T, U>, __y: *const pair<*const T, U>) -> bool {
        __unordered_map_equal::<*const T, pair<*const T, U>, equal_to<*const T>, V>::call_2(this, __x, __y)
    }
}

impl<T: Copy, U: Copy> small_map::Call<*const pair<i32, T>, *const pair<i32, T>>
    for __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, U>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<i32, T>, __y: *const pair<i32, T>) -> bool {
        __unordered_map_equal::<i32, pair<i32, T>, equal_to<i32>, U>::call_2(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualI8Isize as small_map::Call<*const pair<pair<isize, i8>, *mut Node>, *const pair<pair<isize, i8>, *mut Node>>: call(this: Self, __x: *const pair<pair<isize, i8>, *mut Node>, __y: *const pair<pair<isize, i8>, *mut Node>) -> bool = Self::call_2);
#[cfg(feature = "redline")]
rt::forward!(UnorderedMapEqualI8CharTraitsStringView as small_map::Call<*const pair<string_view, BindingInfo>, *const pair<string_view, BindingInfo>>: call(this: Self, __x: *const pair<string_view, BindingInfo>, __y: *const pair<string_view, BindingInfo>) -> bool = Self::call_2);

impl<T: Copy, U: Copy> small_map::Call<*const pair<u32, T>, *const pair<u32, T>>
    for __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, U>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<u32, T>, __y: *const pair<u32, T>) -> bool {
        __unordered_map_equal::<u32, pair<u32, T>, equal_to<u32>, U>::call_2(this, __x, __y)
    }
}

impl<T: Copy> small_map::Call<*const pair<usize, T>, *const pair<usize, T>>
    for __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<usize, T>, __y: *const pair<usize, T>) -> bool {
        __unordered_map_equal::<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>::call_2(this, __x, __y)
    }
}

impl<T: Copy, U: Copy, V: Copy> small_map::Call<*const pair<*mut T, U>, *const pair<*mut T, U>>
    for __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, V>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<*mut T, U>, __y: *const pair<*mut T, U>) -> bool {
        __unordered_map_equal::<*mut T, pair<*mut T, U>, equal_to<*mut T>, V>::call_2(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualStringUnorderedMap as small_map::Call<*const pair<InstanceType, UnorderedMapI32String>, *const pair<InstanceType, UnorderedMapI32String>>: call(this: Self, __x: *const pair<InstanceType, UnorderedMapI32String>, __y: *const pair<InstanceType, UnorderedMapI32String>) -> bool = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualEphemeronHashTable as small_map::Call<*const pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>, *const pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>>: call(this: Self, __x: *const pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>, __y: *const pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>) -> bool = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo as small_map::Call<*const pair<TaggedHeapObject, NativeContextTagInfo>, *const pair<TaggedHeapObject, NativeContextTagInfo>>: call(this: Self, __x: *const pair<TaggedHeapObject, NativeContextTagInfo>, __y: *const pair<TaggedHeapObject, NativeContextTagInfo>) -> bool = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualGapJumpRecordRecord as small_map::Call<*const pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>, *const pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>>: call(this: Self, __x: *const pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>, __y: *const pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>) -> bool = Self::call_2);

#[cfg(feature = "v8")]
impl<T: Copy> small_map::Call<*const pair<OpIndex, T>, *const pair<OpIndex, T>>
    for __unordered_map_equal<OpIndex, pair<OpIndex, T>, equal_to<OpIndex>, hash<OpIndex>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<OpIndex, T>, __y: *const pair<OpIndex, T>) -> bool {
        __unordered_map_equal::<OpIndex, pair<OpIndex, T>, equal_to<OpIndex>, hash<OpIndex>>::call_2(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualOpIndexSnapshotTableKey as small_map::Call<*const pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>, *const pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>>: call(this: Self, __x: *const pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>, __y: *const pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>) -> bool = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey as small_map::Call<*const pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>, *const pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>>: call(this: Self, __x: *const pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>, __y: *const pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>) -> bool = Self::call_2);

impl<T: Copy, U: Copy, V: Copy> small_map::Call<pair<*const T, U>, pair<*const T, U>>
    for __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, V>
where
    equal_to<*const T>: small_map::Call<*const T, *const T>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<*const T, U>, __y: pair<*const T, U>) -> bool {
        __unordered_map_equal::<*const T, pair<*const T, U>, equal_to<*const T>, V>::call(this, __x, __y)
    }
}

impl<T: Copy, U: Copy, V: Copy> small_map::Call<pair<*mut T, U>, pair<*mut T, U>>
    for __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, V>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<*mut T, U>, __y: pair<*mut T, U>) -> bool {
        __unordered_map_equal::<*mut T, pair<*mut T, U>, equal_to<*mut T>, V>::call(this, __x, __y)
    }
}

rt::forward!(UnorderedMapEqualI32I32 as small_map::Call<pair<i32, i32>, pair<i32, i32>>: call(this: Self, __x: pair<i32, i32>, __y: pair<i32, i32>) -> bool = Self::call);

impl<T: Copy> small_map::Call<pair<i32, unique_ptr<T, default_delete<T>>>, pair<i32, unique_ptr<T, default_delete<T>>>>
    for __unordered_map_equal<i32, pair<i32, unique_ptr<T, default_delete<T>>>, equal_to<i32>, functional::hash<i32>>
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __x: pair<i32, unique_ptr<T, default_delete<T>>>,
        __y: pair<i32, unique_ptr<T, default_delete<T>>>,
    ) -> bool {
        __unordered_map_equal::<i32, pair<i32, unique_ptr<T, default_delete<T>>>, equal_to<i32>, functional::hash<i32>>::call(this, __x, __y)
    }
}

rt::forward!(UnorderedMapEqualUsizeI32 as small_map::Call<pair<i32, usize>, pair<i32, usize>>: call(this: Self, __x: pair<i32, usize>, __y: pair<i32, usize>) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> small_map::Call<pair<i32, Handle<T>>, pair<i32, Handle<T>>>
    for __unordered_map_equal<i32, pair<i32, Handle<T>>, equal_to<i32>, functional::hash<i32>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<i32, Handle<T>>, __y: pair<i32, Handle<T>>) -> bool {
        __unordered_map_equal::<i32, pair<i32, Handle<T>>, equal_to<i32>, functional::hash<i32>>::call(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualScopeInfoTagged as small_map::Call<pair<i32, Tagged<ScopeInfo>>, pair<i32, Tagged<ScopeInfo>>>: call(this: Self, __x: pair<i32, Tagged<ScopeInfo>>, __y: pair<i32, Tagged<ScopeInfo>>) -> bool = Self::call);

impl<T: Copy, U: Copy> small_map::Call<pair<i32, *mut T>, pair<i32, *mut T>>
    for __unordered_map_equal<i32, pair<i32, *mut T>, equal_to<i32>, U>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<i32, *mut T>, __y: pair<i32, *mut T>) -> bool {
        __unordered_map_equal::<i32, pair<i32, *mut T>, equal_to<i32>, U>::call(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    small_map::Call<pair<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>
    for __unordered_map_equal<i32, pair<i32, SnapshotTableKey<T, U, V>>, equal_to<i32>, hash<i32>>
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __x: pair<i32, SnapshotTableKey<T, U, V>>,
        __y: pair<i32, SnapshotTableKey<T, U, V>>,
    ) -> bool {
        __unordered_map_equal::<i32, pair<i32, SnapshotTableKey<T, U, V>>, equal_to<i32>, hash<i32>>::call(
            this, __x, __y,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualNodeIsize as small_map::Call<pair<isize, *mut Node>, pair<isize, *mut Node>>: call(this: Self, __x: pair<isize, *mut Node>, __y: pair<isize, *mut Node>) -> bool = Self::call);

impl<T: Copy, U: Copy> small_map::Call<pair<pair<i32, T>, U>, pair<pair<i32, T>, U>>
    for __unordered_map_equal<pair<i32, T>, pair<pair<i32, T>, U>, equal_to<pair<i32, T>>, hash<pair<i32, T>>>
where
    equal_to<pair<i32, T>>: small_map::Call<pair<i32, T>, pair<i32, T>>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<pair<i32, T>, U>, __y: pair<pair<i32, T>, U>) -> bool {
        __unordered_map_equal::<pair<i32, T>, pair<pair<i32, T>, U>, equal_to<pair<i32, T>>, hash<pair<i32, T>>>::call(
            this, __x, __y,
        )
    }
}

impl<T: Copy, U: Copy> small_map::Call<pair<u32, T>, pair<u32, T>>
    for __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, U>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<u32, T>, __y: pair<u32, T>) -> bool {
        __unordered_map_equal::<u32, pair<u32, T>, equal_to<u32>, U>::call(this, __x, __y)
    }
}

impl<T: Copy, U: Copy> small_map::Call<pair<usize, T>, pair<usize, T>>
    for __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, U>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<usize, T>, __y: pair<usize, T>) -> bool {
        __unordered_map_equal::<usize, pair<usize, T>, equal_to<usize>, U>::call(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualU32JSDispatchHandle as small_map::Call<pair<JSDispatchHandle, u32>, pair<JSDispatchHandle, u32>>: call(this: Self, __x: pair<JSDispatchHandle, u32>, __y: pair<JSDispatchHandle, u32>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualPerIsolateThreadData as small_map::Call<pair<ThreadId, *mut PerIsolateThreadData>, pair<ThreadId, *mut PerIsolateThreadData>>: call(this: Self, __x: pair<ThreadId, *mut PerIsolateThreadData>, __y: pair<ThreadId, *mut PerIsolateThreadData>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualU32Builtin as small_map::Call<pair<i32, u32>, pair<i32, u32>>: call(this: Self, __x: pair<i32, u32>, __y: pair<i32, u32>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualCallProbability as small_map::Call<pair<Builtin, CallProbability>, pair<Builtin, CallProbability>>: call(this: Self, __x: pair<Builtin, CallProbability>, __y: pair<Builtin, CallProbability>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(UnorderedMapEqualI32ScriptType as small_map::Call<pair<ScriptType, i32>, pair<ScriptType, i32>>: call(this: Self, __x: pair<ScriptType, i32>, __y: pair<ScriptType, i32>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualHeapObjectTaggedMap as small_map::Call<pair<TaggedHeapObject, Tagged<Map>>, pair<TaggedHeapObject, Tagged<Map>>>: call(this: Self, __x: pair<TaggedHeapObject, Tagged<Map>>, __y: pair<TaggedHeapObject, Tagged<Map>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualMap as small_map::Call<pair<Tagged<Map>, JSObjectFieldStats>, pair<Tagged<Map>, JSObjectFieldStats>>: call(this: Self, __x: pair<Tagged<Map>, JSObjectFieldStats>, __y: pair<Tagged<Map>, JSObjectFieldStats>) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> small_map::Call<pair<OpIndex, T>, pair<OpIndex, T>>
    for __unordered_map_equal<OpIndex, pair<OpIndex, T>, equal_to<OpIndex>, hash<OpIndex>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<OpIndex, T>, __y: pair<OpIndex, T>) -> bool {
        __unordered_map_equal::<OpIndex, pair<OpIndex, T>, equal_to<OpIndex>, hash<OpIndex>>::call(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualBytecodeSequenceNode as small_map::Call<PairBytecodeConst, PairBytecodeConst>: call(this: Self, __x: PairBytecodeConst, __y: PairBytecodeConst) -> bool = Self::call);

impl<T: Copy> small_map::Call<*const pair<string, T>, *const pair<string, T>>
    for __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<string, T>, __y: *const pair<string, T>) -> bool {
        __unordered_map_equal::<string, pair<string, T>, equal_to<string>, HashBasicString>::call_3(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualI32ValueNode as small_map::Call<*const pair<TupleValueNode, *mut maglev_ir::Node>, *const pair<TupleValueNode, *mut maglev_ir::Node>>: call(this: Self, __x: *const pair<TupleValueNode, *mut maglev_ir::Node>, __y: *const pair<TupleValueNode, *mut maglev_ir::Node>) -> bool = Self::call_3);
#[cfg(feature = "shell")]
rt::forward!(UnorderedMapEqualModuleGlobal as small_map::Call<*const pair<Global<v8_script::Module>, string>, *const pair<Global<v8_script::Module>, string>>: call(this: Self, __x: *const pair<Global<v8_script::Module>, string>, __y: *const pair<Global<v8_script::Module>, string>) -> bool = Self::call_3);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualFunctionSig as small_map::Call<*const pair<FunctionSig, ModuleTypeIndex>, *const pair<FunctionSig, ModuleTypeIndex>>: call(this: Self, __x: *const pair<FunctionSig, ModuleTypeIndex>, __y: *const pair<FunctionSig, ModuleTypeIndex>) -> bool = Self::call_3);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualWasmWrapperHandleWeakPtrImportWrapperCacheKey as small_map::Call<*const pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>, *const pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>>: call(this: Self, __x: *const pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>, __y: *const pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>) -> bool = Self::call_3);

#[cfg(feature = "v8")]
impl<T: Copy> small_map::Call<*const pair<String16, T>, *const pair<String16, T>>
    for __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<String16, T>, __y: *const pair<String16, T>) -> bool {
        __unordered_map_equal::<String16, pair<String16, T>, equal_to<String16>, HashString16>::call_3(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualProfileNode as small_map::Call<*const pair<CodeEntryAndPosition, *mut ProfileNode>, *const pair<CodeEntryAndPosition, *mut ProfileNode>>: call(this: Self, __x: *const pair<CodeEntryAndPosition, *mut ProfileNode>, __y: *const pair<CodeEntryAndPosition, *mut ProfileNode>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualHeapObjectHandle as small_map::Call<pair<Handle<HeapObject>, usize>, pair<Handle<HeapObject>, usize>>: call(this: Self, __x: pair<Handle<HeapObject>, usize>, __y: pair<Handle<HeapObject>, usize>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualModuleHandle as small_map::Call<pair<Handle<Module>, *mut UnorderedStringSet>, pair<Handle<Module>, *mut UnorderedStringSet>>: call(this: Self, __x: pair<Handle<Module>, *mut UnorderedStringSet>, __y: pair<Handle<Module>, *mut UnorderedStringSet>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualString as small_map::Call<pair<Handle<String>, Handle<Object>>, pair<Handle<String>, Handle<Object>>>: call(this: Self, __x: pair<Handle<String>, Handle<Object>>, __y: pair<Handle<String>, Handle<Object>>) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> small_map::Call<pair<TaggedHeapObject, T>, pair<TaggedHeapObject, T>>
    for __unordered_map_equal<TaggedHeapObject, pair<TaggedHeapObject, T>, KeyEqualSafe, ObjectHasher>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<TaggedHeapObject, T>, __y: pair<TaggedHeapObject, T>) -> bool {
        __unordered_map_equal::<TaggedHeapObject, pair<TaggedHeapObject, T>, KeyEqualSafe, ObjectHasher>::call(
            this, __x, __y,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualProcessedFeedback as small_map::Call<*const pair<FeedbackSource, *const ProcessedFeedback>, *const pair<FeedbackSource, *const ProcessedFeedback>>: call(this: Self, __x: *const pair<FeedbackSource, *const ProcessedFeedback>, __y: *const pair<FeedbackSource, *const ProcessedFeedback>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualPropertyAccessInfo as small_map::Call<*const pair<PropertyAccessTarget, PropertyAccessInfo>, *const pair<PropertyAccessTarget, PropertyAccessInfo>>: call(this: Self, __x: *const pair<PropertyAccessTarget, PropertyAccessInfo>, __y: *const pair<PropertyAccessTarget, PropertyAccessInfo>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualStackFrame as small_map::Call<*const pair<CachedStackFrameKey, weak_ptr<StackFrame>>, *const pair<CachedStackFrameKey, weak_ptr<StackFrame>>>: call(this: Self, __x: *const pair<CachedStackFrameKey, weak_ptr<StackFrame>>, __y: *const pair<CachedStackFrameKey, weak_ptr<StackFrame>>) -> bool = Self::call);

impl<_Key: Copy, T: Copy, _Hash: Copy> CallWithValue<_Key, T>
    for __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, _Hash>
where
    equal_to<_Key>: small_map::Call<_Key, _Key>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<_Key, T>, __y: _Key) -> bool {
        __unordered_map_equal::<_Key, pair<_Key, T>, equal_to<_Key>, _Hash>::call_value_3(this, __x, __y)
    }
}

impl<T: Copy, U: Copy, V: Copy> small_map::Call<pair<*const T, U>, *const T>
    for __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, V>
where
    equal_to<*const T>: small_map::Call<*const T, *const T>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<*const T, U>, __y: *const T) -> bool {
        __unordered_map_equal::<*const T, pair<*const T, U>, equal_to<*const T>, V>::call_value(this, __x, __y)
    }
}

impl<T: Copy, U: Copy, V: Copy> small_map::Call<pair<*mut T, U>, *mut T>
    for __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, V>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<*mut T, U>, __y: *mut T) -> bool {
        __unordered_map_equal::<*mut T, pair<*mut T, U>, equal_to<*mut T>, V>::call_value(this, __x, __y)
    }
}

impl<T: Copy, U: Copy> small_map::Call<pair<i32, T>, i32>
    for __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, U>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<i32, T>, __y: i32) -> bool {
        __unordered_map_equal::<i32, pair<i32, T>, equal_to<i32>, U>::call_value(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualNodeIsize as small_map::Call<pair<isize, *mut Node>, isize>: call(this: Self, __x: pair<isize, *mut Node>, __y: isize) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualI8I32 as small_map::Call<pair<pair<i32, i8>, *mut Node>, pair<i32, i8>>: call(this: Self, __x: pair<pair<i32, i8>, *mut Node>, __y: pair<i32, i8>) -> bool = Self::call_value);
rt::forward!(UnorderedMapEqualI32I32Pair as small_map::Call<pair<pair<i32, i32>, i32>, pair<i32, i32>>: call(this: Self, __x: pair<pair<i32, i32>, i32>, __y: pair<i32, i32>) -> bool = Self::call_value);

impl<T: Copy, U: Copy> small_map::Call<pair<u32, T>, u32>
    for __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, U>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<u32, T>, __y: u32) -> bool {
        __unordered_map_equal::<u32, pair<u32, T>, equal_to<u32>, U>::call_value(this, __x, __y)
    }
}

impl<T: Copy, U: Copy> small_map::Call<pair<usize, T>, usize>
    for __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, U>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<usize, T>, __y: usize) -> bool {
        __unordered_map_equal::<usize, pair<usize, T>, equal_to<usize>, U>::call_value(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualU32JSDispatchHandle as small_map::Call<pair<JSDispatchHandle, u32>, JSDispatchHandle>: call(this: Self, __x: pair<JSDispatchHandle, u32>, __y: JSDispatchHandle) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualPerIsolateThreadData as small_map::Call<pair<ThreadId, *mut PerIsolateThreadData>, ThreadId>: call(this: Self, __x: pair<ThreadId, *mut PerIsolateThreadData>, __y: ThreadId) -> bool = Self::call_value);
#[cfg(feature = "unittests")]
rt::forward!(UnorderedMapEqualI32ScriptType as small_map::Call<pair<ScriptType, i32>, ScriptType>: call(this: Self, __x: pair<ScriptType, i32>, __y: ScriptType) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualHeapObjectTaggedMap as small_map::Call<pair<TaggedHeapObject, Tagged<Map>>, TaggedHeapObject>: call(this: Self, __x: pair<TaggedHeapObject, Tagged<Map>>, __y: TaggedHeapObject) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualMap as small_map::Call<pair<Tagged<Map>, JSObjectFieldStats>, Tagged<Map>>: call(this: Self, __x: pair<Tagged<Map>, JSObjectFieldStats>, __y: Tagged<Map>) -> bool = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> small_map::Call<pair<OpIndex, T>, OpIndex>
    for __unordered_map_equal<OpIndex, pair<OpIndex, T>, equal_to<OpIndex>, hash<OpIndex>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<OpIndex, T>, __y: OpIndex) -> bool {
        __unordered_map_equal::<OpIndex, pair<OpIndex, T>, equal_to<OpIndex>, hash<OpIndex>>::call_value(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualBytecodeSequenceNode as small_map::Call<PairBytecodeConst, Bytecode>: call(this: Self, __x: PairBytecodeConst, __y: Bytecode) -> bool = Self::call_value);

impl<T: Copy> small_map::Call<*const pair<string, T>, *const string>
    for __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<string, T>, __y: *const string) -> bool {
        __unordered_map_equal::<string, pair<string, T>, equal_to<string>, HashBasicString>::call_value_2(
            this, __x, __y,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualI32ValueNode as small_map::Call<*const pair<TupleValueNode, *mut maglev_ir::Node>, *const TupleValueNode>: call(this: Self, __x: *const pair<TupleValueNode, *mut maglev_ir::Node>, __y: *const TupleValueNode) -> bool = Self::call_value_2);

#[cfg(feature = "torque_base")]
impl<T: Copy> small_map::Call<*const pair<TypeVector, T>, *const TypeVector>
    for __unordered_map_equal<TypeVector, pair<TypeVector, T>, equal_to<TypeVector>, hash<TypeVector>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<TypeVector, T>, __y: *const TypeVector) -> bool {
        __unordered_map_equal::<TypeVector, pair<TypeVector, T>, equal_to<TypeVector>, hash<TypeVector>>::call_value_2(
            this, __x, __y,
        )
    }
}

#[cfg(feature = "shell")]
rt::forward!(UnorderedMapEqualModuleGlobal as small_map::Call<*const pair<Global<v8_script::Module>, string>, *const Global<v8_script::Module>>: call(this: Self, __x: *const pair<Global<v8_script::Module>, string>, __y: *const Global<v8_script::Module>) -> bool = Self::call_value_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualFunctionSig as small_map::Call<*const pair<FunctionSig, ModuleTypeIndex>, *const FunctionSig>: call(this: Self, __x: *const pair<FunctionSig, ModuleTypeIndex>, __y: *const FunctionSig) -> bool = Self::call_value_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualWasmWrapperHandleWeakPtrImportWrapperCacheKey as small_map::Call<*const pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>, *const ImportWrapperCacheKey>: call(this: Self, __x: *const pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>, __y: *const ImportWrapperCacheKey) -> bool = Self::call_value_2);

#[cfg(feature = "v8")]
impl<T: Copy> small_map::Call<*const pair<String16, T>, *const String16>
    for __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<String16, T>, __y: *const String16) -> bool {
        __unordered_map_equal::<String16, pair<String16, T>, equal_to<String16>, HashString16>::call_value_2(
            this, __x, __y,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualProfileNode as CallWithValue<CodeEntryAndPosition, *mut ProfileNode>: call(this: Self, __x: *const pair<CodeEntryAndPosition, *mut ProfileNode>, __y: CodeEntryAndPosition) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualHeapObjectHandle as small_map::Call<pair<Handle<HeapObject>, usize>, Handle<HeapObject>>: call(this: Self, __x: pair<Handle<HeapObject>, usize>, __y: Handle<HeapObject>) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualModuleHandle as small_map::Call<pair<Handle<Module>, *mut UnorderedStringSet>, Handle<Module>>: call(this: Self, __x: pair<Handle<Module>, *mut UnorderedStringSet>, __y: Handle<Module>) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualString as small_map::Call<pair<Handle<String>, Handle<Object>>, Handle<String>>: call(this: Self, __x: pair<Handle<String>, Handle<Object>>, __y: Handle<String>) -> bool = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> small_map::Call<pair<TaggedHeapObject, T>, TaggedHeapObject>
    for __unordered_map_equal<TaggedHeapObject, pair<TaggedHeapObject, T>, KeyEqualSafe, ObjectHasher>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<TaggedHeapObject, T>, __y: TaggedHeapObject) -> bool {
        __unordered_map_equal::<TaggedHeapObject, pair<TaggedHeapObject, T>, KeyEqualSafe, ObjectHasher>::call_value(
            this, __x, __y,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualProcessedFeedback as CallWithValue<FeedbackSource, *const ProcessedFeedback>: call(this: Self, __x: *const pair<FeedbackSource, *const ProcessedFeedback>, __y: FeedbackSource) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualPropertyAccessInfo as small_map::Call<*const pair<PropertyAccessTarget, PropertyAccessInfo>, *const PropertyAccessTarget>: call(this: Self, __x: *const pair<PropertyAccessTarget, PropertyAccessInfo>, __y: *const PropertyAccessTarget) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualStackFrame as CallWithValue<CachedStackFrameKey, weak_ptr<StackFrame>>: call(this: Self, __x: *const pair<CachedStackFrameKey, weak_ptr<StackFrame>>, __y: CachedStackFrameKey) -> bool = Self::call_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator<_HashIterator> {
    pub __i: _HashIterator,
}

impl<T: Copy, U: Copy> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: __hash_iterator::new() } }

    #[inline]
    pub unsafe fn from___hash_value_type(
        __i: __hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    ) -> Self {
        Self { __i }
    }

    #[inline]
    pub unsafe fn deref(self) -> *mut pair<T, U> { self.__i.deref() }

    #[inline]
    pub unsafe fn arrow(self) -> *mut pair<T, U> { pointer_traits::<*mut pair<T, U>>::pointer_to(self.__i.deref()) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        __hash_iterator::inc(&raw mut (*this).__i);
        this
    }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::inc(this);
        t
    }
}

#[inline]
pub unsafe fn eq<T: Copy, U: Copy>(
    __x: __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    __y: __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
) -> bool {
    hash_table::eq(__x.__i, __y.__i)
}

impl<T: Copy, U: Copy> New
    for __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn new() -> Self {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>::new()
    }
}

impl<T: Copy, U: Copy> utility::New<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>
    for __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn new(__i: __hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>) -> Self {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>::from___hash_value_type(__i)
    }
}

impl<T: Copy, U: Copy> Inc_2
    for __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>::inc(this)
    }
}

impl<T: Copy, U: Copy> EqString<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>
    for __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq::<T, U>(__x, __y) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator<_HashIterator> {
    pub __i: _HashIterator,
}

impl<T: Copy, U: Copy>
    __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>
{
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: __hash_const_iterator::new() } }

    #[inline]
    pub unsafe fn from___hash_value_type(
        __i: __hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    ) -> Self {
        Self { __i }
    }

    #[inline]
    pub unsafe fn from___hash_value_type_hash_iterator(
        __i: __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    ) -> Self {
        Self { __i: __hash_const_iterator::from___hash_node(__i.__i) }
    }

    #[inline]
    pub unsafe fn deref(self) -> *const pair<T, U> { self.__i.deref() }

    #[inline]
    pub unsafe fn arrow(self) -> *const pair<T, U> { pointer_traits::<*const pair<T, U>>::pointer_to(self.__i.deref()) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator::inc(&raw mut (*this).__i);
        this
    }
}

#[inline]
pub unsafe fn eq_hash_const_iterator<T: Copy, U: Copy>(
    __x: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    __y: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
) -> bool {
    hash_table::eq_hash_const_iterator(__x.__i, __y.__i)
}

impl<T: Copy, U: Copy> v8_maybe::New
    for __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn new() -> Self {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>::new()
    }
}

impl<T: Copy, U: Copy> Inc
    for __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>::inc(
            this,
        )
    }
}

impl<T: Copy, U: Copy> EqString<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>
    for __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_hash_const_iterator::<T, U>(__x, __y) }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedMapPairZoneAllocator<_Key, _Tp, _Hash, _Pred = equal_to<_Key>> {
    pub __table: HashTableZoneAllocator<
        __hash_value_type<_Key, _Tp>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
        pair<_Key, _Tp>,
    >,
    pub _of: PhantomData<(_Key, _Tp, _Hash, _Pred)>,
}

#[cfg(feature = "v8")]
pub type UnorderedMapSimd128ReplaceLaneOp = UnorderedMapPairZoneAllocator<
    *const LoadOp,
    *const Simd128ReplaceLaneOp,
    hash<*const LoadOp>,
    equal_to<*const LoadOp>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapOpIndexSimd128ReplaceLaneOp = UnorderedMapPairZoneAllocator<
    *const Simd128ReplaceLaneOp,
    OpIndex,
    hash<*const Simd128ReplaceLaneOp>,
    equal_to<*const Simd128ReplaceLaneOp>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map<_Key, _Tp, _Hash, _Pred> {
    pub __table: __hash_table<
        __hash_value_type<_Key, _Tp>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
        pair<_Key, _Tp>,
    >,
    pub _of: PhantomData<(_Key, _Tp, _Hash, _Pred)>,
}

#[cfg(feature = "v8")]
pub type UnorderedMapBasicBlockBasicBlock =
    unordered_map<*const BasicBlock, *const BasicBlock, HashPtr<*const BasicBlock>, equal_to<*const BasicBlock>>;

#[cfg(feature = "v8")]
pub type UnorderedMapNodeBase = unordered_map<
    *const BasicBlock,
    vector<*const NodeBase, allocator<*const NodeBase>>,
    HashPtr<*const BasicBlock>,
    equal_to<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapGeneratorSplitEdge = unordered_map<
    *const BasicBlock,
    vector<GeneratorSplitEdge, allocator<GeneratorSplitEdge>>,
    HashPtr<*const BasicBlock>,
    equal_to<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapBlock =
    UnorderedMapPairZoneAllocator<*const BasicBlock, *mut Block, hash<*const BasicBlock>, equal_to<*const BasicBlock>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32DeoptFrame =
    unordered_map<*const DeoptFrame, i32, HashPtr<*const DeoptFrame>, equal_to<*const DeoptFrame>>;

#[cfg(feature = "v8")]
pub type UnorderedMapBasicBlockNodeBase =
    unordered_map<*const NodeBase, *const BasicBlock, HashPtr<*const NodeBase>, equal_to<*const NodeBase>>;

#[cfg(feature = "v8")]
pub type UnorderedMapOpIndexNodeBase =
    UnorderedMapPairZoneAllocator<*const NodeBase, OpIndex, hash<*const NodeBase>, equal_to<*const NodeBase>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32VirtualObject =
    unordered_map<*const VirtualObject, i32, HashPtr<*const VirtualObject>, equal_to<*const VirtualObject>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapInstanceTypeTree =
    unordered_map<*const ClassType, *mut InstanceTypeTree, HashPtr<*const ClassType>, equal_to<*const ClassType>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapUsizeDeclarable =
    unordered_map<*const Declarable, usize, HashPtr<*const Declarable>, equal_to<*const Declarable>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapIdentifier =
    unordered_map<*const Expression, *const Identifier, HashPtr<*const Expression>, equal_to<*const Expression>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapSourcePosition =
    unordered_map<*const Field, SetSourcePosition, HashPtr<*const Field>, equal_to<*const Field>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapUsizeField = unordered_map<*const Field, usize, HashPtr<*const Field>, equal_to<*const Field>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapUsizeValue = unordered_map<*const Value, usize, HashPtr<*const Value>, equal_to<*const Value>>;

#[cfg(feature = "v8")]
pub type UnorderedMapDebugSideTable = unordered_map<
    *const WasmCode,
    unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
    HashPtr<*const WasmCode>,
    equal_to<*const WasmCode>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapU8 =
    unordered_map<*const WasmCode, UniqueArray<u8>, HashPtr<*const WasmCode>, equal_to<*const WasmCode>>;

pub type UnorderedMapVoidPtr =
    unordered_map<*const rt::c_void, *mut *const rt::c_void, HashPtr<*const rt::c_void>, equal_to<*const rt::c_void>>;

#[cfg(feature = "v8")]
pub type UnorderedMapBackingStore =
    unordered_map<*const rt::c_void, weak_ptr<BackingStore>, HashPtr<*const rt::c_void>, equal_to<*const rt::c_void>>;

pub type UnorderedMapUsizeVoid =
    unordered_map<*const rt::c_void, usize, HashPtr<*const rt::c_void>, equal_to<*const rt::c_void>>;

#[cfg(feature = "v8")]
pub type UnorderedMapPageMemoryRegion = unordered_map<
    *mut PageMemoryRegion,
    unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>,
    HashPtr<*mut PageMemoryRegion>,
    equal_to<*mut PageMemoryRegion>,
>;

pub type UnorderedMapI32I32 = unordered_map<i32, i32, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32Map = unordered_map<i32, MapV8InspectorSessionImpl, functional::hash<i32>, equal_to<i32>>;

pub type UnorderedMapBuiltin = unordered_map<i32, SetI32Allocator, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapWasmWrapperHandleSharedPtr =
    unordered_map<i32, shared_ptr<WasmWrapperHandle>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapInjectedScript =
    unordered_map<i32, shared_ptr<InjectedScript>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapInspectedContext =
    unordered_map<i32, shared_ptr<InspectedContext>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32UnorderedMapUniquePtr = unordered_map<
    i32,
    unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>,
    functional::hash<i32>,
    equal_to<i32>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapV8ConsoleMessageStorage = unordered_map<
    i32,
    unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>,
    functional::hash<i32>,
    equal_to<i32>,
>;

pub type UnorderedMapI32VectorI32 =
    unordered_map<i32, vector<i32, allocator<i32>>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapProfileStackTrace = unordered_map<i32, ProfileStackTrace, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapSampler =
    unordered_map<i32, vector<*mut Sampler, allocator<*mut Sampler>>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapAsyncStackTraceI32 =
    unordered_map<i32, weak_ptr<AsyncStackTrace>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapV8DebuggerBarrier =
    unordered_map<i32, weak_ptr<V8DebuggerBarrier>, functional::hash<i32>, equal_to<i32>>;

pub type UnorderedMapUsizeI32 = unordered_map<i32, usize, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapValueGlobal = unordered_map<i32, Global<v8_value::Value>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapOpIndexDoublyThreadedList =
    UnorderedMapPairZoneAllocator<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>, hash<i32>>;

pub type UnorderedMapI32SmallVector = unordered_map<i32, SmallVector<i32, 32>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapScriptData = unordered_map<i32, AllocationTrackerScriptData, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapObjectI32 = unordered_map<i32, Handle<Object>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapScopeInfoHandle = unordered_map<i32, Handle<ScopeInfo>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapScopeInfoTagged = unordered_map<i32, Tagged<ScopeInfo>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapValueNode =
    UnorderedMapPairZoneAllocator<i32, SnapshotTableKey<*const ValueNode, NoKeyData>, hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapString16 = unordered_map<i32, String16, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapV8DebuggerId = unordered_map<i32, V8DebuggerId, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapNodeIsize = UnorderedMapPairZoneAllocator<isize, *mut Node, hash<isize>, equal_to<isize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapNodeI32 =
    UnorderedMapPairZoneAllocator<pair<i32, i8>, *mut Node, hash<pair<i32, i8>>, equal_to<pair<i32, i8>>>;

pub type UnorderedMapI32I32Pair = unordered_map<pair<i32, i32>, i32, hash<pair<i32, i32>>, equal_to<pair<i32, i32>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapNodeIsizePair =
    UnorderedMapPairZoneAllocator<pair<isize, i8>, *mut Node, hash<pair<isize, i8>>, equal_to<pair<isize, i8>>>;

pub type UnorderedMapBoolString = unordered_map<string, bool, HashBasicString, equal_to<string>>;

pub type UnorderedMapF64 = unordered_map<string, f64, HashBasicString, equal_to<string>>;

pub type UnorderedMapI32String = unordered_map<string, i32, HashBasicString, equal_to<string>>;

#[cfg(feature = "redline")]
pub type UnorderedMapAction = unordered_map<string, Action, HashBasicString, equal_to<string>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapLocalLabel =
    unordered_map<string, optional<*mut Binding<LocalLabel>>, HashBasicString, equal_to<string>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapLocalValue =
    unordered_map<string, optional<*mut Binding<LocalValue>>, HashBasicString, equal_to<string>>;

pub type UnorderedMapStringBasicStringString = unordered_map<string, string, HashBasicString, equal_to<string>>;

#[cfg(feature = "unittests")]
pub type UnorderedMapCrashKeyStoreEntry = unordered_map<
    string,
    unique_ptr<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>,
    HashBasicString,
    equal_to<string>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapFlag =
    unordered_map<string, vector<*mut Flag, allocator<*mut Flag>>, HashBasicString, equal_to<string>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapDeclarable =
    unordered_map<string, vector<*mut Declarable, allocator<*mut Declarable>>, HashBasicString, equal_to<string>>;

#[cfg(feature = "testing")]
pub type UnorderedMapTestSuite = unordered_map<string, *mut TestSuite, HashBasicString, equal_to<string>>;

pub type UnorderedMapUsizeString = unordered_map<string, usize, HashBasicString, equal_to<string>>;

#[cfg(feature = "shell")]
pub type CounterMap = unordered_map<string, *mut Counter, HashBasicString, equal_to<string>>;

#[cfg(feature = "builtins")]
pub type UnorderedMapProfileDataFromFileInternal =
    unordered_map<string, ProfileDataFromFileInternal, HashBasicString, equal_to<string>>;

#[cfg(feature = "v8")]
pub type UnorderedMapInstanceType = unordered_map<string, InstanceType, HashBasicString, equal_to<string>>;

#[cfg(feature = "unittests")]
pub type KeyCache = unordered_map<string, CachedKey, HashBasicString, equal_to<string>>;

#[cfg(feature = "redline")]
pub type UnorderedMapBindingInfo = unordered_map<string_view, BindingInfo, HashStringView, equal_to<string_view>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapType = unordered_map<TypeVector, *const Type, hash<TypeVector>, equal_to<TypeVector>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapCallable = unordered_map<TypeVector, *mut Callable, hash<TypeVector>, equal_to<TypeVector>>;

pub type UnorderedMapI32U32 = unordered_map<u32, i32, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapU32Vector = unordered_map<u32, vector<u32, allocator<u32>>, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapUsizeVectorU32 =
    unordered_map<u32, vector<usize, allocator<usize>>, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapU32U32 = unordered_map<u32, u32, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapUsizePtr = unordered_map<u32, *mut usize, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapBranchHint = unordered_map<u32, BranchHint, functional::hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapFixedUInt16Array = UnorderedMapPairZoneAllocator<u32, Handle<FixedUInt16Array>, hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapCharacterRange = UnorderedMapPairZoneAllocator<u32, *mut ZoneList<CharacterRange>, hash<u32>>;

#[cfg(feature = "v8")]
pub type BranchHintInfo = unordered_map<u32, BranchHintMap, functional::hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapFunctionTypeFeedback =
    unordered_map<u32, FunctionTypeFeedback, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapStr = unordered_map<usize, *const u8, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapU16 = unordered_map<usize, *const u16, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapStringBasicStringUsize = unordered_map<usize, string, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapI8 =
    unordered_map<usize, UniquePtrArray_2<[i8; 0], *mut i8>, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapUsizeVectorUsize =
    unordered_map<usize, vector<usize, allocator<usize>>, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapAsyncStackTraceUsize =
    unordered_map<usize, weak_ptr<AsyncStackTrace>, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "testing")]
pub type UnorderedMapCallReaction = unordered_map<usize, CallReaction, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapU32Usize = unordered_map<usize, u32, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapU32ContextHash = unordered_map<usize, u32, ContextHash, equal_to<usize>>;

pub type UnorderedMapUsizeUsize = unordered_map<usize, usize, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapContext = unordered_map<usize, Global<Context>, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapCancelable = unordered_map<usize, *mut Cancelable, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapVoidUsize = unordered_map<usize, *mut rt::c_void, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "shell")]
pub type UnorderedMapDelayedTaskRunner =
    unordered_map<*mut TaskRunner, weak_ptr<DelayedTaskRunner>, HashPtr<*mut TaskRunner>, equal_to<*mut TaskRunner>>;

#[cfg(feature = "v8")]
pub type UnorderedMapU32JSDispatchHandle =
    unordered_map<JSDispatchHandle, u32, HashStrongAlias, equal_to<JSDispatchHandle>>;

#[cfg(feature = "v8")]
pub type UnorderedMapPerIsolateThreadData =
    unordered_map<ThreadId, *mut PerIsolateThreadData, ThreadDataTableHasher, equal_to<ThreadId>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHeapObject = unordered_map<
    *mut BasePage,
    unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>,
    HashBasePage,
    equal_to<*mut BasePage>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32UnorderedMap =
    unordered_map<Builtin, UnorderedMapBuiltin, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapCallProbabilities =
    unordered_map<Builtin, CallProbabilities, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapU32Builtin = unordered_map<Builtin, u32, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type CallProbabilities = unordered_map<Builtin, CallProbability, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type BuiltinClusterMap = unordered_map<Builtin, *mut Cluster, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapUsizeHeapObject =
    unordered_map<Handle<HeapObject>, usize, HandleHash<HeapObject>, HandleEqualTo<HeapObject>>;

#[cfg(feature = "v8")]
pub type UnorderedMapUnorderedStringSet =
    UnorderedMapPairZoneAllocator<Handle<Module>, *mut UnorderedStringSet, ModuleHandleHash, ModuleHandleEqual>;

#[cfg(feature = "v8")]
pub type UnorderedMapObjectString =
    UnorderedMapPairZoneAllocator<Handle<String>, Handle<Object>, StringHandleHash, StringHandleEqual>;

#[cfg(feature = "v8")]
pub type UnorderedMapStringUnorderedMap =
    unordered_map<InstanceType, UnorderedMapI32String, functional::hash<InstanceType>, equal_to<u16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapIsolateInfo = unordered_map<
    *mut Isolate,
    unique_ptr<IsolateInfo, default_delete<IsolateInfo>>,
    HashPtr<*mut Isolate>,
    equal_to<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapWasmGCForegroundTask =
    unordered_map<*mut Isolate, *mut WasmGCForegroundTask, HashPtr<*mut Isolate>, equal_to<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type UnorderedMapPerIsolateDebugData =
    unordered_map<*mut Isolate, PerIsolateDebugData, HashPtr<*mut Isolate>, equal_to<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type UnorderedMapUsizePair =
    unordered_map<*mut MemoryChunk, VectorUsizePairUsize, HashMemoryChunk_2, equal_to<*mut MemoryChunk>>;

#[cfg(feature = "v8")]
pub type UnorderedMapIsize = unordered_map<*mut MutablePage, isize, HashMutablePage, equal_to<*mut MutablePage>>;

#[cfg(feature = "v8")]
pub type UnorderedMapTypedSlots = unordered_map<
    *mut MutablePage,
    unique_ptr<TypedSlots, default_delete<TypedSlots>>,
    HashMutablePage,
    equal_to<*mut MutablePage>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapSamplingHeapProfilerSample = unordered_map<
    *mut SamplingHeapProfilerSample,
    unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>,
    HashPtr<*mut SamplingHeapProfilerSample>,
    equal_to<*mut SamplingHeapProfilerSample>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32Scope = unordered_map<*mut Scope, i32, HashPtr<*mut Scope>, equal_to<*mut Scope>>;

#[cfg(feature = "unittests")]
pub type UnorderedMapI32ScriptType = unordered_map<ScriptType, i32, functional::hash<ScriptType>, equal_to<ScriptType>>;

#[cfg(feature = "v8")]
pub type UnorderedMapModuleTypeIndex =
    UnorderedMapPairZoneAllocator<FunctionSig, ModuleTypeIndex, hash<FunctionSig>, equal_to<FunctionSig>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32FlatHashSet = unordered_map<
    Tagged<EphemeronHashTable>,
    FlatHashSetI32Allocator,
    ObjectHasher,
    equal_to<Tagged<EphemeronHashTable>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapMap = unordered_map<TaggedHeapObject, Tagged<Map>, ObjectHasher, equal_to<TaggedHeapObject>>;

#[cfg(feature = "v8")]
pub type UnorderedMapNativeContextTagInfo =
    unordered_map<TaggedHeapObject, NativeContextTagInfo, ObjectHasher, equal_to<TaggedHeapObject>>;

#[cfg(feature = "v8")]
pub type UnorderedMapJSObjectFieldStats =
    unordered_map<Tagged<Map>, JSObjectFieldStats, ObjectHasher, equal_to<Tagged<Map>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapBoolNode = UnorderedMapPairZoneAllocator<*mut Node, bool, hash<*mut Node>, equal_to<*mut Node>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32Node = UnorderedMapPairZoneAllocator<*mut Node, i32, hash<*mut Node>, equal_to<*mut Node>>;

#[cfg(feature = "v8")]
pub type UnorderedMapNodeVector =
    UnorderedMapPairZoneAllocator<*mut Node, NodeVector, hash<*mut Node>, equal_to<*mut Node>>;

#[cfg(feature = "v8")]
pub type UnorderedMapGapJumpRecordRecord =
    UnorderedMapPairZoneAllocator<RpoNumber, ZoneVector<GapJumpRecordRecord>, RpoNumberHash, equal_to<RpoNumber>>;

#[cfg(feature = "v8")]
pub type UnorderedMapPackNodeZoneVector =
    UnorderedMapPairZoneAllocator<OpIndex, ZoneVector<*mut PackNode>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapShufflePackNode =
    UnorderedMapPairZoneAllocator<OpIndex, ZoneVector<*mut ShufflePackNode>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapPackNode = UnorderedMapPairZoneAllocator<OpIndex, *mut PackNode, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapBaseData = UnorderedMapPairZoneAllocator<OpIndex, BaseData, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapValueType = UnorderedMapPairZoneAllocator<OpIndex, ValueType, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapOpIndexSnapshotTableKey = UnorderedMapPairZoneAllocator<
    WasmMemoryAddress,
    SnapshotTableKeyOpIndex_2,
    hash<WasmMemoryAddress>,
    equal_to<WasmMemoryAddress>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapInlinedAllocation = UnorderedMapPairZoneAllocator<
    *mut InlinedAllocation,
    *mut ZoneUnorderedSetInlinedAllocation,
    hash<*mut InlinedAllocation>,
    equal_to<*mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapVirtualObject =
    unordered_map<*mut ValueNode, *mut VirtualObject, HashPtr<*mut ValueNode>, equal_to<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type UnorderedMapBytecodeSequenceNode = unordered_map<
    Bytecode,
    unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>>,
    functional::hash<Bytecode>,
    equal_to<Bytecode>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapUsizeCallable =
    unordered_map<*mut Callable, usize, HashPtr<*mut Callable>, equal_to<*mut Callable>>;

#[cfg(feature = "v8")]
pub type UnorderedMapAsyncCompileJob = unordered_map<
    *mut AsyncCompileJob,
    unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>,
    HashPtr<*mut AsyncCompileJob>,
    equal_to<*mut AsyncCompileJob>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey = unordered_map<
    ImportWrapperCacheKey,
    weak_ptr<WasmWrapperHandle>,
    ImportWrapperCacheKeyHash,
    equal_to<ImportWrapperCacheKey>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapNativeModuleInfo = unordered_map<
    *mut NativeModule,
    unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>,
    HashPtr<*mut NativeModule>,
    equal_to<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapWeakScriptHandle = unordered_map<
    *mut NativeModule,
    vector<WeakScriptHandle, allocator<WeakScriptHandle>>,
    HashPtr<*mut NativeModule>,
    equal_to<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapWasmCode = unordered_map<
    *mut NativeModule,
    vector<*mut WasmCode, allocator<*mut WasmCode>>,
    HashPtr<*mut NativeModule>,
    equal_to<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapCodeToLogPerModule =
    unordered_map<*mut NativeModule, CodeToLogPerModule, HashPtr<*mut NativeModule>, equal_to<*mut NativeModule>>;

#[cfg(feature = "v8")]
pub type UnorderedMapWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey = unordered_map<
    StackEntryWrapperCacheKey,
    weak_ptr<WasmWrapperHandle>,
    StackEntryWrapperCacheKeyHash,
    equal_to<StackEntryWrapperCacheKey>,
>;

#[cfg(feature = "testing")]
pub type UnorderedMapInstructionStatisticsEntry =
    unordered_map<WasmOpcode, InstructionStatisticsEntry, functional::hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapV8DebuggerScript =
    unordered_map<String16, shared_ptr<V8DebuggerScript>, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapScript = unordered_map<String16, UniquePtrScript, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapValueUniquePtr = unordered_map<
    String16,
    unique_ptr<Protocol::Value, default_delete<Protocol::Value>>,
    HashString16,
    equal_to<String16>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32UnorderedSet =
    unordered_map<String16, UnorderedSetI32EqualTo, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32VectorString16 =
    unordered_map<String16, vector<i32, allocator<i32>>, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32Pair = unordered_map<String16, VectorI32PairI32, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapPropertyPreview = unordered_map<String16, *mut PropertyPreview, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapStackFrame =
    unordered_map<CachedStackFrameKey, weak_ptr<StackFrame>, CachedStackFrameKeyHash, CachedStackFrameKeyEqual>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32V8DebuggerAgentImpl =
    unordered_map<*mut V8DebuggerAgentImpl, i32, HashPtr<*mut V8DebuggerAgentImpl>, equal_to<*mut V8DebuggerAgentImpl>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32V8RuntimeAgentImpl =
    unordered_map<*mut V8RuntimeAgentImpl, i32, HashPtr<*mut V8RuntimeAgentImpl>, equal_to<*mut V8RuntimeAgentImpl>>;

#[cfg(feature = "v8")]
pub type UnorderedMapAsyncStackTraceVoid =
    unordered_map<*mut rt::c_void, weak_ptr<AsyncStackTrace>, HashPtr<*mut rt::c_void>, equal_to<*mut rt::c_void>>;

pub type UnorderedMapUsizeVoid_2 =
    unordered_map<*mut rt::c_void, usize, HashPtr<*mut rt::c_void>, equal_to<*mut rt::c_void>>;

#[cfg(feature = "v8")]
pub type UnorderedMapSerializerReference =
    unordered_map<*mut rt::c_void, SerializerReference, HashPtr<*mut rt::c_void>, equal_to<*mut rt::c_void>>;

pub type UnorderedMapVoidVoid =
    unordered_map<*mut rt::c_void, *mut rt::c_void, HashPtr<*mut rt::c_void>, equal_to<*mut rt::c_void>>;

impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Pred: Copy> unordered_map<_Key, _Tp, _Hash, _Pred> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table: __hash_table::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __hash_table::destroy_4(&raw mut (*this).__table); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::destroy_3(&raw mut (*this).__table);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table::size(&raw const (*this).__table) == 0 }

    #[inline]
    pub unsafe fn begin_mut(
        this: *mut Self,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>> {
        __hash_map_iterator::from___hash_value_type(__hash_table::begin_mut(&raw mut (*this).__table))
    }

    #[inline]
    pub unsafe fn end_mut(
        this: *mut Self,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>> {
        __hash_map_iterator::from___hash_value_type(__hash_table::end_mut(&raw mut (*this).__table))
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    {
        __hash_map_const_iterator::from___hash_value_type(__hash_table::begin(&raw const (*this).__table))
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    {
        __hash_map_const_iterator::from___hash_value_type(__hash_table::end(&raw const (*this).__table))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace<_Args0: Copy, _Args1: Copy, T: Copy>(
        this: *mut Self,
        __args: *mut _Key,
        __args_2: *mut T,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>:
            hashing::Call<_Key, ()> + hashing::Call<pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>:
            small_map::Call<pair<_Key, _Tp>, _Key> + small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
        *mut pair<_Key, _Tp>: ConstructAt<_Key, T, _Args0, _Args1>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_3::<_Args0, _Args1, T>(
            &raw mut (*this).__table, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
    {
        __hash_map_iterator::from___hash_value_type(__hash_table::erase(
            &raw mut (*this).__table,
            __hash_const_iterator::from___hash_node(__p.__i),
        ))
    }

    #[inline]
    pub unsafe fn find_mut_3(
        this: *mut Self,
        __k: *const _Key,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>: CallWithValue<_Key, _Tp>,
    {
        __hash_map_iterator::from___hash_value_type(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::find_mut_4(&raw mut (*this).__table, __k))
    }

    #[inline]
    pub unsafe fn find_mut_2(
        this: *mut Self,
        __k: *const _Key,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>: small_map::Call<pair<_Key, _Tp>, _Key>,
    {
        __hash_map_iterator::from___hash_value_type(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::find_mut::<_Key>(&raw mut (*this).__table, __k))
    }

    #[inline]
    pub unsafe fn find(
        this: *const Self,
        __k: *const _Key,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>: small_map::Call<pair<_Key, _Tp>, _Key>,
    {
        __hash_map_const_iterator::from___hash_value_type(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::find::<_Key>(&raw const (*this).__table, __k))
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const _Key) -> usize
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>: small_map::Call<pair<_Key, _Tp>, _Key>,
    {
        __hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::__count_unique::<_Key>(&raw const (*this).__table, __k)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>:
            hashing::Call<_Key, ()> + hashing::Call<pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>:
            small_map::Call<pair<_Key, _Tp>, _Key> + small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                (),
            >,
    {
        &raw mut (*__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_tuple_tuple_2::<tuple_1<*const _Key>, ()>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }

    pub unsafe fn index_move(this: *mut Self, __k: *mut _Key) -> *mut _Tp
    where
        __hash_table<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >: EmplaceUnique<tuple_1_2<*mut _Key>, tuple_0, _Key, _Tp, (), ()>,
    {
        &raw mut (*<__hash_table<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        > as EmplaceUnique<tuple_1_2<*mut _Key>, tuple_0, _Key, _Tp, (), ()>>::__emplace_unique(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_2::<_Key, _, tuple_1_2<*mut _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl<_Key: Copy, _Tp: Copy, _Hash: Copy> unordered_map<_Key, _Tp, _Hash, equal_to<_Key>> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __u: *mut Self) {
        __hash_table::construct_move(&raw mut (*this).__table, &raw mut (*__u).__table);
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) { __hash_table::destroy(&raw mut (*this).__table); }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::destroy_6(&raw mut (*this).__table);
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::destroy_7(&raw mut (*this).__table);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __u: *mut Self) -> *mut Self
    where
        __hash_table<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >: Clear,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: AssignMove,
    {
        __hash_table::assign_move(&raw mut (*this).__table, &raw mut (*__u).__table);
        this
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table::size(&raw const (*this).__table) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_move_2(
        this: *mut Self,
        __x: *mut pair<_Key, _Tp>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosure<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            allocator<pair<_Key, _Tp>>,
            pair<_Key, _Tp>,
            __hash_table<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                pair<_Key, _Tp>,
            >,
        >: TryKeyExtraction<*mut pair<_Key, _Tp>, __hash_value_type<_Key, _Tp>, pair<_Key, _Tp>, _Key>,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: hash_table::ConstructAt<
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                *mut pair<_Key, _Tp>,
                *mut allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
            >,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<*const pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<*const pair<_Key, _Tp>, *const pair<_Key, _Tp>>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_4::<pair<_Key, _Tp>, *mut pair<_Key, _Tp>, _Key>(
            &raw mut (*this).__table, __x
        ))
    }

    #[inline]
    pub unsafe fn insert_move(
        this: *mut Self,
        __x: *mut pair<_Key, _Tp>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hashing::Call<_Key, ()> + hashing::Call<pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<pair<_Key, _Tp>, _Key> + small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: hash_table::ConstructAt<
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
                *mut allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
            >,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_5::<pair<_Key, _Tp>, *mut pair<_Key, _Tp>, _Key>(
            &raw mut (*this).__table, __x
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_value_2(
        this: *mut Self,
        __x: *mut pair<_Key, _Tp>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hashing::Call<_Key, ()> + hashing::Call<pair<_Key, _Tp>, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_pair(&raw mut (*this).__table, __x))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_value(
        this: *mut Self,
        __x: *mut pair<_Key, _Tp>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hashing::Call<_Key, ()> + hashing::Call<pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<pair<_Key, _Tp>, _Key> + small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
        __hash_table<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >: ConstructNodeHash<*mut pair<_Key, _Tp>, __hash_value_type<_Key, _Tp>, pair<_Key, _Tp>, pair<_Key, _Tp>>,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: hash_table::ConstructAt<
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                *mut pair<_Key, _Tp>,
                *mut allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
            >,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_pair_2(&raw mut (*this).__table, __x))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_move_ref(
        this: *mut Self,
        __args: *mut _Key,
        __args_2: *mut _Tp,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hashing::Call<_Key, ()> + hashing::Call<*const pair<_Key, _Tp>, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
        __hash_table<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >: ConstructNodeHashWasmCode<_Key, _Tp, _Tp, *mut _Key, _Tp>,
        *mut pair<_Key, _Tp>: ConstructAt<_Key, *mut _Tp, *mut _Key, _Tp>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<*const pair<_Key, _Tp>, *const pair<_Key, _Tp>>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_ref(&raw mut (*this).__table, __args, __args_2))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_move<_Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: _Args0,
        __args_2: *mut _Args1,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_0: TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                _Key,
                _Tp,
                _Args0,
                _Args1,
                _Args0,
                *mut _Args1,
                _Key,
                pair<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>, bool>,
                HashTableEmplaceUniqueClosure_2<
                    __hash_value_type<_Key, _Tp>,
                    __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                    __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                    allocator<pair<_Key, _Tp>>,
                    _Args0,
                    _Args1,
                    __hash_table<
                        __hash_value_type<_Key, _Tp>,
                        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                        pair<_Key, _Tp>,
                    >,
                >,
            >,
        __hash_table<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >: ConstructNodeWasmCode<_Args0, _Args1, _Key, _Tp>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<*const pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<*const pair<_Key, _Tp>, *const pair<_Key, _Tp>>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_move::<_Args0, _Args1>(
            &raw mut (*this).__table, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn erase_value(this: *mut Self, __k: *const _Key) -> usize
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>: small_map::Call<pair<_Key, _Tp>, _Key>,
    {
        __hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__erase_unique::<_Key>(&raw mut (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn erase_value_2(this: *mut Self, __k: *const _Key) -> usize
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<_Key, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        __hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__erase_unique_2(&raw mut (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn erase_value_3(this: *mut Self, __k: *const _Key) -> usize
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<*const _Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<*const pair<_Key, _Tp>, *const _Key>,
    {
        __hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__erase_unique_3(&raw mut (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self)
    where
        __hash_table<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >: Clear,
    {
        <__hash_table<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        > as Clear>::clear(&raw mut (*this).__table);
    }

    #[inline]
    pub unsafe fn clear_2(this: *mut Self) { __hash_table::clear(&raw mut (*this).__table); }

    #[inline]
    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const _Key,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<*const _Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<*const pair<_Key, _Tp>, *const _Key>,
    {
        __hash_map_iterator::from___hash_value_type(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::find_mut_2::<_Key>(&raw mut (*this).__table, __k))
    }

    #[inline]
    pub unsafe fn find_3(
        this: *const Self,
        __k: *const _Key,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<*const _Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<*const pair<_Key, _Tp>, *const _Key>,
    {
        __hash_map_const_iterator::from___hash_value_type(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::find_3::<_Key>(&raw const (*this).__table, __k))
    }

    #[inline]
    pub unsafe fn find_4(
        this: *const Self,
        __k: *const _Key,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<*const _Key, ()>,
        equal_to<_Key>: small_map::Call<*const _Key, *const _Key>,
    {
        __hash_map_const_iterator::from___hash_value_type(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::find_4(&raw const (*this).__table, __k))
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const _Key) -> bool
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>: small_map::Call<pair<_Key, _Tp>, _Key>,
    {
        !eq_hash_const_iterator(Self::find(this, __k), Self::end(this))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_4(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            allocator<pair<_Key, _Tp>>,
            tuple_1<*const _Key>,
            tuple_0,
            __hash_table<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                pair<_Key, _Tp>,
            >,
        >: TryKeyExtractionPiecewiseConstructT<
                *const piecewise_construct_t,
                *mut tuple_1<*const _Key>,
                *mut tuple_0,
                _Key,
                _Tp,
                tuple_1<*const _Key>,
                tuple_0,
                (),
            >,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                (),
            >,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<*const pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<*const pair<_Key, _Tp>, *const pair<_Key, _Tp>>,
    {
        &raw mut (*__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_tuple::<tuple_1<*const _Key>, tuple_0, (), ()>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_3(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hashing::Call<_Key, ()> + hashing::Call<pair<_Key, _Tp>, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                (),
            >,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
    {
        &raw mut (*__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_tuple_tuple_5(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_2(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            allocator<pair<_Key, _Tp>>,
            tuple_1<*const _Key>,
            tuple_0,
            __hash_table<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                pair<_Key, _Tp>,
            >,
        >: TryKeyExtractionPiecewiseConstructT<
                *const piecewise_construct_t,
                *mut tuple_1<*const _Key>,
                *mut tuple_0,
                _Key,
                _Tp,
                tuple_1<*const _Key>,
                tuple_0,
                *const _Key,
            >,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                *const _Key,
            >,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<*const pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<*const pair<_Key, _Tp>, *const pair<_Key, _Tp>>,
    {
        &raw mut (*__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_tuple::<tuple_1<*const _Key>, tuple_0, *const _Key, *const _Key>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_5(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            allocator<pair<_Key, _Tp>>,
            tuple_1<*const _Key>,
            tuple_0,
            __hash_table<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                pair<_Key, _Tp>,
            >,
        >: TryKeyExtractionPiecewiseConstructT<
                *const piecewise_construct_t,
                *mut tuple_1<*const _Key>,
                *mut tuple_0,
                _Key,
                _Tp,
                tuple_1<*const _Key>,
                tuple_0,
                (),
            >,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                *const _Key,
            >,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<*const pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<*const pair<_Key, _Tp>, *const pair<_Key, _Tp>>,
    {
        &raw mut (*__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_tuple::<tuple_1<*const _Key>, tuple_0, (), *const _Key>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_move_2(this: *mut Self, __k: *mut _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hashing::Call<_Key, ()> + hashing::Call<pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<pair<_Key, _Tp>, _Key> + small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                (),
            >,
    {
        &raw mut (*__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_tuple_tuple_2::<tuple_1_2<*mut _Key>, ()>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_2::<_Key, _, tuple_1_2<*mut _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index(this: *mut Self, __k: *mut _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            allocator<pair<_Key, _Tp>>,
            tuple_1_2<*mut _Key>,
            tuple_0,
            __hash_table<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                pair<_Key, _Tp>,
            >,
        >: TryKeyExtractionPiecewiseConstructT<
                *const piecewise_construct_t,
                *mut tuple_1_2<*mut _Key>,
                *mut tuple_0,
                _Key,
                _Tp,
                tuple_1_2<*mut _Key>,
                tuple_0,
                *mut _Key,
            >,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                *mut _Key,
            >,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<*const pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>:
            small_map::Call<*const pair<_Key, _Tp>, *const pair<_Key, _Tp>>,
    {
        &raw mut (*__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_tuple::<tuple_1_2<*mut _Key>, tuple_0, *mut _Key, *mut _Key>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_2::<_Key, _, tuple_1_2<*mut _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }

    pub unsafe fn at_mut_2(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>: small_map::Call<pair<_Key, _Tp>, _Key>,
    {
        let i = Self::find_mut_2(this, __k);
        if eq(i, Self::end_mut(this)) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.arrow()).second
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Pred: Copy> UnorderedMapPairZoneAllocator<_Key, _Tp, _Hash, _Pred> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashTableZoneAllocator::destroy(&raw mut (*this).__table); }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) { HashTableZoneAllocator::destroy_2(&raw mut (*this).__table); }

    #[inline]
    pub unsafe fn begin_mut(
        this: *mut Self,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>> {
        __hash_map_iterator::from___hash_value_type(HashTableZoneAllocator::begin_mut(&raw mut (*this).__table))
    }

    #[inline]
    pub unsafe fn end_mut(
        this: *mut Self,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>> {
        __hash_map_iterator::from___hash_value_type(HashTableZoneAllocator::end_mut(&raw mut (*this).__table))
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    {
        __hash_map_const_iterator::from___hash_value_type(HashTableZoneAllocator::end(&raw const (*this).__table))
    }

    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __x: *mut pair<_Key, _Tp>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosure<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            ZoneAllocator<pair<_Key, _Tp>>,
            pair<_Key, _Tp>,
            HashTableZoneAllocator<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
                pair<_Key, _Tp>,
            >,
        >: TryKeyExtractionBlock<_Key, _Tp>,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: hashing::Call<*const pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>:
            small_map::Call<*const pair<_Key, _Tp>, *const pair<_Key, _Tp>>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_pair_2(&raw mut (*this).__table, __x))
    }

    #[inline]
    pub unsafe fn insert_pair_move(
        this: *mut Self,
        __x: *mut pair<_Key, _Tp>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>:
            hashing::Call<_Key, ()> + hashing::Call<pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>:
            small_map::Call<pair<_Key, _Tp>, _Key> + small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
        HashTableZoneAllocator<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >: ConstructNodeHashCompilationDependency<
                *mut pair<_Key, _Tp>,
                __hash_value_type<_Key, _Tp>,
                pair<_Key, _Tp>,
                pair<_Key, _Tp>,
            >,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: hash_table::ConstructAt<
                *mut ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
                *mut ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
            >,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_pair::<_Tp>(&raw mut (*this).__table, __x))
    }

    #[inline]
    pub unsafe fn insert_pair_move_2(
        this: *mut Self,
        __x: *mut pair<_Key, _Tp>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>:
            hashing::Call<*const _Key, ()> + hashing::Call<*const pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>:
            CallWithValue<_Key, _Tp> + small_map::Call<*const pair<_Key, _Tp>, *const pair<_Key, _Tp>>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::__emplace_unique_pair_3(&raw mut (*this).__table, __x))
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { HashTableZoneAllocator::clear(&raw mut (*this).__table); }

    #[inline]
    pub unsafe fn find_mut_3(
        this: *mut Self,
        __k: *const _Key,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: hashing::Call<*const _Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>:
            small_map::Call<*const pair<_Key, _Tp>, *const _Key>,
    {
        __hash_map_iterator::from___hash_value_type(HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::find_mut_3(&raw mut (*this).__table, __k))
    }

    pub unsafe fn construct(
        this: *mut Self,
        __n: usize,
        __hf: _Hash,
        __eql: _Pred,
        __a: ZoneAllocator<pair<_Key, _Tp>>,
    ) {
        (*this).__table = HashTableZoneAllocator::new(
            &__unordered_map_hasher::<_Key, pair<_Key, _Tp>, _Hash, _Pred>::from_value(__hf),
            &__unordered_map_equal::<_Key, pair<_Key, _Tp>, _Pred, _Hash>::from_value(__eql),
            &{ __a },
        );
        HashTableZoneAllocator::__rehash_unique(&raw mut (*this).__table, __n);
    }
}

impl<_Key: Copy, T: Copy, _Hash: Copy> unordered_map<_Key, unique_ptr<T, default_delete<T>>, _Hash, equal_to<_Key>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        __hash_table::<
            __hash_value_type<_Key, unique_ptr<T, default_delete<T>>>,
            __unordered_map_hasher<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, equal_to<_Key>, _Hash>,
            pair<_Key, unique_ptr<T, default_delete<T>>>,
        >::destroy_5(&raw mut (*this).__table);
    }

    #[inline]
    pub unsafe fn destroy_8(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __hash_table::<
            __hash_value_type<_Key, unique_ptr<T, default_delete<T>>>,
            __unordered_map_hasher<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, equal_to<_Key>, _Hash>,
            pair<_Key, unique_ptr<T, default_delete<T>>>,
        >::destroy_8(&raw mut (*this).__table);
    }
}

impl<_Tp: Copy> unordered_map<string, _Tp, HashBasicString, equal_to<string>> {
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        __hash_table::<
            __hash_value_type<string, _Tp>,
            __unordered_map_hasher<string, pair<string, _Tp>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, _Tp>, equal_to<string>, HashBasicString>,
            pair<string, _Tp>,
        >::destroy_2(&raw mut (*this).__table);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_string(
        this: *mut Self,
        __args: *const string,
        __args_2: *const _Tp,
    ) -> pair<
        __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<string, _Tp>, pair<string, _Tp>>>>,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<string, _Tp>, pair<string, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, _Tp>, pair<string, _Tp>>>>,
        >: rt::Destroy,
        *mut pair<string, _Tp>: ConstructAt<*const string, *const _Tp, *const string, *const _Tp>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<string, _Tp>, pair<string, _Tp>>>>,
            bool,
        >::from_pair(__hash_table::<
            __hash_value_type<string, _Tp>,
            __unordered_map_hasher<string, pair<string, _Tp>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, _Tp>, equal_to<string>, HashBasicString>,
            pair<string, _Tp>,
        >::__emplace_unique_string(&raw mut (*this).__table, __args, __args_2))
    }

    #[inline]
    pub unsafe fn find_mut_string(
        this: *mut Self,
        __k: *const string,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<string, _Tp>, pair<string, _Tp>>>> {
        __hash_map_iterator::from___hash_value_type(__hash_table::find_mut_string(&raw mut (*this).__table, __k))
    }
}

impl UnorderedMapStringBasicStringString {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        HashTableStringBasicStringString::destroy_string(&raw mut (*this).__table);
    }
}

#[cfg(feature = "torque_base")]
impl<_Tp: Copy> unordered_map<TypeVector, _Tp, hash<TypeVector>, equal_to<TypeVector>> {
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        __hash_table::<
            __hash_value_type<TypeVector, _Tp>,
            __unordered_map_hasher<TypeVector, pair<TypeVector, _Tp>, hash<TypeVector>, equal_to<TypeVector>>,
            __unordered_map_equal<TypeVector, pair<TypeVector, _Tp>, equal_to<TypeVector>, hash<TypeVector>>,
            pair<TypeVector, _Tp>,
        >::destroy_2(&raw mut (*this).__table);
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy> UnorderedMapPairZoneAllocator<_Key, _Tp, hash<_Key>, equal_to<_Key>> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { HashTableZoneAllocator::size(&raw const (*this).__table) == 0 }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    {
        __hash_map_const_iterator::from___hash_value_type(HashTableZoneAllocator::begin(&raw const (*this).__table))
    }

    #[inline]
    pub unsafe fn emplace<_Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: _Args0,
        __args_2: *mut _Tp,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureClosureWithArg1<
                _Key,
                _Tp,
                hash<_Key>,
                equal_to<_Key>,
                ZoneAllocator<pair<_Key, _Tp>>,
                _Args0,
                _Args1,
                HashTableZoneAllocator<
                    __hash_value_type<_Key, _Tp>,
                    __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>,
                    __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>,
                    pair<_Key, _Tp>,
                >,
                _Args0,
                *mut _Tp,
                _Args0,
                *mut _Tp,
                pair<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>, bool>,
                HashTableEmplaceUniqueClosure_2<
                    __hash_value_type<_Key, _Tp>,
                    __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>,
                    __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>,
                    ZoneAllocator<pair<_Key, _Tp>>,
                    _Args0,
                    _Args1,
                    HashTableZoneAllocator<
                        __hash_value_type<_Key, _Tp>,
                        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>,
                        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>,
                        pair<_Key, _Tp>,
                    >,
                >,
            >,
        HashTableZoneAllocator<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>,
            pair<_Key, _Tp>,
        >: ConstructNode<_Args0, _Tp, _Key, _Args1>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>:
            hashing::Call<*const pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>:
            small_map::Call<*const pair<_Key, _Tp>, *const pair<_Key, _Tp>>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>,
            pair<_Key, _Tp>,
        >::__emplace_unique_2::<_Args0, _Args1>(&raw mut (*this).__table, __args, __args_2))
    }

    #[inline]
    pub unsafe fn insert_or_assign<T: Copy>(
        this: *mut Self,
        __k: *const _Key,
        __v: *mut _Tp,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>:
            hashing::Call<_Key, ()> + hashing::Call<pair<_Key, _Tp>, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
        *mut pair<_Key, _Tp>: ConstructAt<_Key, _Tp, *const _Key, *mut T>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>:
            small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
    {
        let res = pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>,
            pair<_Key, _Tp>,
        >::__emplace_unique::<_Tp, T>(&raw mut (*this).__table, __k, __v));
        if !res.second {
            (*res.first.arrow()).second = *__v;
        }
        res
    }

    #[inline]
    pub unsafe fn find_mut_2(
        this: *mut Self,
        __k: *const _Key,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>:
            small_map::Call<pair<_Key, _Tp>, _Key>,
    {
        __hash_map_iterator::from___hash_value_type(HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>,
            pair<_Key, _Tp>,
        >::find_mut::<_Key>(&raw mut (*this).__table, __k))
    }

    #[inline]
    pub unsafe fn find_2(
        this: *const Self,
        __k: *const _Key,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>:
            small_map::Call<pair<_Key, _Tp>, _Key>,
    {
        __hash_map_const_iterator::from___hash_value_type(HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>,
            pair<_Key, _Tp>,
        >::find::<_Key>(&raw const (*this).__table, __k))
    }

    pub unsafe fn index_copy_ptr(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>:
            hashing::Call<_Key, ()> + hashing::Call<pair<_Key, _Tp>, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                *mut ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>:
            small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
    {
        &raw mut (*HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>,
            pair<_Key, _Tp>,
        >::__emplace_unique_tuple::<
            tuple_1<*const _Key>,
            ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }

    pub unsafe fn index_copy(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>:
            hashing::Call<_Key, ()> + hashing::Call<pair<_Key, _Tp>, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                *mut ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                (),
            >,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>:
            small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
    {
        &raw mut (*HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>,
            pair<_Key, _Tp>,
        >::__emplace_unique_tuple::<tuple_1<*const _Key>, ()>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }

    pub unsafe fn index(this: *mut Self, __k: *mut _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>:
            hashing::Call<_Key, ()> + hashing::Call<pair<_Key, _Tp>, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                *mut ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                (),
            >,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>:
            small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
    {
        &raw mut (*HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>,
            pair<_Key, _Tp>,
        >::__emplace_unique_tuple::<tuple_1_2<*mut _Key>, ()>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_2::<_Key, _, tuple_1_2<*mut _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> UnorderedMapPairZoneAllocator<*const Block, _Tp, hash<*const Block>> {
    #[inline]
    pub unsafe fn insert_block(
        this: *mut Self,
        __x: *mut pair<*const Block, _Tp>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<*mut __hash_node<__hash_value_type<*const Block, _Tp>, pair<*const Block, _Tp>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<*const Block, _Tp>, pair<*const Block, _Tp>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<*const Block, _Tp>, pair<*const Block, _Tp>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<*mut __hash_node<__hash_value_type<*const Block, _Tp>, pair<*const Block, _Tp>>>,
            >,
            bool,
        >::from_pair(HashTableZoneAllocator::__emplace_unique_block(&raw mut (*this).__table, __x))
    }
}

impl<_Key: Copy, _Hash: Copy> unordered_map<_Key, usize, _Hash, equal_to<_Key>> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_value_3(
        this: *mut Self,
        __x: *mut pair<_Key, usize>,
    ) -> pair<
        __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, usize>, _Hash, equal_to<_Key>>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, usize>, equal_to<_Key>, _Hash>: small_map::Call<pair<_Key, usize>, _Key>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>,
            bool,
        >::from_pair::<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>(
            __hash_table::__emplace_unique::<pair<_Key, usize>, _, _Key>(&raw mut (*this).__table, __x),
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_hash_value_type(
        this: *mut Self,
        p1: __hash_map_const_iterator<
            __hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>,
        >,
        __x: *mut pair<_Key, usize>,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, usize>, _Hash, equal_to<_Key>>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, usize>, equal_to<_Key>, _Hash>: small_map::Call<pair<_Key, usize>, _Key>,
    {
        Self::insert_value_3(this, __x).first
    }

    #[inline]
    pub unsafe fn find_mut_4(
        this: *mut Self,
        __k: *const _Key,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, usize>, _Hash, equal_to<_Key>>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, usize>, equal_to<_Key>, _Hash>: small_map::Call<pair<_Key, usize>, _Key>,
    {
        __hash_map_iterator::from___hash_value_type(__hash_table::<
            __hash_value_type<_Key, usize>,
            __unordered_map_hasher<_Key, pair<_Key, usize>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, usize>, equal_to<_Key>, _Hash>,
            pair<_Key, usize>,
        >::find_mut_3::<_Key>(&raw mut (*this).__table, __k))
    }
}

impl<T: Copy, U: Copy, _Hash: Copy> unordered_map<*mut T, unique_ptr<U, default_delete<U>>, _Hash, equal_to<*mut T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_unique_ptr<V: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
        __args_2: *mut unique_ptr<U, default_delete<U>>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<
                *mut __hash_node<
                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, _Hash, equal_to<*mut T>>:
            hashing::Call<*mut T, ()> + hashing::Call<pair<*mut T, unique_ptr<U, default_delete<U>>>, ()>,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<
                    *mut __hash_node<
                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
            bool,
        >::from_pair(__hash_table::<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, _Hash, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, _Hash>,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >::__emplace_unique_unique_ptr::<V>(&raw mut (*this).__table, __args, __args_2))
    }
}

impl<_Key: Copy, T: Copy, _Hash: Copy, _Pred: Copy> unordered_map<_Key, weak_ptr<T>, _Hash, _Pred> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_shared_ptr(
        this: *mut Self,
        __args: *mut _Key,
        __args_2: *mut shared_ptr<T>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<*mut __hash_node<__hash_value_type<_Key, weak_ptr<T>>, pair<_Key, weak_ptr<T>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, weak_ptr<T>>, pair<_Key, weak_ptr<T>>>,
            __hash_node_destructor<
                allocator<__hash_node<__hash_value_type<_Key, weak_ptr<T>>, pair<_Key, weak_ptr<T>>>>,
            >,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, weak_ptr<T>>, _Hash, _Pred>:
            hashing::Call<_Key, ()> + hashing::Call<*const pair<_Key, weak_ptr<T>>, ()>,
        __unordered_map_equal<_Key, pair<_Key, weak_ptr<T>>, _Pred, _Hash>: CallWithValue<_Key, weak_ptr<T>>
            + small_map::Call<*const pair<_Key, weak_ptr<T>>, *const pair<_Key, weak_ptr<T>>>,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<*mut __hash_node<__hash_value_type<_Key, weak_ptr<T>>, pair<_Key, weak_ptr<T>>>>,
            >,
            bool,
        >::from_pair(__hash_table::<
            __hash_value_type<_Key, weak_ptr<T>>,
            __unordered_map_hasher<_Key, pair<_Key, weak_ptr<T>>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, weak_ptr<T>>, _Pred, _Hash>,
            pair<_Key, weak_ptr<T>>,
        >::__emplace_unique_shared_ptr_ref(&raw mut (*this).__table, __args, __args_2))
    }
}

impl<_Key: Copy, _Tp: Copy> unordered_map<_Key, _Tp, functional::hash<_Key>, equal_to<_Key>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_2<_Args1: Copy>(
        this: *mut Self,
        __args: *const _Key,
        __args_2: _Args1,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosure_2<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, functional::hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, functional::hash<_Key>>,
            allocator<pair<_Key, _Tp>>,
            *const _Key,
            _Args1,
            __hash_table<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, functional::hash<_Key>, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, functional::hash<_Key>>,
                pair<_Key, _Tp>,
            >,
        >: CallWithKeyWasmCode<_Key, *const _Key, _Args1, _Tp>,
        *mut pair<_Key, _Tp>: ConstructAt<_Key, _Tp, *const _Key, _Args1>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, functional::hash<_Key>, equal_to<_Key>>:
            hashing::Call<pair<_Key, _Tp>, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, functional::hash<_Key>>:
            small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            bool,
        >::from_pair(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, functional::hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, functional::hash<_Key>>,
            pair<_Key, _Tp>,
        >::__emplace_unique_2::<_Args1>(&raw mut (*this).__table, __args, __args_2))
    }

    #[inline]
    pub unsafe fn find_2(
        this: *const Self,
        __k: *const _Key,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, functional::hash<_Key>, equal_to<_Key>>: hashing::Call<_Key, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        __hash_map_const_iterator::from___hash_value_type(__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, functional::hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, functional::hash<_Key>>,
            pair<_Key, _Tp>,
        >::find_2(&raw const (*this).__table, __k))
    }

    pub unsafe fn at(this: *const Self, __k: *const _Key) -> *const _Tp
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, functional::hash<_Key>, equal_to<_Key>>: hashing::Call<_Key, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        let i = Self::find_2(this, __k);
        if eq_hash_const_iterator(i, Self::end(this)) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".as_ptr());
        }
        &raw const (*i.arrow()).second
    }

    pub unsafe fn at_2(this: *const Self, __k: *const _Key) -> *const _Tp
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, functional::hash<_Key>, equal_to<_Key>>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, functional::hash<_Key>>:
            small_map::Call<pair<_Key, _Tp>, _Key>,
    {
        let i = Self::find(this, __k);
        if eq_hash_const_iterator(i, Self::end(this)) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".as_ptr());
        }
        &raw const (*i.arrow()).second
    }
}

#[cfg(feature = "v8")]
impl UnorderedMapNativeContextTagInfo {
    #[inline]
    pub unsafe fn emplace_native_context_tag_info_move<_Args0: Copy>(
        this: *mut Self,
        __args: *mut TaggedHeapObject,
        __args_2: *mut NativeContextTagInfo,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeNativeContextTagInfo>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeNativeContextTagInfo>>, bool>::from_pair(
            HashTableNativeContextTagInfo::__emplace_unique_native_context_tag_info::<_Args0>(
                &raw mut (*this).__table,
                __args,
                __args_2,
            ),
        )
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Hash: Copy> UnorderedMapPairZoneAllocator<_Key, _Tp, _Hash, equal_to<_Key>> {
    #[inline]
    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const _Key,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hashing::Call<_Key, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        __hash_map_iterator::from___hash_value_type(HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::find_mut_2(&raw mut (*this).__table, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy> UnorderedMapPairZoneAllocator<_Key, _Tp, hash<_Key>> {
    #[inline]
    pub unsafe fn find(
        this: *const Self,
        __k: *const _Key,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>: hashing::Call<_Key, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        __hash_map_const_iterator::from___hash_value_type(HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, hash<_Key>>,
            pair<_Key, _Tp>,
        >::find_2(&raw const (*this).__table, __k))
    }
}

impl<_Tp: Copy> unordered_map<i32, _Tp, functional::hash<i32>, equal_to<i32>> {
    #[inline]
    pub unsafe fn count_2(this: *const Self, __k: *const i32) -> usize
    where
        __unordered_map_hasher<i32, pair<i32, _Tp>, functional::hash<i32>, equal_to<i32>>: hashing::Call<i32, ()>,
    {
        __hash_table::<
            __hash_value_type<i32, _Tp>,
            __unordered_map_hasher<i32, pair<i32, _Tp>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, _Tp>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, _Tp>,
        >::__count_unique_2(&raw const (*this).__table, __k)
    }

    pub unsafe fn at_mut(this: *mut Self, __k: *const i32) -> *mut _Tp
    where
        __unordered_map_hasher<i32, pair<i32, _Tp>, functional::hash<i32>, equal_to<i32>>: hashing::Call<i32, ()>,
    {
        let i = Self::find_mut_3(this, __k);
        if eq(i, Self::end_mut(this)) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.arrow()).second
    }
}

impl rt::Destroy for UnorderedMapStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapStringBasicStringString) {
        UnorderedMapStringBasicStringString::destroy_string(this)
    }
}

impl rt::Destroy for UnorderedMapUsizeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeUsize) { UnorderedMapUsizeUsize::destroy_3(this) }
}

impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Pred: Copy> v8_maybe::New for unordered_map<_Key, _Tp, _Hash, _Pred> {
    #[inline(always)]
    unsafe fn new() -> Self { unordered_map::<_Key, _Tp, _Hash, _Pred>::new() }
}

impl<_Key: Copy, _Tp: Copy, _Hash: Copy>
    Ctor<*mut unordered_map<_Key, _Tp, _Hash, equal_to<_Key>>, 0, (), (), (), (), (), (), (), (), (), ()>
    for unordered_map<_Key, _Tp, _Hash, equal_to<_Key>>
{
    #[inline(always)]
    unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        unordered_map::<_Key, _Tp, _Hash, equal_to<_Key>>::construct_move(this, __u)
    }
}

impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Pred: Copy> Dtor<(), (), (), 0, 0, 0>
    for unordered_map<_Key, _Tp, _Hash, _Pred>
where
    _Tp: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { unordered_map::<_Key, _Tp, _Hash, _Pred>::destroy_2(this) }
}

impl<_Key: Copy, _Tp: Copy, _Hash: Copy> Size for unordered_map<_Key, _Tp, _Hash, equal_to<_Key>> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { unordered_map::<_Key, _Tp, _Hash, equal_to<_Key>>::size(this) }
}

impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Pred: Copy>
    Begin<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    for unordered_map<_Key, _Tp, _Hash, _Pred>
{
    #[inline(always)]
    unsafe fn begin(
        this: *mut Self,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>> {
        unordered_map::<_Key, _Tp, _Hash, _Pred>::begin_mut(this)
    }
}

impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Pred: Copy>
    End<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    for unordered_map<_Key, _Tp, _Hash, _Pred>
{
    #[inline(always)]
    unsafe fn end(
        this: *mut Self,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>> {
        unordered_map::<_Key, _Tp, _Hash, _Pred>::end_mut(this)
    }
}

impl<_Key: Copy, _Tp: Copy> unordered_map<_Key, _Tp, HashPtr<_Key>, equal_to<_Key>> {
    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_ptr(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, HashPtr<_Key>, equal_to<_Key>>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, HashPtr<_Key>>:
            small_map::Call<pair<_Key, _Tp>, _Key> + small_map::Call<pair<_Key, _Tp>, pair<_Key, _Tp>>,
        *mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
    {
        &raw mut (*__hash_table::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, HashPtr<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, HashPtr<_Key>>,
            pair<_Key, _Tp>,
        >::__emplace_unique_tuple_tuple_2::<
            tuple_1<*const _Key>,
            allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy> UnorderedMapPairZoneAllocator<_Key, *mut T, hash<_Key>, equal_to<_Key>> {
    pub unsafe fn index_copy_2(this: *mut Self, __k: *const _Key) -> *mut *mut T
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, *mut T>, pair<_Key, *mut T>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, *mut T>, pair<_Key, *mut T>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_Key, *mut T>,
            __unordered_map_hasher<_Key, pair<_Key, *mut T>, hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, *mut T>, equal_to<_Key>, hash<_Key>>,
            ZoneAllocator<pair<_Key, *mut T>>,
            tuple_1<*const _Key>,
            tuple_0,
            HashTableZoneAllocator<
                __hash_value_type<_Key, *mut T>,
                __unordered_map_hasher<_Key, pair<_Key, *mut T>, hash<_Key>, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, *mut T>, equal_to<_Key>, hash<_Key>>,
                pair<_Key, *mut T>,
            >,
        >: TryKeyExtractionPiecewiseConstructTIsize<_Key, T>,
        *mut __hash_node<__hash_value_type<_Key, *mut T>, pair<_Key, *mut T>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                *mut ZoneAllocator<__hash_node<__hash_value_type<_Key, *mut T>, pair<_Key, *mut T>>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                (),
            >,
        hash<_Key>: hashing::Call<*const _Key, ()>,
        __unordered_map_hasher<_Key, pair<_Key, *mut T>, hash<_Key>, equal_to<_Key>>:
            hashing::Call<*const pair<_Key, *mut T>, ()>,
        __unordered_map_equal<_Key, pair<_Key, *mut T>, equal_to<_Key>, hash<_Key>>:
            small_map::Call<*const pair<_Key, *mut T>, *const pair<_Key, *mut T>>,
    {
        &raw mut (*HashTableZoneAllocator::<
            __hash_value_type<_Key, *mut T>,
            __unordered_map_hasher<_Key, pair<_Key, *mut T>, hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, *mut T>, equal_to<_Key>, hash<_Key>>,
            pair<_Key, *mut T>,
        >::__emplace_unique_tuple_2(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(UnorderedMapLocalLabel as Index<LocalLabel>: index(this: *mut Self, __k: *const string) -> *mut optional<*mut Binding<LocalLabel>> = Self::index_copy_local_label);
#[cfg(feature = "torque_base")]
rt::forward!(UnorderedMapLocalValue as Index<LocalValue>: index(this: *mut Self, __k: *const string) -> *mut optional<*mut Binding<LocalValue>> = Self::index_copy_local_value);
#[cfg(feature = "torque_base")]
rt::forward!(UnorderedMapType as declarable::Index<*const Type>: index(this: *mut Self, __k: *const TypeVector) -> *mut *const Type = Self::index_copy_type);
#[cfg(feature = "torque_base")]
rt::forward!(UnorderedMapCallable as declarable::Index<*mut Callable>: index(this: *mut Self, __k: *const TypeVector) -> *mut *mut Callable = Self::index_copy_callable);

pub trait EmplaceUnique<_Args1, _Args2, T, U, V, W>: Sized {
    unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut _Args2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>;
}

#[cfg(feature = "v8")]
impl<T: Copy> unordered_map<i32, Handle<T>, functional::hash<i32>, equal_to<i32>> {
    pub unsafe fn index_i32_move(this: *mut Self, __k: *mut i32) -> *mut Handle<T>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>>>,
        >: rt::Destroy,
    {
        &raw mut (*__hash_table::<
            __hash_value_type<i32, Handle<T>>,
            __unordered_map_hasher<i32, pair<i32, Handle<T>>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, Handle<T>>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, Handle<T>>,
        >::__emplace_unique_tuple_tuple_2::<tuple_1_2<*mut i32>, *mut i32>(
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

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/unordered_map.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
