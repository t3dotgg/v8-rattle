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
use crate::include::v8_maybe::NewWithZone;
use crate::lib::{functional, hash_table};
use crate::lib::functional::{Call, HashPtr, __hash_impl, __hash_impl_2, equal_to};
use crate::lib::hash_table::{
    AssignMove, CallBasicBlock, CallBlock, CallBlockPair, CallBlockPairBlock, CallLoadOp, CallLoadOpWithLoadOp,
    CallLoadOpWithLoadOpPair, CallPair, CallString, CallStringPair, CallWithValue, ConstructAt, ConstructAtBasicBlock,
    ConstructAtLoadOp, ConstructNodeHashWasmCode, HashTableEmplaceUniqueClosure, HashTableEmplaceUniqueClosureTuple,
    TryKeyExtractionPiecewiseConstructT, __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_destructor,
    __hash_table,
};
use crate::lib::memory::{
    ConstructAtChunkSourceChunk, ConstructWithU1, DefaultDeleteArray, Destroy, UniquePtrArray, allocator,
    default_delete, pointer_traits, shared_ptr, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::{HashBasicString, __string_hash, string};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_arg, tuple_0, tuple_1, tuple_3};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::{
    CallWithKeyBlock, Construct, NewWithWrapperTypeInfo, PIECEWISE_CONSTRUCT_STATIC, PairI32ConstI32Vector,
    PairU32ConstU32, PairU32ConstUsize, PairUsizeConstI8, PairUsizeConstUsize, pair, piecewise_construct_t,
};
use crate::lib::vector::{VectorI32PairI32, VectorUsizePairUsize, vector};
use crate::opaque::__hash_value_type;
use crate::src::base::iterator;
use crate::src::base::hashing::{HashValue, HashValueNode, HashValueWithId, HashValueWithValue, hash};
use crate::src::base::logging::EqUsize;
use crate::src::base::small_map::New;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::operator;
use crate::src::maglev::maglev_kna_map;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetI32Allocator;
use rt::{Place as _, Ptr, Text as _};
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
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue};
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
use crate::lib::hash_table::{ConstructNodeHashCompilationDependency, HashTableZoneAllocator};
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
use crate::src::base::unique_array::UniqueArray;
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
use crate::src::copies::lib::functional::HashBuiltin;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::{Isolate, PerIsolateThreadData, ThreadDataTableHasher};
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl::Flag;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{Handle, HandleEqualTo, HandleHash, Handle_2};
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
use crate::lib::optional::optional_2;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::{HashStringView, string_view};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::CallWithKeyString;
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
pub type UnorderedMapHasherIterationCount =
    __unordered_map_hasher<Ptr<Block>, pair<Ptr<Block>, IterationCount>, hash<Ptr<Block>>, equal_to<Ptr<Block>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherLoopInfo =
    __unordered_map_hasher<Ptr<Block>, pair<Ptr<Block>, LoopFinderLoopInfo>, hash<Ptr<Block>>, equal_to<Ptr<Block>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherSimd128ReplaceLaneOp = __unordered_map_hasher<
    Ptr<LoadOp>,
    pair<Ptr<LoadOp>, Ptr<Simd128ReplaceLaneOp>>,
    hash<Ptr<LoadOp>>,
    equal_to<Ptr<LoadOp>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherOpIndexSimd128ReplaceLaneOp = __unordered_map_hasher<
    Ptr<Simd128ReplaceLaneOp>,
    pair<Ptr<Simd128ReplaceLaneOp>, OpIndex>,
    hash<Ptr<Simd128ReplaceLaneOp>>,
    equal_to<Ptr<Simd128ReplaceLaneOp>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBasicBlockBasicBlock = __unordered_map_hasher<
    Ptr<BasicBlock>,
    pair<Ptr<BasicBlock>, Ptr<BasicBlock>>,
    HashPtr<Ptr<BasicBlock>>,
    equal_to<Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherNodeBase = __unordered_map_hasher<
    Ptr<BasicBlock>,
    PairBasicBlockConstNodeBase,
    HashPtr<Ptr<BasicBlock>>,
    equal_to<Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherGeneratorSplitEdge = __unordered_map_hasher<
    Ptr<BasicBlock>,
    PairBasicBlockConstGeneratorSplitEdge,
    HashPtr<Ptr<BasicBlock>>,
    equal_to<Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBlock = __unordered_map_hasher<
    Ptr<BasicBlock>,
    pair<Ptr<BasicBlock>, Ptr<Block>>,
    hash<Ptr<BasicBlock>>,
    equal_to<Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32DeoptFrame = __unordered_map_hasher<
    Ptr<DeoptFrame>,
    pair<Ptr<DeoptFrame>, i32>,
    HashPtr<Ptr<DeoptFrame>>,
    equal_to<Ptr<DeoptFrame>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBasicBlockNodeBase = __unordered_map_hasher<
    Ptr<NodeBase>,
    pair<Ptr<NodeBase>, Ptr<BasicBlock>>,
    HashPtr<Ptr<NodeBase>>,
    equal_to<Ptr<NodeBase>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherOpIndexNodeBase =
    __unordered_map_hasher<Ptr<NodeBase>, pair<Ptr<NodeBase>, OpIndex>, hash<Ptr<NodeBase>>, equal_to<Ptr<NodeBase>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32VirtualObject = __unordered_map_hasher<
    Ptr<VirtualObject>,
    pair<Ptr<VirtualObject>, i32>,
    HashPtr<Ptr<VirtualObject>>,
    equal_to<Ptr<VirtualObject>>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherInstanceTypeTree = __unordered_map_hasher<
    Ptr<ClassType>,
    pair<Ptr<ClassType>, Ptr<InstanceTypeTree>>,
    HashPtr<Ptr<ClassType>>,
    equal_to<Ptr<ClassType>>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherUsizeDeclarable = __unordered_map_hasher<
    Ptr<Declarable>,
    pair<Ptr<Declarable>, usize>,
    HashPtr<Ptr<Declarable>>,
    equal_to<Ptr<Declarable>>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherIdentifier = __unordered_map_hasher<
    Ptr<Expression>,
    pair<Ptr<Expression>, Ptr<Identifier>>,
    HashPtr<Ptr<Expression>>,
    equal_to<Ptr<Expression>>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherSourcePosition =
    __unordered_map_hasher<Ptr<Field>, pair<Ptr<Field>, SetSourcePosition>, HashPtr<Ptr<Field>>, equal_to<Ptr<Field>>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherUsizeField =
    __unordered_map_hasher<Ptr<Field>, pair<Ptr<Field>, usize>, HashPtr<Ptr<Field>>, equal_to<Ptr<Field>>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherUsizeValue =
    __unordered_map_hasher<Ptr<Value>, pair<Ptr<Value>, usize>, HashPtr<Ptr<Value>>, equal_to<Ptr<Value>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherDebugSideTable =
    __unordered_map_hasher<Ptr<WasmCode>, PairWasmCodeConst, HashPtr<Ptr<WasmCode>>, equal_to<Ptr<WasmCode>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherU8 = __unordered_map_hasher<
    Ptr<WasmCode>,
    pair<Ptr<WasmCode>, UniqueArray<u8>>,
    HashPtr<Ptr<WasmCode>>,
    equal_to<Ptr<WasmCode>>,
>;

pub type UnorderedMapHasherVoidPtr = __unordered_map_hasher<
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, Ptr<Ptr<rt::c_void>>>,
    HashPtr<Ptr<rt::c_void>>,
    equal_to<Ptr<rt::c_void>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBackingStore = __unordered_map_hasher<
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, weak_ptr<BackingStore>>,
    HashPtr<Ptr<rt::c_void>>,
    equal_to<Ptr<rt::c_void>>,
>;

pub type UnorderedMapHasherUsizeVoid = __unordered_map_hasher<
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, usize>,
    HashPtr<Ptr<rt::c_void>>,
    equal_to<Ptr<rt::c_void>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherPageMemoryRegion = __unordered_map_hasher<
    Ptr<PageMemoryRegion>,
    PairPageMemoryRegionConst,
    HashPtr<Ptr<PageMemoryRegion>>,
    equal_to<Ptr<PageMemoryRegion>>,
>;

pub type UnorderedMapHasherI32I32 = __unordered_map_hasher<i32, pair<i32, i32>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32Map =
    __unordered_map_hasher<i32, pair<i32, MapV8InspectorSessionImpl>, functional::hash<i32>, equal_to<i32>>;

pub type UnorderedMapHasherBuiltin =
    __unordered_map_hasher<i32, pair<i32, SetI32AllocatorI32>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherWasmWrapperHandleSharedPtr =
    __unordered_map_hasher<i32, pair<i32, shared_ptr<WasmWrapperHandle>>, functional::hash<i32>, equal_to<i32>>;

impl<_Key: Copy, T: Copy> __unordered_map_hasher<_Key, pair<_Key, T>, functional::hash<_Key>, equal_to<_Key>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.p().cast::<functional::hash<_Key>>().assign_move(functional::hash::<_Key> { _empty: 0, _of: PhantomData });
        self.p()
    }

    #[inline]
    pub unsafe fn call(self, __x: pair<_Key, T>) -> usize
    where
        __hash_impl<_Key>: Call<_Key>,
    {
        <__hash_impl<_Key> as Call<_Key>>::call(&__hash_impl::<_Key> { _empty: 0, _of: PhantomData }, __x.first)
    }

    #[inline]
    pub unsafe fn call_pair(self, __x: Ptr<pair<_Key, T>>) -> usize
    where
        __hash_impl<_Key>: Call<_Key>,
    {
        <__hash_impl<_Key> as Call<_Key>>::call(&__hash_impl::<_Key> { _empty: 0, _of: PhantomData }, __x.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: _Key) -> usize
    where
        __hash_impl<_Key>: Call<_Key>,
    {
        <__hash_impl<_Key> as Call<_Key>>::call(&__hash_impl::<_Key> { _empty: 0, _of: PhantomData }, __x)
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
    __unordered_map_hasher<i32, pair<i32, Handle_2<ScopeInfo>>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherScopeInfoTagged =
    __unordered_map_hasher<i32, pair<i32, Tagged<ScopeInfo>>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherConstant = __unordered_map_hasher<i32, pair<i32, Constant>, hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherScheduleGraphNode =
    __unordered_map_hasher<i32, pair<i32, Ptr<ScheduleGraphNode>>, hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherNodeI32 = __unordered_map_hasher<i32, pair<i32, Ptr<Node>>, hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherValueNode =
    __unordered_map_hasher<i32, pair<i32, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>, hash<i32>, equal_to<i32>>;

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
    __unordered_map_hasher<isize, pair<isize, Ptr<Node>>, hash<isize>, equal_to<isize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI8I32 =
    __unordered_map_hasher<pair<i32, i8>, pair<pair<i32, i8>, Ptr<Node>>, hash<pair<i32, i8>>, equal_to<pair<i32, i8>>>;

pub type UnorderedMapHasherI32I32Pair =
    __unordered_map_hasher<pair<i32, i32>, pair<pair<i32, i32>, i32>, hash<pair<i32, i32>>, equal_to<pair<i32, i32>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI8Isize = __unordered_map_hasher<
    pair<isize, i8>,
    pair<pair<isize, i8>, Ptr<Node>>,
    hash<pair<isize, i8>>,
    equal_to<pair<isize, i8>>,
>;

#[cfg(feature = "cctest")]
pub type UnorderedMapHasherI8CharTraitsCcTest =
    __unordered_map_hasher<string, pair<string, Ptr<CcTest>>, HashBasicString, equal_to<string>>;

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
pub type UnorderedMapHasherI8CharTraitsLocalLabel = __unordered_map_hasher<
    string,
    pair<string, optional_2<Ptr<Binding<LocalLabel>>>>,
    HashBasicString,
    equal_to<string>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherI8CharTraitsLocalValue = __unordered_map_hasher<
    string,
    pair<string, optional_2<Ptr<Binding<LocalValue>>>>,
    HashBasicString,
    equal_to<string>,
>;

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
    __unordered_map_hasher<string, pair<string, Ptr<TestSuite>>, HashBasicString, equal_to<string>>;

pub type UnorderedMapHasherI8CharTraitsUsize =
    __unordered_map_hasher<string, pair<string, usize>, HashBasicString, equal_to<string>>;

#[cfg(feature = "shell")]
pub type UnorderedMapHasherI8CharTraitsCounter =
    __unordered_map_hasher<string, pair<string, Ptr<Counter>>, HashBasicString, equal_to<string>>;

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
    tuple_3<Ptr<ValueNode>>,
    pair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>,
    hash<tuple_3<Ptr<ValueNode>>>,
    equal_to<tuple_3<Ptr<ValueNode>>>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherTypeType =
    __unordered_map_hasher<TypeVector, pair<TypeVector, Ptr<Type>>, hash<TypeVector>, equal_to<TypeVector>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherTypeCallable =
    __unordered_map_hasher<TypeVector, pair<TypeVector, Ptr<Callable>>, hash<TypeVector>, equal_to<TypeVector>>;

pub type UnorderedMapHasherI32U32 = __unordered_map_hasher<u32, pair<u32, i32>, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherI32U32_2 = __unordered_map_hasher<u32, pair<u32, i32>, hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherU32Vector =
    __unordered_map_hasher<u32, PairU32ConstU32, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherUsizeVectorU32 =
    __unordered_map_hasher<u32, PairU32ConstUsize, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherU32U32 = __unordered_map_hasher<u32, pair<u32, u32>, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherUsizePtr =
    __unordered_map_hasher<u32, pair<u32, Ptr<usize>>, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapHasherBranchHint =
    __unordered_map_hasher<u32, pair<u32, BranchHint>, functional::hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherFixedUInt16Array =
    __unordered_map_hasher<u32, pair<u32, Handle_2<FixedUInt16Array>>, hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCharacterRange =
    __unordered_map_hasher<u32, pair<u32, Ptr<ZoneList<CharacterRange>>>, hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherVariableTrackerState =
    __unordered_map_hasher<u32, pair<u32, VariableTrackerState>, hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherVirtualObject =
    __unordered_map_hasher<u32, pair<u32, Ptr<escape_analysis::VirtualObject>>, hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBranchHintMap =
    __unordered_map_hasher<u32, pair<u32, BranchHintMap>, functional::hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherFunctionTypeFeedback =
    __unordered_map_hasher<u32, pair<u32, FunctionTypeFeedback>, functional::hash<u32>, equal_to<u32>>;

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
    __unordered_map_hasher<usize, pair<usize, Ptr<Cancelable>>, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapHasherVoidUsize =
    __unordered_map_hasher<usize, pair<usize, Ptr<rt::c_void>>, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "shell")]
pub type UnorderedMapHasherDelayedTaskRunner = __unordered_map_hasher<
    Ptr<TaskRunner>,
    pair<Ptr<TaskRunner>, weak_ptr<DelayedTaskRunner>>,
    HashPtr<Ptr<TaskRunner>>,
    equal_to<Ptr<TaskRunner>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherU32JSDispatchHandle =
    __unordered_map_hasher<JSDispatchHandle, pair<JSDispatchHandle, u32>, HashStrongAlias, equal_to<JSDispatchHandle>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherPerIsolateThreadData = __unordered_map_hasher<
    ThreadId,
    pair<ThreadId, Ptr<PerIsolateThreadData>>,
    ThreadDataTableHasher,
    equal_to<ThreadId>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherHeapObjectUnorderedSet =
    __unordered_map_hasher<Ptr<BasePage>, PairBasePageConst, HashBasePage, equal_to<Ptr<BasePage>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32UnorderedMap =
    __unordered_map_hasher<Builtin, pair<Builtin, UnorderedMapBuiltin>, HashBuiltin, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCallProbabilities =
    __unordered_map_hasher<Builtin, pair<Builtin, CallProbabilities>, HashBuiltin, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherU32Builtin = __unordered_map_hasher<Builtin, pair<i32, u32>, HashBuiltin, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCallProbability =
    __unordered_map_hasher<Builtin, pair<Builtin, CallProbability>, HashBuiltin, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCluster =
    __unordered_map_hasher<Builtin, pair<Builtin, Ptr<Cluster>>, HashBuiltin, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherProfileNode = __unordered_map_hasher<
    CodeEntryAndPosition,
    pair<CodeEntryAndPosition, Ptr<ProfileNode>>,
    ProfileNodeHasher,
    ProfileNodeEquals,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherHeapObjectHandle = __unordered_map_hasher<
    Handle_2<HeapObject>,
    pair<Handle_2<HeapObject>, usize>,
    HandleHash<HeapObject>,
    HandleEqualTo<HeapObject>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherModuleHandle = __unordered_map_hasher<
    Handle_2<Module>,
    pair<Handle_2<Module>, Ptr<UnorderedStringSet>>,
    ModuleHandleHash,
    ModuleHandleEqual,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherString = __unordered_map_hasher<
    Handle_2<String>,
    pair<Handle_2<String>, Handle<Object>>,
    StringHandleHash,
    StringHandleEqual,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherStringUnorderedMap = __unordered_map_hasher<
    InstanceType,
    pair<InstanceType, UnorderedMapI32String>,
    functional::hash<InstanceType>,
    equal_to<u16>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherIsolateInfo =
    __unordered_map_hasher<Ptr<Isolate>, PairIsolateConstIsolateInfo, HashPtr<Ptr<Isolate>>, equal_to<Ptr<Isolate>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCpuProfiler = __unordered_map_hasher<
    Ptr<Isolate>,
    pair<Ptr<Isolate>, Ptr<CpuProfiler>>,
    HashPtr<Ptr<Isolate>>,
    equal_to<Ptr<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherWasmGCForegroundTask = __unordered_map_hasher<
    Ptr<Isolate>,
    pair<Ptr<Isolate>, Ptr<WasmGCForegroundTask>>,
    HashPtr<Ptr<Isolate>>,
    equal_to<Ptr<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherPerIsolateDebugData = __unordered_map_hasher<
    Ptr<Isolate>,
    pair<Ptr<Isolate>, PerIsolateDebugData>,
    HashPtr<Ptr<Isolate>>,
    equal_to<Ptr<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherUsizePair = __unordered_map_hasher<
    Ptr<MemoryChunk>,
    pair<Ptr<MemoryChunk>, VectorUsizePairUsize>,
    HashMemoryChunk_2,
    equal_to<Ptr<MemoryChunk>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherIsize = __unordered_map_hasher<
    Ptr<MutablePage>,
    pair<Ptr<MutablePage>, isize>,
    HashMutablePage,
    equal_to<Ptr<MutablePage>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherTypedSlots =
    __unordered_map_hasher<Ptr<MutablePage>, PairMutablePage, HashMutablePage, equal_to<Ptr<MutablePage>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherSamplingHeapProfilerSample = __unordered_map_hasher<
    Ptr<SamplingHeapProfilerSample>,
    PairSamplingHeapProfilerSampleConst,
    HashPtr<Ptr<SamplingHeapProfilerSample>>,
    equal_to<Ptr<SamplingHeapProfilerSample>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32Scope =
    __unordered_map_hasher<Ptr<Scope>, pair<Ptr<Scope>, i32>, HashPtr<Ptr<Scope>>, equal_to<Ptr<Scope>>>;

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
    __unordered_map_hasher<TaggedHeapObject, pair<TaggedHeapObject, Ptr<i8>>, ObjectHasher, KeyEqualSafe>;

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
    pair<FeedbackSource, Ptr<ProcessedFeedback>>,
    FeedbackSourceHash,
    FeedbackSourceEqual,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCachedStateValues = __unordered_map_hasher<
    FrameStateInput,
    pair<FrameStateInput, Ptr<CachedStateValues>>,
    FrameStateInputHash,
    FrameStateInputEqual,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBool =
    __unordered_map_hasher<Ptr<Node>, pair<Ptr<Node>, bool>, hash<Ptr<Node>>, equal_to<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32Node =
    __unordered_map_hasher<Ptr<Node>, pair<Ptr<Node>, i32>, hash<Ptr<Node>>, equal_to<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherNodeVector =
    __unordered_map_hasher<Ptr<Node>, pair<Ptr<Node>, NodeVector>, hash<Ptr<Node>>, equal_to<Ptr<Node>>>;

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
    __unordered_map_hasher<OpIndex, pair<OpIndex, ZoneVector<Ptr<PackNode>>>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherShufflePackNode =
    __unordered_map_hasher<OpIndex, pair<OpIndex, ZoneVector<Ptr<ShufflePackNode>>>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherPackNode =
    __unordered_map_hasher<OpIndex, pair<OpIndex, Ptr<PackNode>>, hash<OpIndex>, equal_to<OpIndex>>;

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
    Ptr<InlinedAllocation>,
    pair<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>,
    hash<Ptr<InlinedAllocation>>,
    equal_to<Ptr<InlinedAllocation>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherBytecodeSequenceNode =
    __unordered_map_hasher<Bytecode, PairBytecodeConst, functional::hash<Bytecode>, equal_to<Bytecode>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapHasherUsizeCallable =
    __unordered_map_hasher<Ptr<Callable>, pair<Ptr<Callable>, usize>, HashPtr<Ptr<Callable>>, equal_to<Ptr<Callable>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherAsyncCompileJob = __unordered_map_hasher<
    Ptr<AsyncCompileJob>,
    PairAsyncCompileJobConst,
    HashPtr<Ptr<AsyncCompileJob>>,
    equal_to<Ptr<AsyncCompileJob>>,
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
    Ptr<NativeModule>,
    PairNativeModulePtr,
    HashPtr<Ptr<NativeModule>>,
    equal_to<Ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherWeakScriptHandle = __unordered_map_hasher<
    Ptr<NativeModule>,
    PairNativeModuleConstWeakScriptHandle,
    HashPtr<Ptr<NativeModule>>,
    equal_to<Ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherWasmCode = __unordered_map_hasher<
    Ptr<NativeModule>,
    PairNativeModuleConstWasmCode,
    HashPtr<Ptr<NativeModule>>,
    equal_to<Ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherCodeToLogPerModule = __unordered_map_hasher<
    Ptr<NativeModule>,
    pair<Ptr<NativeModule>, CodeToLogPerModule>,
    HashPtr<Ptr<NativeModule>>,
    equal_to<Ptr<NativeModule>>,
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
    __unordered_map_hasher<String16, pair<String16, Ptr<PropertyPreview>>, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherStackFrame = __unordered_map_hasher<
    CachedStackFrameKey,
    pair<CachedStackFrameKey, weak_ptr<StackFrame>>,
    CachedStackFrameKeyHash,
    CachedStackFrameKeyEqual,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32V8DebuggerAgentImpl = __unordered_map_hasher<
    Ptr<V8DebuggerAgentImpl>,
    pair<Ptr<V8DebuggerAgentImpl>, i32>,
    HashPtr<Ptr<V8DebuggerAgentImpl>>,
    equal_to<Ptr<V8DebuggerAgentImpl>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherI32V8RuntimeAgentImpl = __unordered_map_hasher<
    Ptr<V8RuntimeAgentImpl>,
    pair<Ptr<V8RuntimeAgentImpl>, i32>,
    HashPtr<Ptr<V8RuntimeAgentImpl>>,
    equal_to<Ptr<V8RuntimeAgentImpl>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherAsyncStackTraceVoid = __unordered_map_hasher<
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, weak_ptr<AsyncStackTrace>>,
    HashPtr<Ptr<rt::c_void>>,
    equal_to<Ptr<rt::c_void>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapHasherSerializerReference = __unordered_map_hasher<
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, SerializerReference>,
    HashPtr<Ptr<rt::c_void>>,
    equal_to<Ptr<rt::c_void>>,
>;

pub type UnorderedMapHasherVoidVoid = __unordered_map_hasher<
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, Ptr<rt::c_void>>,
    HashPtr<Ptr<rt::c_void>>,
    equal_to<Ptr<rt::c_void>>,
>;

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy> AssignMove
    for __unordered_map_hasher<_Key, pair<_Key, T>, functional::hash<_Key>, equal_to<_Key>>
{
    #[inline(always)]
    unsafe fn assign_move(
        &self,
        other: Ptr<__unordered_map_hasher<_Key, pair<_Key, T>, functional::hash<_Key>, equal_to<_Key>>>,
    ) -> Ptr<__unordered_map_hasher<_Key, pair<_Key, T>, functional::hash<_Key>, equal_to<_Key>>> {
        __unordered_map_hasher::<_Key, pair<_Key, T>, functional::hash<_Key>, equal_to<_Key>>::assign_move(self, other)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32Pair as AssignMove: assign_move(&self, other: Ptr<UnorderedMapHasherI32Pair>) -> Ptr<UnorderedMapHasherI32Pair> = Self::assign_move);

impl<_Key: Copy, T: Copy, _Hash: Copy, _Pred: Copy> __unordered_map_hasher<_Key, pair<_Key, T>, _Hash, _Pred> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_value(__h: _Hash) -> Self { Self { _empty: 0, _of: PhantomData } }
}

impl<T: Copy, U: Copy> __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, U>, hash<Ptr<T>>, equal_to<Ptr<T>>> {
    #[inline]
    pub unsafe fn call_ptr_2(self, __x: Ptr<pair<Ptr<T>, U>>) -> usize
    where
        Ptr<T>: HashValue<T>,
    {
        hash::<Ptr<T>> { _empty: 0, _of: PhantomData }.call_2::<_, T>(__x.first)
    }

    #[inline]
    pub unsafe fn call_ptr(self, __x: pair<Ptr<T>, U>) -> usize
    where
        Ptr<T>: HashValue<T>,
    {
        hash::<Ptr<T>> { _empty: 0, _of: PhantomData }.call_2::<_, T>(__x.first)
    }
}

impl<T: Copy, U: Copy> __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, U>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>> {
    #[inline]
    pub unsafe fn call(self, __x: pair<Ptr<T>, U>) -> usize {
        HashPtr::<Ptr<T>> { _empty: 0, _of: PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_ptr(self, __x: Ptr<pair<Ptr<T>, U>>) -> usize {
        HashPtr::<Ptr<T>> { _empty: 0, _of: PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<T>) -> usize { HashPtr::<Ptr<T>> { _empty: 0, _of: PhantomData }.call(__x) }
}

impl<T: Copy> __unordered_map_hasher<i32, pair<i32, T>, hash<i32>, equal_to<i32>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_i32(self, __x: Ptr<pair<i32, T>>) -> usize {
        hash::<i32> { _empty: 0, _of: PhantomData }.call_i32(__x.first)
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

impl<_Key: Copy, T: Copy> __unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>> {
    #[inline]
    pub unsafe fn call(self, __x: pair<_Key, T>) -> usize
    where
        _Key: HashValueWithId,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_pair<U: Copy, V: Copy>(self, __x: Ptr<pair<_Key, T>>) -> usize
    where
        Ptr<_Key>: HashValueNode<U, V>,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call_4::<U, V>(__x.first.p())
    }

    #[inline]
    pub unsafe fn call_pair_3(self, __x: Ptr<pair<_Key, T>>) -> usize
    where
        _Key: HashValueWithId,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_value_3<U: Copy, V: Copy>(self, __x: Ptr<U>) -> usize
    where
        Ptr<U>: HashValue<V>,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call_2::<_, V>(__x)
    }

    #[inline]
    pub unsafe fn call_value_4(self, __x: _Key) -> usize
    where
        _Key: HashValueWithId,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call(__x)
    }

    #[inline]
    pub unsafe fn call_value<U: Copy, V: Copy>(self, __x: Ptr<_Key>) -> usize
    where
        Ptr<_Key>: HashValueNode<U, V>,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call_4::<U, V>(__x)
    }

    #[inline]
    pub unsafe fn call_value_5(self, __x: Ptr<_Key>) -> usize
    where
        Ptr<_Key>: HashValueWithValue,
    {
        hash::<_Key> { _empty: 0, _of: PhantomData }.call_3(__x)
    }
}

impl<T: Copy> __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>> {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<string, T>>) -> usize { __string_hash { _empty: 0 }.call(__x.first.p()) }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<string>) -> usize { __string_hash { _empty: 0 }.call(__x) }
}

impl<_Key: Copy, T: Copy, U: Copy, V: Copy, _Hash: Copy>
    __unordered_map_hasher<_Key, pair<_Key, unordered_map<T, U, V, equal_to<T>>>, _Hash, equal_to<_Key>>
{
    #[inline]
    pub unsafe fn call_pair_4(self, __x: Ptr<pair<_Key, unordered_map<T, U, V, equal_to<T>>>>) -> usize
    where
        __hash_impl<_Key>: Call<_Key>,
    {
        __hash_impl_2::<_Key> { _empty: 0, _of: PhantomData }.call(__x.first)
    }
}

impl<_Key: Copy, T: Copy, _Hash: Copy> __unordered_map_hasher<_Key, pair<_Key, T>, _Hash, equal_to<_Key>> {
    #[inline]
    pub unsafe fn call_pair_2(self, __x: pair<_Key, T>) -> usize
    where
        __hash_impl_2<_Key>: CallWithValue<_Key>,
    {
        <__hash_impl_2<_Key> as CallWithValue<_Key>>::call(
            &__hash_impl_2::<_Key> { _empty: 0, _of: PhantomData },
            __x.first,
        )
    }

    #[inline]
    pub unsafe fn call_value_2(self, __x: _Key) -> usize
    where
        __hash_impl_2<_Key>: CallWithValue<_Key>,
    {
        <__hash_impl_2<_Key> as CallWithValue<_Key>>::call(&__hash_impl_2::<_Key> { _empty: 0, _of: PhantomData }, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __unordered_map_hasher<Ptr<MutablePage>, pair<Ptr<MutablePage>, T>, HashMutablePage, equal_to<Ptr<MutablePage>>>
{
    #[inline]
    pub unsafe fn call(self, __x: pair<Ptr<MutablePage>, T>) -> usize {
        HashBasePage { _empty: 0 }.call(__x.first.cast())
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<MutablePage>) -> usize { HashBasePage { _empty: 0 }.call(__x.cast()) }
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
    pub unsafe fn call(self, __x: Ptr<pair<String16, T>>) -> usize { HashString16 { _empty: 0 }.call(__x.first.p()) }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<String16>) -> usize { HashString16 { _empty: 0 }.call(__x) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> __unordered_map_hasher<Tagged<T>, pair<Tagged<T>, U>, ObjectHasher, equal_to<Tagged<T>>> {
    #[inline]
    pub unsafe fn call_value(self, __x: Tagged<T>) -> usize {
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(__x.base.base))
    }
}

impl<T: Copy, U: Copy> CallPair<Ptr<T>, U>
    for __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, U>, hash<Ptr<T>>, equal_to<Ptr<T>>>
where
    Ptr<T>: HashValue<T>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<Ptr<T>, U>>) -> usize {
        __unordered_map_hasher::<Ptr<T>, pair<Ptr<T>, U>, hash<Ptr<T>>, equal_to<Ptr<T>>>::call_ptr_2(*self, __x)
    }
}

impl<T: Copy, U: Copy> CallLoadOp<Ptr<T>, U>
    for __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, U>, hash<Ptr<T>>, equal_to<Ptr<T>>>
where
    Ptr<T>: HashValue<T>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<Ptr<T>, U>) -> usize {
        __unordered_map_hasher::<Ptr<T>, pair<Ptr<T>, U>, hash<Ptr<T>>, equal_to<Ptr<T>>>::call_ptr(*self, __x)
    }
}

impl<T: Copy, U: Copy> CallBasicBlock<Ptr<T>, U>
    for __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, U>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<Ptr<T>, U>) -> usize {
        __unordered_map_hasher::<Ptr<T>, pair<Ptr<T>, U>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>::call(*self, __x)
    }
}

impl<T: Copy, U: Copy> CallPair<Ptr<T>, U>
    for __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, U>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<Ptr<T>, U>>) -> usize {
        __unordered_map_hasher::<Ptr<T>, pair<Ptr<T>, U>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>::call_ptr(*self, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CallBasicBlock<i32, T>
    for __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<i32, T>) -> usize {
        __unordered_map_hasher::<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>::call(*self, __x)
    }
}

#[cfg(feature = "redline")]
rt::forward!(UnorderedMapHasherI32U32 as CallBasicBlock<u32, i32>: call(self, __x: pair<u32, i32>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32U32 as CallBasicBlock<u32, u32>: call(self, __x: pair<u32, u32>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherUsizePtr as CallBasicBlock<u32, Ptr<usize>>: call(self, __x: pair<u32, Ptr<usize>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBranchHint as CallBasicBlock<u32, BranchHint>: call(self, __x: pair<u32, BranchHint>) -> usize = Self::call);

impl<T: Copy> CallBasicBlock<usize, T>
    for __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<usize, T>) -> usize {
        __unordered_map_hasher::<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>::call(*self, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CallPair<i32, T> for __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>> {
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<i32, T>>) -> usize {
        __unordered_map_hasher::<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>::call_pair(*self, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CallPair<u32, T> for __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>> {
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<u32, T>>) -> usize {
        __unordered_map_hasher::<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>::call_pair(*self, __x)
    }
}

impl<T: Copy> CallPair<usize, T>
    for __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<usize, T>>) -> usize {
        __unordered_map_hasher::<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>::call_pair(*self, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CallPair<i32, T> for __unordered_map_hasher<i32, pair<i32, T>, hash<i32>, equal_to<i32>> {
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<i32, T>>) -> usize {
        __unordered_map_hasher::<i32, pair<i32, T>, hash<i32>, equal_to<i32>>::call_i32(*self, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CallLoadOp<i32, T> for __unordered_map_hasher<i32, pair<i32, T>, hash<i32>, equal_to<i32>> {
    #[inline(always)]
    unsafe fn call(&self, __x: pair<i32, T>) -> usize {
        __unordered_map_hasher::<i32, pair<i32, T>, hash<i32>, equal_to<i32>>::call_i32_2(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherNodeIsize as CallLoadOp<isize, Ptr<Node>>: call(self, __x: pair<isize, Ptr<Node>>) -> usize = Self::call);

impl<T: Copy> CallLoadOp<u32, T> for __unordered_map_hasher<u32, pair<u32, T>, hash<u32>, equal_to<u32>> {
    #[inline(always)]
    unsafe fn call(&self, __x: pair<u32, T>) -> usize {
        __unordered_map_hasher::<u32, pair<u32, T>, hash<u32>, equal_to<u32>>::call(*self, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CallLoadOp<OpIndex, T>
    for __unordered_map_hasher<OpIndex, pair<OpIndex, T>, hash<OpIndex>, equal_to<OpIndex>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<OpIndex, T>) -> usize {
        __unordered_map_hasher::<OpIndex, pair<OpIndex, T>, hash<OpIndex>, equal_to<OpIndex>>::call(*self, __x)
    }
}

impl<T: Copy, U: Copy, V: Copy> CallPair<pair<T, U>, V>
    for __unordered_map_hasher<pair<T, U>, pair<pair<T, U>, V>, hash<pair<T, U>>, equal_to<pair<T, U>>>
where
    Ptr<pair<T, U>>: HashValueNode<T, U>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<pair<T, U>, V>>) -> usize {
        __unordered_map_hasher::<pair<T, U>, pair<pair<T, U>, V>, hash<pair<T, U>>, equal_to<pair<T, U>>>::call_pair::<
            T,
            U,
        >(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32ValueNode as CallPair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>: call(self, __x: Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>>) -> usize = Self::call_pair::<Ptr<ValueNode>, i32>);

impl<T: Copy> CallPair<string, T>
    for __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<string, T>>) -> usize {
        __unordered_map_hasher::<string, pair<string, T>, HashBasicString, equal_to<string>>::call(*self, __x)
    }
}

#[cfg(feature = "redline")]
rt::forward!(UnorderedMapHasherI8CharTraitsStringView as CallPair<string_view, BindingInfo>: call(self, __x: Ptr<pair<string_view, BindingInfo>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherVariableTrackerState as CallPair<u32, VariableTrackerState>: call(self, __x: Ptr<pair<u32, VariableTrackerState>>) -> usize = Self::call_pair_3);

#[cfg(feature = "v8")]
impl<T: Copy> CallPair<OpIndex, T>
    for __unordered_map_hasher<OpIndex, pair<OpIndex, T>, hash<OpIndex>, equal_to<OpIndex>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<OpIndex, T>>) -> usize {
        __unordered_map_hasher::<OpIndex, pair<OpIndex, T>, hash<OpIndex>, equal_to<OpIndex>>::call_pair_3(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32ContextHash as CallBasicBlock<usize, u32>: call(self, __x: pair<usize, u32>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32JSDispatchHandle as CallPair<JSDispatchHandle, u32>: call(self, __x: Ptr<pair<JSDispatchHandle, u32>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherPerIsolateThreadData as CallBasicBlock<ThreadId, Ptr<PerIsolateThreadData>>: call(self, __x: pair<ThreadId, Ptr<PerIsolateThreadData>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherHeapObjectUnorderedSet as CallBasicBlock<Ptr<BasePage>, unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>>: call(self, __x: PairBasePageConst) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> CallPair<Builtin, unordered_map<i32, T, U, equal_to<i32>>>
    for __unordered_map_hasher<
        Builtin,
        pair<Builtin, unordered_map<i32, T, U, equal_to<i32>>>,
        HashBuiltin,
        equal_to<i32>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<Builtin, unordered_map<i32, T, U, equal_to<i32>>>>) -> usize {
        __unordered_map_hasher::<
            Builtin,
            pair<Builtin, unordered_map<i32, T, U, equal_to<i32>>>,
            HashBuiltin,
            equal_to<i32>,
        >::call_pair_4(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherStringUnorderedMap as CallPair<InstanceType, UnorderedMapI32String>: call(self, __x: Ptr<pair<InstanceType, UnorderedMapI32String>>) -> usize = Self::call_pair_4);

#[cfg(feature = "v8")]
impl<T: Copy> CallBasicBlock<Builtin, T>
    for __unordered_map_hasher<Builtin, pair<Builtin, T>, HashBuiltin, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<Builtin, T>) -> usize {
        __unordered_map_hasher::<Builtin, pair<Builtin, T>, HashBuiltin, equal_to<i32>>::call_pair_2(*self, __x)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnorderedMapHasherI32ScriptType as CallBasicBlock<ScriptType, i32>: call(self, __x: pair<ScriptType, i32>) -> usize = Self::call_pair_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBytecodeSequenceNode as CallBasicBlock<Bytecode, unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>>>: call(self, __x: PairBytecodeConst) -> usize = Self::call_pair_2);
#[cfg(feature = "testing")]
rt::forward!(UnorderedMapHasherInstructionStatisticsEntry as CallBasicBlock<WasmOpcode, InstructionStatisticsEntry>: call(self, __x: pair<WasmOpcode, InstructionStatisticsEntry>) -> usize = Self::call_pair_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherProfileNode as CallPair<CodeEntryAndPosition, Ptr<ProfileNode>>: call(self, __x: Ptr<pair<CodeEntryAndPosition, Ptr<ProfileNode>>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherHeapObjectHandle as CallBasicBlock<Handle_2<HeapObject>, usize>: call(self, __x: pair<Handle_2<HeapObject>, usize>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherModuleHandle as CallLoadOp<Handle_2<Module>, Ptr<UnorderedStringSet>>: call(self, __x: pair<Handle_2<Module>, Ptr<UnorderedStringSet>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherString as CallLoadOp<Handle_2<String>, Handle<Object>>: call(self, __x: pair<Handle_2<String>, Handle<Object>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherUsizePair as CallPair<Ptr<MemoryChunk>, VectorUsizePairUsize>: call(self, __x: Ptr<pair<Ptr<MemoryChunk>, VectorUsizePairUsize>>) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> CallBasicBlock<Ptr<MutablePage>, T>
    for __unordered_map_hasher<Ptr<MutablePage>, pair<Ptr<MutablePage>, T>, HashMutablePage, equal_to<Ptr<MutablePage>>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<Ptr<MutablePage>, T>) -> usize {
        __unordered_map_hasher::<Ptr<MutablePage>, pair<Ptr<MutablePage>, T>, HashMutablePage, equal_to<Ptr<MutablePage>>>::call(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherFunctionSig as CallPair<FunctionSig, ModuleTypeIndex>: call(self, __x: Ptr<pair<FunctionSig, ModuleTypeIndex>>) -> usize = Self::call_function_sig);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherEphemeronHashTable as CallPair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>: call(self, __x: Ptr<pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>>) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy, _Pred: Copy> CallBasicBlock<TaggedHeapObject, T>
    for __unordered_map_hasher<TaggedHeapObject, pair<TaggedHeapObject, T>, ObjectHasher, _Pred>
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<TaggedHeapObject, T>) -> usize {
        __unordered_map_hasher::<TaggedHeapObject, pair<TaggedHeapObject, T>, ObjectHasher, _Pred>::call(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo as CallPair<TaggedHeapObject, NativeContextTagInfo>: call(self, __x: Ptr<pair<TaggedHeapObject, NativeContextTagInfo>>) -> usize = Self::call_heap_object);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherMap as CallBasicBlock<Tagged<Map>, JSObjectFieldStats>: call(self, __x: pair<Tagged<Map>, JSObjectFieldStats>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherProcessedFeedback as CallPair<FeedbackSource, Ptr<ProcessedFeedback>>: call(self, __x: Ptr<pair<FeedbackSource, Ptr<ProcessedFeedback>>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherPropertyAccessInfo as CallPair<PropertyAccessTarget, PropertyAccessInfo>: call(self, __x: Ptr<pair<PropertyAccessTarget, PropertyAccessInfo>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherGapJumpRecordRecord as CallPair<RpoNumber, ZoneVector<GapJumpRecordRecord>>: call(self, __x: Ptr<pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherOpIndexSnapshotTableKey as CallPair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>: call(self, __x: Ptr<pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>>) -> usize = Self::call_wasm_memory_address);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey as CallPair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>: call(self, __x: Ptr<pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>>) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey as CallPair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>: call(self, __x: Ptr<pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>>) -> usize = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> CallPair<String16, T>
    for __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<String16, T>>) -> usize {
        __unordered_map_hasher::<String16, pair<String16, T>, HashString16, equal_to<String16>>::call(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherStackFrame as CallPair<CachedStackFrameKey, weak_ptr<StackFrame>>: call(self, __x: Ptr<pair<CachedStackFrameKey, weak_ptr<StackFrame>>>) -> usize = Self::call);

impl<T: Copy, U: Copy> CallBlock<Ptr<T>>
    for __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, U>, hash<Ptr<T>>, equal_to<Ptr<T>>>
where
    Ptr<T>: HashValue<T>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<T>) -> usize {
        __unordered_map_hasher::<Ptr<T>, pair<Ptr<T>, U>, hash<Ptr<T>>, equal_to<Ptr<T>>>::call_value_3::<T, T>(
            *self, __x,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherFunctionSig as CallBlock<Ptr<FunctionSig>>: call(self, __x: Ptr<FunctionSig>) -> usize = Self::call_value_3::<FunctionSig, ValueType>);

impl<T: Copy, U: Copy> hash_table::Call<Ptr<T>>
    for __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, U>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<T>) -> usize {
        __unordered_map_hasher::<Ptr<T>, pair<Ptr<T>, U>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>::call_value(*self, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> hash_table::Call<i32>
    for __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: i32) -> usize {
        __unordered_map_hasher::<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>::call_value(*self, __x)
    }
}

#[cfg(feature = "redline")]
rt::forward!(UnorderedMapHasherI32U32 as hash_table::Call<u32>: call(self, __x: u32) -> usize = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> hash_table::Call<u32>
    for __unordered_map_hasher<u32, pair<u32, vector<T, allocator<T>>>, functional::hash<u32>, equal_to<u32>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: u32) -> usize {
        __unordered_map_hasher::<u32, pair<u32, vector<T, allocator<T>>>, functional::hash<u32>, equal_to<u32>>::call_value(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32U32 as hash_table::Call<u32>: call(self, __x: u32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherUsizePtr as hash_table::Call<u32>: call(self, __x: u32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBranchHint as hash_table::Call<u32>: call(self, __x: u32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBranchHintMap as hash_table::Call<u32>: call(self, __x: u32) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherFunctionTypeFeedback as hash_table::Call<u32>: call(self, __x: u32) -> usize = Self::call_value);

impl<T: Copy> hash_table::Call<usize>
    for __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: usize) -> usize {
        __unordered_map_hasher::<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>::call_value(
            *self, __x,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CallBlock<i32> for __unordered_map_hasher<i32, pair<i32, T>, hash<i32>, equal_to<i32>> {
    #[inline(always)]
    unsafe fn call(&self, __x: i32) -> usize {
        __unordered_map_hasher::<i32, pair<i32, T>, hash<i32>, equal_to<i32>>::call_value_i32(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherNodeIsize as CallBlock<isize>: call(self, __x: isize) -> usize = Self::call_value_4);

impl<T: Copy> CallBlock<u32> for __unordered_map_hasher<u32, pair<u32, T>, hash<u32>, equal_to<u32>> {
    #[inline(always)]
    unsafe fn call(&self, __x: u32) -> usize {
        __unordered_map_hasher::<u32, pair<u32, T>, hash<u32>, equal_to<u32>>::call_value_4(*self, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CallBlock<OpIndex>
    for __unordered_map_hasher<OpIndex, pair<OpIndex, T>, hash<OpIndex>, equal_to<OpIndex>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: OpIndex) -> usize {
        __unordered_map_hasher::<OpIndex, pair<OpIndex, T>, hash<OpIndex>, equal_to<OpIndex>>::call_value_4(*self, __x)
    }
}

impl<T: Copy, U: Copy, V: Copy> CallBlock<Ptr<pair<T, U>>>
    for __unordered_map_hasher<pair<T, U>, pair<pair<T, U>, V>, hash<pair<T, U>>, equal_to<pair<T, U>>>
where
    Ptr<pair<T, U>>: HashValueNode<T, U>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<T, U>>) -> usize {
        __unordered_map_hasher::<pair<T, U>, pair<pair<T, U>, V>, hash<pair<T, U>>, equal_to<pair<T, U>>>::call_value::<
            T,
            U,
        >(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherI32ValueNode as CallBlock<Ptr<tuple_3<Ptr<ValueNode>>>>: call(self, __x: Ptr<tuple_3<Ptr<ValueNode>>>) -> usize = Self::call_value::<Ptr<ValueNode>, i32>);

impl<T: Copy> CallString<string>
    for __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<string>) -> usize {
        __unordered_map_hasher::<string, pair<string, T>, HashBasicString, equal_to<string>>::call_value(*self, __x)
    }
}

#[cfg(feature = "redline")]
rt::forward!(UnorderedMapHasherI8CharTraitsStringView as hash_table::Call<string_view>: call(self, __x: string_view) -> usize = Self::call_value);

impl<_Key: Copy, T: Copy> CallString<_Key> for __unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>>
where
    Ptr<_Key>: HashValueWithValue,
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<_Key>) -> usize {
        __unordered_map_hasher::<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>>::call_value_5(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32ContextHash as hash_table::Call<usize>: call(self, __x: usize) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherU32JSDispatchHandle as CallBlock<Ptr<JSDispatchHandle>>: call(self, __x: Ptr<JSDispatchHandle>) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherPerIsolateThreadData as hash_table::Call<ThreadId>: call(self, __x: ThreadId) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherHeapObjectUnorderedSet as hash_table::Call<Ptr<BasePage>>: call(self, __x: Ptr<BasePage>) -> usize = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> hash_table::Call<Builtin>
    for __unordered_map_hasher<Builtin, pair<Builtin, T>, HashBuiltin, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Builtin) -> usize {
        __unordered_map_hasher::<Builtin, pair<Builtin, T>, HashBuiltin, equal_to<i32>>::call_value_2(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherStringUnorderedMap as hash_table::Call<InstanceType>: call(self, __x: InstanceType) -> usize = Self::call_value_2);
#[cfg(feature = "unittests")]
rt::forward!(UnorderedMapHasherI32ScriptType as hash_table::Call<ScriptType>: call(self, __x: ScriptType) -> usize = Self::call_value_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherBytecodeSequenceNode as hash_table::Call<Bytecode>: call(self, __x: Bytecode) -> usize = Self::call_value_2);
#[cfg(feature = "testing")]
rt::forward!(UnorderedMapHasherInstructionStatisticsEntry as hash_table::Call<WasmOpcode>: call(self, __x: WasmOpcode) -> usize = Self::call_value_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherProfileNode as hash_table::Call<CodeEntryAndPosition>: call(self, __x: CodeEntryAndPosition) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherHeapObjectHandle as hash_table::Call<Handle_2<HeapObject>>: call(self, __x: Handle_2<HeapObject>) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherModuleHandle as CallBlock<Handle_2<Module>>: call(self, __x: Handle_2<Module>) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherString as CallBlock<Handle_2<String>>: call(self, __x: Handle_2<String>) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherUsizePair as hash_table::Call<Ptr<MemoryChunk>>: call(self, __x: Ptr<MemoryChunk>) -> usize = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> hash_table::Call<Ptr<MutablePage>>
    for __unordered_map_hasher<Ptr<MutablePage>, pair<Ptr<MutablePage>, T>, HashMutablePage, equal_to<Ptr<MutablePage>>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<MutablePage>) -> usize {
        __unordered_map_hasher::<Ptr<MutablePage>, pair<Ptr<MutablePage>, T>, HashMutablePage, equal_to<Ptr<MutablePage>>>::call_value(*self, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> hash_table::Call<Tagged<T>>
    for __unordered_map_hasher<Tagged<T>, pair<Tagged<T>, U>, ObjectHasher, equal_to<Tagged<T>>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Tagged<T>) -> usize {
        __unordered_map_hasher::<Tagged<T>, pair<Tagged<T>, U>, ObjectHasher, equal_to<Tagged<T>>>::call_value(
            *self, __x,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Pred: Copy> hash_table::Call<TaggedHeapObject>
    for __unordered_map_hasher<TaggedHeapObject, pair<TaggedHeapObject, T>, ObjectHasher, _Pred>
{
    #[inline(always)]
    unsafe fn call(&self, __x: TaggedHeapObject) -> usize {
        __unordered_map_hasher::<TaggedHeapObject, pair<TaggedHeapObject, T>, ObjectHasher, _Pred>::call_value(
            *self, __x,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherProcessedFeedback as CallString<FeedbackSource>: call(self, __x: Ptr<FeedbackSource>) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherPropertyAccessInfo as CallBlock<Ptr<PropertyAccessTarget>>: call(self, __x: Ptr<PropertyAccessTarget>) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherGapJumpRecordRecord as CallBlock<RpoNumber>: call(self, __x: RpoNumber) -> usize = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey as CallString<ImportWrapperCacheKey>: call(self, __x: Ptr<ImportWrapperCacheKey>) -> usize = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> CallString<String16>
    for __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<String16>) -> usize {
        __unordered_map_hasher::<String16, pair<String16, T>, HashString16, equal_to<String16>>::call_value(*self, __x)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapHasherStackFrame as hash_table::Call<CachedStackFrameKey>: call(self, __x: CachedStackFrameKey) -> usize = Self::call_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal<_Key, _Cp, _Pred, _Hash> {
    pub _empty: u8,
    pub _of: PhantomData<(_Key, _Cp, _Pred, _Hash)>,
}

#[cfg(feature = "v8")]
pub type UnorderedMapEqualIterationCount =
    __unordered_map_equal<Ptr<Block>, pair<Ptr<Block>, IterationCount>, equal_to<Ptr<Block>>, hash<Ptr<Block>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualLoopInfo =
    __unordered_map_equal<Ptr<Block>, pair<Ptr<Block>, LoopFinderLoopInfo>, equal_to<Ptr<Block>>, hash<Ptr<Block>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualSimd128ReplaceLaneOp = __unordered_map_equal<
    Ptr<LoadOp>,
    pair<Ptr<LoadOp>, Ptr<Simd128ReplaceLaneOp>>,
    equal_to<Ptr<LoadOp>>,
    hash<Ptr<LoadOp>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualOpIndexSimd128ReplaceLaneOp = __unordered_map_equal<
    Ptr<Simd128ReplaceLaneOp>,
    pair<Ptr<Simd128ReplaceLaneOp>, OpIndex>,
    equal_to<Ptr<Simd128ReplaceLaneOp>>,
    hash<Ptr<Simd128ReplaceLaneOp>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBasicBlockBasicBlock = __unordered_map_equal<
    Ptr<BasicBlock>,
    pair<Ptr<BasicBlock>, Ptr<BasicBlock>>,
    equal_to<Ptr<BasicBlock>>,
    HashPtr<Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualNodeBase = __unordered_map_equal<
    Ptr<BasicBlock>,
    PairBasicBlockConstNodeBase,
    equal_to<Ptr<BasicBlock>>,
    HashPtr<Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualGeneratorSplitEdge = __unordered_map_equal<
    Ptr<BasicBlock>,
    PairBasicBlockConstGeneratorSplitEdge,
    equal_to<Ptr<BasicBlock>>,
    HashPtr<Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBlock = __unordered_map_equal<
    Ptr<BasicBlock>,
    pair<Ptr<BasicBlock>, Ptr<Block>>,
    equal_to<Ptr<BasicBlock>>,
    hash<Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32DeoptFrame = __unordered_map_equal<
    Ptr<DeoptFrame>,
    pair<Ptr<DeoptFrame>, i32>,
    equal_to<Ptr<DeoptFrame>>,
    HashPtr<Ptr<DeoptFrame>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBasicBlockNodeBase = __unordered_map_equal<
    Ptr<NodeBase>,
    pair<Ptr<NodeBase>, Ptr<BasicBlock>>,
    equal_to<Ptr<NodeBase>>,
    HashPtr<Ptr<NodeBase>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualOpIndexNodeBase =
    __unordered_map_equal<Ptr<NodeBase>, pair<Ptr<NodeBase>, OpIndex>, equal_to<Ptr<NodeBase>>, hash<Ptr<NodeBase>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32VirtualObject = __unordered_map_equal<
    Ptr<VirtualObject>,
    pair<Ptr<VirtualObject>, i32>,
    equal_to<Ptr<VirtualObject>>,
    HashPtr<Ptr<VirtualObject>>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualInstanceTypeTree = __unordered_map_equal<
    Ptr<ClassType>,
    pair<Ptr<ClassType>, Ptr<InstanceTypeTree>>,
    equal_to<Ptr<ClassType>>,
    HashPtr<Ptr<ClassType>>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualUsizeDeclarable = __unordered_map_equal<
    Ptr<Declarable>,
    pair<Ptr<Declarable>, usize>,
    equal_to<Ptr<Declarable>>,
    HashPtr<Ptr<Declarable>>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualIdentifier = __unordered_map_equal<
    Ptr<Expression>,
    pair<Ptr<Expression>, Ptr<Identifier>>,
    equal_to<Ptr<Expression>>,
    HashPtr<Ptr<Expression>>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualSourcePosition =
    __unordered_map_equal<Ptr<Field>, pair<Ptr<Field>, SetSourcePosition>, equal_to<Ptr<Field>>, HashPtr<Ptr<Field>>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualUsizeField =
    __unordered_map_equal<Ptr<Field>, pair<Ptr<Field>, usize>, equal_to<Ptr<Field>>, HashPtr<Ptr<Field>>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualUsizeValue =
    __unordered_map_equal<Ptr<Value>, pair<Ptr<Value>, usize>, equal_to<Ptr<Value>>, HashPtr<Ptr<Value>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualDebugSideTable =
    __unordered_map_equal<Ptr<WasmCode>, PairWasmCodeConst, equal_to<Ptr<WasmCode>>, HashPtr<Ptr<WasmCode>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualU8 = __unordered_map_equal<
    Ptr<WasmCode>,
    pair<Ptr<WasmCode>, UniqueArray<u8>>,
    equal_to<Ptr<WasmCode>>,
    HashPtr<Ptr<WasmCode>>,
>;

pub type UnorderedMapEqualVoidPtr = __unordered_map_equal<
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, Ptr<Ptr<rt::c_void>>>,
    equal_to<Ptr<rt::c_void>>,
    HashPtr<Ptr<rt::c_void>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBackingStore = __unordered_map_equal<
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, weak_ptr<BackingStore>>,
    equal_to<Ptr<rt::c_void>>,
    HashPtr<Ptr<rt::c_void>>,
>;

pub type UnorderedMapEqualUsizeVoid = __unordered_map_equal<
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, usize>,
    equal_to<Ptr<rt::c_void>>,
    HashPtr<Ptr<rt::c_void>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualPageMemoryRegion = __unordered_map_equal<
    Ptr<PageMemoryRegion>,
    PairPageMemoryRegionConst,
    equal_to<Ptr<PageMemoryRegion>>,
    HashPtr<Ptr<PageMemoryRegion>>,
>;

pub type UnorderedMapEqualI32I32 = __unordered_map_equal<i32, pair<i32, i32>, equal_to<i32>, functional::hash<i32>>;

impl<_Key: Copy, T: Copy, _Hash: Copy> __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, _Hash> {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.p().cast::<equal_to<_Key>>().assign(equal_to::<_Key> { _empty: 0, _of: PhantomData });
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.p().cast::<equal_to<_Key>>().assign_move(equal_to::<_Key> { _empty: 0, _of: PhantomData });
        self.p()
    }

    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<_Key, T>>, __y: Ptr<pair<_Key, T>>) -> bool
    where
        equal_to<_Key>: operator::Call<_Key>,
    {
        <equal_to<_Key> as operator::Call<_Key>>::call(
            &equal_to::<_Key> { _empty: 0, _of: PhantomData },
            __x.first,
            __y.first,
        )
    }

    #[inline]
    pub unsafe fn call_3(self, __x: pair<_Key, T>, __y: pair<_Key, T>) -> bool
    where
        equal_to<_Key>: operator::Call<_Key>,
    {
        <equal_to<_Key> as operator::Call<_Key>>::call(
            &equal_to::<_Key> { _empty: 0, _of: PhantomData },
            __x.first,
            __y.first,
        )
    }

    #[inline]
    pub unsafe fn call_2(self, __x: Ptr<pair<_Key, T>>, __y: Ptr<pair<_Key, T>>) -> bool
    where
        equal_to<_Key>: operator::Call<Ptr<_Key>>,
    {
        <equal_to<_Key> as operator::Call<Ptr<_Key>>>::call(
            &equal_to::<_Key> { _empty: 0, _of: PhantomData },
            __x.first.p(),
            __y.first.p(),
        )
    }

    #[inline]
    pub unsafe fn call_value_3(self, __x: Ptr<pair<_Key, T>>, __y: _Key) -> bool
    where
        equal_to<_Key>: operator::Call<_Key>,
    {
        <equal_to<_Key> as operator::Call<_Key>>::call(
            &equal_to::<_Key> { _empty: 0, _of: PhantomData },
            __x.first,
            __y,
        )
    }

    #[inline]
    pub unsafe fn call_value(self, __x: pair<_Key, T>, __y: _Key) -> bool
    where
        equal_to<_Key>: operator::Call<_Key>,
    {
        <equal_to<_Key> as operator::Call<_Key>>::call(
            &equal_to::<_Key> { _empty: 0, _of: PhantomData },
            __x.first,
            __y,
        )
    }

    #[inline]
    pub unsafe fn call_value_2(self, __x: Ptr<pair<_Key, T>>, __y: Ptr<_Key>) -> bool
    where
        equal_to<_Key>: operator::Call<Ptr<_Key>>,
    {
        <equal_to<_Key> as operator::Call<Ptr<_Key>>>::call(
            &equal_to::<_Key> { _empty: 0, _of: PhantomData },
            __x.first.p(),
            __y,
        )
    }
}

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32Map =
    __unordered_map_equal<i32, pair<i32, MapV8InspectorSessionImpl>, equal_to<i32>, functional::hash<i32>>;

pub type UnorderedMapEqualBuiltin =
    __unordered_map_equal<i32, pair<i32, SetI32AllocatorI32>, equal_to<i32>, functional::hash<i32>>;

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
    __unordered_map_equal<i32, pair<i32, Handle_2<ScopeInfo>>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualScopeInfoTagged =
    __unordered_map_equal<i32, pair<i32, Tagged<ScopeInfo>>, equal_to<i32>, functional::hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualConstant = __unordered_map_equal<i32, pair<i32, Constant>, equal_to<i32>, hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualScheduleGraphNode =
    __unordered_map_equal<i32, pair<i32, Ptr<ScheduleGraphNode>>, equal_to<i32>, hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualNodeI32 = __unordered_map_equal<i32, pair<i32, Ptr<Node>>, equal_to<i32>, hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualValueNode =
    __unordered_map_equal<i32, pair<i32, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>, equal_to<i32>, hash<i32>>;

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
    __unordered_map_equal<isize, pair<isize, Ptr<Node>>, equal_to<isize>, hash<isize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI8I32 =
    __unordered_map_equal<pair<i32, i8>, pair<pair<i32, i8>, Ptr<Node>>, equal_to<pair<i32, i8>>, hash<pair<i32, i8>>>;

pub type UnorderedMapEqualI32I32Pair =
    __unordered_map_equal<pair<i32, i32>, pair<pair<i32, i32>, i32>, equal_to<pair<i32, i32>>, hash<pair<i32, i32>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI8Isize = __unordered_map_equal<
    pair<isize, i8>,
    pair<pair<isize, i8>, Ptr<Node>>,
    equal_to<pair<isize, i8>>,
    hash<pair<isize, i8>>,
>;

#[cfg(feature = "cctest")]
pub type UnorderedMapEqualI8CharTraitsCcTest =
    __unordered_map_equal<string, pair<string, Ptr<CcTest>>, equal_to<string>, HashBasicString>;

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
pub type UnorderedMapEqualI8CharTraitsLocalLabel = __unordered_map_equal<
    string,
    pair<string, optional_2<Ptr<Binding<LocalLabel>>>>,
    equal_to<string>,
    HashBasicString,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualI8CharTraitsLocalValue = __unordered_map_equal<
    string,
    pair<string, optional_2<Ptr<Binding<LocalValue>>>>,
    equal_to<string>,
    HashBasicString,
>;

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
    __unordered_map_equal<string, pair<string, Ptr<TestSuite>>, equal_to<string>, HashBasicString>;

pub type UnorderedMapEqualI8CharTraitsUsize =
    __unordered_map_equal<string, pair<string, usize>, equal_to<string>, HashBasicString>;

#[cfg(feature = "shell")]
pub type UnorderedMapEqualI8CharTraitsCounter =
    __unordered_map_equal<string, pair<string, Ptr<Counter>>, equal_to<string>, HashBasicString>;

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
    tuple_3<Ptr<ValueNode>>,
    pair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>,
    equal_to<tuple_3<Ptr<ValueNode>>>,
    hash<tuple_3<Ptr<ValueNode>>>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualTypeType =
    __unordered_map_equal<TypeVector, pair<TypeVector, Ptr<Type>>, equal_to<TypeVector>, hash<TypeVector>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualTypeCallable =
    __unordered_map_equal<TypeVector, pair<TypeVector, Ptr<Callable>>, equal_to<TypeVector>, hash<TypeVector>>;

pub type UnorderedMapEqualI32U32 = __unordered_map_equal<u32, pair<u32, i32>, equal_to<u32>, functional::hash<u32>>;

pub type UnorderedMapEqualI32U32_2 = __unordered_map_equal<u32, pair<u32, i32>, equal_to<u32>, hash<u32>>;

pub type UnorderedMapEqualU32Vector = __unordered_map_equal<u32, PairU32ConstU32, equal_to<u32>, functional::hash<u32>>;

pub type UnorderedMapEqualUsizeVectorU32 =
    __unordered_map_equal<u32, PairU32ConstUsize, equal_to<u32>, functional::hash<u32>>;

pub type UnorderedMapEqualU32U32 = __unordered_map_equal<u32, pair<u32, u32>, equal_to<u32>, functional::hash<u32>>;

pub type UnorderedMapEqualUsizePtr =
    __unordered_map_equal<u32, pair<u32, Ptr<usize>>, equal_to<u32>, functional::hash<u32>>;

pub type UnorderedMapEqualBranchHint =
    __unordered_map_equal<u32, pair<u32, BranchHint>, equal_to<u32>, functional::hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualFixedUInt16Array =
    __unordered_map_equal<u32, pair<u32, Handle_2<FixedUInt16Array>>, equal_to<u32>, hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCharacterRange =
    __unordered_map_equal<u32, pair<u32, Ptr<ZoneList<CharacterRange>>>, equal_to<u32>, hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualVariableTrackerState =
    __unordered_map_equal<u32, pair<u32, VariableTrackerState>, equal_to<u32>, hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualVirtualObject =
    __unordered_map_equal<u32, pair<u32, Ptr<escape_analysis::VirtualObject>>, equal_to<u32>, hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBranchHintMap =
    __unordered_map_equal<u32, pair<u32, BranchHintMap>, equal_to<u32>, functional::hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualFunctionTypeFeedback =
    __unordered_map_equal<u32, pair<u32, FunctionTypeFeedback>, equal_to<u32>, functional::hash<u32>>;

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
    __unordered_map_equal<usize, pair<usize, Ptr<Cancelable>>, equal_to<usize>, functional::hash<usize>>;

pub type UnorderedMapEqualVoidUsize =
    __unordered_map_equal<usize, pair<usize, Ptr<rt::c_void>>, equal_to<usize>, functional::hash<usize>>;

#[cfg(feature = "shell")]
pub type UnorderedMapEqualModuleGlobal = __unordered_map_equal<
    Global<v8_script::Module>,
    pair<Global<v8_script::Module>, string>,
    equal_to<Global<v8_script::Module>>,
    ModuleGlobalHash,
>;

#[cfg(feature = "shell")]
pub type UnorderedMapEqualDelayedTaskRunner = __unordered_map_equal<
    Ptr<TaskRunner>,
    pair<Ptr<TaskRunner>, weak_ptr<DelayedTaskRunner>>,
    equal_to<Ptr<TaskRunner>>,
    HashPtr<Ptr<TaskRunner>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualU32JSDispatchHandle =
    __unordered_map_equal<JSDispatchHandle, pair<JSDispatchHandle, u32>, equal_to<JSDispatchHandle>, HashStrongAlias>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualPerIsolateThreadData = __unordered_map_equal<
    ThreadId,
    pair<ThreadId, Ptr<PerIsolateThreadData>>,
    equal_to<ThreadId>,
    ThreadDataTableHasher,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualHeapObjectUnorderedSet =
    __unordered_map_equal<Ptr<BasePage>, PairBasePageConst, equal_to<Ptr<BasePage>>, HashBasePage>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32UnorderedMap =
    __unordered_map_equal<Builtin, pair<Builtin, UnorderedMapBuiltin>, equal_to<i32>, HashBuiltin>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCallProbabilities =
    __unordered_map_equal<Builtin, pair<Builtin, CallProbabilities>, equal_to<i32>, HashBuiltin>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualU32Builtin = __unordered_map_equal<Builtin, pair<i32, u32>, equal_to<i32>, HashBuiltin>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCallProbability =
    __unordered_map_equal<Builtin, pair<Builtin, CallProbability>, equal_to<i32>, HashBuiltin>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCluster =
    __unordered_map_equal<Builtin, pair<Builtin, Ptr<Cluster>>, equal_to<i32>, HashBuiltin>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualProfileNode = __unordered_map_equal<
    CodeEntryAndPosition,
    pair<CodeEntryAndPosition, Ptr<ProfileNode>>,
    ProfileNodeEquals,
    ProfileNodeHasher,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualHeapObjectHandle = __unordered_map_equal<
    Handle_2<HeapObject>,
    pair<Handle_2<HeapObject>, usize>,
    HandleEqualTo<HeapObject>,
    HandleHash<HeapObject>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualModuleHandle = __unordered_map_equal<
    Handle_2<Module>,
    pair<Handle_2<Module>, Ptr<UnorderedStringSet>>,
    ModuleHandleEqual,
    ModuleHandleHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualString = __unordered_map_equal<
    Handle_2<String>,
    pair<Handle_2<String>, Handle<Object>>,
    StringHandleEqual,
    StringHandleHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualStringUnorderedMap = __unordered_map_equal<
    InstanceType,
    pair<InstanceType, UnorderedMapI32String>,
    equal_to<u16>,
    functional::hash<InstanceType>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualIsolateInfo =
    __unordered_map_equal<Ptr<Isolate>, PairIsolateConstIsolateInfo, equal_to<Ptr<Isolate>>, HashPtr<Ptr<Isolate>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCpuProfiler = __unordered_map_equal<
    Ptr<Isolate>,
    pair<Ptr<Isolate>, Ptr<CpuProfiler>>,
    equal_to<Ptr<Isolate>>,
    HashPtr<Ptr<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualWasmGCForegroundTask = __unordered_map_equal<
    Ptr<Isolate>,
    pair<Ptr<Isolate>, Ptr<WasmGCForegroundTask>>,
    equal_to<Ptr<Isolate>>,
    HashPtr<Ptr<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualPerIsolateDebugData = __unordered_map_equal<
    Ptr<Isolate>,
    pair<Ptr<Isolate>, PerIsolateDebugData>,
    equal_to<Ptr<Isolate>>,
    HashPtr<Ptr<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualUsizePair = __unordered_map_equal<
    Ptr<MemoryChunk>,
    pair<Ptr<MemoryChunk>, VectorUsizePairUsize>,
    equal_to<Ptr<MemoryChunk>>,
    HashMemoryChunk_2,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualIsize =
    __unordered_map_equal<Ptr<MutablePage>, pair<Ptr<MutablePage>, isize>, equal_to<Ptr<MutablePage>>, HashMutablePage>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualTypedSlots =
    __unordered_map_equal<Ptr<MutablePage>, PairMutablePage, equal_to<Ptr<MutablePage>>, HashMutablePage>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualSamplingHeapProfilerSample = __unordered_map_equal<
    Ptr<SamplingHeapProfilerSample>,
    PairSamplingHeapProfilerSampleConst,
    equal_to<Ptr<SamplingHeapProfilerSample>>,
    HashPtr<Ptr<SamplingHeapProfilerSample>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32Scope =
    __unordered_map_equal<Ptr<Scope>, pair<Ptr<Scope>, i32>, equal_to<Ptr<Scope>>, HashPtr<Ptr<Scope>>>;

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
    __unordered_map_equal<TaggedHeapObject, pair<TaggedHeapObject, Ptr<i8>>, KeyEqualSafe, ObjectHasher>;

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
    pair<FeedbackSource, Ptr<ProcessedFeedback>>,
    FeedbackSourceEqual,
    FeedbackSourceHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCachedStateValues = __unordered_map_equal<
    FrameStateInput,
    pair<FrameStateInput, Ptr<CachedStateValues>>,
    FrameStateInputEqual,
    FrameStateInputHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBool =
    __unordered_map_equal<Ptr<Node>, pair<Ptr<Node>, bool>, equal_to<Ptr<Node>>, hash<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32Node =
    __unordered_map_equal<Ptr<Node>, pair<Ptr<Node>, i32>, equal_to<Ptr<Node>>, hash<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualNodeVector =
    __unordered_map_equal<Ptr<Node>, pair<Ptr<Node>, NodeVector>, equal_to<Ptr<Node>>, hash<Ptr<Node>>>;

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
    __unordered_map_equal<OpIndex, pair<OpIndex, ZoneVector<Ptr<PackNode>>>, equal_to<OpIndex>, hash<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualShufflePackNode =
    __unordered_map_equal<OpIndex, pair<OpIndex, ZoneVector<Ptr<ShufflePackNode>>>, equal_to<OpIndex>, hash<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualPackNode =
    __unordered_map_equal<OpIndex, pair<OpIndex, Ptr<PackNode>>, equal_to<OpIndex>, hash<OpIndex>>;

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
    Ptr<InlinedAllocation>,
    pair<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>,
    equal_to<Ptr<InlinedAllocation>>,
    hash<Ptr<InlinedAllocation>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualBytecodeSequenceNode =
    __unordered_map_equal<Bytecode, PairBytecodeConst, equal_to<Bytecode>, functional::hash<Bytecode>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapEqualUsizeCallable =
    __unordered_map_equal<Ptr<Callable>, pair<Ptr<Callable>, usize>, equal_to<Ptr<Callable>>, HashPtr<Ptr<Callable>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualAsyncCompileJob = __unordered_map_equal<
    Ptr<AsyncCompileJob>,
    PairAsyncCompileJobConst,
    equal_to<Ptr<AsyncCompileJob>>,
    HashPtr<Ptr<AsyncCompileJob>>,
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
    Ptr<NativeModule>,
    PairNativeModulePtr,
    equal_to<Ptr<NativeModule>>,
    HashPtr<Ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualWeakScriptHandle = __unordered_map_equal<
    Ptr<NativeModule>,
    PairNativeModuleConstWeakScriptHandle,
    equal_to<Ptr<NativeModule>>,
    HashPtr<Ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualWasmCode = __unordered_map_equal<
    Ptr<NativeModule>,
    PairNativeModuleConstWasmCode,
    equal_to<Ptr<NativeModule>>,
    HashPtr<Ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualCodeToLogPerModule = __unordered_map_equal<
    Ptr<NativeModule>,
    pair<Ptr<NativeModule>, CodeToLogPerModule>,
    equal_to<Ptr<NativeModule>>,
    HashPtr<Ptr<NativeModule>>,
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
    __unordered_map_equal<String16, pair<String16, Ptr<PropertyPreview>>, equal_to<String16>, HashString16>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualStackFrame = __unordered_map_equal<
    CachedStackFrameKey,
    pair<CachedStackFrameKey, weak_ptr<StackFrame>>,
    CachedStackFrameKeyEqual,
    CachedStackFrameKeyHash,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32V8DebuggerAgentImpl = __unordered_map_equal<
    Ptr<V8DebuggerAgentImpl>,
    pair<Ptr<V8DebuggerAgentImpl>, i32>,
    equal_to<Ptr<V8DebuggerAgentImpl>>,
    HashPtr<Ptr<V8DebuggerAgentImpl>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualI32V8RuntimeAgentImpl = __unordered_map_equal<
    Ptr<V8RuntimeAgentImpl>,
    pair<Ptr<V8RuntimeAgentImpl>, i32>,
    equal_to<Ptr<V8RuntimeAgentImpl>>,
    HashPtr<Ptr<V8RuntimeAgentImpl>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualAsyncStackTraceVoid = __unordered_map_equal<
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, weak_ptr<AsyncStackTrace>>,
    equal_to<Ptr<rt::c_void>>,
    HashPtr<Ptr<rt::c_void>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapEqualSerializerReference = __unordered_map_equal<
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, SerializerReference>,
    equal_to<Ptr<rt::c_void>>,
    HashPtr<Ptr<rt::c_void>>,
>;

pub type UnorderedMapEqualVoidVoid = __unordered_map_equal<
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, Ptr<rt::c_void>>,
    equal_to<Ptr<rt::c_void>>,
    HashPtr<Ptr<rt::c_void>>,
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

impl<T: Copy, U: Copy, V: Copy> CallBlockPair<Ptr<T>, U>
    for __unordered_map_equal<Ptr<T>, pair<Ptr<T>, U>, equal_to<Ptr<T>>, V>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<Ptr<T>, U>>, __y: Ptr<pair<Ptr<T>, U>>) -> bool {
        __unordered_map_equal::<Ptr<T>, pair<Ptr<T>, U>, equal_to<Ptr<T>>, V>::call(*self, __x, __y)
    }
}

impl<T: Copy, U: Copy> CallBlockPair<i32, T> for __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, U> {
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<i32, T>>, __y: Ptr<pair<i32, T>>) -> bool {
        __unordered_map_equal::<i32, pair<i32, T>, equal_to<i32>, U>::call(*self, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualI8Isize as CallBlockPair<pair<isize, i8>, Ptr<Node>>: call(self, __x: Ptr<pair<pair<isize, i8>, Ptr<Node>>>, __y: Ptr<pair<pair<isize, i8>, Ptr<Node>>>) -> bool = Self::call);
#[cfg(feature = "redline")]
rt::forward!(UnorderedMapEqualI8CharTraitsStringView as CallBlockPair<string_view, BindingInfo>: call(self, __x: Ptr<pair<string_view, BindingInfo>>, __y: Ptr<pair<string_view, BindingInfo>>) -> bool = Self::call);

impl<T: Copy, U: Copy> CallBlockPair<u32, T> for __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, U> {
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<u32, T>>, __y: Ptr<pair<u32, T>>) -> bool {
        __unordered_map_equal::<u32, pair<u32, T>, equal_to<u32>, U>::call(*self, __x, __y)
    }
}

impl<T: Copy> CallBlockPair<usize, T>
    for __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<usize, T>>, __y: Ptr<pair<usize, T>>) -> bool {
        __unordered_map_equal::<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>::call(*self, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualStringUnorderedMap as CallBlockPair<InstanceType, UnorderedMapI32String>: call(self, __x: Ptr<pair<InstanceType, UnorderedMapI32String>>, __y: Ptr<pair<InstanceType, UnorderedMapI32String>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualEphemeronHashTable as CallBlockPair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>: call(self, __x: Ptr<pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>>, __y: Ptr<pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo as CallBlockPair<TaggedHeapObject, NativeContextTagInfo>: call(self, __x: Ptr<pair<TaggedHeapObject, NativeContextTagInfo>>, __y: Ptr<pair<TaggedHeapObject, NativeContextTagInfo>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualGapJumpRecordRecord as CallBlockPair<RpoNumber, ZoneVector<GapJumpRecordRecord>>: call(self, __x: Ptr<pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>>, __y: Ptr<pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>>) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> CallBlockPair<OpIndex, T>
    for __unordered_map_equal<OpIndex, pair<OpIndex, T>, equal_to<OpIndex>, hash<OpIndex>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<OpIndex, T>>, __y: Ptr<pair<OpIndex, T>>) -> bool {
        __unordered_map_equal::<OpIndex, pair<OpIndex, T>, equal_to<OpIndex>, hash<OpIndex>>::call(*self, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualOpIndexSnapshotTableKey as CallBlockPair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>: call(self, __x: Ptr<pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>>, __y: Ptr<pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey as CallBlockPair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>: call(self, __x: Ptr<pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>>, __y: Ptr<pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>>) -> bool = Self::call);

impl<_Key: Copy, T: Copy, _Hash: Copy> CallLoadOpWithLoadOpPair<_Key, T>
    for __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, _Hash>
where
    equal_to<_Key>: operator::Call<_Key>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<_Key, T>, __y: pair<_Key, T>) -> bool {
        __unordered_map_equal::<_Key, pair<_Key, T>, equal_to<_Key>, _Hash>::call_3(*self, __x, __y)
    }
}

impl<T: Copy> CallBlockPair<string, T>
    for __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<string, T>>, __y: Ptr<pair<string, T>>) -> bool {
        __unordered_map_equal::<string, pair<string, T>, equal_to<string>, HashBasicString>::call_2(*self, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualI32ValueNode as CallBlockPair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>: call(self, __x: Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>>, __y: Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>>) -> bool = Self::call_2);
#[cfg(feature = "shell")]
rt::forward!(UnorderedMapEqualModuleGlobal as CallBlockPair<Global<v8_script::Module>, string>: call(self, __x: Ptr<pair<Global<v8_script::Module>, string>>, __y: Ptr<pair<Global<v8_script::Module>, string>>) -> bool = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualFunctionSig as CallBlockPair<FunctionSig, ModuleTypeIndex>: call(self, __x: Ptr<pair<FunctionSig, ModuleTypeIndex>>, __y: Ptr<pair<FunctionSig, ModuleTypeIndex>>) -> bool = Self::call_2);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualWasmWrapperHandleWeakPtrImportWrapperCacheKey as CallBlockPair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>: call(self, __x: Ptr<pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>>, __y: Ptr<pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>>) -> bool = Self::call_2);

#[cfg(feature = "v8")]
impl<T: Copy> CallBlockPair<String16, T>
    for __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<String16, T>>, __y: Ptr<pair<String16, T>>) -> bool {
        __unordered_map_equal::<String16, pair<String16, T>, equal_to<String16>, HashString16>::call_2(*self, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualProfileNode as CallBlockPair<CodeEntryAndPosition, Ptr<ProfileNode>>: call(self, __x: Ptr<pair<CodeEntryAndPosition, Ptr<ProfileNode>>>, __y: Ptr<pair<CodeEntryAndPosition, Ptr<ProfileNode>>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualHeapObjectHandle as CallLoadOpWithLoadOpPair<Handle_2<HeapObject>, usize>: call(self, __x: pair<Handle_2<HeapObject>, usize>, __y: pair<Handle_2<HeapObject>, usize>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualModuleHandle as CallLoadOpWithLoadOpPair<Handle_2<Module>, Ptr<UnorderedStringSet>>: call(self, __x: pair<Handle_2<Module>, Ptr<UnorderedStringSet>>, __y: pair<Handle_2<Module>, Ptr<UnorderedStringSet>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualString as CallLoadOpWithLoadOpPair<Handle_2<String>, Handle<Object>>: call(self, __x: pair<Handle_2<String>, Handle<Object>>, __y: pair<Handle_2<String>, Handle<Object>>) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> CallLoadOpWithLoadOpPair<TaggedHeapObject, T>
    for __unordered_map_equal<TaggedHeapObject, pair<TaggedHeapObject, T>, KeyEqualSafe, ObjectHasher>
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<TaggedHeapObject, T>, __y: pair<TaggedHeapObject, T>) -> bool {
        __unordered_map_equal::<TaggedHeapObject, pair<TaggedHeapObject, T>, KeyEqualSafe, ObjectHasher>::call(
            *self, __x, __y,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualProcessedFeedback as CallBlockPair<FeedbackSource, Ptr<ProcessedFeedback>>: call(self, __x: Ptr<pair<FeedbackSource, Ptr<ProcessedFeedback>>>, __y: Ptr<pair<FeedbackSource, Ptr<ProcessedFeedback>>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualPropertyAccessInfo as CallBlockPair<PropertyAccessTarget, PropertyAccessInfo>: call(self, __x: Ptr<pair<PropertyAccessTarget, PropertyAccessInfo>>, __y: Ptr<pair<PropertyAccessTarget, PropertyAccessInfo>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualStackFrame as CallBlockPair<CachedStackFrameKey, weak_ptr<StackFrame>>: call(self, __x: Ptr<pair<CachedStackFrameKey, weak_ptr<StackFrame>>>, __y: Ptr<pair<CachedStackFrameKey, weak_ptr<StackFrame>>>) -> bool = Self::call);

impl<_Key: Copy, T: Copy, _Hash: Copy> CallBlockPairBlock<_Key, T>
    for __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, _Hash>
where
    equal_to<_Key>: operator::Call<_Key>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<_Key, T>>, __y: _Key) -> bool {
        __unordered_map_equal::<_Key, pair<_Key, T>, equal_to<_Key>, _Hash>::call_value_3(*self, __x, __y)
    }
}

impl<_Key: Copy, T: Copy, _Hash: Copy> CallLoadOpWithLoadOp<_Key, T>
    for __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, _Hash>
where
    equal_to<_Key>: operator::Call<_Key>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<_Key, T>, __y: _Key) -> bool {
        __unordered_map_equal::<_Key, pair<_Key, T>, equal_to<_Key>, _Hash>::call_value(*self, __x, __y)
    }
}

impl<_Key: Copy, T: Copy, _Hash: Copy> CallStringPair<_Key, T>
    for __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, _Hash>
where
    equal_to<_Key>: operator::Call<Ptr<_Key>>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<_Key, T>>, __y: Ptr<_Key>) -> bool {
        __unordered_map_equal::<_Key, pair<_Key, T>, equal_to<_Key>, _Hash>::call_value_2(*self, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualProfileNode as CallBlockPairBlock<CodeEntryAndPosition, Ptr<ProfileNode>>: call(self, __x: Ptr<pair<CodeEntryAndPosition, Ptr<ProfileNode>>>, __y: CodeEntryAndPosition) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualHeapObjectHandle as CallLoadOpWithLoadOp<Handle_2<HeapObject>, usize>: call(self, __x: pair<Handle_2<HeapObject>, usize>, __y: Handle_2<HeapObject>) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualModuleHandle as CallLoadOpWithLoadOp<Handle_2<Module>, Ptr<UnorderedStringSet>>: call(self, __x: pair<Handle_2<Module>, Ptr<UnorderedStringSet>>, __y: Handle_2<Module>) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualString as CallLoadOpWithLoadOp<Handle_2<String>, Handle<Object>>: call(self, __x: pair<Handle_2<String>, Handle<Object>>, __y: Handle_2<String>) -> bool = Self::call_value);

#[cfg(feature = "v8")]
impl<T: Copy> CallLoadOpWithLoadOp<TaggedHeapObject, T>
    for __unordered_map_equal<TaggedHeapObject, pair<TaggedHeapObject, T>, KeyEqualSafe, ObjectHasher>
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<TaggedHeapObject, T>, __y: TaggedHeapObject) -> bool {
        __unordered_map_equal::<TaggedHeapObject, pair<TaggedHeapObject, T>, KeyEqualSafe, ObjectHasher>::call_value(
            *self, __x, __y,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualProcessedFeedback as CallBlockPairBlock<FeedbackSource, Ptr<ProcessedFeedback>>: call(self, __x: Ptr<pair<FeedbackSource, Ptr<ProcessedFeedback>>>, __y: FeedbackSource) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualPropertyAccessInfo as CallStringPair<PropertyAccessTarget, PropertyAccessInfo>: call(self, __x: Ptr<pair<PropertyAccessTarget, PropertyAccessInfo>>, __y: Ptr<PropertyAccessTarget>) -> bool = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(UnorderedMapEqualStackFrame as CallBlockPairBlock<CachedStackFrameKey, weak_ptr<StackFrame>>: call(self, __x: Ptr<pair<CachedStackFrameKey, weak_ptr<StackFrame>>>, __y: CachedStackFrameKey) -> bool = Self::call_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator<_HashIterator> {
    pub __i: _HashIterator,
}

impl<T: Copy, U: Copy> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: __hash_iterator::new() } }

    #[inline]
    pub unsafe fn from___hash_value_type(
        __i: __hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    ) -> Self {
        Self { __i }
    }

    #[inline]
    pub unsafe fn deref(self) -> Ptr<pair<T, U>> { self.__i.deref() }

    #[inline]
    pub unsafe fn arrow(self) -> Ptr<pair<T, U>> { pointer_traits::<Ptr<pair<T, U>>>::pointer_to(self.__i.deref()) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.__i.inc();
        self.p()
    }

    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let t = *self;
        self.inc();
        t
    }
}

#[inline]
pub unsafe fn eq<T: Copy, U: Copy>(
    __x: __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>,
    __y: __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>,
) -> bool {
    hash_table::eq(__x.__i, __y.__i)
}

rt::leads!([T: Copy, U: Copy] __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>> => pair<T, U>, |this| this.arrow());

impl<T: Copy, U: Copy> New
    for __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
{
    #[inline(always)]
    unsafe fn new() -> Self {
        __hash_map_iterator::<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::new()
    }
}

impl<T: Copy, U: Copy> NewWithWrapperTypeInfo<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
    for __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
{
    #[inline(always)]
    unsafe fn new(__i: __hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>) -> Self {
        __hash_map_iterator::<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::from___hash_value_type(__i)
    }
}

impl<T: Copy, U: Copy> EqUsize<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
    for __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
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
    __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
{
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: __hash_const_iterator::new() } }

    #[inline]
    pub unsafe fn from___hash_value_type(
        __i: __hash_const_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    ) -> Self {
        Self { __i }
    }

    #[inline]
    pub unsafe fn from___hash_value_type_hash_iterator(
        __i: __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>,
    ) -> Self {
        Self { __i: __hash_const_iterator::from___hash_node(__i.__i) }
    }

    #[inline]
    pub unsafe fn deref(self) -> Ptr<pair<T, U>> { self.__i.deref() }

    #[inline]
    pub unsafe fn arrow(self) -> Ptr<pair<T, U>> { pointer_traits::<Ptr<pair<T, U>>>::pointer_to(self.__i.deref()) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.__i.inc();
        self.p()
    }
}

#[inline]
pub unsafe fn eq_hash_const_iterator<T: Copy, U: Copy>(
    __x: __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>,
    __y: __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>,
) -> bool {
    hash_table::eq_hash_const_iterator(__x.__i, __y.__i)
}

rt::leads!([T: Copy, U: Copy] __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>> => pair<T, U>, |this| this.arrow());

impl<T: Copy, U: Copy> v8_maybe::New
    for __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
{
    #[inline(always)]
    unsafe fn new() -> Self {
        __hash_map_const_iterator::<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::new()
    }
}

impl<T: Copy, U: Copy> EqUsize<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
    for __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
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
pub type UnorderedMapSimd128ReplaceLaneOp =
    UnorderedMapPairZoneAllocator<Ptr<LoadOp>, Ptr<Simd128ReplaceLaneOp>, hash<Ptr<LoadOp>>, equal_to<Ptr<LoadOp>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapOpIndexSimd128ReplaceLaneOp = UnorderedMapPairZoneAllocator<
    Ptr<Simd128ReplaceLaneOp>,
    OpIndex,
    hash<Ptr<Simd128ReplaceLaneOp>>,
    equal_to<Ptr<Simd128ReplaceLaneOp>>,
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
    unordered_map<Ptr<BasicBlock>, Ptr<BasicBlock>, HashPtr<Ptr<BasicBlock>>, equal_to<Ptr<BasicBlock>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapNodeBase = unordered_map<
    Ptr<BasicBlock>,
    vector<Ptr<NodeBase>, allocator<Ptr<NodeBase>>>,
    HashPtr<Ptr<BasicBlock>>,
    equal_to<Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapGeneratorSplitEdge = unordered_map<
    Ptr<BasicBlock>,
    vector<GeneratorSplitEdge, allocator<GeneratorSplitEdge>>,
    HashPtr<Ptr<BasicBlock>>,
    equal_to<Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapBlock =
    UnorderedMapPairZoneAllocator<Ptr<BasicBlock>, Ptr<Block>, hash<Ptr<BasicBlock>>, equal_to<Ptr<BasicBlock>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32DeoptFrame =
    unordered_map<Ptr<DeoptFrame>, i32, HashPtr<Ptr<DeoptFrame>>, equal_to<Ptr<DeoptFrame>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapBasicBlockNodeBase =
    unordered_map<Ptr<NodeBase>, Ptr<BasicBlock>, HashPtr<Ptr<NodeBase>>, equal_to<Ptr<NodeBase>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapOpIndexNodeBase =
    UnorderedMapPairZoneAllocator<Ptr<NodeBase>, OpIndex, hash<Ptr<NodeBase>>, equal_to<Ptr<NodeBase>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32VirtualObject =
    unordered_map<Ptr<VirtualObject>, i32, HashPtr<Ptr<VirtualObject>>, equal_to<Ptr<VirtualObject>>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapInstanceTypeTree =
    unordered_map<Ptr<ClassType>, Ptr<InstanceTypeTree>, HashPtr<Ptr<ClassType>>, equal_to<Ptr<ClassType>>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapUsizeDeclarable =
    unordered_map<Ptr<Declarable>, usize, HashPtr<Ptr<Declarable>>, equal_to<Ptr<Declarable>>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapIdentifier =
    unordered_map<Ptr<Expression>, Ptr<Identifier>, HashPtr<Ptr<Expression>>, equal_to<Ptr<Expression>>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapSourcePosition =
    unordered_map<Ptr<Field>, SetSourcePosition, HashPtr<Ptr<Field>>, equal_to<Ptr<Field>>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapUsizeField = unordered_map<Ptr<Field>, usize, HashPtr<Ptr<Field>>, equal_to<Ptr<Field>>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapUsizeValue = unordered_map<Ptr<Value>, usize, HashPtr<Ptr<Value>>, equal_to<Ptr<Value>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapDebugSideTable = unordered_map<
    Ptr<WasmCode>,
    unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
    HashPtr<Ptr<WasmCode>>,
    equal_to<Ptr<WasmCode>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapU8 =
    unordered_map<Ptr<WasmCode>, UniqueArray<u8>, HashPtr<Ptr<WasmCode>>, equal_to<Ptr<WasmCode>>>;

pub type UnorderedMapVoidPtr =
    unordered_map<Ptr<rt::c_void>, Ptr<Ptr<rt::c_void>>, HashPtr<Ptr<rt::c_void>>, equal_to<Ptr<rt::c_void>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapBackingStore =
    unordered_map<Ptr<rt::c_void>, weak_ptr<BackingStore>, HashPtr<Ptr<rt::c_void>>, equal_to<Ptr<rt::c_void>>>;

pub type UnorderedMapUsizeVoid =
    unordered_map<Ptr<rt::c_void>, usize, HashPtr<Ptr<rt::c_void>>, equal_to<Ptr<rt::c_void>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapPageMemoryRegion = unordered_map<
    Ptr<PageMemoryRegion>,
    unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>,
    HashPtr<Ptr<PageMemoryRegion>>,
    equal_to<Ptr<PageMemoryRegion>>,
>;

pub type UnorderedMapI32I32 = unordered_map<i32, i32, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32Map = unordered_map<i32, MapV8InspectorSessionImpl, functional::hash<i32>, equal_to<i32>>;

pub type UnorderedMapBuiltin = unordered_map<i32, SetI32AllocatorI32, functional::hash<i32>, equal_to<i32>>;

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
    unordered_map<i32, vector<Ptr<Sampler>, allocator<Ptr<Sampler>>>, functional::hash<i32>, equal_to<i32>>;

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
pub type UnorderedMapScopeInfoHandle = unordered_map<i32, Handle_2<ScopeInfo>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapScopeInfoTagged = unordered_map<i32, Tagged<ScopeInfo>, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapValueNode =
    UnorderedMapPairZoneAllocator<i32, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>, hash<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapString16 = unordered_map<i32, String16, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapV8DebuggerId = unordered_map<i32, V8DebuggerId, functional::hash<i32>, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapNodeIsize = UnorderedMapPairZoneAllocator<isize, Ptr<Node>, hash<isize>, equal_to<isize>>;

#[cfg(feature = "v8")]
pub type UnorderedMapNodeI32 =
    UnorderedMapPairZoneAllocator<pair<i32, i8>, Ptr<Node>, hash<pair<i32, i8>>, equal_to<pair<i32, i8>>>;

pub type UnorderedMapI32I32Pair = unordered_map<pair<i32, i32>, i32, hash<pair<i32, i32>>, equal_to<pair<i32, i32>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapNodeIsizePair =
    UnorderedMapPairZoneAllocator<pair<isize, i8>, Ptr<Node>, hash<pair<isize, i8>>, equal_to<pair<isize, i8>>>;

pub type UnorderedMapBoolString = unordered_map<string, bool, HashBasicString, equal_to<string>>;

pub type UnorderedMapF64 = unordered_map<string, f64, HashBasicString, equal_to<string>>;

pub type UnorderedMapI32String = unordered_map<string, i32, HashBasicString, equal_to<string>>;

#[cfg(feature = "redline")]
pub type UnorderedMapAction = unordered_map<string, Action, HashBasicString, equal_to<string>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapLocalLabel =
    unordered_map<string, optional_2<Ptr<Binding<LocalLabel>>>, HashBasicString, equal_to<string>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapLocalValue =
    unordered_map<string, optional_2<Ptr<Binding<LocalValue>>>, HashBasicString, equal_to<string>>;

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
    unordered_map<string, vector<Ptr<Flag>, allocator<Ptr<Flag>>>, HashBasicString, equal_to<string>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapDeclarable =
    unordered_map<string, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>, HashBasicString, equal_to<string>>;

#[cfg(feature = "testing")]
pub type UnorderedMapTestSuite = unordered_map<string, Ptr<TestSuite>, HashBasicString, equal_to<string>>;

pub type UnorderedMapUsizeString = unordered_map<string, usize, HashBasicString, equal_to<string>>;

#[cfg(feature = "shell")]
pub type CounterMap = unordered_map<string, Ptr<Counter>, HashBasicString, equal_to<string>>;

#[cfg(feature = "builtins")]
pub type UnorderedMapProfileDataFromFileInternal =
    unordered_map<string, ProfileDataFromFileInternal, HashBasicString, equal_to<string>>;

#[cfg(feature = "v8")]
pub type UnorderedMapInstanceType = unordered_map<string, InstanceType, HashBasicString, equal_to<string>>;

#[cfg(feature = "unittests")]
pub type KeyCache = unordered_map<string, CachedKey, HashBasicString, equal_to<string>>;

#[cfg(feature = "redline")]
pub type UnorderedMapBindingInfo = unordered_map<string_view, BindingInfo, HashStringView, equal_to<string_view>>;

#[cfg(feature = "v8")]
pub type UnorderedMapNodeValueNode =
    UnorderedMapPairZoneAllocator<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>, hash<tuple_3<Ptr<ValueNode>>>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapType = unordered_map<TypeVector, Ptr<Type>, hash<TypeVector>, equal_to<TypeVector>>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapCallable = unordered_map<TypeVector, Ptr<Callable>, hash<TypeVector>, equal_to<TypeVector>>;

pub type UnorderedMapI32U32 = unordered_map<u32, i32, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapU32Vector = unordered_map<u32, vector<u32, allocator<u32>>, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapUsizeVectorU32 =
    unordered_map<u32, vector<usize, allocator<usize>>, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapU32U32 = unordered_map<u32, u32, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapUsizePtr = unordered_map<u32, Ptr<usize>, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapBranchHint = unordered_map<u32, BranchHint, functional::hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapFixedUInt16Array = UnorderedMapPairZoneAllocator<u32, Handle_2<FixedUInt16Array>, hash<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapCharacterRange = UnorderedMapPairZoneAllocator<u32, Ptr<ZoneList<CharacterRange>>, hash<u32>>;

#[cfg(feature = "v8")]
pub type BranchHintInfo = unordered_map<u32, BranchHintMap, functional::hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapFunctionTypeFeedback =
    unordered_map<u32, FunctionTypeFeedback, functional::hash<u32>, equal_to<u32>>;

pub type UnorderedMapStringBasicStringUsize = unordered_map<usize, string, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapI8 =
    unordered_map<usize, UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, functional::hash<usize>, equal_to<usize>>;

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
pub type UnorderedMapCancelable = unordered_map<usize, Ptr<Cancelable>, functional::hash<usize>, equal_to<usize>>;

pub type UnorderedMapVoidUsize = unordered_map<usize, Ptr<rt::c_void>, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "shell")]
pub type UnorderedMapDelayedTaskRunner =
    unordered_map<Ptr<TaskRunner>, weak_ptr<DelayedTaskRunner>, HashPtr<Ptr<TaskRunner>>, equal_to<Ptr<TaskRunner>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapU32JSDispatchHandle =
    unordered_map<JSDispatchHandle, u32, HashStrongAlias, equal_to<JSDispatchHandle>>;

#[cfg(feature = "v8")]
pub type UnorderedMapPerIsolateThreadData =
    unordered_map<ThreadId, Ptr<PerIsolateThreadData>, ThreadDataTableHasher, equal_to<ThreadId>>;

#[cfg(feature = "v8")]
pub type UnorderedMapHeapObject = unordered_map<
    Ptr<BasePage>,
    unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>,
    HashBasePage,
    equal_to<Ptr<BasePage>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32UnorderedMap = unordered_map<Builtin, UnorderedMapBuiltin, HashBuiltin, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapCallProbabilities = unordered_map<Builtin, CallProbabilities, HashBuiltin, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapU32Builtin = unordered_map<Builtin, u32, HashBuiltin, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type CallProbabilities = unordered_map<Builtin, CallProbability, HashBuiltin, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type BuiltinClusterMap = unordered_map<Builtin, Ptr<Cluster>, HashBuiltin, equal_to<i32>>;

#[cfg(feature = "v8")]
pub type UnorderedMapUsizeHeapObject =
    unordered_map<Handle_2<HeapObject>, usize, HandleHash<HeapObject>, HandleEqualTo<HeapObject>>;

#[cfg(feature = "v8")]
pub type UnorderedMapUnorderedStringSet =
    UnorderedMapPairZoneAllocator<Handle_2<Module>, Ptr<UnorderedStringSet>, ModuleHandleHash, ModuleHandleEqual>;

#[cfg(feature = "v8")]
pub type UnorderedMapObjectString =
    UnorderedMapPairZoneAllocator<Handle_2<String>, Handle<Object>, StringHandleHash, StringHandleEqual>;

#[cfg(feature = "v8")]
pub type UnorderedMapStringUnorderedMap =
    unordered_map<InstanceType, UnorderedMapI32String, functional::hash<InstanceType>, equal_to<u16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapIsolateInfo = unordered_map<
    Ptr<Isolate>,
    unique_ptr<IsolateInfo, default_delete<IsolateInfo>>,
    HashPtr<Ptr<Isolate>>,
    equal_to<Ptr<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapWasmGCForegroundTask =
    unordered_map<Ptr<Isolate>, Ptr<WasmGCForegroundTask>, HashPtr<Ptr<Isolate>>, equal_to<Ptr<Isolate>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapPerIsolateDebugData =
    unordered_map<Ptr<Isolate>, PerIsolateDebugData, HashPtr<Ptr<Isolate>>, equal_to<Ptr<Isolate>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapUsizePair =
    unordered_map<Ptr<MemoryChunk>, VectorUsizePairUsize, HashMemoryChunk_2, equal_to<Ptr<MemoryChunk>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapIsize = unordered_map<Ptr<MutablePage>, isize, HashMutablePage, equal_to<Ptr<MutablePage>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapTypedSlots = unordered_map<
    Ptr<MutablePage>,
    unique_ptr<TypedSlots, default_delete<TypedSlots>>,
    HashMutablePage,
    equal_to<Ptr<MutablePage>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapSamplingHeapProfilerSample = unordered_map<
    Ptr<SamplingHeapProfilerSample>,
    unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>,
    HashPtr<Ptr<SamplingHeapProfilerSample>>,
    equal_to<Ptr<SamplingHeapProfilerSample>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32Scope = unordered_map<Ptr<Scope>, i32, HashPtr<Ptr<Scope>>, equal_to<Ptr<Scope>>>;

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
pub type UnorderedMapBoolNode = UnorderedMapPairZoneAllocator<Ptr<Node>, bool, hash<Ptr<Node>>, equal_to<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32Node = UnorderedMapPairZoneAllocator<Ptr<Node>, i32, hash<Ptr<Node>>, equal_to<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapNodeVector =
    UnorderedMapPairZoneAllocator<Ptr<Node>, NodeVector, hash<Ptr<Node>>, equal_to<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapGapJumpRecordRecord =
    UnorderedMapPairZoneAllocator<RpoNumber, ZoneVector<GapJumpRecordRecord>, RpoNumberHash, equal_to<RpoNumber>>;

#[cfg(feature = "v8")]
pub type UnorderedMapPackNodeZoneVector =
    UnorderedMapPairZoneAllocator<OpIndex, ZoneVector<Ptr<PackNode>>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapShufflePackNode =
    UnorderedMapPairZoneAllocator<OpIndex, ZoneVector<Ptr<ShufflePackNode>>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type UnorderedMapPackNode = UnorderedMapPairZoneAllocator<OpIndex, Ptr<PackNode>, hash<OpIndex>, equal_to<OpIndex>>;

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
    Ptr<InlinedAllocation>,
    Ptr<ZoneUnorderedSetInlinedAllocation>,
    hash<Ptr<InlinedAllocation>>,
    equal_to<Ptr<InlinedAllocation>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapBytecodeSequenceNode = unordered_map<
    Bytecode,
    unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>>,
    functional::hash<Bytecode>,
    equal_to<Bytecode>,
>;

#[cfg(feature = "torque_base")]
pub type UnorderedMapUsizeCallable =
    unordered_map<Ptr<Callable>, usize, HashPtr<Ptr<Callable>>, equal_to<Ptr<Callable>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapAsyncCompileJob = unordered_map<
    Ptr<AsyncCompileJob>,
    unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>,
    HashPtr<Ptr<AsyncCompileJob>>,
    equal_to<Ptr<AsyncCompileJob>>,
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
    Ptr<NativeModule>,
    unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>,
    HashPtr<Ptr<NativeModule>>,
    equal_to<Ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapWeakScriptHandle = unordered_map<
    Ptr<NativeModule>,
    vector<WeakScriptHandle, allocator<WeakScriptHandle>>,
    HashPtr<Ptr<NativeModule>>,
    equal_to<Ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapWasmCode = unordered_map<
    Ptr<NativeModule>,
    vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>,
    HashPtr<Ptr<NativeModule>>,
    equal_to<Ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type UnorderedMapCodeToLogPerModule =
    unordered_map<Ptr<NativeModule>, CodeToLogPerModule, HashPtr<Ptr<NativeModule>>, equal_to<Ptr<NativeModule>>>;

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
pub type UnorderedMapPropertyPreview = unordered_map<String16, Ptr<PropertyPreview>, HashString16, equal_to<String16>>;

#[cfg(feature = "v8")]
pub type UnorderedMapStackFrame =
    unordered_map<CachedStackFrameKey, weak_ptr<StackFrame>, CachedStackFrameKeyHash, CachedStackFrameKeyEqual>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32V8DebuggerAgentImpl =
    unordered_map<Ptr<V8DebuggerAgentImpl>, i32, HashPtr<Ptr<V8DebuggerAgentImpl>>, equal_to<Ptr<V8DebuggerAgentImpl>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapI32V8RuntimeAgentImpl =
    unordered_map<Ptr<V8RuntimeAgentImpl>, i32, HashPtr<Ptr<V8RuntimeAgentImpl>>, equal_to<Ptr<V8RuntimeAgentImpl>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapAsyncStackTraceVoid =
    unordered_map<Ptr<rt::c_void>, weak_ptr<AsyncStackTrace>, HashPtr<Ptr<rt::c_void>>, equal_to<Ptr<rt::c_void>>>;

#[cfg(feature = "v8")]
pub type UnorderedMapSerializerReference =
    unordered_map<Ptr<rt::c_void>, SerializerReference, HashPtr<Ptr<rt::c_void>>, equal_to<Ptr<rt::c_void>>>;

pub type UnorderedMapVoidVoid =
    unordered_map<Ptr<rt::c_void>, Ptr<rt::c_void>, HashPtr<Ptr<rt::c_void>>, equal_to<Ptr<rt::c_void>>>;

impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Pred: Copy> unordered_map<_Key, _Tp, _Hash, _Pred> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table: __hash_table::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn destroy_2(&self) { self.__table.destroy_3(); }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        pair<_Key, _Tp>: Destroy,
    {
        self.__table.destroy_4();
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__table.size() == 0 }

    #[inline]
    pub unsafe fn begin_mut(
        &self,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>> {
        __hash_map_iterator::from___hash_value_type(self.__table.begin_mut())
    }

    #[inline]
    pub unsafe fn end_mut(
        &self,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>> {
        __hash_map_iterator::from___hash_value_type(self.__table.end_mut())
    }

    #[inline]
    pub unsafe fn begin(
        &self,
    ) -> __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    {
        __hash_map_const_iterator::from___hash_value_type(self.__table.begin())
    }

    #[inline]
    pub unsafe fn end(
        &self,
    ) -> __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    {
        __hash_map_const_iterator::from___hash_value_type(self.__table.end())
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace<_Args0: Copy, _Args1: Copy, T: Copy>(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<T>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: hash_table::Call<_Key> + CallBasicBlock<_Key, _Tp>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>:
            CallLoadOpWithLoadOp<_Key, _Tp> + CallLoadOpWithLoadOpPair<_Key, _Tp>,
        Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>: ConstructAtBasicBlock<
                usize,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                _Key,
                T,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                _Args0,
                _Args1,
            >,
        pair<_Key, _Tp>: iterator::New<_Key, T, _Args0, _Args1>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
            bool,
        >::from_pair(self.__table.__emplace_unique_3::<_Args0, _Args1, T>(__args, __args_2))
    }

    #[inline]
    pub unsafe fn erase(
        &self,
        __p: __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
    {
        __hash_map_iterator::from___hash_value_type(
            self.__table.erase(__hash_const_iterator::from___hash_node(__p.__i)),
        )
    }

    #[inline]
    pub unsafe fn find_mut_3(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: hash_table::Call<_Key>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>: CallBlockPairBlock<_Key, _Tp>,
    {
        __hash_map_iterator::from___hash_value_type(self.__table.find_mut_2(__k))
    }

    #[inline]
    pub unsafe fn find_mut_2(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: hash_table::Call<_Key>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>: CallLoadOpWithLoadOp<_Key, _Tp>,
    {
        __hash_map_iterator::from___hash_value_type(self.__table.find_mut(__k))
    }

    #[inline]
    pub unsafe fn find(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: hash_table::Call<_Key>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>: CallLoadOpWithLoadOp<_Key, _Tp>,
    {
        __hash_map_const_iterator::from___hash_value_type(self.__table.find(__k))
    }

    #[inline]
    pub unsafe fn count(&self, __k: Ptr<_Key>) -> usize
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: hash_table::Call<_Key>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>: CallLoadOpWithLoadOp<_Key, _Tp>,
    {
        self.__table.__count_unique(__k)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_2(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: hash_table::Call<_Key> + CallBasicBlock<_Key, _Tp>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>:
            CallLoadOpWithLoadOp<_Key, _Tp> + CallLoadOpWithLoadOpPair<_Key, _Tp>,
        Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>: ConstructAtLoadOp<
                usize,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<Ptr<_Key>>,
                tuple_0,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<_Key>>,
                tuple_0,
                (),
                (),
            >,
        pair<_Key, _Tp>: maglev_kna_map::New<_Key, Ptr<_Key>>,
    {
        self.__table
            .__emplace_unique_tuple_tuple_2(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

impl<_Key: Copy, _Tp: Copy, _Hash: Copy> unordered_map<_Key, _Tp, _Hash, equal_to<_Key>> {
    #[inline]
    pub unsafe fn construct_move(&self, __u: Ptr<Self>) { self.__table.construct_move(__u.__table.p()); }

    #[inline]
    pub unsafe fn destroy_4(&self) { self.__table.destroy_2(); }

    #[inline]
    pub unsafe fn destroy_3(&self)
    where
        pair<_Key, _Tp>: Destroy,
    {
        self.__table.destroy();
    }

    #[inline]
    pub unsafe fn assign_move(&self, __u: Ptr<Self>) -> Ptr<Self>
    where
        pair<_Key, _Tp>: Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: AssignMove,
    {
        self.__table.assign_move(__u.__table.p());
        self.p()
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__table.size() }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_move_pair_move<const N: bool>(
        &self,
        __x: Ptr<pair<_Key, _Tp>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hash_table::Call<_Key> + CallPair<_Key, _Tp>,
        equal_to<_Key>: operator::Call<_Key>,
        Ptr<pair<_Key, _Tp>>: ConstructAtChunkSourceChunk<Ptr<pair<_Key, _Tp>>, pair<_Key, _Tp>, 0, 0, N>,
        Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>: ConstructAt<
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                Ptr<pair<_Key, _Tp>>,
                Ptr<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                pair<_Key, _Tp>,
            >,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>: CallBlockPair<_Key, _Tp>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
            bool,
        >::from_pair(self.__table.__emplace_unique_pair_2::<N>(__x))
    }

    #[inline]
    pub unsafe fn insert_move(
        &self,
        __x: Ptr<pair<_Key, _Tp>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hash_table::Call<_Key> + CallBasicBlock<_Key, _Tp>,
        equal_to<_Key>: operator::Call<_Key>,
        Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>: ConstructAt<
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
                Ptr<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                pair<_Key, _Tp>,
            >,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
            bool,
        >::from_pair(self.__table.__emplace_unique_pair::<pair<_Key, _Tp>>(__x))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_value_2(
        &self,
        __x: Ptr<pair<_Key, _Tp>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hash_table::Call<_Key> + CallBasicBlock<_Key, _Tp>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
            bool,
        >::from_pair(self.__table.__emplace_unique_pair_3(__x))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_value(
        &self,
        __x: Ptr<pair<_Key, _Tp>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hash_table::Call<_Key> + CallBasicBlock<_Key, _Tp>,
        equal_to<_Key>: operator::Call<_Key>,
        _Tp: NewWithZone<Ptr<_Tp>, false, (), (), (), false>,
        Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>: ConstructAt<
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                Ptr<pair<_Key, _Tp>>,
                Ptr<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                pair<_Key, _Tp>,
            >,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
            bool,
        >::from_pair(self.__table.__emplace_unique_pair_4(__x))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_ref(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<_Tp>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hash_table::Call<_Key> + CallPair<_Key, _Tp>,
        equal_to<_Key>: operator::Call<_Key>,
        __hash_table<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >: ConstructNodeHashWasmCode<_Key, _Tp, _Tp, Ptr<_Key>, _Tp>,
        pair<_Key, _Tp>: ConstructWithU1<_Key, _Tp, Ptr<_Key>, _Tp>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>: CallBlockPair<_Key, _Tp>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
            bool,
        >::from_pair(self.__table.__emplace_unique_ref(__args, __args_2))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_ref_2(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<_Tp>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hash_table::Call<_Key> + CallPair<_Key, _Tp>,
        equal_to<_Key>: operator::Call<_Key>,
        __hash_table<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >: ConstructNodeHashWasmCode<_Key, _Tp, _Tp, Ptr<_Key>, _Tp>,
        pair<_Key, _Tp>: iterator::New<_Key, Ptr<_Tp>, Ptr<_Key>, _Tp>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>: CallBlockPair<_Key, _Tp>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
            bool,
        >::from_pair(self.__table.__emplace_unique_ref_2(__args, __args_2))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_move<_Args1: Copy, T: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<_Args1>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        pair<_Key, _Tp>: iterator::New<T, Ptr<_Args1>, Ptr<T>, _Args1>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: CallPair<_Key, _Tp>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>: CallBlockPair<_Key, _Tp>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
            bool,
        >::from_pair(self.__table.__emplace_unique_move::<_Args1, T>(__args, __args_2))
    }

    #[inline]
    pub unsafe fn erase_value(&self, __k: Ptr<_Key>) -> usize
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hash_table::Call<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        self.__table.__erase_unique(__k)
    }

    #[inline]
    pub unsafe fn erase_value_2(&self, __k: Ptr<_Key>) -> usize
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hash_table::Call<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        self.__table.__erase_unique_2(__k)
    }

    #[inline]
    pub unsafe fn erase_value_3(&self, __k: Ptr<_Key>) -> usize
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: CallString<_Key>,
        equal_to<_Key>: operator::Call<Ptr<_Key>>,
    {
        self.__table.__erase_unique_3(__k)
    }

    #[inline]
    pub unsafe fn clear(&self)
    where
        pair<_Key, _Tp>: Destroy,
    {
        self.__table.clear_2();
    }

    #[inline]
    pub unsafe fn clear_2(&self) { self.__table.clear(); }

    #[inline]
    pub unsafe fn find_mut(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: CallString<_Key>,
        equal_to<_Key>: operator::Call<Ptr<_Key>>,
    {
        __hash_map_iterator::from___hash_value_type(self.__table.find_mut_3(__k))
    }

    #[inline]
    pub unsafe fn find_3(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: CallString<_Key>,
        equal_to<_Key>: operator::Call<Ptr<_Key>>,
    {
        __hash_map_const_iterator::from___hash_value_type(self.__table.find_3(__k))
    }

    #[inline]
    pub unsafe fn find_4(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: CallString<_Key>,
        equal_to<_Key>: operator::Call<Ptr<_Key>>,
    {
        __hash_map_const_iterator::from___hash_value_type(self.__table.find_4(__k))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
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
            tuple_1<Ptr<_Key>>,
            tuple_0,
            __hash_table<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                pair<_Key, _Tp>,
            >,
        >: TryKeyExtractionPiecewiseConstructT<
                Ptr<piecewise_construct_t>,
                Ptr<tuple_1<Ptr<_Key>>>,
                Ptr<tuple_0>,
                _Key,
                _Tp,
                tuple_0,
            >,
        pair<_Key, _Tp>: maglev_kna_map::New<_Key, Ptr<_Key>>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: CallPair<_Key, _Tp>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>: CallBlockPair<_Key, _Tp>,
    {
        self.__table
            .__emplace_unique_tuple_tuple(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn index_copy_4(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            allocator<pair<_Key, _Tp>>,
            tuple_1<Ptr<_Key>>,
            tuple_0,
            __hash_table<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                pair<_Key, _Tp>,
            >,
        >: CallWithKeyString<_Key, _Tp>,
    {
        self.__table
            .__emplace_unique_tuple_tuple_3(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .arrow()
            .second
            .p()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_3(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hash_table::Call<_Key> + CallBasicBlock<_Key, _Tp>,
        equal_to<_Key>: operator::Call<_Key>,
        Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>: ConstructAtLoadOp<
                usize,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<Ptr<_Key>>,
                tuple_0,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<_Key>>,
                tuple_0,
                (),
                (),
            >,
        pair<_Key, _Tp>: maglev_kna_map::New<_Key, Ptr<_Key>>,
    {
        self.__table
            .__emplace_unique_tuple_tuple_6(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_5(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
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
            tuple_1<Ptr<_Key>>,
            tuple_0,
            __hash_table<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                pair<_Key, _Tp>,
            >,
        >: TryKeyExtractionPiecewiseConstructT<
                Ptr<piecewise_construct_t>,
                Ptr<tuple_1<Ptr<_Key>>>,
                Ptr<tuple_0>,
                _Key,
                _Tp,
                tuple_0,
            >,
        pair<_Key, _Tp>: Construct<_Key, Ptr<_Key>>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: CallPair<_Key, _Tp>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>: CallBlockPair<_Key, _Tp>,
    {
        self.__table
            .__emplace_unique_tuple_tuple_4(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_move_2(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>:
            hash_table::Call<_Key> + CallBasicBlock<_Key, _Tp>,
        equal_to<_Key>: operator::Call<_Key>,
        Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>: ConstructAtLoadOp<
                usize,
                allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<Ptr<_Key>>,
                tuple_0,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<_Key>>,
                tuple_0,
                (),
                (),
            >,
        pair<_Key, _Tp>: maglev_kna_map::New<_Key, Ptr<_Key>>,
    {
        self.__table
            .__emplace_unique_tuple_tuple_2(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn index_move(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
            allocator<pair<_Key, _Tp>>,
            tuple_1<Ptr<_Key>>,
            tuple_0,
            __hash_table<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                pair<_Key, _Tp>,
            >,
        >: CallWithKeyString<_Key, _Tp>,
    {
        self.__table
            .__emplace_unique_tuple_tuple_3(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .arrow()
            .second
            .p()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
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
            tuple_1<Ptr<_Key>>,
            tuple_0,
            __hash_table<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>,
                pair<_Key, _Tp>,
            >,
        >: TryKeyExtractionPiecewiseConstructT<
                Ptr<piecewise_construct_t>,
                Ptr<tuple_1<Ptr<_Key>>>,
                Ptr<tuple_0>,
                _Key,
                _Tp,
                tuple_0,
            >,
        pair<_Key, _Tp>: maglev_kna_map::New<_Key, Ptr<_Key>>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: CallPair<_Key, _Tp>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, equal_to<_Key>, _Hash>: CallBlockPair<_Key, _Tp>,
    {
        self.__table
            .__emplace_unique_tuple_tuple(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn at_2(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: hash_table::Call<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        let i = self.find(__k);
        if eq_hash_const_iterator(i, self.end()) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".p());
        }
        i.second.p()
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Pred: Copy> UnorderedMapPairZoneAllocator<_Key, _Tp, _Hash, _Pred> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__table.destroy(); }

    #[inline]
    pub unsafe fn destroy_2(&self) { self.__table.destroy_2(); }

    #[inline]
    pub unsafe fn begin_mut(
        &self,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>> {
        __hash_map_iterator::from___hash_value_type(self.__table.begin_mut())
    }

    #[inline]
    pub unsafe fn end_mut(
        &self,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>> {
        __hash_map_iterator::from___hash_value_type(self.__table.end_mut())
    }

    #[inline]
    pub unsafe fn end(
        &self,
    ) -> __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    {
        __hash_map_const_iterator::from___hash_value_type(self.__table.end())
    }

    #[inline]
    pub unsafe fn insert(
        &self,
        __x: Ptr<pair<_Key, _Tp>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, bool>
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
        >: CallWithKeyBlock<_Key, _Tp>,
        Ptr<pair<_Key, _Tp>>: ConstructAtChunkSourceChunk<Ptr<pair<_Key, _Tp>>, pair<_Key, _Tp>, 0, 0, false>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: CallPair<_Key, _Tp>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>: CallBlockPair<_Key, _Tp>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
            bool,
        >::from_pair(self.__table.__emplace_unique_pair_2(__x))
    }

    #[inline]
    pub unsafe fn insert_2(
        &self,
        __x: Ptr<pair<_Key, _Tp>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: CallBlock<_Key> + CallLoadOp<_Key, _Tp>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>:
            CallLoadOpWithLoadOp<_Key, _Tp> + CallLoadOpWithLoadOpPair<_Key, _Tp>,
        HashTableZoneAllocator<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >: ConstructNodeHashCompilationDependency<
                pair<_Key, _Tp>,
                __hash_value_type<_Key, _Tp>,
                pair<_Key, _Tp>,
                pair<_Key, _Tp>,
            >,
        Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>: ConstructAt<
                Ptr<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                pair<_Key, _Tp>,
                Ptr<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                pair<_Key, _Tp>,
            >,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
            bool,
        >::from_pair(self.__table.__emplace_unique_pair::<_Tp>(__x))
    }

    #[inline]
    pub unsafe fn insert_3(
        &self,
        __x: Ptr<pair<_Key, _Tp>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: CallString<_Key> + CallPair<_Key, _Tp>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>:
            CallBlockPairBlock<_Key, _Tp> + CallBlockPair<_Key, _Tp>,
        Ptr<pair<_Key, _Tp>>: ConstructAtChunkSourceChunk<Ptr<pair<_Key, _Tp>>, pair<_Key, _Tp>, 0, 0, false>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
            bool,
        >::from_pair(self.__table.__emplace_unique_pair_3(__x))
    }

    #[inline]
    pub unsafe fn find_mut_3(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>: CallBlock<Ptr<_Key>>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>: CallStringPair<_Key, _Tp>,
    {
        __hash_map_iterator::from___hash_value_type(self.__table.find_mut_3(__k))
    }

    #[inline]
    pub unsafe fn find(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        HashTableZoneAllocator<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >: Find<_Key, _Tp>,
    {
        __hash_map_const_iterator::from___hash_value_type(<HashTableZoneAllocator<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        > as Find<_Key, _Tp>>::find(&self.__table, __k))
    }

    pub unsafe fn construct(&self, __n: usize, __hf: _Hash, __eql: _Pred, __a: ZoneAllocator<pair<_Key, _Tp>>) {
        self.m().__table = HashTableZoneAllocator::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::new(
            Ptr::to(&mut __unordered_map_hasher::<_Key, pair<_Key, _Tp>, _Hash, _Pred>::from_value(__hf)),
            Ptr::to(&mut __unordered_map_equal::<_Key, pair<_Key, _Tp>, _Pred, _Hash>::from_value(__eql)),
            Ptr::to(&mut { __a }),
        );
        self.__table.__rehash_unique(__n);
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy> UnorderedMapPairZoneAllocator<_Key, Ptr<T>, hash<_Key>, equal_to<_Key>> {
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__table.size() == 0 }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> UnorderedMapPairZoneAllocator<OpIndex, _Tp, hash<OpIndex>, equal_to<OpIndex>> {
    #[inline]
    pub unsafe fn size(&self) -> usize { self.__table.size() }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy> UnorderedMapPairZoneAllocator<_Key, _Tp, hash<_Key>, equal_to<_Key>> {
    #[inline]
    pub unsafe fn begin(
        &self,
    ) -> __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    {
        __hash_map_const_iterator::from___hash_value_type(self.__table.begin())
    }

    #[inline]
    pub unsafe fn insert_or_assign<T: Copy>(
        &self,
        __k: Ptr<_Key>,
        __v: Ptr<_Tp>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>:
            CallBlock<_Key> + CallLoadOp<_Key, _Tp>,
        equal_to<_Key>: operator::Call<_Key>,
        pair<_Key, _Tp>: iterator::New<_Key, _Tp, Ptr<_Key>, Ptr<T>>,
    {
        let res = pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>,
            bool,
        >::from_pair(self.__table.__emplace_unique_3::<_Tp, T>(__k, __v));
        if !res.second {
            res.first.m().second = *__v;
        }
        res
    }

    #[inline]
    pub unsafe fn find_mut_2(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>: CallBlock<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        __hash_map_iterator::from___hash_value_type(self.__table.find_mut(__k))
    }

    #[inline]
    pub unsafe fn find_2(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>: CallBlock<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        __hash_map_const_iterator::from___hash_value_type(self.__table.find(__k))
    }

    pub unsafe fn index_copy(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>:
            CallBlock<_Key> + CallLoadOp<_Key, _Tp>,
        equal_to<_Key>: operator::Call<_Key>,
        pair<_Key, _Tp>: maglev_kna_map::New<_Key, Ptr<_Key>>,
    {
        self.__table
            .__emplace_unique_tuple(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }

    pub unsafe fn index(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, equal_to<_Key>>:
            CallBlock<_Key> + CallLoadOp<_Key, _Tp>,
        equal_to<_Key>: operator::Call<_Key>,
        pair<_Key, _Tp>: maglev_kna_map::New<_Key, Ptr<_Key>>,
    {
        self.__table
            .__emplace_unique_tuple(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

impl<_Key: Copy, _Hash: Copy> unordered_map<_Key, usize, _Hash, equal_to<_Key>> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_value_3(
        &self,
        __x: Ptr<pair<_Key, usize>>,
    ) -> pair<
        __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>>,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, usize>, _Hash, equal_to<_Key>>: hash_table::Call<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>>,
            bool,
        >::from_pair::<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>>(
            self.__table.__emplace_unique_4::<pair<_Key, usize>, _Key>(__x),
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_hash_value_type(
        &self,
        p1: __hash_map_const_iterator<
            __hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>,
        >,
        __x: Ptr<pair<_Key, usize>>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, usize>, _Hash, equal_to<_Key>>: hash_table::Call<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        self.insert_value_3(__x).first
    }

    #[inline]
    pub unsafe fn find_mut_4(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, usize>, _Hash, equal_to<_Key>>: hash_table::Call<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        __hash_map_iterator::from___hash_value_type(self.__table.find_mut_4(__k))
    }
}

impl<T: Copy, U: Copy, _Hash: Copy> unordered_map<Ptr<T>, unique_ptr<U, default_delete<U>>, _Hash, equal_to<Ptr<T>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_unique_ptr<V: Copy>(
        &self,
        __args: Ptr<Ptr<T>>,
        __args_2: Ptr<unique_ptr<U, default_delete<U>>>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<
                Ptr<
                    __hash_node<
                        __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                        pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                        pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, _Hash, equal_to<Ptr<T>>>:
            hash_table::Call<Ptr<T>> + CallBasicBlock<Ptr<T>, unique_ptr<U, default_delete<U>>>,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<
                    Ptr<
                        __hash_node<
                            __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                            pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                        >,
                    >,
                >,
            >,
            bool,
        >::from_pair(self.__table.__emplace_unique_unique_ptr::<V>(__args, __args_2))
    }
}

impl<_Key: Copy, T: Copy, _Hash: Copy, _Pred: Copy> unordered_map<_Key, weak_ptr<T>, _Hash, _Pred> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_ref_shared_ptr_ref(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<shared_ptr<T>>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, weak_ptr<T>>, pair<_Key, weak_ptr<T>>>>>,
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
            hash_table::Call<_Key> + CallPair<_Key, weak_ptr<T>>,
        __unordered_map_equal<_Key, pair<_Key, weak_ptr<T>>, _Pred, _Hash>:
            CallBlockPairBlock<_Key, weak_ptr<T>> + CallBlockPair<_Key, weak_ptr<T>>,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, weak_ptr<T>>, pair<_Key, weak_ptr<T>>>>>,
            >,
            bool,
        >::from_pair(self.__table.__emplace_unique_shared_ptr(__args, __args_2))
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy> UnorderedMapPairZoneAllocator<_Key, ZoneVector<Ptr<T>>, hash<_Key>, equal_to<_Key>> {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<ZoneVector<Ptr<T>>>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<
                Ptr<__hash_node<__hash_value_type<_Key, ZoneVector<Ptr<T>>>, pair<_Key, ZoneVector<Ptr<T>>>>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, ZoneVector<Ptr<T>>>, pair<_Key, ZoneVector<Ptr<T>>>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<_Key, ZoneVector<Ptr<T>>>, pair<_Key, ZoneVector<Ptr<T>>>>>,
            >,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, ZoneVector<Ptr<T>>>, hash<_Key>, equal_to<_Key>>:
            CallBlock<_Key> + CallPair<_Key, ZoneVector<Ptr<T>>>,
        equal_to<_Key>: operator::Call<_Key>,
        __unordered_map_equal<_Key, pair<_Key, ZoneVector<Ptr<T>>>, equal_to<_Key>, hash<_Key>>:
            CallBlockPair<_Key, ZoneVector<Ptr<T>>>,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<
                    Ptr<__hash_node<__hash_value_type<_Key, ZoneVector<Ptr<T>>>, pair<_Key, ZoneVector<Ptr<T>>>>>,
                >,
            >,
            bool,
        >::from_pair(self.__table.__emplace_unique_2::<ZoneVector<Ptr<T>>>(__args, __args_2))
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy, _Hash: Copy, _Pred: Copy> UnorderedMapPairZoneAllocator<_Key, Ptr<T>, _Hash, _Pred> {
    #[inline]
    pub unsafe fn clear(&self) { self.__table.clear(); }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Hash: Copy> UnorderedMapPairZoneAllocator<_Key, _Tp, _Hash, equal_to<_Key>> {
    #[inline]
    pub unsafe fn find_mut(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, equal_to<_Key>>: CallBlock<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        __hash_map_iterator::from___hash_value_type(self.__table.find_mut_2(__k))
    }
}

impl<_Tp: Copy> unordered_map<string, _Tp, HashBasicString, equal_to<string>> {
    #[inline]
    pub unsafe fn find_mut_string(
        &self,
        __k: Ptr<string>,
    ) -> __hash_map_iterator<__hash_iterator<Ptr<__hash_node<__hash_value_type<string, _Tp>, pair<string, _Tp>>>>> {
        __hash_map_iterator::from___hash_value_type(self.__table.find_mut_string(__k))
    }
}

impl<_Key: Copy, _Tp: Copy> unordered_map<_Key, _Tp, functional::hash<_Key>, equal_to<_Key>> {
    #[inline]
    pub unsafe fn find_2(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_map_const_iterator<__hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, functional::hash<_Key>, equal_to<_Key>>: hash_table::Call<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        __hash_map_const_iterator::from___hash_value_type(self.__table.find_2(__k))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn at(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, functional::hash<_Key>, equal_to<_Key>>: hash_table::Call<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        let i = self.find_2(__k);
        if eq_hash_const_iterator(i, self.end()) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".p());
        }
        i.second.p()
    }
}

impl<_Tp: Copy, _Hash: Copy> unordered_map<i32, _Tp, _Hash, equal_to<i32>> {
    #[inline]
    pub unsafe fn count_2(&self, __k: Ptr<i32>) -> usize
    where
        __unordered_map_hasher<i32, pair<i32, _Tp>, _Hash, equal_to<i32>>: hash_table::Call<i32>,
    {
        self.__table.__count_unique_2(__k)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn at_mut(&self, __k: Ptr<i32>) -> Ptr<_Tp>
    where
        __unordered_map_hasher<i32, pair<i32, _Tp>, _Hash, equal_to<i32>>: hash_table::Call<i32>,
    {
        let i = self.find_mut_3(__k);
        if eq(i, self.end_mut()) {
            __throw_out_of_range_2(c"unordered_map::at: key not found".p());
        }
        i.second.p()
    }
}

impl<_Key: Copy, _Hash: Copy> unordered_map<_Key, _Key, _Hash, equal_to<_Key>> {
    #[inline]
    pub unsafe fn contains(&self, __k: Ptr<_Key>) -> bool
    where
        __unordered_map_hasher<_Key, pair<_Key, _Key>, _Hash, equal_to<_Key>>: hash_table::Call<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        !eq_hash_const_iterator(self.find(__k), self.end())
    }
}

impl rt::Destroy for UnorderedMapStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapStringBasicStringString) {
        UnorderedMapStringBasicStringString::destroy_3(&*this)
    }
}

impl rt::Destroy for UnorderedMapUsizeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeUsize) { UnorderedMapUsizeUsize::destroy_4(&*this) }
}

impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Pred: Copy> v8_maybe::New for unordered_map<_Key, _Tp, _Hash, _Pred> {
    #[inline(always)]
    unsafe fn new() -> Self { unordered_map::<_Key, _Tp, _Hash, _Pred>::new() }
}

pub trait Find<_Key, T>: Sized {
    unsafe fn find(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>;
}

impl UnorderedMapI32String {
    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_string(&self, __k: Ptr<string>) -> Ptr<i32> {
        self.__table
            .__emplace_unique_string_tuple(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}
