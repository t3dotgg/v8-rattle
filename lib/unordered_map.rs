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

use crate::include::v8_platform::TaskRunner;
use crate::lib::__functional::hash::{__Cr___hash_impl_caa6d, __Cr___hash_impl_f4add, __Cr_hash_1c9ed, __Cr_hash_27b25};
use crate::lib::__functional::operations::{
    __Cr_equal_to_7c429, equal_to_pair_i32_i32, equal_to_pair_i32_i8, equal_to_pair_isize_i8, equal_to_string_view,
};
use crate::lib::__hash_table::{
    __Cr___hash_table_761e3, __Cr_op_eq_T_T_1717d, __Cr_op_eq_T_T_6fbb5, __hash_const_iterator, __hash_iterator,
    __hash_node, __hash_node_destructor, __hash_table_1c7b, __hash_table_67aa,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::pointer_traits::pointer_traits;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_b539b, unique_ptr_i8_array,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{pair, pair_const_pair_i32_i32_i32};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_BigO, vector_ElementOfImplCorpusType, vector_i32, vector_pair_i32_i32,
    vector_pair_usize_usize,
};
use crate::lib::set::set_i32;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::{__string_hash_i8_allocator_i8, hash_string, string};
use crate::lib::string_view::{basic_string_view, hash_string_view};
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::lib::unordered_set::unordered_set_i32;
use crate::opaque::{JSDispatchHandleAliasTag, __hash_value_type};
use crate::src::base::hashing::{hash, hash_pair_i32_i32, hash_pair_i32_i8, hash_pair_isize_i8};
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::BranchHint;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::CcTest;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::BindingInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::Action;
#[cfg(feature = "redline")]
use crate::lib::__utility::pair::pair_const_string_view_BindingInfo;
#[cfg(feature = "shell")]
use crate::lib::__utility::pair::{pair_b085, pair_const_Global_Module_string};
#[cfg(feature = "shell")]
use crate::src::d8::d8::{Counter, ModuleEmbedderData_ModuleGlobalHash};
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTasksPlatform_DelayedTaskRunner;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
#[cfg(feature = "testing")]
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;
#[cfg(feature = "torque_base")]
use crate::lib::__utility::pair::{pair_const_string_0af9, pair_const_string_5287};
#[cfg(feature = "torque_base")]
use crate::lib::__vector::vector::{vector_Declarable_ptr, vector_const_Type_ptr};
#[cfg(feature = "torque_base")]
use crate::lib::set::set_SourcePosition;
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
use crate::lib::__memory::unique_ptr::unique_ptr_Entry;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::lib::__functional::operations::equal_to_JSDispatchHandle;
#[cfg(feature = "v8")]
use crate::lib::__hash_table::{__Cr___hash_table_51e7d, __hash_table_485b};
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_4834, unique_ptr_AsyncCompileJob, unique_ptr_BytecodeSequenceNode, unique_ptr_DebugSideTable,
    unique_ptr_Global_Script, unique_ptr_IsolateInfo, unique_ptr_NativeModuleInfo, unique_ptr_PageMemoryRegion,
    unique_ptr_Sample, unique_ptr_TypedSlots, unique_ptr_V8ConsoleMessageStorage, unique_ptr_Value, unique_ptr_b4f2,
};
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    pair_0776, pair_0cf4, pair_1640, pair_3afd, pair_82de, pair_8c02, pair_90cb, pair_9265, pair_b12d,
    pair_const_Handle_HeapObject_usize, pair_const_JSDispatchHandle_u32, pair_const_Node_ptr_e8ba,
    pair_const_OpIndex_99ac, pair_const_OpIndex_dd4e, pair_const_RpoNumber_2ac4, pair_const_String16_041c,
    pair_const_Tagged_Map_7408, pair_const_i32_3936, pair_const_i32_3b35, pair_const_i32_534b, pair_const_i32_6dc7,
    pair_const_i32_71f1, pair_const_i32_Global_Value, pair_const_i32_Handle_Object, pair_const_i32_Handle_ScopeInfo,
    pair_const_i32_Tagged_ScopeInfo, pair_const_i32_Variable, pair_const_i32_f71e, pair_const_pair_i32_i8_Node_ptr,
    pair_const_pair_isize_i8_Node_ptr, pair_const_u32_acfb, pair_const_usize_418c, pair_const_usize_Global_Context,
    pair_const_void_ptr_43a2, pair_const_void_ptr_c98d, pair_d8d8,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{
    ProfileStackTrace, vector_Flag_ptr, vector_GeneratorSplitEdge, vector_Sampler_ptr, vector_WasmCode_ptr,
    vector_WeakScriptHandle, vector_const_NodeBase_ptr,
};
#[cfg(feature = "v8")]
use crate::lib::map::map_i32_V8InspectorSessionImpl_ptr;
#[cfg(feature = "v8")]
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
#[cfg(feature = "v8")]
use crate::src::ast::scopes::Scope;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::SmallVector_i32_32;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::{StrongAlias, hash_JSDispatchHandle};
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
#[cfg(feature = "v8")]
use crate::src::codegen::signature::Signature;
#[cfg(feature = "v8")]
use crate::src::compiler::access_info::PropertyAccessInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{Constant, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector::{
    InstructionSelector_CachedStateValues, InstructionSelector_FrameStateInput,
    InstructionSelector_FrameStateInput_Equal, InstructionSelector_FrameStateInput_Hash,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::jump_threading::{GapJumpRecord_Record, GapJumpRecord_RpoNumberHash};
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::VariableTracker_State;
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSource_Equal, FeedbackSource_Hash};
#[cfg(feature = "v8")]
use crate::src::compiler::js_heap_broker::{PropertyAccessTarget, PropertyAccessTarget_Equal, PropertyAccessTarget_Hash};
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::processed_feedback::ProcessedFeedback;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_finder::LoopFinder_LoopInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_unrolling_reducer::IterationCount;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{LoadOp, Simd128ReplaceLaneOp, VariableData};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableKey, SnapshotTableKey_const_ValueNode_ptr_NoKeyData, turboshaft_SnapshotTableEntry_13633,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{BaseData, OffsetListTraits, WasmMemoryAddress};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{PackNode, ShufflePackNode};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::{Isolate, Isolate_PerIsolateThreadData, Isolate_ThreadDataTable_Hasher};
#[cfg(feature = "v8")]
use crate::src::handles::handles::{Handle, Handle_FixedUInt16Array, Handle_equal_to, Handle_hash};
#[cfg(feature = "v8")]
use crate::src::heap::base_page::{BasePage, hash_BasePage_ptr};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::MarkingWorklists_ContextHash;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::{MemoryChunk, hash_MemoryChunk_ptr};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::{MutablePage, hash_MutablePage_ptr};
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::FieldStatsCollector_JSObjectFieldStats;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::InjectedScript;
#[cfg(feature = "v8")]
use crate::src::inspector::inspected_context::InspectedContext;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::{String16, hash_String16};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger::{
    V8Debugger_CachedStackFrameKey, V8Debugger_CachedStackFrameKey_Equal, V8Debugger_CachedStackFrameKey_Hash,
};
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
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, NodeBase, ValueNode, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStore;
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
use crate::src::objects::objects::{Object, Object_Hasher, Object_KeyEqualSafe};
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{StringHandleEqual, StringHandleHash, UnorderedStringSet};
#[cfg(feature = "v8")]
use crate::src::objects::string::String_;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::AllocationTracker_ScriptData;
#[cfg(feature = "v8")]
use crate::src::profiler::cpu_profiler::CpuProfiler;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::V8HeapExplorer_NativeContextTagInfo;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CodeEntryAndPosition, ProfileNode, ProfileNode_Equals, ProfileNode_Hasher};
#[cfg(feature = "v8")]
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfiler_Sample;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::CharacterRange;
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
use crate::src::wasm::wasm_debug::DebugInfoImpl_PerIsolateDebugData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::{WasmEngine_IsolateInfo_CodeToLogPerModule, WasmGCForegroundTask};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, ImportWrapperCacheKey_Hash};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::FunctionTypeFeedback;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{ZoneUnorderedSet_InlinedAllocation_ptr, ZoneVector};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_i32_Hash_i32_e113;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher<_Key, _Cp, _Hash, _Pred> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Key, _Cp, _Hash, _Pred)>,
}

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_const_Block_ptr_4467 = __unordered_map_hasher<
    *const Block,
    pair<*const Block, IterationCount>,
    hash<*const Block>,
    __Cr_equal_to_7c429<*const Block>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_const_Block_ptr_9a24 = __unordered_map_hasher<
    *const Block,
    pair<*const Block, LoopFinder_LoopInfo>,
    hash<*const Block>,
    __Cr_equal_to_7c429<*const Block>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_const_LoadOp_ptr_5ce4 = __unordered_map_hasher<
    *const LoadOp,
    pair<*const LoadOp, *const Simd128ReplaceLaneOp>,
    hash<*const LoadOp>,
    __Cr_equal_to_7c429<*const LoadOp>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_6aa1 = __unordered_map_hasher<
    *const Simd128ReplaceLaneOp,
    pair<*const Simd128ReplaceLaneOp, OpIndex>,
    hash<*const Simd128ReplaceLaneOp>,
    __Cr_equal_to_7c429<*const Simd128ReplaceLaneOp>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_7fa9 = __unordered_map_hasher<
    *const BasicBlock,
    pair<*const BasicBlock, *const BasicBlock>,
    __Cr_hash_1c9ed<*const BasicBlock>,
    __Cr_equal_to_7c429<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_80c7 = __unordered_map_hasher<
    *const BasicBlock,
    pair<*const BasicBlock, vector_const_NodeBase_ptr>,
    __Cr_hash_1c9ed<*const BasicBlock>,
    __Cr_equal_to_7c429<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_e928 = __unordered_map_hasher<
    *const BasicBlock,
    pair<*const BasicBlock, vector_GeneratorSplitEdge>,
    __Cr_hash_1c9ed<*const BasicBlock>,
    __Cr_equal_to_7c429<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_8870 = __unordered_map_hasher<
    *const BasicBlock,
    pair<*const BasicBlock, *mut Block>,
    hash<*const BasicBlock>,
    __Cr_equal_to_7c429<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_fc2a = __unordered_map_hasher<
    *const DeoptFrame,
    pair<*const DeoptFrame, i32>,
    __Cr_hash_1c9ed<*const DeoptFrame>,
    __Cr_equal_to_7c429<*const DeoptFrame>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_7e08 = __unordered_map_hasher<
    *const NodeBase,
    pair<*const NodeBase, *const BasicBlock>,
    __Cr_hash_1c9ed<*const NodeBase>,
    __Cr_equal_to_7c429<*const NodeBase>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_fba8 = __unordered_map_hasher<
    *const NodeBase,
    pair<*const NodeBase, OpIndex>,
    hash<*const NodeBase>,
    __Cr_equal_to_7c429<*const NodeBase>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_78af = __unordered_map_hasher<
    *const VirtualObject,
    pair<*const VirtualObject, i32>,
    __Cr_hash_1c9ed<*const VirtualObject>,
    __Cr_equal_to_7c429<*const VirtualObject>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_hasher_12fa = __unordered_map_hasher<
    *const ClassType,
    pair<*const ClassType, *mut InstanceTypeTree>,
    __Cr_hash_1c9ed<*const ClassType>,
    __Cr_equal_to_7c429<*const ClassType>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_hasher_de6b = __unordered_map_hasher<
    *const Declarable,
    pair<*const Declarable, usize>,
    __Cr_hash_1c9ed<*const Declarable>,
    __Cr_equal_to_7c429<*const Declarable>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_hasher_70f9 = __unordered_map_hasher<
    *const Expression,
    pair<*const Expression, *const Identifier>,
    __Cr_hash_1c9ed<*const Expression>,
    __Cr_equal_to_7c429<*const Expression>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_hasher_const_Field_ptr_1ba6 = __unordered_map_hasher<
    *const Field,
    pair<*const Field, set_SourcePosition>,
    __Cr_hash_1c9ed<*const Field>,
    __Cr_equal_to_7c429<*const Field>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_hasher_const_Field_ptr_3a25 = __unordered_map_hasher<
    *const Field,
    pair<*const Field, usize>,
    __Cr_hash_1c9ed<*const Field>,
    __Cr_equal_to_7c429<*const Field>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_hasher_const_Value_ptr_2b17 = __unordered_map_hasher<
    *const Value,
    pair<*const Value, usize>,
    __Cr_hash_1c9ed<*const Value>,
    __Cr_equal_to_7c429<*const Value>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_0900 = __unordered_map_hasher<
    *const WasmCode,
    pair<*const WasmCode, unique_ptr_DebugSideTable>,
    __Cr_hash_1c9ed<*const WasmCode>,
    __Cr_equal_to_7c429<*const WasmCode>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_136c = __unordered_map_hasher<
    *const WasmCode,
    pair_3afd,
    __Cr_hash_1c9ed<*const WasmCode>,
    __Cr_equal_to_7c429<*const WasmCode>,
>;

pub type __unordered_map_hasher_const_void_ptr_31c9 = __unordered_map_hasher<
    *const rt::c_void,
    pair<*const rt::c_void, *mut *const rt::c_void>,
    __Cr_hash_1c9ed<*const rt::c_void>,
    __Cr_equal_to_7c429<*const rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_const_void_ptr_f0dd = __unordered_map_hasher<
    *const rt::c_void,
    pair_const_void_ptr_c98d,
    __Cr_hash_1c9ed<*const rt::c_void>,
    __Cr_equal_to_7c429<*const rt::c_void>,
>;

pub type __unordered_map_hasher_const_void_ptr_9143 = __unordered_map_hasher<
    *const rt::c_void,
    pair<*const rt::c_void, usize>,
    __Cr_hash_1c9ed<*const rt::c_void>,
    __Cr_equal_to_7c429<*const rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_9ee1 = __unordered_map_hasher<
    *mut PageMemoryRegion,
    pair<*mut PageMemoryRegion, unique_ptr_PageMemoryRegion>,
    __Cr_hash_1c9ed<*mut PageMemoryRegion>,
    __Cr_equal_to_7c429<*mut PageMemoryRegion>,
>;

pub type __unordered_map_hasher_i32_59a3 =
    __unordered_map_hasher<i32, pair<i32, i32>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_102b = __unordered_map_hasher<
    i32,
    pair<i32, map_i32_V8InspectorSessionImpl_ptr>,
    __Cr_hash_27b25<i32>,
    __Cr_equal_to_7c429<i32>,
>;

pub type __unordered_map_hasher_i32_9a8e =
    __unordered_map_hasher<i32, pair<i32, set_i32>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_8b7c =
    __unordered_map_hasher<i32, pair_const_i32_f71e, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

impl<_Key: Copy, T: Copy>
    __unordered_map_hasher<_Key, pair<_Key, T>, __Cr_hash_27b25<_Key>, __Cr_equal_to_7c429<_Key>>
{
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr_hash_27b25::<_Key>::op_assign(
            this as *mut __Cr_hash_27b25<_Key>,
            __Cr_hash_27b25::<_Key> { _empty: 0, _of: std::marker::PhantomData },
        );
        this
    }
}

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_30c1 =
    __unordered_map_hasher<i32, pair_const_i32_3936, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_8475 =
    __unordered_map_hasher<i32, pair_const_i32_6dc7, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_ca5f =
    __unordered_map_hasher<i32, pair<i32, unique_ptr_b4f2>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_29ff = __unordered_map_hasher<
    i32,
    pair<i32, unique_ptr_V8ConsoleMessageStorage>,
    __Cr_hash_27b25<i32>,
    __Cr_equal_to_7c429<i32>,
>;

pub type __unordered_map_hasher_i32_622a =
    __unordered_map_hasher<i32, pair<i32, vector_i32>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_422f =
    __unordered_map_hasher<i32, pair<i32, ProfileStackTrace>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_f9bc =
    __unordered_map_hasher<i32, pair<i32, vector_Sampler_ptr>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_963c =
    __unordered_map_hasher<i32, pair_const_i32_3b35, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_fb37 =
    __unordered_map_hasher<i32, pair_const_i32_534b, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

pub type __unordered_map_hasher_i32_5ad8 =
    __unordered_map_hasher<i32, pair<i32, usize>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_91e3 =
    __unordered_map_hasher<i32, pair_const_i32_Global_Value, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_0654 =
    __unordered_map_hasher<i32, pair_const_i32_71f1, hash<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_35a8 =
    __unordered_map_hasher<i32, pair<i32, SmallVector_i32_32>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_0767 = __unordered_map_hasher<
    i32,
    pair<i32, AllocationTracker_ScriptData>,
    __Cr_hash_27b25<i32>,
    __Cr_equal_to_7c429<i32>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_a838 =
    __unordered_map_hasher<i32, pair_const_i32_Handle_Object, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_cf48 =
    __unordered_map_hasher<i32, pair_const_i32_Handle_ScopeInfo, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_2a9e =
    __unordered_map_hasher<i32, pair_const_i32_Tagged_ScopeInfo, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_ac80 =
    __unordered_map_hasher<i32, pair<i32, Constant>, hash<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_2e91 = __unordered_map_hasher<
    i32,
    pair<i32, *mut InstructionScheduler_ScheduleGraphNode>,
    hash<i32>,
    __Cr_equal_to_7c429<i32>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_39ed =
    __unordered_map_hasher<i32, pair<i32, *mut Node>, hash<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_5fbc = __unordered_map_hasher<
    i32,
    pair<i32, SnapshotTableKey_const_ValueNode_ptr_NoKeyData>,
    hash<i32>,
    __Cr_equal_to_7c429<i32>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_4116 =
    __unordered_map_hasher<i32, pair_const_i32_Variable, hash<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_9a5e =
    __unordered_map_hasher<i32, pair<i32, String16>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_i32_95f9 =
    __unordered_map_hasher<i32, pair<i32, V8DebuggerId>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_isize_bd83 =
    __unordered_map_hasher<isize, pair<isize, *mut Node>, hash<isize>, __Cr_equal_to_7c429<isize>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_pair_i32_i8_2d76 =
    __unordered_map_hasher<pair<i32, i8>, pair_const_pair_i32_i8_Node_ptr, hash_pair_i32_i8, equal_to_pair_i32_i8>;

pub type __unordered_map_hasher_pair_i32_i32_50b4 =
    __unordered_map_hasher<pair<i32, i32>, pair_const_pair_i32_i32_i32, hash_pair_i32_i32, equal_to_pair_i32_i32>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_pair_isize_i8_45d8 = __unordered_map_hasher<
    pair<isize, i8>,
    pair_const_pair_isize_i8_Node_ptr,
    hash_pair_isize_i8,
    equal_to_pair_isize_i8,
>;

#[cfg(feature = "cctest")]
pub type __unordered_map_hasher_string_d1f4 =
    __unordered_map_hasher<string, pair<string, *mut CcTest>, hash_string, __Cr_equal_to_7c429<string>>;

pub type __unordered_map_hasher_string_1461 =
    __unordered_map_hasher<string, pair<string, bool>, hash_string, __Cr_equal_to_7c429<string>>;

pub type __unordered_map_hasher_string_0b16 =
    __unordered_map_hasher<string, pair<string, f64>, hash_string, __Cr_equal_to_7c429<string>>;

pub type __unordered_map_hasher_string_39bf =
    __unordered_map_hasher<string, pair<string, i32>, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "redline")]
pub type __unordered_map_hasher_string_3a30 =
    __unordered_map_hasher<string, pair<string, Action>, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_hasher_string_1a24 =
    __unordered_map_hasher<string, pair_const_string_5287, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_hasher_string_f69d =
    __unordered_map_hasher<string, pair_const_string_0af9, hash_string, __Cr_equal_to_7c429<string>>;

pub type __unordered_map_hasher_string_aebe =
    __unordered_map_hasher<string, pair<string, string>, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "unittests")]
pub type __unordered_map_hasher_string_869c =
    __unordered_map_hasher<string, pair<string, unique_ptr_Entry>, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_string_984e =
    __unordered_map_hasher<string, pair<string, vector_Flag_ptr>, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_hasher_string_9f9b =
    __unordered_map_hasher<string, pair<string, vector_Declarable_ptr>, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "testing")]
pub type __unordered_map_hasher_string_3dee =
    __unordered_map_hasher<string, pair<string, *mut TestSuite>, hash_string, __Cr_equal_to_7c429<string>>;

pub type __unordered_map_hasher_string_3c4e =
    __unordered_map_hasher<string, pair<string, usize>, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "shell")]
pub type __unordered_map_hasher_string_0fd9 =
    __unordered_map_hasher<string, pair<string, *mut Counter>, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "builtins")]
pub type __unordered_map_hasher_string_9ce4 =
    __unordered_map_hasher<string, pair<string, ProfileDataFromFileInternal>, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_string_9185 =
    __unordered_map_hasher<string, pair<string, InstanceType>, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "unittests")]
pub type __unordered_map_hasher_string_027c =
    __unordered_map_hasher<string, pair<string, CachedKey>, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "redline")]
pub type __unordered_map_hasher_string_view_de01 = __unordered_map_hasher<
    basic_string_view<i8, char_traits_i8>,
    pair_const_string_view_BindingInfo,
    hash_string_view,
    equal_to_string_view,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_bce2 = __unordered_map_hasher<
    tuple_ValueNode_ptr_i32,
    pair<tuple_ValueNode_ptr_i32, *mut crate::src::maglev::maglev_ir::Node>,
    hash<tuple_ValueNode_ptr_i32>,
    __Cr_equal_to_7c429<tuple_ValueNode_ptr_i32>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_hasher_f8db = __unordered_map_hasher<
    vector_const_Type_ptr,
    pair<vector_const_Type_ptr, *const Type>,
    hash<vector_const_Type_ptr>,
    __Cr_equal_to_7c429<vector_const_Type_ptr>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_hasher_3f56 = __unordered_map_hasher<
    vector_const_Type_ptr,
    pair<vector_const_Type_ptr, *mut Callable>,
    hash<vector_const_Type_ptr>,
    __Cr_equal_to_7c429<vector_const_Type_ptr>,
>;

pub type __unordered_map_hasher_u32_1154 =
    __unordered_map_hasher<u32, pair<u32, i32>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

pub type __unordered_map_hasher_u32_1db8 =
    __unordered_map_hasher<u32, pair<u32, i32>, hash<u32>, __Cr_equal_to_7c429<u32>>;

pub type __unordered_map_hasher_u32_8a22 =
    __unordered_map_hasher<u32, pair<u32, vector_BigO>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

pub type __unordered_map_hasher_u32_1d84 = __unordered_map_hasher<
    u32,
    pair<u32, vector_ElementOfImplCorpusType>,
    __Cr_hash_27b25<u32>,
    __Cr_equal_to_7c429<u32>,
>;

pub type __unordered_map_hasher_u32_1c58 =
    __unordered_map_hasher<u32, pair<u32, u32>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

pub type __unordered_map_hasher_u32_d6cc =
    __unordered_map_hasher<u32, pair<u32, *mut usize>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

pub type __unordered_map_hasher_u32_3dfb =
    __unordered_map_hasher<u32, pair<u32, u8>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_u32_e3c2 =
    __unordered_map_hasher<u32, pair<u32, Handle_FixedUInt16Array>, hash<u32>, __Cr_equal_to_7c429<u32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_u32_3383 =
    __unordered_map_hasher<u32, pair_const_u32_acfb, hash<u32>, __Cr_equal_to_7c429<u32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_u32_5b1f =
    __unordered_map_hasher<u32, pair<u32, VariableTracker_State>, hash<u32>, __Cr_equal_to_7c429<u32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_u32_19d2 = __unordered_map_hasher<
    u32,
    pair<u32, *mut crate::src::compiler::escape_analysis::VirtualObject>,
    hash<u32>,
    __Cr_equal_to_7c429<u32>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_u32_d650 =
    __unordered_map_hasher<u32, pair<u32, BranchHintMap>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_u32_86d8 =
    __unordered_map_hasher<u32, pair<u32, FunctionTypeFeedback>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

pub type __unordered_map_hasher_usize_394c =
    __unordered_map_hasher<usize, pair<usize, *const u8>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

pub type __unordered_map_hasher_usize_7de8 =
    __unordered_map_hasher<usize, pair<usize, *const u16>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

pub type __unordered_map_hasher_usize_07aa =
    __unordered_map_hasher<usize, pair<usize, string>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

pub type __unordered_map_hasher_usize_187f =
    __unordered_map_hasher<usize, pair<usize, unique_ptr_i8_array>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

pub type __unordered_map_hasher_usize_e301 = __unordered_map_hasher<
    usize,
    pair<usize, vector_ElementOfImplCorpusType>,
    __Cr_hash_27b25<usize>,
    __Cr_equal_to_7c429<usize>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_usize_77d7 =
    __unordered_map_hasher<usize, pair_const_usize_418c, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

pub type __unordered_map_hasher_usize_dac9 =
    __unordered_map_hasher<usize, pair<usize, u32>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_usize_0723 =
    __unordered_map_hasher<usize, pair<usize, u32>, MarkingWorklists_ContextHash, __Cr_equal_to_7c429<usize>>;

pub type __unordered_map_hasher_usize_4400 =
    __unordered_map_hasher<usize, pair<usize, usize>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_usize_29c0 =
    __unordered_map_hasher<usize, pair_const_usize_Global_Context, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_usize_60cd =
    __unordered_map_hasher<usize, pair<usize, *mut Cancelable>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

pub type __unordered_map_hasher_usize_f6c2 =
    __unordered_map_hasher<usize, pair<usize, *mut rt::c_void>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

#[cfg(feature = "shell")]
pub type __unordered_map_hasher_TaskRunner_ptr_4e6a = __unordered_map_hasher<
    *mut TaskRunner,
    pair_b085,
    __Cr_hash_1c9ed<*mut TaskRunner>,
    __Cr_equal_to_7c429<*mut TaskRunner>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_JSDispatchHandle_3688 = __unordered_map_hasher<
    StrongAlias<JSDispatchHandleAliasTag, u32>,
    pair_const_JSDispatchHandle_u32,
    hash_JSDispatchHandle,
    equal_to_JSDispatchHandle,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_ThreadId_2772 = __unordered_map_hasher<
    ThreadId,
    pair<ThreadId, *mut Isolate_PerIsolateThreadData>,
    Isolate_ThreadDataTable_Hasher,
    __Cr_equal_to_7c429<ThreadId>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_BasePage_ptr_0b81 = __unordered_map_hasher<
    *mut BasePage,
    pair<*mut BasePage, unique_ptr_4834>,
    hash_BasePage_ptr,
    __Cr_equal_to_7c429<*mut BasePage>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Builtin_4ae3 = __unordered_map_hasher<
    Builtin,
    pair<Builtin, unordered_map_i32_set_Builtin>,
    __Cr_hash_27b25<i32>,
    __Cr_equal_to_7c429<i32>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Builtin_a018 =
    __unordered_map_hasher<Builtin, pair<Builtin, CallProbabilities>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Builtin_857e =
    __unordered_map_hasher<Builtin, pair<i32, u32>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Builtin_fd0d =
    __unordered_map_hasher<Builtin, pair<Builtin, CallProbability>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Builtin_7d93 =
    __unordered_map_hasher<Builtin, pair<Builtin, *mut Cluster>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_1da8 = __unordered_map_hasher<
    CodeEntryAndPosition,
    pair<CodeEntryAndPosition, *mut ProfileNode>,
    ProfileNode_Hasher,
    ProfileNode_Equals,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_d07f = __unordered_map_hasher<
    Handle<HeapObject>,
    pair_const_Handle_HeapObject_usize,
    Handle_hash<HeapObject>,
    Handle_equal_to<HeapObject>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Handle_Module_341d =
    __unordered_map_hasher<Handle<Module>, pair_0776, ModuleHandleHash, ModuleHandleEqual>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Handle_String__a265 =
    __unordered_map_hasher<Handle<String_>, pair_1640, StringHandleHash, StringHandleEqual>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_InstanceType_1afb = __unordered_map_hasher<
    InstanceType,
    pair<InstanceType, unordered_map_string_i32>,
    __Cr_hash_27b25<InstanceType>,
    __Cr_equal_to_7c429<u16>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Isolate_ptr_87ac = __unordered_map_hasher<
    *mut Isolate,
    pair<*mut Isolate, unique_ptr_IsolateInfo>,
    __Cr_hash_1c9ed<*mut Isolate>,
    __Cr_equal_to_7c429<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Isolate_ptr_1f5f = __unordered_map_hasher<
    *mut Isolate,
    pair<*mut Isolate, *mut CpuProfiler>,
    __Cr_hash_1c9ed<*mut Isolate>,
    __Cr_equal_to_7c429<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Isolate_ptr_0507 = __unordered_map_hasher<
    *mut Isolate,
    pair<*mut Isolate, *mut WasmGCForegroundTask>,
    __Cr_hash_1c9ed<*mut Isolate>,
    __Cr_equal_to_7c429<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Isolate_ptr_6c10 = __unordered_map_hasher<
    *mut Isolate,
    pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>,
    __Cr_hash_1c9ed<*mut Isolate>,
    __Cr_equal_to_7c429<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_MemoryChunk_ptr_7cc8 = __unordered_map_hasher<
    *mut MemoryChunk,
    pair<*mut MemoryChunk, vector_pair_usize_usize>,
    hash_MemoryChunk_ptr,
    __Cr_equal_to_7c429<*mut MemoryChunk>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_MutablePage_ptr_b714 = __unordered_map_hasher<
    *mut MutablePage,
    pair<*mut MutablePage, isize>,
    hash_MutablePage_ptr,
    __Cr_equal_to_7c429<*mut MutablePage>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_MutablePage_ptr_3bad = __unordered_map_hasher<
    *mut MutablePage,
    pair<*mut MutablePage, unique_ptr_TypedSlots>,
    hash_MutablePage_ptr,
    __Cr_equal_to_7c429<*mut MutablePage>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Sample_ptr_12c1 = __unordered_map_hasher<
    *mut SamplingHeapProfiler_Sample,
    pair<*mut SamplingHeapProfiler_Sample, unique_ptr_Sample>,
    __Cr_hash_1c9ed<*mut SamplingHeapProfiler_Sample>,
    __Cr_equal_to_7c429<*mut SamplingHeapProfiler_Sample>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Scope_ptr_444e = __unordered_map_hasher<
    *mut Scope,
    pair<*mut Scope, i32>,
    __Cr_hash_1c9ed<*mut Scope>,
    __Cr_equal_to_7c429<*mut Scope>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_FunctionSig_6a15 = __unordered_map_hasher<
    Signature<ValueType>,
    pair_82de,
    hash<Signature<ValueType>>,
    __Cr_equal_to_7c429<Signature<ValueType>>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_f02d = __unordered_map_hasher<
    internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
    pair_0cf4,
    Object_Hasher,
    __Cr_equal_to_7c429<internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_e8fb =
    __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, *const i8>, Object_Hasher, Object_KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_ad6b = __unordered_map_hasher<
    Tagged_HeapObject,
    pair<Tagged_HeapObject, Tagged_HeapObject>,
    Object_Hasher,
    Object_KeyEqualSafe,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_2c35 =
    __unordered_map_hasher<Tagged_HeapObject, pair_b12d, Object_Hasher, __Cr_equal_to_7c429<Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_c9dc = __unordered_map_hasher<
    Tagged_HeapObject,
    pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
    Object_Hasher,
    __Cr_equal_to_7c429<Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Tagged_Map_ea88 = __unordered_map_hasher<
    internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    pair_const_Tagged_Map_7408,
    Object_Hasher,
    __Cr_equal_to_7c429<internal_Tagged_c3d49<Map, Tagged_HeapObject>>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_FeedbackSource_a10a = __unordered_map_hasher<
    FeedbackSource,
    pair<FeedbackSource, *const ProcessedFeedback>,
    FeedbackSource_Hash,
    FeedbackSource_Equal,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_FrameStateInput_64b4 = __unordered_map_hasher<
    InstructionSelector_FrameStateInput,
    pair<InstructionSelector_FrameStateInput, *mut InstructionSelector_CachedStateValues>,
    InstructionSelector_FrameStateInput_Hash,
    InstructionSelector_FrameStateInput_Equal,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Node_ptr_965e =
    __unordered_map_hasher<*mut Node, pair<*mut Node, bool>, hash<*mut Node>, __Cr_equal_to_7c429<*mut Node>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Node_ptr_9d70 =
    __unordered_map_hasher<*mut Node, pair<*mut Node, i32>, hash<*mut Node>, __Cr_equal_to_7c429<*mut Node>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Node_ptr_db87 =
    __unordered_map_hasher<*mut Node, pair_const_Node_ptr_e8ba, hash<*mut Node>, __Cr_equal_to_7c429<*mut Node>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_6537 = __unordered_map_hasher<
    PropertyAccessTarget,
    pair<PropertyAccessTarget, PropertyAccessInfo>,
    PropertyAccessTarget_Hash,
    PropertyAccessTarget_Equal,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_RpoNumber_d1d5 = __unordered_map_hasher<
    RpoNumber,
    pair_const_RpoNumber_2ac4,
    GapJumpRecord_RpoNumberHash,
    __Cr_equal_to_7c429<RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_OpIndex_8716 =
    __unordered_map_hasher<OpIndex, pair_const_OpIndex_99ac, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_OpIndex_26e2 =
    __unordered_map_hasher<OpIndex, pair_const_OpIndex_dd4e, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_OpIndex_8a9a =
    __unordered_map_hasher<OpIndex, pair<OpIndex, *mut PackNode>, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_OpIndex_8a5a =
    __unordered_map_hasher<OpIndex, pair<OpIndex, BaseData>, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_OpIndex_a30a =
    __unordered_map_hasher<OpIndex, pair<OpIndex, ValueType>, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_25ee = __unordered_map_hasher<
    WasmMemoryAddress,
    pair<WasmMemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>,
    hash<WasmMemoryAddress>,
    __Cr_equal_to_7c429<WasmMemoryAddress>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_eef7 = __unordered_map_hasher<
    *mut InlinedAllocation,
    pair<*mut InlinedAllocation, *mut ZoneUnorderedSet_InlinedAllocation_ptr>,
    hash<*mut InlinedAllocation>,
    __Cr_equal_to_7c429<*mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_ValueNode_ptr_e8c7 = __unordered_map_hasher<
    *mut ValueNode,
    pair<*mut ValueNode, *mut VirtualObject>,
    __Cr_hash_1c9ed<*mut ValueNode>,
    __Cr_equal_to_7c429<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_Bytecode_f19c = __unordered_map_hasher<
    Bytecode,
    pair<Bytecode, unique_ptr_BytecodeSequenceNode>,
    __Cr_hash_27b25<Bytecode>,
    __Cr_equal_to_7c429<u8>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_hasher_Callable_ptr_2295 = __unordered_map_hasher<
    *mut Callable,
    pair<*mut Callable, usize>,
    __Cr_hash_1c9ed<*mut Callable>,
    __Cr_equal_to_7c429<*mut Callable>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_6eb7 = __unordered_map_hasher<
    *mut AsyncCompileJob,
    pair<*mut AsyncCompileJob, unique_ptr_AsyncCompileJob>,
    __Cr_hash_1c9ed<*mut AsyncCompileJob>,
    __Cr_equal_to_7c429<*mut AsyncCompileJob>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_6f92 = __unordered_map_hasher<
    ImportWrapperCacheKey,
    pair_9265,
    ImportWrapperCacheKey_Hash,
    __Cr_equal_to_7c429<ImportWrapperCacheKey>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_NativeModule_ptr_bccf = __unordered_map_hasher<
    *mut NativeModule,
    pair<*mut NativeModule, unique_ptr_NativeModuleInfo>,
    __Cr_hash_1c9ed<*mut NativeModule>,
    __Cr_equal_to_7c429<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_NativeModule_ptr_a311 = __unordered_map_hasher<
    *mut NativeModule,
    pair<*mut NativeModule, vector_WeakScriptHandle>,
    __Cr_hash_1c9ed<*mut NativeModule>,
    __Cr_equal_to_7c429<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_NativeModule_ptr_59dc = __unordered_map_hasher<
    *mut NativeModule,
    pair<*mut NativeModule, vector_WasmCode_ptr>,
    __Cr_hash_1c9ed<*mut NativeModule>,
    __Cr_equal_to_7c429<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_NativeModule_ptr_26f3 = __unordered_map_hasher<
    *mut NativeModule,
    pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>,
    __Cr_hash_1c9ed<*mut NativeModule>,
    __Cr_equal_to_7c429<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_706e = __unordered_map_hasher<
    StackEntryWrapperCacheKey,
    pair_90cb,
    StackEntryWrapperCacheKey_Hash,
    __Cr_equal_to_7c429<StackEntryWrapperCacheKey>,
>;

#[cfg(feature = "testing")]
pub type __unordered_map_hasher_WasmOpcode_dee7 = __unordered_map_hasher<
    WasmOpcode,
    pair<WasmOpcode, InstructionStatistics_Entry>,
    __Cr_hash_27b25<u32>,
    __Cr_equal_to_7c429<u32>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_String16_06fd =
    __unordered_map_hasher<String16, pair_const_String16_041c, hash_String16, __Cr_equal_to_7c429<String16>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_String16_942c = __unordered_map_hasher<
    String16,
    pair<String16, unique_ptr_Global_Script>,
    hash_String16,
    __Cr_equal_to_7c429<String16>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_String16_96fc =
    __unordered_map_hasher<String16, pair<String16, unique_ptr_Value>, hash_String16, __Cr_equal_to_7c429<String16>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_String16_e2f0 =
    __unordered_map_hasher<String16, pair<String16, unordered_set_i32>, hash_String16, __Cr_equal_to_7c429<String16>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_String16_f84a =
    __unordered_map_hasher<String16, pair<String16, vector_i32>, hash_String16, __Cr_equal_to_7c429<String16>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_String16_cf84 =
    __unordered_map_hasher<String16, pair<String16, vector_pair_i32_i32>, hash_String16, __Cr_equal_to_7c429<String16>>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_String16_31cf = __unordered_map_hasher<
    String16,
    pair<String16, *mut PropertyPreview>,
    hash_String16,
    __Cr_equal_to_7c429<String16>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_a418 = __unordered_map_hasher<
    V8Debugger_CachedStackFrameKey,
    pair_d8d8,
    V8Debugger_CachedStackFrameKey_Hash,
    V8Debugger_CachedStackFrameKey_Equal,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_1863 = __unordered_map_hasher<
    *mut V8DebuggerAgentImpl,
    pair<*mut V8DebuggerAgentImpl, i32>,
    __Cr_hash_1c9ed<*mut V8DebuggerAgentImpl>,
    __Cr_equal_to_7c429<*mut V8DebuggerAgentImpl>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_e54a = __unordered_map_hasher<
    *mut V8RuntimeAgentImpl,
    pair<*mut V8RuntimeAgentImpl, i32>,
    __Cr_hash_1c9ed<*mut V8RuntimeAgentImpl>,
    __Cr_equal_to_7c429<*mut V8RuntimeAgentImpl>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_void_ptr_3189 = __unordered_map_hasher<
    *mut rt::c_void,
    pair_const_void_ptr_43a2,
    __Cr_hash_1c9ed<*mut rt::c_void>,
    __Cr_equal_to_7c429<*mut rt::c_void>,
>;

pub type __unordered_map_hasher_void_ptr_f2fa = __unordered_map_hasher<
    *mut rt::c_void,
    pair<*mut rt::c_void, usize>,
    __Cr_hash_1c9ed<*mut rt::c_void>,
    __Cr_equal_to_7c429<*mut rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_hasher_void_ptr_b843 = __unordered_map_hasher<
    *mut rt::c_void,
    pair<*mut rt::c_void, SerializerReference>,
    __Cr_hash_1c9ed<*mut rt::c_void>,
    __Cr_equal_to_7c429<*mut rt::c_void>,
>;

pub type __unordered_map_hasher_void_ptr_6332 = __unordered_map_hasher<
    *mut rt::c_void,
    pair<*mut rt::c_void, *mut rt::c_void>,
    __Cr_hash_1c9ed<*mut rt::c_void>,
    __Cr_equal_to_7c429<*mut rt::c_void>,
>;

impl<_Key: Copy, T: Copy, _Hash: Copy, _Pred: Copy> __unordered_map_hasher<_Key, pair<_Key, T>, _Hash, _Pred> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn new_T(__h: _Hash) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }
}

impl<_Key: Copy, T: Copy>
    __unordered_map_hasher<_Key, pair<_Key, T>, __Cr_hash_1c9ed<_Key>, __Cr_equal_to_7c429<_Key>>
{
    #[inline]
    pub unsafe fn __Cr_call_T_const_9fedb(self, __x: pair<_Key, T>) -> usize {
        __Cr_hash_1c9ed::<_Key> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_const_147dd(self, __x: _Key) -> usize {
        __Cr_hash_1c9ed::<_Key> { _empty: 0, _of: std::marker::PhantomData }.call(__x)
    }
}

impl<T: Copy> __unordered_map_hasher<string, pair<string, T>, hash_string, __Cr_equal_to_7c429<string>> {
    #[inline]
    pub unsafe fn __Cr_call_T_const_32ce1(self, __x: *const pair<string, T>) -> usize {
        __string_hash_i8_allocator_i8 { _empty: 0 }.call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call_string_ref(self, __x: *const string) -> usize {
        __string_hash_i8_allocator_i8 { _empty: 0 }.call(__x)
    }
}

impl<T: Copy, U: Copy>
    __unordered_map_hasher<*const T, pair<*const T, U>, hash<*const T>, __Cr_equal_to_7c429<*const T>>
{
    #[inline]
    pub unsafe fn __Cr_call_T_const_263ef(self, __x: *const T) -> usize {
        hash::<*const T> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_3fd89(__x)
    }
}

impl<T: Copy> __unordered_map_hasher<i32, pair<i32, T>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_const_0840f(self, __x: i32) -> usize {
        __Cr___hash_impl_caa6d::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_i32(__x)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_T_const_20293(self, __x: i32) -> usize {
        __Cr___hash_impl_f4add::<i32> { _empty: 0, _of: std::marker::PhantomData }.__Cr_call_T_const_14ba7(__x)
    }
}

impl<T: Copy> __unordered_map_hasher<i32, pair<i32, T>, hash<i32>, __Cr_equal_to_7c429<i32>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_const_338dd(self, __x: i32) -> usize {
        hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_i32_ref(__x)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __unordered_map_hasher<
        vector_const_Type_ptr,
        pair<vector_const_Type_ptr, T>,
        hash<vector_const_Type_ptr>,
        __Cr_equal_to_7c429<vector_const_Type_ptr>,
    >
{
    #[inline]
    pub unsafe fn call_vector_const_Type_ptr_ref(self, __x: *const vector_const_Type_ptr) -> usize {
        hash::<vector_const_Type_ptr> { _empty: 0, _of: std::marker::PhantomData }.call_vector_const_Type_ptr_ref(__x)
    }
}

impl<T: Copy> __unordered_map_hasher<u32, pair<u32, T>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_const_0e87f(self, __x: u32) -> usize {
        __Cr___hash_impl_caa6d::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_u32(__x)
    }
}

impl<T: Copy> __unordered_map_hasher<u32, pair<u32, T>, hash<u32>, __Cr_equal_to_7c429<u32>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_const_774c1(self, __x: u32) -> usize {
        hash::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_u32_ref(__x)
    }
}

impl<T: Copy> __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>> {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_const_0a9e7(self, __x: usize) -> usize {
        __Cr___hash_impl_caa6d::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize(__x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __unordered_map_hasher<
        *mut MutablePage,
        pair<*mut MutablePage, T>,
        hash_MutablePage_ptr,
        __Cr_equal_to_7c429<*mut MutablePage>,
    >
{
    #[inline]
    pub unsafe fn call_MutablePage_ptr_ref(self, __x: *mut MutablePage) -> usize {
        hash_BasePage_ptr { _empty: 0 }.call(__x as *mut BasePage)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    __unordered_map_hasher<
        internal_Tagged_c3d49<T, Tagged_HeapObject>,
        pair<internal_Tagged_c3d49<T, Tagged_HeapObject>, U>,
        Object_Hasher,
        __Cr_equal_to_7c429<internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_T_const_8bdb1(self, __x: internal_Tagged_c3d49<T, Tagged_HeapObject>) -> usize {
        Object_Hasher { _empty: 0 }.call(Tagged_Object::new_TaggedImpl_1_usize(__x.base.base))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Pred: Copy> __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_Hasher, _Pred> {
    #[inline]
    pub unsafe fn call_Tagged_HeapObject_ref(self, __x: Tagged_HeapObject) -> usize {
        Object_Hasher { _empty: 0 }.call(Tagged_Object::new_TaggedImpl_1_usize(__x.base))
    }
}

impl<T: Copy, U: Copy> __unordered_map_hasher<*mut T, pair<*mut T, U>, hash<*mut T>, __Cr_equal_to_7c429<*mut T>> {
    #[inline]
    pub unsafe fn __Cr_call_T_const_00421(self, __x: *mut T) -> usize {
        hash::<*mut T> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_2e019(__x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __unordered_map_hasher<OpIndex, pair<OpIndex, T>, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>> {
    #[inline]
    pub unsafe fn call_OpIndex_ref(self, __x: OpIndex) -> usize {
        hash::<OpIndex> { _empty: 0, _of: std::marker::PhantomData }.call_OpIndex_ref(__x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __unordered_map_hasher<String16, pair<String16, T>, hash_String16, __Cr_equal_to_7c429<String16>> {
    #[inline]
    pub unsafe fn call_String16_ref(self, __x: *const String16) -> usize { hash_String16 { _empty: 0 }.call(__x) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal<_Key, _Cp, _Pred, _Hash> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Key, _Cp, _Pred, _Hash)>,
}

#[cfg(feature = "v8")]
pub type __unordered_map_equal_const_Block_ptr_d77e = __unordered_map_equal<
    *const Block,
    pair<*const Block, IterationCount>,
    __Cr_equal_to_7c429<*const Block>,
    hash<*const Block>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_const_Block_ptr_0ea2 = __unordered_map_equal<
    *const Block,
    pair<*const Block, LoopFinder_LoopInfo>,
    __Cr_equal_to_7c429<*const Block>,
    hash<*const Block>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_const_LoadOp_ptr_0977 = __unordered_map_equal<
    *const LoadOp,
    pair<*const LoadOp, *const Simd128ReplaceLaneOp>,
    __Cr_equal_to_7c429<*const LoadOp>,
    hash<*const LoadOp>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_986b = __unordered_map_equal<
    *const Simd128ReplaceLaneOp,
    pair<*const Simd128ReplaceLaneOp, OpIndex>,
    __Cr_equal_to_7c429<*const Simd128ReplaceLaneOp>,
    hash<*const Simd128ReplaceLaneOp>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_ac7a = __unordered_map_equal<
    *const BasicBlock,
    pair<*const BasicBlock, *const BasicBlock>,
    __Cr_equal_to_7c429<*const BasicBlock>,
    __Cr_hash_1c9ed<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_e538 = __unordered_map_equal<
    *const BasicBlock,
    pair<*const BasicBlock, vector_const_NodeBase_ptr>,
    __Cr_equal_to_7c429<*const BasicBlock>,
    __Cr_hash_1c9ed<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_2897 = __unordered_map_equal<
    *const BasicBlock,
    pair<*const BasicBlock, vector_GeneratorSplitEdge>,
    __Cr_equal_to_7c429<*const BasicBlock>,
    __Cr_hash_1c9ed<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_c0c0 = __unordered_map_equal<
    *const BasicBlock,
    pair<*const BasicBlock, *mut Block>,
    __Cr_equal_to_7c429<*const BasicBlock>,
    hash<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_c6e1 = __unordered_map_equal<
    *const DeoptFrame,
    pair<*const DeoptFrame, i32>,
    __Cr_equal_to_7c429<*const DeoptFrame>,
    __Cr_hash_1c9ed<*const DeoptFrame>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_f08e = __unordered_map_equal<
    *const NodeBase,
    pair<*const NodeBase, *const BasicBlock>,
    __Cr_equal_to_7c429<*const NodeBase>,
    __Cr_hash_1c9ed<*const NodeBase>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_6aaf = __unordered_map_equal<
    *const NodeBase,
    pair<*const NodeBase, OpIndex>,
    __Cr_equal_to_7c429<*const NodeBase>,
    hash<*const NodeBase>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_aa65 = __unordered_map_equal<
    *const VirtualObject,
    pair<*const VirtualObject, i32>,
    __Cr_equal_to_7c429<*const VirtualObject>,
    __Cr_hash_1c9ed<*const VirtualObject>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_equal_5ded = __unordered_map_equal<
    *const ClassType,
    pair<*const ClassType, *mut InstanceTypeTree>,
    __Cr_equal_to_7c429<*const ClassType>,
    __Cr_hash_1c9ed<*const ClassType>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_equal_bdea = __unordered_map_equal<
    *const Declarable,
    pair<*const Declarable, usize>,
    __Cr_equal_to_7c429<*const Declarable>,
    __Cr_hash_1c9ed<*const Declarable>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_equal_ea7d = __unordered_map_equal<
    *const Expression,
    pair<*const Expression, *const Identifier>,
    __Cr_equal_to_7c429<*const Expression>,
    __Cr_hash_1c9ed<*const Expression>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_equal_const_Field_ptr_e234 = __unordered_map_equal<
    *const Field,
    pair<*const Field, set_SourcePosition>,
    __Cr_equal_to_7c429<*const Field>,
    __Cr_hash_1c9ed<*const Field>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_equal_const_Field_ptr_d8f8 = __unordered_map_equal<
    *const Field,
    pair<*const Field, usize>,
    __Cr_equal_to_7c429<*const Field>,
    __Cr_hash_1c9ed<*const Field>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_equal_const_Value_ptr_fff4 = __unordered_map_equal<
    *const Value,
    pair<*const Value, usize>,
    __Cr_equal_to_7c429<*const Value>,
    __Cr_hash_1c9ed<*const Value>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_3423 = __unordered_map_equal<
    *const WasmCode,
    pair<*const WasmCode, unique_ptr_DebugSideTable>,
    __Cr_equal_to_7c429<*const WasmCode>,
    __Cr_hash_1c9ed<*const WasmCode>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_c30d = __unordered_map_equal<
    *const WasmCode,
    pair_3afd,
    __Cr_equal_to_7c429<*const WasmCode>,
    __Cr_hash_1c9ed<*const WasmCode>,
>;

pub type __unordered_map_equal_const_void_ptr_4e1e = __unordered_map_equal<
    *const rt::c_void,
    pair<*const rt::c_void, *mut *const rt::c_void>,
    __Cr_equal_to_7c429<*const rt::c_void>,
    __Cr_hash_1c9ed<*const rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_const_void_ptr_6f25 = __unordered_map_equal<
    *const rt::c_void,
    pair_const_void_ptr_c98d,
    __Cr_equal_to_7c429<*const rt::c_void>,
    __Cr_hash_1c9ed<*const rt::c_void>,
>;

pub type __unordered_map_equal_const_void_ptr_1237 = __unordered_map_equal<
    *const rt::c_void,
    pair<*const rt::c_void, usize>,
    __Cr_equal_to_7c429<*const rt::c_void>,
    __Cr_hash_1c9ed<*const rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_39bf = __unordered_map_equal<
    *mut PageMemoryRegion,
    pair<*mut PageMemoryRegion, unique_ptr_PageMemoryRegion>,
    __Cr_equal_to_7c429<*mut PageMemoryRegion>,
    __Cr_hash_1c9ed<*mut PageMemoryRegion>,
>;

pub type __unordered_map_equal_i32_7bb9 =
    __unordered_map_equal<i32, pair<i32, i32>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

impl<_Key: Copy, T: Copy, _Hash: Copy> __unordered_map_equal<_Key, pair<_Key, T>, __Cr_equal_to_7c429<_Key>, _Hash> {
    #[inline]
    pub unsafe fn __Cr_op_assign_T_afc63(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_equal_to_7c429::<_Key>::__Cr_op_assign_T_a3001(
            this as *mut __Cr_equal_to_7c429<_Key>,
            __Cr_equal_to_7c429::<_Key> { _empty: 0, _of: std::marker::PhantomData },
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_fb8b1(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr_equal_to_7c429::<_Key>::__Cr_op_assign_T_7a8e3(
            this as *mut __Cr_equal_to_7c429<_Key>,
            __Cr_equal_to_7c429::<_Key> { _empty: 0, _of: std::marker::PhantomData },
        );
        this
    }
}

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_1584 = __unordered_map_equal<
    i32,
    pair<i32, map_i32_V8InspectorSessionImpl_ptr>,
    __Cr_equal_to_7c429<i32>,
    __Cr_hash_27b25<i32>,
>;

pub type __unordered_map_equal_i32_2f79 =
    __unordered_map_equal<i32, pair<i32, set_i32>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_c8e5 =
    __unordered_map_equal<i32, pair_const_i32_f71e, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_40ad =
    __unordered_map_equal<i32, pair_const_i32_3936, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_fb7d =
    __unordered_map_equal<i32, pair_const_i32_6dc7, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_a4c3 =
    __unordered_map_equal<i32, pair<i32, unique_ptr_b4f2>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_72e0 = __unordered_map_equal<
    i32,
    pair<i32, unique_ptr_V8ConsoleMessageStorage>,
    __Cr_equal_to_7c429<i32>,
    __Cr_hash_27b25<i32>,
>;

pub type __unordered_map_equal_i32_ee41 =
    __unordered_map_equal<i32, pair<i32, vector_i32>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_188f =
    __unordered_map_equal<i32, pair<i32, ProfileStackTrace>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_f3e0 =
    __unordered_map_equal<i32, pair<i32, vector_Sampler_ptr>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_6a66 =
    __unordered_map_equal<i32, pair_const_i32_3b35, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_0c2c =
    __unordered_map_equal<i32, pair_const_i32_534b, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

pub type __unordered_map_equal_i32_a888 =
    __unordered_map_equal<i32, pair<i32, usize>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_b20f =
    __unordered_map_equal<i32, pair_const_i32_Global_Value, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_4ffd =
    __unordered_map_equal<i32, pair_const_i32_71f1, __Cr_equal_to_7c429<i32>, hash<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_592d =
    __unordered_map_equal<i32, pair<i32, SmallVector_i32_32>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_7335 =
    __unordered_map_equal<i32, pair<i32, AllocationTracker_ScriptData>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_2481 =
    __unordered_map_equal<i32, pair_const_i32_Handle_Object, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_3e1d =
    __unordered_map_equal<i32, pair_const_i32_Handle_ScopeInfo, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_c415 =
    __unordered_map_equal<i32, pair_const_i32_Tagged_ScopeInfo, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_24c4 =
    __unordered_map_equal<i32, pair<i32, Constant>, __Cr_equal_to_7c429<i32>, hash<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_5f5c = __unordered_map_equal<
    i32,
    pair<i32, *mut InstructionScheduler_ScheduleGraphNode>,
    __Cr_equal_to_7c429<i32>,
    hash<i32>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_195e =
    __unordered_map_equal<i32, pair<i32, *mut Node>, __Cr_equal_to_7c429<i32>, hash<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_fd9f = __unordered_map_equal<
    i32,
    pair<i32, SnapshotTableKey_const_ValueNode_ptr_NoKeyData>,
    __Cr_equal_to_7c429<i32>,
    hash<i32>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_e64a =
    __unordered_map_equal<i32, pair_const_i32_Variable, __Cr_equal_to_7c429<i32>, hash<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_5552 =
    __unordered_map_equal<i32, pair<i32, String16>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_i32_f158 =
    __unordered_map_equal<i32, pair<i32, V8DebuggerId>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_isize_eb22 =
    __unordered_map_equal<isize, pair<isize, *mut Node>, __Cr_equal_to_7c429<isize>, hash<isize>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_pair_i32_i8_6c51 =
    __unordered_map_equal<pair<i32, i8>, pair_const_pair_i32_i8_Node_ptr, equal_to_pair_i32_i8, hash_pair_i32_i8>;

pub type __unordered_map_equal_pair_i32_i32_ae1e =
    __unordered_map_equal<pair<i32, i32>, pair_const_pair_i32_i32_i32, equal_to_pair_i32_i32, hash_pair_i32_i32>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_pair_isize_i8_b10c = __unordered_map_equal<
    pair<isize, i8>,
    pair_const_pair_isize_i8_Node_ptr,
    equal_to_pair_isize_i8,
    hash_pair_isize_i8,
>;

#[cfg(feature = "cctest")]
pub type __unordered_map_equal_string_7a50 =
    __unordered_map_equal<string, pair<string, *mut CcTest>, __Cr_equal_to_7c429<string>, hash_string>;

pub type __unordered_map_equal_string_7c9c =
    __unordered_map_equal<string, pair<string, bool>, __Cr_equal_to_7c429<string>, hash_string>;

pub type __unordered_map_equal_string_5db8 =
    __unordered_map_equal<string, pair<string, f64>, __Cr_equal_to_7c429<string>, hash_string>;

pub type __unordered_map_equal_string_ed99 =
    __unordered_map_equal<string, pair<string, i32>, __Cr_equal_to_7c429<string>, hash_string>;

#[cfg(feature = "redline")]
pub type __unordered_map_equal_string_7fdb =
    __unordered_map_equal<string, pair<string, Action>, __Cr_equal_to_7c429<string>, hash_string>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_equal_string_0676 =
    __unordered_map_equal<string, pair_const_string_5287, __Cr_equal_to_7c429<string>, hash_string>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_equal_string_b90f =
    __unordered_map_equal<string, pair_const_string_0af9, __Cr_equal_to_7c429<string>, hash_string>;

pub type __unordered_map_equal_string_4cc3 =
    __unordered_map_equal<string, pair<string, string>, __Cr_equal_to_7c429<string>, hash_string>;

#[cfg(feature = "unittests")]
pub type __unordered_map_equal_string_5433 =
    __unordered_map_equal<string, pair<string, unique_ptr_Entry>, __Cr_equal_to_7c429<string>, hash_string>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_string_c527 =
    __unordered_map_equal<string, pair<string, vector_Flag_ptr>, __Cr_equal_to_7c429<string>, hash_string>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_equal_string_7e8d =
    __unordered_map_equal<string, pair<string, vector_Declarable_ptr>, __Cr_equal_to_7c429<string>, hash_string>;

#[cfg(feature = "testing")]
pub type __unordered_map_equal_string_3159 =
    __unordered_map_equal<string, pair<string, *mut TestSuite>, __Cr_equal_to_7c429<string>, hash_string>;

pub type __unordered_map_equal_string_e87e =
    __unordered_map_equal<string, pair<string, usize>, __Cr_equal_to_7c429<string>, hash_string>;

#[cfg(feature = "shell")]
pub type __unordered_map_equal_string_b7a6 =
    __unordered_map_equal<string, pair<string, *mut Counter>, __Cr_equal_to_7c429<string>, hash_string>;

#[cfg(feature = "builtins")]
pub type __unordered_map_equal_string_29d0 =
    __unordered_map_equal<string, pair<string, ProfileDataFromFileInternal>, __Cr_equal_to_7c429<string>, hash_string>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_string_b450 =
    __unordered_map_equal<string, pair<string, InstanceType>, __Cr_equal_to_7c429<string>, hash_string>;

#[cfg(feature = "unittests")]
pub type __unordered_map_equal_string_c963 =
    __unordered_map_equal<string, pair<string, CachedKey>, __Cr_equal_to_7c429<string>, hash_string>;

#[cfg(feature = "redline")]
pub type __unordered_map_equal_string_view_6a73 = __unordered_map_equal<
    basic_string_view<i8, char_traits_i8>,
    pair_const_string_view_BindingInfo,
    equal_to_string_view,
    hash_string_view,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_00f9 = __unordered_map_equal<
    tuple_ValueNode_ptr_i32,
    pair<tuple_ValueNode_ptr_i32, *mut crate::src::maglev::maglev_ir::Node>,
    __Cr_equal_to_7c429<tuple_ValueNode_ptr_i32>,
    hash<tuple_ValueNode_ptr_i32>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_equal_3836 = __unordered_map_equal<
    vector_const_Type_ptr,
    pair<vector_const_Type_ptr, *const Type>,
    __Cr_equal_to_7c429<vector_const_Type_ptr>,
    hash<vector_const_Type_ptr>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_equal_b715 = __unordered_map_equal<
    vector_const_Type_ptr,
    pair<vector_const_Type_ptr, *mut Callable>,
    __Cr_equal_to_7c429<vector_const_Type_ptr>,
    hash<vector_const_Type_ptr>,
>;

pub type __unordered_map_equal_u32_99e5 =
    __unordered_map_equal<u32, pair<u32, i32>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>;

pub type __unordered_map_equal_u32_e979 =
    __unordered_map_equal<u32, pair<u32, i32>, __Cr_equal_to_7c429<u32>, hash<u32>>;

pub type __unordered_map_equal_u32_011a =
    __unordered_map_equal<u32, pair<u32, vector_BigO>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>;

pub type __unordered_map_equal_u32_6d13 = __unordered_map_equal<
    u32,
    pair<u32, vector_ElementOfImplCorpusType>,
    __Cr_equal_to_7c429<u32>,
    __Cr_hash_27b25<u32>,
>;

pub type __unordered_map_equal_u32_d18a =
    __unordered_map_equal<u32, pair<u32, u32>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>;

pub type __unordered_map_equal_u32_10e4 =
    __unordered_map_equal<u32, pair<u32, *mut usize>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>;

pub type __unordered_map_equal_u32_3617 =
    __unordered_map_equal<u32, pair<u32, u8>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_u32_5d0e =
    __unordered_map_equal<u32, pair<u32, Handle_FixedUInt16Array>, __Cr_equal_to_7c429<u32>, hash<u32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_u32_1243 =
    __unordered_map_equal<u32, pair_const_u32_acfb, __Cr_equal_to_7c429<u32>, hash<u32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_u32_eb88 =
    __unordered_map_equal<u32, pair<u32, VariableTracker_State>, __Cr_equal_to_7c429<u32>, hash<u32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_u32_e9e7 = __unordered_map_equal<
    u32,
    pair<u32, *mut crate::src::compiler::escape_analysis::VirtualObject>,
    __Cr_equal_to_7c429<u32>,
    hash<u32>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_u32_67ca =
    __unordered_map_equal<u32, pair<u32, BranchHintMap>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_u32_ccec =
    __unordered_map_equal<u32, pair<u32, FunctionTypeFeedback>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>;

pub type __unordered_map_equal_usize_5baf =
    __unordered_map_equal<usize, pair<usize, *const u8>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>;

pub type __unordered_map_equal_usize_219e =
    __unordered_map_equal<usize, pair<usize, *const u16>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>;

pub type __unordered_map_equal_usize_ad71 =
    __unordered_map_equal<usize, pair<usize, string>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>;

pub type __unordered_map_equal_usize_d87c =
    __unordered_map_equal<usize, pair<usize, unique_ptr_i8_array>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>;

pub type __unordered_map_equal_usize_47fb = __unordered_map_equal<
    usize,
    pair<usize, vector_ElementOfImplCorpusType>,
    __Cr_equal_to_7c429<usize>,
    __Cr_hash_27b25<usize>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_usize_867d =
    __unordered_map_equal<usize, pair_const_usize_418c, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>;

pub type __unordered_map_equal_usize_9a7e =
    __unordered_map_equal<usize, pair<usize, u32>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_usize_8da8 =
    __unordered_map_equal<usize, pair<usize, u32>, __Cr_equal_to_7c429<usize>, MarkingWorklists_ContextHash>;

pub type __unordered_map_equal_usize_b1d6 =
    __unordered_map_equal<usize, pair<usize, usize>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_usize_906d =
    __unordered_map_equal<usize, pair_const_usize_Global_Context, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_usize_2e8b =
    __unordered_map_equal<usize, pair<usize, *mut Cancelable>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>;

pub type __unordered_map_equal_usize_e620 =
    __unordered_map_equal<usize, pair<usize, *mut rt::c_void>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>;

#[cfg(feature = "shell")]
pub type __unordered_map_equal_Global_Module_2dee = __unordered_map_equal<
    Global<crate::include::v8_script::Module>,
    pair_const_Global_Module_string,
    __Cr_equal_to_7c429<Global<crate::include::v8_script::Module>>,
    ModuleEmbedderData_ModuleGlobalHash,
>;

#[cfg(feature = "shell")]
pub type __unordered_map_equal_TaskRunner_ptr_af27 = __unordered_map_equal<
    *mut TaskRunner,
    pair_b085,
    __Cr_equal_to_7c429<*mut TaskRunner>,
    __Cr_hash_1c9ed<*mut TaskRunner>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_JSDispatchHandle_bc35 = __unordered_map_equal<
    StrongAlias<JSDispatchHandleAliasTag, u32>,
    pair_const_JSDispatchHandle_u32,
    equal_to_JSDispatchHandle,
    hash_JSDispatchHandle,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_ThreadId_f6be = __unordered_map_equal<
    ThreadId,
    pair<ThreadId, *mut Isolate_PerIsolateThreadData>,
    __Cr_equal_to_7c429<ThreadId>,
    Isolate_ThreadDataTable_Hasher,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_BasePage_ptr_03fe = __unordered_map_equal<
    *mut BasePage,
    pair<*mut BasePage, unique_ptr_4834>,
    __Cr_equal_to_7c429<*mut BasePage>,
    hash_BasePage_ptr,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Builtin_8819 = __unordered_map_equal<
    Builtin,
    pair<Builtin, unordered_map_i32_set_Builtin>,
    __Cr_equal_to_7c429<i32>,
    __Cr_hash_27b25<i32>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Builtin_237f =
    __unordered_map_equal<Builtin, pair<Builtin, CallProbabilities>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Builtin_cedc =
    __unordered_map_equal<Builtin, pair<i32, u32>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Builtin_26b1 =
    __unordered_map_equal<Builtin, pair<Builtin, CallProbability>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Builtin_43b4 =
    __unordered_map_equal<Builtin, pair<Builtin, *mut Cluster>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_c0fd = __unordered_map_equal<
    CodeEntryAndPosition,
    pair<CodeEntryAndPosition, *mut ProfileNode>,
    ProfileNode_Equals,
    ProfileNode_Hasher,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_ce95 = __unordered_map_equal<
    Handle<HeapObject>,
    pair_const_Handle_HeapObject_usize,
    Handle_equal_to<HeapObject>,
    Handle_hash<HeapObject>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Handle_Module_edde =
    __unordered_map_equal<Handle<Module>, pair_0776, ModuleHandleEqual, ModuleHandleHash>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Handle_String__ee97 =
    __unordered_map_equal<Handle<String_>, pair_1640, StringHandleEqual, StringHandleHash>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_InstanceType_5065 = __unordered_map_equal<
    InstanceType,
    pair<InstanceType, unordered_map_string_i32>,
    __Cr_equal_to_7c429<u16>,
    __Cr_hash_27b25<InstanceType>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Isolate_ptr_06e4 = __unordered_map_equal<
    *mut Isolate,
    pair<*mut Isolate, unique_ptr_IsolateInfo>,
    __Cr_equal_to_7c429<*mut Isolate>,
    __Cr_hash_1c9ed<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Isolate_ptr_95fe = __unordered_map_equal<
    *mut Isolate,
    pair<*mut Isolate, *mut CpuProfiler>,
    __Cr_equal_to_7c429<*mut Isolate>,
    __Cr_hash_1c9ed<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Isolate_ptr_ec5a = __unordered_map_equal<
    *mut Isolate,
    pair<*mut Isolate, *mut WasmGCForegroundTask>,
    __Cr_equal_to_7c429<*mut Isolate>,
    __Cr_hash_1c9ed<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Isolate_ptr_a6b4 = __unordered_map_equal<
    *mut Isolate,
    pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData>,
    __Cr_equal_to_7c429<*mut Isolate>,
    __Cr_hash_1c9ed<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_MemoryChunk_ptr_5142 = __unordered_map_equal<
    *mut MemoryChunk,
    pair<*mut MemoryChunk, vector_pair_usize_usize>,
    __Cr_equal_to_7c429<*mut MemoryChunk>,
    hash_MemoryChunk_ptr,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_MutablePage_ptr_e5cd = __unordered_map_equal<
    *mut MutablePage,
    pair<*mut MutablePage, isize>,
    __Cr_equal_to_7c429<*mut MutablePage>,
    hash_MutablePage_ptr,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_MutablePage_ptr_2bad = __unordered_map_equal<
    *mut MutablePage,
    pair<*mut MutablePage, unique_ptr_TypedSlots>,
    __Cr_equal_to_7c429<*mut MutablePage>,
    hash_MutablePage_ptr,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Sample_ptr_597b = __unordered_map_equal<
    *mut SamplingHeapProfiler_Sample,
    pair<*mut SamplingHeapProfiler_Sample, unique_ptr_Sample>,
    __Cr_equal_to_7c429<*mut SamplingHeapProfiler_Sample>,
    __Cr_hash_1c9ed<*mut SamplingHeapProfiler_Sample>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Scope_ptr_3bbd = __unordered_map_equal<
    *mut Scope,
    pair<*mut Scope, i32>,
    __Cr_equal_to_7c429<*mut Scope>,
    __Cr_hash_1c9ed<*mut Scope>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_FunctionSig_5abb = __unordered_map_equal<
    Signature<ValueType>,
    pair_82de,
    __Cr_equal_to_7c429<Signature<ValueType>>,
    hash<Signature<ValueType>>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_8086 = __unordered_map_equal<
    internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
    pair_0cf4,
    __Cr_equal_to_7c429<internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>>,
    Object_Hasher,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_c2fd =
    __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, *const i8>, Object_KeyEqualSafe, Object_Hasher>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_9fec = __unordered_map_equal<
    Tagged_HeapObject,
    pair<Tagged_HeapObject, Tagged_HeapObject>,
    Object_KeyEqualSafe,
    Object_Hasher,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_a99a =
    __unordered_map_equal<Tagged_HeapObject, pair_b12d, __Cr_equal_to_7c429<Tagged_HeapObject>, Object_Hasher>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_6fa2 = __unordered_map_equal<
    Tagged_HeapObject,
    pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
    __Cr_equal_to_7c429<Tagged_HeapObject>,
    Object_Hasher,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Tagged_Map_a5b8 = __unordered_map_equal<
    internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    pair_const_Tagged_Map_7408,
    __Cr_equal_to_7c429<internal_Tagged_c3d49<Map, Tagged_HeapObject>>,
    Object_Hasher,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_FeedbackSource_654c = __unordered_map_equal<
    FeedbackSource,
    pair<FeedbackSource, *const ProcessedFeedback>,
    FeedbackSource_Equal,
    FeedbackSource_Hash,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_FrameStateInput_1220 = __unordered_map_equal<
    InstructionSelector_FrameStateInput,
    pair<InstructionSelector_FrameStateInput, *mut InstructionSelector_CachedStateValues>,
    InstructionSelector_FrameStateInput_Equal,
    InstructionSelector_FrameStateInput_Hash,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Node_ptr_3fcf =
    __unordered_map_equal<*mut Node, pair<*mut Node, bool>, __Cr_equal_to_7c429<*mut Node>, hash<*mut Node>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Node_ptr_9cc4 =
    __unordered_map_equal<*mut Node, pair<*mut Node, i32>, __Cr_equal_to_7c429<*mut Node>, hash<*mut Node>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Node_ptr_5bfc =
    __unordered_map_equal<*mut Node, pair_const_Node_ptr_e8ba, __Cr_equal_to_7c429<*mut Node>, hash<*mut Node>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_5c4d = __unordered_map_equal<
    PropertyAccessTarget,
    pair<PropertyAccessTarget, PropertyAccessInfo>,
    PropertyAccessTarget_Equal,
    PropertyAccessTarget_Hash,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_RpoNumber_cf4e = __unordered_map_equal<
    RpoNumber,
    pair_const_RpoNumber_2ac4,
    __Cr_equal_to_7c429<RpoNumber>,
    GapJumpRecord_RpoNumberHash,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_OpIndex_dde8 =
    __unordered_map_equal<OpIndex, pair_const_OpIndex_99ac, __Cr_equal_to_7c429<OpIndex>, hash<OpIndex>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_OpIndex_4d82 =
    __unordered_map_equal<OpIndex, pair_const_OpIndex_dd4e, __Cr_equal_to_7c429<OpIndex>, hash<OpIndex>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_OpIndex_6705 =
    __unordered_map_equal<OpIndex, pair<OpIndex, *mut PackNode>, __Cr_equal_to_7c429<OpIndex>, hash<OpIndex>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_OpIndex_b622 =
    __unordered_map_equal<OpIndex, pair<OpIndex, BaseData>, __Cr_equal_to_7c429<OpIndex>, hash<OpIndex>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_OpIndex_bedd =
    __unordered_map_equal<OpIndex, pair<OpIndex, ValueType>, __Cr_equal_to_7c429<OpIndex>, hash<OpIndex>>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_53b6 = __unordered_map_equal<
    WasmMemoryAddress,
    pair<WasmMemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>,
    __Cr_equal_to_7c429<WasmMemoryAddress>,
    hash<WasmMemoryAddress>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_1372 = __unordered_map_equal<
    *mut InlinedAllocation,
    pair<*mut InlinedAllocation, *mut ZoneUnorderedSet_InlinedAllocation_ptr>,
    __Cr_equal_to_7c429<*mut InlinedAllocation>,
    hash<*mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_ValueNode_ptr_b64c = __unordered_map_equal<
    *mut ValueNode,
    pair<*mut ValueNode, *mut VirtualObject>,
    __Cr_equal_to_7c429<*mut ValueNode>,
    __Cr_hash_1c9ed<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_Bytecode_8636 = __unordered_map_equal<
    Bytecode,
    pair<Bytecode, unique_ptr_BytecodeSequenceNode>,
    __Cr_equal_to_7c429<u8>,
    __Cr_hash_27b25<Bytecode>,
>;

#[cfg(feature = "torque_base")]
pub type __unordered_map_equal_Callable_ptr_b6aa = __unordered_map_equal<
    *mut Callable,
    pair<*mut Callable, usize>,
    __Cr_equal_to_7c429<*mut Callable>,
    __Cr_hash_1c9ed<*mut Callable>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_f57b = __unordered_map_equal<
    *mut AsyncCompileJob,
    pair<*mut AsyncCompileJob, unique_ptr_AsyncCompileJob>,
    __Cr_equal_to_7c429<*mut AsyncCompileJob>,
    __Cr_hash_1c9ed<*mut AsyncCompileJob>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_24bb = __unordered_map_equal<
    ImportWrapperCacheKey,
    pair_9265,
    __Cr_equal_to_7c429<ImportWrapperCacheKey>,
    ImportWrapperCacheKey_Hash,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_NativeModule_ptr_59c6 = __unordered_map_equal<
    *mut NativeModule,
    pair<*mut NativeModule, unique_ptr_NativeModuleInfo>,
    __Cr_equal_to_7c429<*mut NativeModule>,
    __Cr_hash_1c9ed<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_NativeModule_ptr_ca4b = __unordered_map_equal<
    *mut NativeModule,
    pair<*mut NativeModule, vector_WeakScriptHandle>,
    __Cr_equal_to_7c429<*mut NativeModule>,
    __Cr_hash_1c9ed<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_NativeModule_ptr_46c4 = __unordered_map_equal<
    *mut NativeModule,
    pair<*mut NativeModule, vector_WasmCode_ptr>,
    __Cr_equal_to_7c429<*mut NativeModule>,
    __Cr_hash_1c9ed<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_NativeModule_ptr_8cfd = __unordered_map_equal<
    *mut NativeModule,
    pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>,
    __Cr_equal_to_7c429<*mut NativeModule>,
    __Cr_hash_1c9ed<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_2779 = __unordered_map_equal<
    StackEntryWrapperCacheKey,
    pair_90cb,
    __Cr_equal_to_7c429<StackEntryWrapperCacheKey>,
    StackEntryWrapperCacheKey_Hash,
>;

#[cfg(feature = "testing")]
pub type __unordered_map_equal_WasmOpcode_6b85 = __unordered_map_equal<
    WasmOpcode,
    pair<WasmOpcode, InstructionStatistics_Entry>,
    __Cr_equal_to_7c429<u32>,
    __Cr_hash_27b25<u32>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_String16_6a25 =
    __unordered_map_equal<String16, pair_const_String16_041c, __Cr_equal_to_7c429<String16>, hash_String16>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_String16_1dda = __unordered_map_equal<
    String16,
    pair<String16, unique_ptr_Global_Script>,
    __Cr_equal_to_7c429<String16>,
    hash_String16,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_String16_5698 =
    __unordered_map_equal<String16, pair<String16, unique_ptr_Value>, __Cr_equal_to_7c429<String16>, hash_String16>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_String16_14c3 =
    __unordered_map_equal<String16, pair<String16, unordered_set_i32>, __Cr_equal_to_7c429<String16>, hash_String16>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_String16_9ec0 =
    __unordered_map_equal<String16, pair<String16, vector_i32>, __Cr_equal_to_7c429<String16>, hash_String16>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_String16_7d4d =
    __unordered_map_equal<String16, pair<String16, vector_pair_i32_i32>, __Cr_equal_to_7c429<String16>, hash_String16>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_String16_bdd2 =
    __unordered_map_equal<String16, pair<String16, *mut PropertyPreview>, __Cr_equal_to_7c429<String16>, hash_String16>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_e3c6 = __unordered_map_equal<
    V8Debugger_CachedStackFrameKey,
    pair_d8d8,
    V8Debugger_CachedStackFrameKey_Equal,
    V8Debugger_CachedStackFrameKey_Hash,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_35e1 = __unordered_map_equal<
    *mut V8DebuggerAgentImpl,
    pair<*mut V8DebuggerAgentImpl, i32>,
    __Cr_equal_to_7c429<*mut V8DebuggerAgentImpl>,
    __Cr_hash_1c9ed<*mut V8DebuggerAgentImpl>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_9cda = __unordered_map_equal<
    *mut V8RuntimeAgentImpl,
    pair<*mut V8RuntimeAgentImpl, i32>,
    __Cr_equal_to_7c429<*mut V8RuntimeAgentImpl>,
    __Cr_hash_1c9ed<*mut V8RuntimeAgentImpl>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_void_ptr_04d1 = __unordered_map_equal<
    *mut rt::c_void,
    pair_const_void_ptr_43a2,
    __Cr_equal_to_7c429<*mut rt::c_void>,
    __Cr_hash_1c9ed<*mut rt::c_void>,
>;

pub type __unordered_map_equal_void_ptr_820f = __unordered_map_equal<
    *mut rt::c_void,
    pair<*mut rt::c_void, usize>,
    __Cr_equal_to_7c429<*mut rt::c_void>,
    __Cr_hash_1c9ed<*mut rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type __unordered_map_equal_void_ptr_0e93 = __unordered_map_equal<
    *mut rt::c_void,
    pair<*mut rt::c_void, SerializerReference>,
    __Cr_equal_to_7c429<*mut rt::c_void>,
    __Cr_hash_1c9ed<*mut rt::c_void>,
>;

pub type __unordered_map_equal_void_ptr_df53 = __unordered_map_equal<
    *mut rt::c_void,
    pair<*mut rt::c_void, *mut rt::c_void>,
    __Cr_equal_to_7c429<*mut rt::c_void>,
    __Cr_hash_1c9ed<*mut rt::c_void>,
>;

impl<_Key: Copy, T: Copy, _Pred: Copy, _Hash: Copy> __unordered_map_equal<_Key, pair<_Key, T>, _Pred, _Hash> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn new_T(__p: _Pred) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }
}

impl<T: Copy> __unordered_map_equal<string, pair<string, T>, __Cr_equal_to_7c429<string>, hash_string> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_ab127(self, __x: *const pair<string, T>, __y: *const pair<string, T>) -> bool {
        __Cr_equal_to_7c429::<string> { _empty: 0, _of: std::marker::PhantomData }
            .call_string_ref(&raw const (*__x).first, &raw const (*__y).first)
    }

    #[inline]
    pub unsafe fn call_string_ref(self, __x: *const pair<string, T>, __y: *const string) -> bool {
        __Cr_equal_to_7c429::<string> { _empty: 0, _of: std::marker::PhantomData }
            .call_string_ref(&raw const (*__x).first, __y)
    }
}

impl<T: Copy, U: Copy, _Hash: Copy>
    __unordered_map_equal<*const T, pair<*const T, U>, __Cr_equal_to_7c429<*const T>, _Hash>
{
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_c13d9(self, __x: *const pair<*const T, U>, __y: *const T) -> bool {
        __Cr_equal_to_7c429::<*const T> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_1419d((*__x).first, __y)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_de733(self, __x: pair<*const T, U>, __y: *const T) -> bool {
        __Cr_equal_to_7c429::<*const T> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_1419d(__x.first, __y)
    }
}

impl<T: Copy, U: Copy, _Hash: Copy> __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, _Hash> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_84e71(self, __x: pair<*mut T, U>, __y: *mut T) -> bool {
        __Cr_equal_to_7c429::<*mut T> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_5f213(__x.first, __y)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_5efcd(self, __x: *const pair<*mut T, U>, __y: *mut T) -> bool {
        __Cr_equal_to_7c429::<*mut T> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_5f213((*__x).first, __y)
    }
}

impl<T: Copy, _Hash: Copy> __unordered_map_equal<i32, pair<i32, T>, __Cr_equal_to_7c429<i32>, _Hash> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_69233(self, __x: pair<i32, T>, __y: i32) -> bool {
        __Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d51b9(__x.first, __y)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_5d297(self, __x: *const pair<i32, T>, __y: i32) -> bool {
        __Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d51b9((*__x).first, __y)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __unordered_map_equal<
        vector_const_Type_ptr,
        pair<vector_const_Type_ptr, T>,
        __Cr_equal_to_7c429<vector_const_Type_ptr>,
        hash<vector_const_Type_ptr>,
    >
{
    #[inline]
    pub unsafe fn call_vector_const_Type_ptr_ref(
        self,
        __x: *const pair<vector_const_Type_ptr, T>,
        __y: *const vector_const_Type_ptr,
    ) -> bool {
        __Cr_equal_to_7c429::<vector_const_Type_ptr> { _empty: 0, _of: std::marker::PhantomData }
            .call_vector_const_Type_ptr_ref(&raw const (*__x).first, __y)
    }
}

impl<T: Copy, _Hash: Copy> __unordered_map_equal<u32, pair<u32, T>, __Cr_equal_to_7c429<u32>, _Hash> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_3a7cf(self, __x: pair<u32, T>, __y: u32) -> bool {
        __Cr_equal_to_7c429::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_93df7(__x.first, __y)
    }

    #[inline]
    pub unsafe fn call_u32_ref(self, __x: *const pair<u32, T>, __y: u32) -> bool {
        __Cr_equal_to_7c429::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_93df7((*__x).first, __y)
    }
}

impl<T: Copy, _Hash: Copy> __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, _Hash> {
    #[inline]
    pub unsafe fn __Cr_call_T_usize_ref_const_a3099(self, __x: pair<usize, T>, __y: usize) -> bool {
        __Cr_equal_to_7c429::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize_ref(__x.first, __y)
    }
}

impl<T: Copy> __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>> {
    #[inline]
    pub unsafe fn __Cr_call_T_usize_ref_const_390fd(self, __x: *const pair<usize, T>, __y: usize) -> bool {
        __Cr_equal_to_7c429::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize_ref((*__x).first, __y)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_KeyEqualSafe, Object_Hasher> {
    #[inline]
    pub unsafe fn call_Tagged_HeapObject_ref(self, __x: pair<Tagged_HeapObject, T>, __y: Tagged_HeapObject) -> bool {
        Object_KeyEqualSafe { _empty: 0 }.call(
            Tagged_Object::new_TaggedImpl_1_usize(__x.first.base),
            Tagged_Object::new_TaggedImpl_1_usize(__y.base),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __unordered_map_equal<OpIndex, pair<OpIndex, T>, __Cr_equal_to_7c429<OpIndex>, hash<OpIndex>> {
    #[inline]
    pub unsafe fn __Cr_call_T_OpIndex_ref_const_35469(self, __x: *const pair<OpIndex, T>, __y: OpIndex) -> bool {
        __Cr_equal_to_7c429::<OpIndex> { _empty: 0, _of: std::marker::PhantomData }.call_OpIndex_ref((*__x).first, __y)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_OpIndex_ref_const_dcefd(self, __x: pair<OpIndex, T>, __y: OpIndex) -> bool {
        __Cr_equal_to_7c429::<OpIndex> { _empty: 0, _of: std::marker::PhantomData }.call_OpIndex_ref(__x.first, __y)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __unordered_map_equal<String16, pair<String16, T>, __Cr_equal_to_7c429<String16>, hash_String16> {
    #[inline]
    pub unsafe fn call_String16_ref(self, __x: *const pair<String16, T>, __y: *const String16) -> bool {
        __Cr_equal_to_7c429::<String16> { _empty: 0, _of: std::marker::PhantomData }
            .call_String16_ref(&raw const (*__x).first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator<_HashIterator> {
    pub __i_: _HashIterator,
}

impl<T: Copy, U: Copy> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __i_: __hash_iterator::<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>::new() }
    }

    #[inline]
    pub unsafe fn new_T(__i: __hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>) -> Self {
        Self { __i_: __i }
    }

    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair<T, U> { self.__i_.op_deref() }

    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair<T, U> {
        pointer_traits::<*mut pair<T, U>>::pointer_to(self.__i_.op_deref())
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator::<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>::op_inc(&raw mut (*this).__i_);
        this
    }

    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_95895<T: Copy, U: Copy>(
    __x: __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    __y: __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
) -> bool {
    __Cr_op_eq_T_T_1717d::<__hash_value_type<T, U>, pair<T, U>>(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator<_HashIterator> {
    pub __i_: _HashIterator,
}

impl<T: Copy, U: Copy>
    __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>
{
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __i_: __hash_const_iterator::<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>::new() }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_92fa9(
        __i: __hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    ) -> Self {
        Self { __i_: __i }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_f60d3(
        __i: __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    ) -> Self {
        Self {
            __i_: __hash_const_iterator::<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>::__Cr_new_T_f085d(
                __i.__i_,
            ),
        }
    }

    #[inline]
    pub unsafe fn op_deref(self) -> *const pair<T, U> { self.__i_.op_deref() }

    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair<T, U> {
        pointer_traits::<*const pair<T, U>>::pointer_to(self.__i_.op_deref())
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator::<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_7a4cb<T: Copy, U: Copy>(
    __x: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    __y: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
) -> bool {
    __Cr_op_eq_T_T_6fbb5::<__hash_value_type<T, U>, pair<T, U>>(__x.__i_, __y.__i_)
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unordered_map_7b685<_Key, _Tp, _Hash, _Pred> {
    pub __table_: __Cr___hash_table_51e7d<
        __hash_value_type<_Key, _Tp>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
        pair<_Key, _Tp>,
    >,
    pub _of: std::marker::PhantomData<(_Key, _Tp, _Hash, _Pred)>,
}

#[cfg(feature = "v8")]
pub type unordered_map_const_Block_ptr_edf5 =
    __Cr_unordered_map_7b685<*const Block, IterationCount, hash<*const Block>, __Cr_equal_to_7c429<*const Block>>;

#[cfg(feature = "v8")]
pub type unordered_map_const_Block_ptr_640b =
    __Cr_unordered_map_7b685<*const Block, LoopFinder_LoopInfo, hash<*const Block>, __Cr_equal_to_7c429<*const Block>>;

#[cfg(feature = "v8")]
pub type unordered_map_const_LoadOp_ptr_bb07 = __Cr_unordered_map_7b685<
    *const LoadOp,
    *const Simd128ReplaceLaneOp,
    hash<*const LoadOp>,
    __Cr_equal_to_7c429<*const LoadOp>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_ab8d = __Cr_unordered_map_7b685<
    *const Simd128ReplaceLaneOp,
    OpIndex,
    hash<*const Simd128ReplaceLaneOp>,
    __Cr_equal_to_7c429<*const Simd128ReplaceLaneOp>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unordered_map_1adad<_Key, _Tp, _Hash, _Pred> {
    pub __table_: __Cr___hash_table_761e3<
        __hash_value_type<_Key, _Tp>,
        __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
        __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
        pair<_Key, _Tp>,
    >,
    pub _of: std::marker::PhantomData<(_Key, _Tp, _Hash, _Pred)>,
}

#[cfg(feature = "v8")]
pub type unordered_map_53e1 = __Cr_unordered_map_1adad<
    *const BasicBlock,
    *const BasicBlock,
    __Cr_hash_1c9ed<*const BasicBlock>,
    __Cr_equal_to_7c429<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_3226 = __Cr_unordered_map_1adad<
    *const BasicBlock,
    vector_const_NodeBase_ptr,
    __Cr_hash_1c9ed<*const BasicBlock>,
    __Cr_equal_to_7c429<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_445e = __Cr_unordered_map_1adad<
    *const BasicBlock,
    vector_GeneratorSplitEdge,
    __Cr_hash_1c9ed<*const BasicBlock>,
    __Cr_equal_to_7c429<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_8680 = __Cr_unordered_map_7b685<
    *const BasicBlock,
    *mut Block,
    hash<*const BasicBlock>,
    __Cr_equal_to_7c429<*const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_const_DeoptFrame_ptr_i32 = __Cr_unordered_map_1adad<
    *const DeoptFrame,
    i32,
    __Cr_hash_1c9ed<*const DeoptFrame>,
    __Cr_equal_to_7c429<*const DeoptFrame>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_b376 = __Cr_unordered_map_1adad<
    *const NodeBase,
    *const BasicBlock,
    __Cr_hash_1c9ed<*const NodeBase>,
    __Cr_equal_to_7c429<*const NodeBase>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_fc36 =
    __Cr_unordered_map_7b685<*const NodeBase, OpIndex, hash<*const NodeBase>, __Cr_equal_to_7c429<*const NodeBase>>;

#[cfg(feature = "v8")]
pub type unordered_map_const_VirtualObject_ptr_i32 = __Cr_unordered_map_1adad<
    *const VirtualObject,
    i32,
    __Cr_hash_1c9ed<*const VirtualObject>,
    __Cr_equal_to_7c429<*const VirtualObject>,
>;

#[cfg(feature = "torque_base")]
pub type unordered_map_1b46 = __Cr_unordered_map_1adad<
    *const ClassType,
    *mut InstanceTypeTree,
    __Cr_hash_1c9ed<*const ClassType>,
    __Cr_equal_to_7c429<*const ClassType>,
>;

#[cfg(feature = "torque_base")]
pub type unordered_map_const_Declarable_ptr_usize = __Cr_unordered_map_1adad<
    *const Declarable,
    usize,
    __Cr_hash_1c9ed<*const Declarable>,
    __Cr_equal_to_7c429<*const Declarable>,
>;

#[cfg(feature = "torque_base")]
pub type unordered_map_9a6c = __Cr_unordered_map_1adad<
    *const Expression,
    *const Identifier,
    __Cr_hash_1c9ed<*const Expression>,
    __Cr_equal_to_7c429<*const Expression>,
>;

#[cfg(feature = "torque_base")]
pub type unordered_map_const_Field_ptr_5242 = __Cr_unordered_map_1adad<
    *const Field,
    set_SourcePosition,
    __Cr_hash_1c9ed<*const Field>,
    __Cr_equal_to_7c429<*const Field>,
>;

#[cfg(feature = "torque_base")]
pub type unordered_map_const_Field_ptr_usize =
    __Cr_unordered_map_1adad<*const Field, usize, __Cr_hash_1c9ed<*const Field>, __Cr_equal_to_7c429<*const Field>>;

#[cfg(feature = "torque_base")]
pub type unordered_map_const_Value_ptr_usize =
    __Cr_unordered_map_1adad<*const Value, usize, __Cr_hash_1c9ed<*const Value>, __Cr_equal_to_7c429<*const Value>>;

#[cfg(feature = "v8")]
pub type unordered_map_9650 = __Cr_unordered_map_1adad<
    *const WasmCode,
    unique_ptr_DebugSideTable,
    __Cr_hash_1c9ed<*const WasmCode>,
    __Cr_equal_to_7c429<*const WasmCode>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_dce0 = __Cr_unordered_map_1adad<
    *const WasmCode,
    UniqueArray<u8, *mut u8>,
    __Cr_hash_1c9ed<*const WasmCode>,
    __Cr_equal_to_7c429<*const WasmCode>,
>;

pub type unordered_map_const_void_ptr_void_ptr_ptr = __Cr_unordered_map_1adad<
    *const rt::c_void,
    *mut *const rt::c_void,
    __Cr_hash_1c9ed<*const rt::c_void>,
    __Cr_equal_to_7c429<*const rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_const_void_ptr_605c = __Cr_unordered_map_1adad<
    *const rt::c_void,
    weak_ptr<BackingStore>,
    __Cr_hash_1c9ed<*const rt::c_void>,
    __Cr_equal_to_7c429<*const rt::c_void>,
>;

pub type unordered_map_const_void_ptr_usize = __Cr_unordered_map_1adad<
    *const rt::c_void,
    usize,
    __Cr_hash_1c9ed<*const rt::c_void>,
    __Cr_equal_to_7c429<*const rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_6e0e = __Cr_unordered_map_1adad<
    *mut PageMemoryRegion,
    unique_ptr_PageMemoryRegion,
    __Cr_hash_1c9ed<*mut PageMemoryRegion>,
    __Cr_equal_to_7c429<*mut PageMemoryRegion>,
>;

pub type unordered_map_i32_i32 = __Cr_unordered_map_1adad<i32, i32, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_8315 =
    __Cr_unordered_map_1adad<i32, map_i32_V8InspectorSessionImpl_ptr, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

pub type unordered_map_i32_set_Builtin =
    __Cr_unordered_map_1adad<i32, set_i32, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_shared_ptr_WasmWrapperHandle = __Cr_unordered_map_1adad<
    i32,
    shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    __Cr_hash_27b25<i32>,
    __Cr_equal_to_7c429<i32>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_shared_ptr_InjectedScript = __Cr_unordered_map_1adad<
    i32,
    shared_ptr<InjectedScript, *mut InjectedScript>,
    __Cr_hash_27b25<i32>,
    __Cr_equal_to_7c429<i32>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_shared_ptr_InspectedContext = __Cr_unordered_map_1adad<
    i32,
    shared_ptr<InspectedContext, *mut InspectedContext>,
    __Cr_hash_27b25<i32>,
    __Cr_equal_to_7c429<i32>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_e97c =
    __Cr_unordered_map_1adad<i32, unique_ptr_b4f2, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_8649 =
    __Cr_unordered_map_1adad<i32, unique_ptr_V8ConsoleMessageStorage, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

pub type unordered_map_i32_vector_i32 =
    __Cr_unordered_map_1adad<i32, vector_i32, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_ProfileStackTrace =
    __Cr_unordered_map_1adad<i32, ProfileStackTrace, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_vector_Sampler_ptr =
    __Cr_unordered_map_1adad<i32, vector_Sampler_ptr, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_weak_ptr_AsyncStackTrace =
    __Cr_unordered_map_1adad<i32, weak_ptr<AsyncStackTrace>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_weak_ptr_V8DebuggerBarrier =
    __Cr_unordered_map_1adad<i32, weak_ptr<V8DebuggerBarrier>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

pub type unordered_map_i32_usize = __Cr_unordered_map_1adad<i32, usize, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_Global_Value = __Cr_unordered_map_1adad<
    i32,
    Global<crate::include::v8_value::Value>,
    __Cr_hash_27b25<i32>,
    __Cr_equal_to_7c429<i32>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_a4c7 = __Cr_unordered_map_7b685<
    i32,
    DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>,
    hash<i32>,
    __Cr_equal_to_7c429<i32>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_SmallVector_i32_32 =
    __Cr_unordered_map_1adad<i32, SmallVector_i32_32, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_ScriptData =
    __Cr_unordered_map_1adad<i32, AllocationTracker_ScriptData, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_Handle_Object =
    __Cr_unordered_map_1adad<i32, Handle<Object>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_Handle_ScopeInfo =
    __Cr_unordered_map_1adad<i32, Handle<ScopeInfo>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_Tagged_ScopeInfo = __Cr_unordered_map_1adad<
    i32,
    internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
    __Cr_hash_27b25<i32>,
    __Cr_equal_to_7c429<i32>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_Constant_58c4 = __Cr_unordered_map_7b685<i32, Constant, hash<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_a718 =
    __Cr_unordered_map_7b685<i32, *mut InstructionScheduler_ScheduleGraphNode, hash<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_Node_ptr_6f58 =
    __Cr_unordered_map_7b685<i32, *mut Node, hash<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_483c =
    __Cr_unordered_map_7b685<i32, SnapshotTableKey_const_ValueNode_ptr_NoKeyData, hash<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_Variable_3ca3 = __Cr_unordered_map_7b685<
    i32,
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    hash<i32>,
    __Cr_equal_to_7c429<i32>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_String16 =
    __Cr_unordered_map_1adad<i32, String16, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_i32_V8DebuggerId =
    __Cr_unordered_map_1adad<i32, V8DebuggerId, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_isize_Node_ptr_dfcb =
    __Cr_unordered_map_7b685<isize, *mut Node, hash<isize>, __Cr_equal_to_7c429<isize>>;

#[cfg(feature = "v8")]
pub type unordered_map_pair_i32_i8_0fc6 =
    __Cr_unordered_map_7b685<pair<i32, i8>, *mut Node, hash_pair_i32_i8, equal_to_pair_i32_i8>;

pub type unordered_map_pair_i32_i32_i32_f161 =
    __Cr_unordered_map_1adad<pair<i32, i32>, i32, hash_pair_i32_i32, equal_to_pair_i32_i32>;

#[cfg(feature = "v8")]
pub type unordered_map_pair_isize_i8_38fc =
    __Cr_unordered_map_7b685<pair<isize, i8>, *mut Node, hash_pair_isize_i8, equal_to_pair_isize_i8>;

pub type unordered_map_string_bool = __Cr_unordered_map_1adad<string, bool, hash_string, __Cr_equal_to_7c429<string>>;

pub type unordered_map_string_f64 = __Cr_unordered_map_1adad<string, f64, hash_string, __Cr_equal_to_7c429<string>>;

pub type unordered_map_string_i32 = __Cr_unordered_map_1adad<string, i32, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "redline")]
pub type unordered_map_string_Action =
    __Cr_unordered_map_1adad<string, Action, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "torque_base")]
pub type unordered_map_string_e2d2 = __Cr_unordered_map_1adad<
    string,
    __Cr_optional_15d95<*mut Binding<LocalLabel>>,
    hash_string,
    __Cr_equal_to_7c429<string>,
>;

#[cfg(feature = "torque_base")]
pub type unordered_map_string_06d4 = __Cr_unordered_map_1adad<
    string,
    __Cr_optional_15d95<*mut Binding<LocalValue>>,
    hash_string,
    __Cr_equal_to_7c429<string>,
>;

pub type unordered_map_string_string =
    __Cr_unordered_map_1adad<string, string, hash_string, __Cr_equal_to_7c429<string>>;

impl rt::Destroy for unordered_map_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_string) { unordered_map_string_string::__Cr_dtor_17bd9(this) }
}

#[cfg(feature = "unittests")]
pub type unordered_map_string_unique_ptr_Entry =
    __Cr_unordered_map_1adad<string, unique_ptr_Entry, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "v8")]
pub type unordered_map_string_vector_Flag_ptr =
    __Cr_unordered_map_1adad<string, vector_Flag_ptr, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "torque_base")]
pub type unordered_map_string_vector_Declarable_ptr =
    __Cr_unordered_map_1adad<string, vector_Declarable_ptr, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "testing")]
pub type unordered_map_string_TestSuite_ptr =
    __Cr_unordered_map_1adad<string, *mut TestSuite, hash_string, __Cr_equal_to_7c429<string>>;

pub type unordered_map_string_usize = __Cr_unordered_map_1adad<string, usize, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "shell")]
pub type unordered_map_string_Counter_ptr =
    __Cr_unordered_map_1adad<string, *mut Counter, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "builtins")]
pub type unordered_map_string_41e4 =
    __Cr_unordered_map_1adad<string, ProfileDataFromFileInternal, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "v8")]
pub type unordered_map_string_InstanceType =
    __Cr_unordered_map_1adad<string, InstanceType, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "unittests")]
pub type KeyCache = __Cr_unordered_map_1adad<string, CachedKey, hash_string, __Cr_equal_to_7c429<string>>;

#[cfg(feature = "redline")]
pub type unordered_map_string_view_BindingInfo = __Cr_unordered_map_1adad<
    basic_string_view<i8, char_traits_i8>,
    BindingInfo,
    hash_string_view,
    equal_to_string_view,
>;

#[cfg(feature = "v8")]
pub type unordered_map_c5d1 = __Cr_unordered_map_7b685<
    tuple_ValueNode_ptr_i32,
    *mut crate::src::maglev::maglev_ir::Node,
    hash<tuple_ValueNode_ptr_i32>,
    __Cr_equal_to_7c429<tuple_ValueNode_ptr_i32>,
>;

#[cfg(feature = "torque_base")]
pub type unordered_map_3528 = __Cr_unordered_map_1adad<
    vector_const_Type_ptr,
    *const Type,
    hash<vector_const_Type_ptr>,
    __Cr_equal_to_7c429<vector_const_Type_ptr>,
>;

#[cfg(feature = "torque_base")]
pub type unordered_map_2366 = __Cr_unordered_map_1adad<
    vector_const_Type_ptr,
    *mut Callable,
    hash<vector_const_Type_ptr>,
    __Cr_equal_to_7c429<vector_const_Type_ptr>,
>;

pub type unordered_map_u32_i32 = __Cr_unordered_map_1adad<u32, i32, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

#[cfg(feature = "v8")]
pub type unordered_map_u32_i32_hash_u32_6d8c = __Cr_unordered_map_7b685<u32, i32, hash<u32>, __Cr_equal_to_7c429<u32>>;

pub type unordered_map_u32_vector_u32 =
    __Cr_unordered_map_1adad<u32, vector_BigO, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

pub type unordered_map_u32_vector_usize =
    __Cr_unordered_map_1adad<u32, vector_ElementOfImplCorpusType, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

pub type unordered_map_u32_u32 = __Cr_unordered_map_1adad<u32, u32, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

pub type unordered_map_u32_usize_ptr =
    __Cr_unordered_map_1adad<u32, *mut usize, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

pub type unordered_map_u32_BranchHint =
    __Cr_unordered_map_1adad<u32, BranchHint, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

#[cfg(feature = "v8")]
pub type unordered_map_u32_cdc7 =
    __Cr_unordered_map_7b685<u32, Handle_FixedUInt16Array, hash<u32>, __Cr_equal_to_7c429<u32>>;

#[cfg(feature = "v8")]
pub type unordered_map_u32_5c9f =
    __Cr_unordered_map_7b685<u32, *mut ZoneList<CharacterRange>, hash<u32>, __Cr_equal_to_7c429<u32>>;

#[cfg(feature = "v8")]
pub type unordered_map_u32_State_c79a =
    __Cr_unordered_map_7b685<u32, VariableTracker_State, hash<u32>, __Cr_equal_to_7c429<u32>>;

#[cfg(feature = "v8")]
pub type unordered_map_u32_e1a2 = __Cr_unordered_map_7b685<
    u32,
    *mut crate::src::compiler::escape_analysis::VirtualObject,
    hash<u32>,
    __Cr_equal_to_7c429<u32>,
>;

#[cfg(feature = "v8")]
pub type BranchHintInfo = __Cr_unordered_map_1adad<u32, BranchHintMap, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

#[cfg(feature = "v8")]
pub type unordered_map_u32_FunctionTypeFeedback =
    __Cr_unordered_map_1adad<u32, FunctionTypeFeedback, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

pub type unordered_map_usize_const_u8_ptr =
    __Cr_unordered_map_1adad<usize, *const u8, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

pub type unordered_map_usize_const_u16_ptr =
    __Cr_unordered_map_1adad<usize, *const u16, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

pub type unordered_map_usize_string =
    __Cr_unordered_map_1adad<usize, string, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

pub type unordered_map_usize_unique_ptr_i8_array =
    __Cr_unordered_map_1adad<usize, unique_ptr_i8_array, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

pub type unordered_map_usize_vector_usize =
    __Cr_unordered_map_1adad<usize, vector_ElementOfImplCorpusType, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

#[cfg(feature = "v8")]
pub type unordered_map_usize_weak_ptr_AsyncStackTrace =
    __Cr_unordered_map_1adad<usize, weak_ptr<AsyncStackTrace>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

pub type unordered_map_usize_CallReaction =
    __Cr_unordered_map_1adad<usize, u32, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

#[cfg(feature = "v8")]
pub type unordered_map_usize_u32_ContextHash =
    __Cr_unordered_map_1adad<usize, u32, MarkingWorklists_ContextHash, __Cr_equal_to_7c429<usize>>;

pub type unordered_map_usize_usize =
    __Cr_unordered_map_1adad<usize, usize, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

impl rt::Destroy for unordered_map_usize_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_usize_usize) { unordered_map_usize_usize::__Cr_dtor_a89c1(this) }
}

#[cfg(feature = "v8")]
pub type unordered_map_usize_Global_Context =
    __Cr_unordered_map_1adad<usize, Global<Context>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

#[cfg(feature = "v8")]
pub type unordered_map_usize_Cancelable_ptr =
    __Cr_unordered_map_1adad<usize, *mut Cancelable, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

pub type unordered_map_usize_void_ptr =
    __Cr_unordered_map_1adad<usize, *mut rt::c_void, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>;

#[cfg(feature = "shell")]
pub type unordered_map_TaskRunner_ptr_f88f = __Cr_unordered_map_1adad<
    *mut TaskRunner,
    weak_ptr<DelayedTasksPlatform_DelayedTaskRunner>,
    __Cr_hash_1c9ed<*mut TaskRunner>,
    __Cr_equal_to_7c429<*mut TaskRunner>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_JSDispatchHandle_u32 = __Cr_unordered_map_1adad<
    StrongAlias<JSDispatchHandleAliasTag, u32>,
    u32,
    hash_JSDispatchHandle,
    equal_to_JSDispatchHandle,
>;

#[cfg(feature = "v8")]
pub type unordered_map_ThreadId_76b7 = __Cr_unordered_map_1adad<
    ThreadId,
    *mut Isolate_PerIsolateThreadData,
    Isolate_ThreadDataTable_Hasher,
    __Cr_equal_to_7c429<ThreadId>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_BasePage_ptr_3855 =
    __Cr_unordered_map_1adad<*mut BasePage, unique_ptr_4834, hash_BasePage_ptr, __Cr_equal_to_7c429<*mut BasePage>>;

#[cfg(feature = "v8")]
pub type unordered_map_Builtin_f708 =
    __Cr_unordered_map_1adad<Builtin, unordered_map_i32_set_Builtin, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_Builtin_CallProbabilities =
    __Cr_unordered_map_1adad<Builtin, CallProbabilities, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_Builtin_u32 =
    __Cr_unordered_map_1adad<Builtin, u32, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type CallProbabilities =
    __Cr_unordered_map_1adad<Builtin, CallProbability, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_Builtin_Cluster_ptr =
    __Cr_unordered_map_1adad<Builtin, *mut Cluster, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>;

#[cfg(feature = "v8")]
pub type unordered_map_9ed4 =
    __Cr_unordered_map_1adad<CodeEntryAndPosition, *mut ProfileNode, ProfileNode_Hasher, ProfileNode_Equals>;

#[cfg(feature = "v8")]
pub type unordered_map_0420 =
    __Cr_unordered_map_1adad<Handle<HeapObject>, usize, Handle_hash<HeapObject>, Handle_equal_to<HeapObject>>;

#[cfg(feature = "v8")]
pub type unordered_map_Handle_Module_0548 =
    __Cr_unordered_map_7b685<Handle<Module>, *mut UnorderedStringSet, ModuleHandleHash, ModuleHandleEqual>;

#[cfg(feature = "v8")]
pub type unordered_map_Handle_String__9318 =
    __Cr_unordered_map_7b685<Handle<String_>, Handle<Object>, StringHandleHash, StringHandleEqual>;

#[cfg(feature = "v8")]
pub type unordered_map_InstanceType_fa78 = __Cr_unordered_map_1adad<
    InstanceType,
    unordered_map_string_i32,
    __Cr_hash_27b25<InstanceType>,
    __Cr_equal_to_7c429<u16>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_Isolate_ptr_ab09 = __Cr_unordered_map_1adad<
    *mut Isolate,
    unique_ptr_IsolateInfo,
    __Cr_hash_1c9ed<*mut Isolate>,
    __Cr_equal_to_7c429<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_Isolate_ptr_a0ef = __Cr_unordered_map_1adad<
    *mut Isolate,
    *mut WasmGCForegroundTask,
    __Cr_hash_1c9ed<*mut Isolate>,
    __Cr_equal_to_7c429<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_Isolate_ptr_PerIsolateDebugData = __Cr_unordered_map_1adad<
    *mut Isolate,
    DebugInfoImpl_PerIsolateDebugData,
    __Cr_hash_1c9ed<*mut Isolate>,
    __Cr_equal_to_7c429<*mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_MemoryChunk_ptr_0661 = __Cr_unordered_map_1adad<
    *mut MemoryChunk,
    vector_pair_usize_usize,
    hash_MemoryChunk_ptr,
    __Cr_equal_to_7c429<*mut MemoryChunk>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_MutablePage_ptr_55cf =
    __Cr_unordered_map_1adad<*mut MutablePage, isize, hash_MutablePage_ptr, __Cr_equal_to_7c429<*mut MutablePage>>;

#[cfg(feature = "v8")]
pub type unordered_map_MutablePage_ptr_d661 = __Cr_unordered_map_1adad<
    *mut MutablePage,
    unique_ptr_TypedSlots,
    hash_MutablePage_ptr,
    __Cr_equal_to_7c429<*mut MutablePage>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_Sample_ptr_unique_ptr_Sample = __Cr_unordered_map_1adad<
    *mut SamplingHeapProfiler_Sample,
    unique_ptr_Sample,
    __Cr_hash_1c9ed<*mut SamplingHeapProfiler_Sample>,
    __Cr_equal_to_7c429<*mut SamplingHeapProfiler_Sample>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_Scope_ptr_i32 =
    __Cr_unordered_map_1adad<*mut Scope, i32, __Cr_hash_1c9ed<*mut Scope>, __Cr_equal_to_7c429<*mut Scope>>;

#[cfg(feature = "v8")]
pub type unordered_map_FunctionSig_85d3 = __Cr_unordered_map_7b685<
    Signature<ValueType>,
    ModuleTypeIndex,
    hash<Signature<ValueType>>,
    __Cr_equal_to_7c429<Signature<ValueType>>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_5a3f = __Cr_unordered_map_1adad<
    internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
    flat_hash_set_i32_Hash_i32_e113,
    Object_Hasher,
    __Cr_equal_to_7c429<internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_bb03 =
    __Cr_unordered_map_1adad<Tagged_HeapObject, *const i8, Object_Hasher, Object_KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type unordered_map_b4e5 =
    __Cr_unordered_map_1adad<Tagged_HeapObject, Tagged_HeapObject, Object_Hasher, Object_KeyEqualSafe>;

#[cfg(feature = "v8")]
pub type unordered_map_9342 = __Cr_unordered_map_1adad<
    Tagged_HeapObject,
    internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    Object_Hasher,
    __Cr_equal_to_7c429<Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_31e9 = __Cr_unordered_map_1adad<
    Tagged_HeapObject,
    V8HeapExplorer_NativeContextTagInfo,
    Object_Hasher,
    __Cr_equal_to_7c429<Tagged_HeapObject>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_Tagged_Map_b899 = __Cr_unordered_map_1adad<
    internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    FieldStatsCollector_JSObjectFieldStats,
    Object_Hasher,
    __Cr_equal_to_7c429<internal_Tagged_c3d49<Map, Tagged_HeapObject>>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_FeedbackSource_0edb =
    __Cr_unordered_map_7b685<FeedbackSource, *const ProcessedFeedback, FeedbackSource_Hash, FeedbackSource_Equal>;

#[cfg(feature = "v8")]
pub type unordered_map_FrameStateInput_8047 = __Cr_unordered_map_7b685<
    InstructionSelector_FrameStateInput,
    *mut InstructionSelector_CachedStateValues,
    InstructionSelector_FrameStateInput_Hash,
    InstructionSelector_FrameStateInput_Equal,
>;

#[cfg(feature = "v8")]
pub type unordered_map_Node_ptr_bool_2f43 =
    __Cr_unordered_map_7b685<*mut Node, bool, hash<*mut Node>, __Cr_equal_to_7c429<*mut Node>>;

#[cfg(feature = "v8")]
pub type unordered_map_Node_ptr_i32_78a0 =
    __Cr_unordered_map_7b685<*mut Node, i32, hash<*mut Node>, __Cr_equal_to_7c429<*mut Node>>;

#[cfg(feature = "v8")]
pub type unordered_map_Node_ptr_6cb6 =
    __Cr_unordered_map_7b685<*mut Node, ZoneVector<*mut Node>, hash<*mut Node>, __Cr_equal_to_7c429<*mut Node>>;

#[cfg(feature = "v8")]
pub type unordered_map_e2e3 = __Cr_unordered_map_7b685<
    PropertyAccessTarget,
    PropertyAccessInfo,
    PropertyAccessTarget_Hash,
    PropertyAccessTarget_Equal,
>;

#[cfg(feature = "v8")]
pub type unordered_map_RpoNumber_8105 = __Cr_unordered_map_7b685<
    RpoNumber,
    ZoneVector<GapJumpRecord_Record>,
    GapJumpRecord_RpoNumberHash,
    __Cr_equal_to_7c429<RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_OpIndex_a721 =
    __Cr_unordered_map_7b685<OpIndex, ZoneVector<*mut PackNode>, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

#[cfg(feature = "v8")]
pub type unordered_map_OpIndex_88f0 =
    __Cr_unordered_map_7b685<OpIndex, ZoneVector<*mut ShufflePackNode>, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

#[cfg(feature = "v8")]
pub type unordered_map_OpIndex_17ef =
    __Cr_unordered_map_7b685<OpIndex, *mut PackNode, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

#[cfg(feature = "v8")]
pub type unordered_map_OpIndex_BaseData_1ecf =
    __Cr_unordered_map_7b685<OpIndex, BaseData, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

#[cfg(feature = "v8")]
pub type unordered_map_OpIndex_5fec =
    __Cr_unordered_map_7b685<OpIndex, ValueType, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

#[cfg(feature = "v8")]
pub type unordered_map_58b8 = __Cr_unordered_map_7b685<
    WasmMemoryAddress,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    hash<WasmMemoryAddress>,
    __Cr_equal_to_7c429<WasmMemoryAddress>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_c887 = __Cr_unordered_map_7b685<
    *mut InlinedAllocation,
    *mut ZoneUnorderedSet_InlinedAllocation_ptr,
    hash<*mut InlinedAllocation>,
    __Cr_equal_to_7c429<*mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_ValueNode_ptr_VirtualObject_ptr = __Cr_unordered_map_1adad<
    *mut ValueNode,
    *mut VirtualObject,
    __Cr_hash_1c9ed<*mut ValueNode>,
    __Cr_equal_to_7c429<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_Bytecode_ba85 = __Cr_unordered_map_1adad<
    Bytecode,
    unique_ptr_BytecodeSequenceNode,
    __Cr_hash_27b25<Bytecode>,
    __Cr_equal_to_7c429<u8>,
>;

#[cfg(feature = "torque_base")]
pub type unordered_map_Callable_ptr_usize =
    __Cr_unordered_map_1adad<*mut Callable, usize, __Cr_hash_1c9ed<*mut Callable>, __Cr_equal_to_7c429<*mut Callable>>;

#[cfg(feature = "v8")]
pub type unordered_map_08be = __Cr_unordered_map_1adad<
    *mut AsyncCompileJob,
    unique_ptr_AsyncCompileJob,
    __Cr_hash_1c9ed<*mut AsyncCompileJob>,
    __Cr_equal_to_7c429<*mut AsyncCompileJob>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_a457 = __Cr_unordered_map_1adad<
    ImportWrapperCacheKey,
    weak_ptr<WasmWrapperHandle>,
    ImportWrapperCacheKey_Hash,
    __Cr_equal_to_7c429<ImportWrapperCacheKey>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_NativeModule_ptr_9eca = __Cr_unordered_map_1adad<
    *mut NativeModule,
    unique_ptr_NativeModuleInfo,
    __Cr_hash_1c9ed<*mut NativeModule>,
    __Cr_equal_to_7c429<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_NativeModule_ptr_c2ff = __Cr_unordered_map_1adad<
    *mut NativeModule,
    vector_WeakScriptHandle,
    __Cr_hash_1c9ed<*mut NativeModule>,
    __Cr_equal_to_7c429<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_NativeModule_ptr_60a2 = __Cr_unordered_map_1adad<
    *mut NativeModule,
    vector_WasmCode_ptr,
    __Cr_hash_1c9ed<*mut NativeModule>,
    __Cr_equal_to_7c429<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_NativeModule_ptr_b21d = __Cr_unordered_map_1adad<
    *mut NativeModule,
    WasmEngine_IsolateInfo_CodeToLogPerModule,
    __Cr_hash_1c9ed<*mut NativeModule>,
    __Cr_equal_to_7c429<*mut NativeModule>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_8abc = __Cr_unordered_map_1adad<
    StackEntryWrapperCacheKey,
    weak_ptr<WasmWrapperHandle>,
    StackEntryWrapperCacheKey_Hash,
    __Cr_equal_to_7c429<StackEntryWrapperCacheKey>,
>;

#[cfg(feature = "testing")]
pub type unordered_map_WasmOpcode_Entry =
    __Cr_unordered_map_1adad<WasmOpcode, InstructionStatistics_Entry, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>;

#[cfg(feature = "v8")]
pub type unordered_map_String16_4913 = __Cr_unordered_map_1adad<
    String16,
    shared_ptr<V8DebuggerScript, *mut V8DebuggerScript>,
    hash_String16,
    __Cr_equal_to_7c429<String16>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_String16_ce82 =
    __Cr_unordered_map_1adad<String16, unique_ptr_Global_Script, hash_String16, __Cr_equal_to_7c429<String16>>;

#[cfg(feature = "v8")]
pub type unordered_map_String16_unique_ptr_Value =
    __Cr_unordered_map_1adad<String16, unique_ptr_Value, hash_String16, __Cr_equal_to_7c429<String16>>;

#[cfg(feature = "v8")]
pub type unordered_map_String16_unordered_set_i32 =
    __Cr_unordered_map_1adad<String16, unordered_set_i32, hash_String16, __Cr_equal_to_7c429<String16>>;

#[cfg(feature = "v8")]
pub type unordered_map_String16_vector_i32 =
    __Cr_unordered_map_1adad<String16, vector_i32, hash_String16, __Cr_equal_to_7c429<String16>>;

#[cfg(feature = "v8")]
pub type unordered_map_String16_vector_pair_i32_i32 =
    __Cr_unordered_map_1adad<String16, vector_pair_i32_i32, hash_String16, __Cr_equal_to_7c429<String16>>;

#[cfg(feature = "v8")]
pub type unordered_map_String16_PropertyPreview_ptr =
    __Cr_unordered_map_1adad<String16, *mut PropertyPreview, hash_String16, __Cr_equal_to_7c429<String16>>;

#[cfg(feature = "v8")]
pub type unordered_map_b4ef = __Cr_unordered_map_1adad<
    V8Debugger_CachedStackFrameKey,
    weak_ptr<StackFrame>,
    V8Debugger_CachedStackFrameKey_Hash,
    V8Debugger_CachedStackFrameKey_Equal,
>;

#[cfg(feature = "v8")]
pub type unordered_map_V8DebuggerAgentImpl_ptr_i32 = __Cr_unordered_map_1adad<
    *mut V8DebuggerAgentImpl,
    i32,
    __Cr_hash_1c9ed<*mut V8DebuggerAgentImpl>,
    __Cr_equal_to_7c429<*mut V8DebuggerAgentImpl>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_V8RuntimeAgentImpl_ptr_i32 = __Cr_unordered_map_1adad<
    *mut V8RuntimeAgentImpl,
    i32,
    __Cr_hash_1c9ed<*mut V8RuntimeAgentImpl>,
    __Cr_equal_to_7c429<*mut V8RuntimeAgentImpl>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_void_ptr_c863 = __Cr_unordered_map_1adad<
    *mut rt::c_void,
    weak_ptr<AsyncStackTrace>,
    __Cr_hash_1c9ed<*mut rt::c_void>,
    __Cr_equal_to_7c429<*mut rt::c_void>,
>;

pub type unordered_map_void_ptr_usize = __Cr_unordered_map_1adad<
    *mut rt::c_void,
    usize,
    __Cr_hash_1c9ed<*mut rt::c_void>,
    __Cr_equal_to_7c429<*mut rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type unordered_map_void_ptr_SerializerReference = __Cr_unordered_map_1adad<
    *mut rt::c_void,
    SerializerReference,
    __Cr_hash_1c9ed<*mut rt::c_void>,
    __Cr_equal_to_7c429<*mut rt::c_void>,
>;

pub type unordered_map_void_ptr_void_ptr = __Cr_unordered_map_1adad<
    *mut rt::c_void,
    *mut rt::c_void,
    __Cr_hash_1c9ed<*mut rt::c_void>,
    __Cr_equal_to_7c429<*mut rt::c_void>,
>;

impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Pred: Copy> __Cr_unordered_map_1adad<_Key, _Tp, _Hash, _Pred> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __table_: __Cr___hash_table_761e3::<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
                pair<_Key, _Tp>,
            >::__Cr_new_a63f9(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0fbf7(this: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::__Cr_dtor_008e3(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __Cr___hash_table_761e3::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::size_const(&raw const (*this).__table_)
            == 0
    }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>::new_T(
            __Cr___hash_table_761e3::<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
                pair<_Key, _Tp>,
            >::begin(&raw mut (*this).__table_),
        )
    }

    #[inline]
    pub unsafe fn end(
        this: *mut Self,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>::new_T(
            __Cr___hash_table_761e3::<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
                pair<_Key, _Tp>,
            >::end(&raw mut (*this).__table_),
        )
    }

    #[inline]
    pub unsafe fn begin_const(
        this: *const Self,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    {
        __hash_map_const_iterator::<
            __hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__Cr_new_T_92fa9(__Cr___hash_table_761e3::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::begin_const(&raw const (*this).__table_))
    }

    #[inline]
    pub unsafe fn end_const(
        this: *const Self,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    {
        __hash_map_const_iterator::<
            __hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__Cr_new_T_92fa9(__Cr___hash_table_761e3::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::end_const(&raw const (*this).__table_))
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_d10a5(
        this: *mut Self,
        __p: __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>,
        >: rt::Destroy,
    {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>::new_T(__Cr___hash_table_761e3::<__hash_value_type<_Key, _Tp>, __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>, __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>, pair<_Key, _Tp>>::__Cr_erase_T_4d0b1(&raw mut (*this).__table_, __hash_const_iterator::<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>::__Cr_new_T_f085d(__p.__i_)))
    }
}

impl<_Key: Copy, _Tp: Copy, _Hash: Copy> __Cr_unordered_map_1adad<_Key, _Tp, _Hash, __Cr_equal_to_7c429<_Key>> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __u: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, __Cr_equal_to_7c429<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, __Cr_equal_to_7c429<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__Cr_ctor_T_df087(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a89c1(this: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, __Cr_equal_to_7c429<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, __Cr_equal_to_7c429<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__Cr_dtor_cc257(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __Cr___hash_table_761e3::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, __Cr_equal_to_7c429<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, __Cr_equal_to_7c429<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::size_const(&raw const (*this).__table_)
    }

    #[inline]
    pub unsafe fn __Cr_clear_8a585(this: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, __Cr_equal_to_7c429<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, __Cr_equal_to_7c429<_Key>, _Hash>,
            pair<_Key, _Tp>,
        >::__Cr_clear_2d6c5(&raw mut (*this).__table_);
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Pred: Copy> __Cr_unordered_map_7b685<_Key, _Tp, _Hash, _Pred> {
    #[inline]
    pub unsafe fn __Cr_dtor_c6833(this: *mut Self) {
        __Cr___hash_table_51e7d::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::__Cr_dtor_e6f3b(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_77b65(this: *mut Self) {
        __Cr___hash_table_51e7d::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::__Cr_dtor_ed147(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>::new_T(
            __Cr___hash_table_51e7d::<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
                pair<_Key, _Tp>,
            >::begin(&raw mut (*this).__table_),
        )
    }

    #[inline]
    pub unsafe fn end(
        this: *mut Self,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>::new_T(
            __Cr___hash_table_51e7d::<
                __hash_value_type<_Key, _Tp>,
                __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
                __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
                pair<_Key, _Tp>,
            >::end(&raw mut (*this).__table_),
        )
    }

    #[inline]
    pub unsafe fn end_const(
        this: *const Self,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    {
        __hash_map_const_iterator::<
            __hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__Cr_new_T_92fa9(__Cr___hash_table_51e7d::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::end_const(&raw const (*this).__table_))
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        __Cr___hash_table_51e7d::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::clear(&raw mut (*this).__table_);
    }

    pub unsafe fn ctor_usize(
        this: *mut Self,
        __n: usize,
        __hf: _Hash,
        __eql: _Pred,
        __a: ZoneAllocator<pair<_Key, _Tp>>,
    ) {
        (*this).__table_ = __Cr___hash_table_51e7d::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::new(
            &__unordered_map_hasher::<_Key, pair<_Key, _Tp>, _Hash, _Pred>::new_T(__hf),
            &__unordered_map_equal::<_Key, pair<_Key, _Tp>, _Pred, _Hash>::new_T(__eql),
            &{ __a },
        );
        __Cr___hash_table_51e7d::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, _Pred, _Hash>,
            pair<_Key, _Tp>,
        >::__rehash_unique(&raw mut (*this).__table_, __n);
    }
}

impl<_Key: Copy, T: Copy, _Hash: Copy>
    __Cr_unordered_map_1adad<_Key, __Cr_vector_a38e9<T, allocator<T>>, _Hash, __Cr_equal_to_7c429<_Key>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_9c003(this: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<_Key, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                _Key,
                pair<_Key, __Cr_vector_a38e9<T, allocator<T>>>,
                _Hash,
                __Cr_equal_to_7c429<_Key>,
            >,
            __unordered_map_equal<
                _Key,
                pair<_Key, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<_Key>,
                _Hash,
            >,
            pair<_Key, __Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_dtor_1e3ff(&raw mut (*this).__table_);
    }
}

impl<T: Copy> __Cr_unordered_map_1adad<i32, shared_ptr<T, *mut T>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>> {
    #[inline]
    pub unsafe fn __Cr_dtor_30203(this: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<i32, shared_ptr<T, *mut T>>,
            __unordered_map_hasher<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, shared_ptr<T, *mut T>>,
        >::__Cr_dtor_462e5(&raw mut (*this).__table_);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_op_index_i32_ref_40bc1(this: *mut Self, __k: *const i32) -> *mut shared_ptr<T, *mut T>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>,
            __hash_node_destructor<
                allocator<__hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>>,
            >,
            __hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_761e3::<
            __hash_value_type<i32, shared_ptr<T, *mut T>>,
            __unordered_map_hasher<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, shared_ptr<T, *mut T>>,
        >::__Cr___emplace_unique_piecewise_construct_t_ref_tuple_i32_ref_ref_tup_04add(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl<_Key: Copy, T: Copy, _Hash: Copy, _Pred: Copy> __Cr_unordered_map_1adad<_Key, weak_ptr<T>, _Hash, _Pred> {
    #[inline]
    pub unsafe fn __Cr_dtor_c5739(this: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<_Key, weak_ptr<T>>,
            __unordered_map_hasher<_Key, pair<_Key, weak_ptr<T>>, _Hash, _Pred>,
            __unordered_map_equal<_Key, pair<_Key, weak_ptr<T>>, _Pred, _Hash>,
            pair<_Key, weak_ptr<T>>,
        >::__Cr_dtor_06453(&raw mut (*this).__table_);
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy> __Cr_unordered_map_1adad<_Key, Global<T>, __Cr_hash_27b25<_Key>, __Cr_equal_to_7c429<_Key>> {
    #[inline]
    pub unsafe fn __Cr_dtor_c2235(this: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<_Key, Global<T>>,
            __unordered_map_hasher<_Key, pair<_Key, Global<T>>, __Cr_hash_27b25<_Key>, __Cr_equal_to_7c429<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, Global<T>>, __Cr_equal_to_7c429<_Key>, __Cr_hash_27b25<_Key>>,
            pair<_Key, Global<T>>,
        >::__Cr_dtor_7de29(&raw mut (*this).__table_);
    }
}

impl<_Tp: Copy> __Cr_unordered_map_1adad<string, _Tp, hash_string, __Cr_equal_to_7c429<string>> {
    #[inline]
    pub unsafe fn __Cr_dtor_2e4bd(this: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<string, _Tp>,
            __unordered_map_hasher<string, pair<string, _Tp>, hash_string, __Cr_equal_to_7c429<string>>,
            __unordered_map_equal<string, pair<string, _Tp>, __Cr_equal_to_7c429<string>, hash_string>,
            pair<string, _Tp>,
        >::__Cr_dtor_06a49(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6a15f(this: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<string, _Tp>,
            __unordered_map_hasher<string, pair<string, _Tp>, hash_string, __Cr_equal_to_7c429<string>>,
            __unordered_map_equal<string, pair<string, _Tp>, __Cr_equal_to_7c429<string>, hash_string>,
            pair<string, _Tp>,
        >::__Cr_dtor_a851b(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn __Cr_find_string_ref_afbfb(
        this: *mut Self,
        __k: *const string,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<string, _Tp>, pair<string, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<string, _Tp>, pair<string, _Tp>>>>::new_T(__Cr___hash_table_761e3::<__hash_value_type<string, _Tp>, __unordered_map_hasher<string, pair<string, _Tp>, hash_string, __Cr_equal_to_7c429<string>>, __unordered_map_equal<string, pair<string, _Tp>, __Cr_equal_to_7c429<string>, hash_string>, pair<string, _Tp>>::__Cr_find_string_ref_1792_a86a3(&raw mut (*this).__table_, __k))
    }

    #[inline]
    pub unsafe fn __Cr_find_string_ref_58c91(
        this: *mut Self,
        __k: *const string,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<string, _Tp>, pair<string, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<string, _Tp>, pair<string, _Tp>>>>::new_T(__Cr___hash_table_761e3::<__hash_value_type<string, _Tp>, __unordered_map_hasher<string, pair<string, _Tp>, hash_string, __Cr_equal_to_7c429<string>>, __unordered_map_equal<string, pair<string, _Tp>, __Cr_equal_to_7c429<string>, hash_string>, pair<string, _Tp>>::__Cr_find_string_ref_1792_592f1(&raw mut (*this).__table_, __k))
    }

    #[inline]
    pub unsafe fn __Cr_find_string_ref_const_50d79(
        this: *const Self,
        __k: *const string,
    ) -> __hash_map_const_iterator<
        __hash_const_iterator<*mut __hash_node<__hash_value_type<string, _Tp>, pair<string, _Tp>>>,
    > {
        __hash_map_const_iterator::<
            __hash_const_iterator<*mut __hash_node<__hash_value_type<string, _Tp>, pair<string, _Tp>>>,
        >::__Cr_new_T_92fa9(__Cr___hash_table_761e3::<
            __hash_value_type<string, _Tp>,
            __unordered_map_hasher<string, pair<string, _Tp>, hash_string, __Cr_equal_to_7c429<string>>,
            __unordered_map_equal<string, pair<string, _Tp>, __Cr_equal_to_7c429<string>, hash_string>,
            pair<string, _Tp>,
        >::find_string_ref_const_1813(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_string_string {
    #[inline]
    pub unsafe fn __Cr_dtor_17bd9(this: *mut Self) { __hash_table_67aa::__Cr_dtor_c44ca(&raw mut (*this).__table_); }
}

#[cfg(feature = "torque_base")]
impl<_Tp: Copy>
    __Cr_unordered_map_1adad<
        vector_const_Type_ptr,
        _Tp,
        hash<vector_const_Type_ptr>,
        __Cr_equal_to_7c429<vector_const_Type_ptr>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_bf5d3(this: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<vector_const_Type_ptr, _Tp>,
            __unordered_map_hasher<
                vector_const_Type_ptr,
                pair<vector_const_Type_ptr, _Tp>,
                hash<vector_const_Type_ptr>,
                __Cr_equal_to_7c429<vector_const_Type_ptr>,
            >,
            __unordered_map_equal<
                vector_const_Type_ptr,
                pair<vector_const_Type_ptr, _Tp>,
                __Cr_equal_to_7c429<vector_const_Type_ptr>,
                hash<vector_const_Type_ptr>,
            >,
            pair<vector_const_Type_ptr, _Tp>,
        >::__Cr_dtor_07d0d(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn find_vector_const_Type_ptr_ref(
        this: *const Self,
        __k: *const vector_const_Type_ptr,
    ) -> __hash_map_const_iterator<
        __hash_const_iterator<
            *mut __hash_node<__hash_value_type<vector_const_Type_ptr, _Tp>, pair<vector_const_Type_ptr, _Tp>>,
        >,
    > {
        __hash_map_const_iterator::<
            __hash_const_iterator<
                *mut __hash_node<__hash_value_type<vector_const_Type_ptr, _Tp>, pair<vector_const_Type_ptr, _Tp>>,
            >,
        >::__Cr_new_T_92fa9(__Cr___hash_table_761e3::<
            __hash_value_type<vector_const_Type_ptr, _Tp>,
            __unordered_map_hasher<
                vector_const_Type_ptr,
                pair<vector_const_Type_ptr, _Tp>,
                hash<vector_const_Type_ptr>,
                __Cr_equal_to_7c429<vector_const_Type_ptr>,
            >,
            __unordered_map_equal<
                vector_const_Type_ptr,
                pair<vector_const_Type_ptr, _Tp>,
                __Cr_equal_to_7c429<vector_const_Type_ptr>,
                hash<vector_const_Type_ptr>,
            >,
            pair<vector_const_Type_ptr, _Tp>,
        >::find_vector_const_Type_ptr_ref(&raw const (*this).__table_, __k))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_unordered_map_1adad<String16, __Cr_vector_a38e9<T, allocator<T>>, hash_String16, __Cr_equal_to_7c429<String16>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_d7ded(this: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_dtor_70bb1(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn __Cr_clear_5b85d(this: *mut Self) {
        __Cr___hash_table_761e3::<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_clear_b3df7(&raw mut (*this).__table_);
    }

    pub unsafe fn __Cr_op_index_String16_ref_d8241(
        this: *mut Self,
        __k: *const String16,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<
                __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                        pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                    >,
                >,
            >,
            __hash_node<
                __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_761e3::<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr___emplace_unique_piecewise_construct_t_ref_tuple_String16_ref_re_e2973(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const String16>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy> __Cr_unordered_map_7b685<_Key, _Tp, hash<_Key>, __Cr_equal_to_7c429<_Key>> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __Cr___hash_table_51e7d::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, __Cr_equal_to_7c429<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, __Cr_equal_to_7c429<_Key>, hash<_Key>>,
            pair<_Key, _Tp>,
        >::size_const(&raw const (*this).__table_)
            == 0
    }

    #[inline]
    pub unsafe fn begin_const(
        this: *const Self,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>>
    {
        __hash_map_const_iterator::<
            __hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__Cr_new_T_92fa9(__Cr___hash_table_51e7d::<
            __hash_value_type<_Key, _Tp>,
            __unordered_map_hasher<_Key, pair<_Key, _Tp>, hash<_Key>, __Cr_equal_to_7c429<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, _Tp>, __Cr_equal_to_7c429<_Key>, hash<_Key>>,
            pair<_Key, _Tp>,
        >::begin_const(&raw const (*this).__table_))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_unordered_map_7b685<OpIndex, _Tp, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>> {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __Cr___hash_table_51e7d::<
            __hash_value_type<OpIndex, _Tp>,
            __unordered_map_hasher<OpIndex, pair<OpIndex, _Tp>, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>,
            __unordered_map_equal<OpIndex, pair<OpIndex, _Tp>, __Cr_equal_to_7c429<OpIndex>, hash<OpIndex>>,
            pair<OpIndex, _Tp>,
        >::size_const(&raw const (*this).__table_)
    }

    #[inline]
    pub unsafe fn __Cr_find_OpIndex_ref_a1faf(
        this: *mut Self,
        __k: *const OpIndex,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<OpIndex, _Tp>, pair<OpIndex, _Tp>>>>
    {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<OpIndex, _Tp>, pair<OpIndex, _Tp>>>>::new_T(__Cr___hash_table_51e7d::<__hash_value_type<OpIndex, _Tp>, __unordered_map_hasher<OpIndex, pair<OpIndex, _Tp>, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>, __unordered_map_equal<OpIndex, pair<OpIndex, _Tp>, __Cr_equal_to_7c429<OpIndex>, hash<OpIndex>>, pair<OpIndex, _Tp>>::find_OpIndex_ref(&raw mut (*this).__table_, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_unordered_map_7b685<*const Block, _Tp, hash<*const Block>, __Cr_equal_to_7c429<*const Block>> {
    #[inline]
    pub unsafe fn __Cr_insert_T_cf27f(
        this: *mut Self,
        __x: *mut pair<*const Block, _Tp>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<*mut __hash_node<__hash_value_type<*const Block, _Tp>, pair<*const Block, _Tp>>>,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<*const Block, _Tp>, pair<*const Block, _Tp>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<*const Block, _Tp>, pair<*const Block, _Tp>>>,
            >,
            __hash_node<__hash_value_type<*const Block, _Tp>, pair<*const Block, _Tp>>,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<*mut __hash_node<__hash_value_type<*const Block, _Tp>, pair<*const Block, _Tp>>>,
            >,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_51e7d::<
            __hash_value_type<*const Block, _Tp>,
            __unordered_map_hasher<
                *const Block,
                pair<*const Block, _Tp>,
                hash<*const Block>,
                __Cr_equal_to_7c429<*const Block>,
            >,
            __unordered_map_equal<
                *const Block,
                pair<*const Block, _Tp>,
                __Cr_equal_to_7c429<*const Block>,
                hash<*const Block>,
            >,
            pair<*const Block, _Tp>,
        >::__Cr___emplace_unique_T_790_3b9c9(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn find_Block_ptr_ref(
        this: *const Self,
        __k: *const *const Block,
    ) -> __hash_map_const_iterator<
        __hash_const_iterator<*mut __hash_node<__hash_value_type<*const Block, _Tp>, pair<*const Block, _Tp>>>,
    > {
        __hash_map_const_iterator::<
            __hash_const_iterator<*mut __hash_node<__hash_value_type<*const Block, _Tp>, pair<*const Block, _Tp>>>,
        >::__Cr_new_T_92fa9(__Cr___hash_table_51e7d::<
            __hash_value_type<*const Block, _Tp>,
            __unordered_map_hasher<
                *const Block,
                pair<*const Block, _Tp>,
                hash<*const Block>,
                __Cr_equal_to_7c429<*const Block>,
            >,
            __unordered_map_equal<
                *const Block,
                pair<*const Block, _Tp>,
                __Cr_equal_to_7c429<*const Block>,
                hash<*const Block>,
            >,
            pair<*const Block, _Tp>,
        >::find_Block_ptr_ref(&raw const (*this).__table_, __k))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    __Cr_unordered_map_7b685<i32, SnapshotTableKey<T, U, V>, hash<i32>, __Cr_equal_to_7c429<i32>>
{
    #[inline]
    pub unsafe fn __Cr_insert_T_85e3b(
        this: *mut Self,
        __x: *mut pair<i32, SnapshotTableKey<T, U, V>>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<
                *mut __hash_node<
                    __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
                    pair<i32, SnapshotTableKey<T, U, V>>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
            __hash_node_destructor<
                ZoneAllocator<
                    __hash_node<
                        __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
                        pair<i32, SnapshotTableKey<T, U, V>>,
                    >,
                >,
            >,
            __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<
                    *mut __hash_node<
                        __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
                        pair<i32, SnapshotTableKey<T, U, V>>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_51e7d::<
            __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
            __unordered_map_hasher<i32, pair<i32, SnapshotTableKey<T, U, V>>, hash<i32>, __Cr_equal_to_7c429<i32>>,
            __unordered_map_equal<i32, pair<i32, SnapshotTableKey<T, U, V>>, __Cr_equal_to_7c429<i32>, hash<i32>>,
            pair<i32, SnapshotTableKey<T, U, V>>,
        >::__Cr___emplace_unique_T_790_c2d81(&raw mut (*this).__table_, __x))
    }
}

impl<_Tp: Copy> __Cr_unordered_map_1adad<usize, _Tp, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>> {
    #[inline]
    pub unsafe fn __Cr_insert_T_c5501(
        this: *mut Self,
        __x: *mut pair<usize, _Tp>,
    ) -> pair<
        __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>>,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>>,
            __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>>,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_761e3::<
            __hash_value_type<usize, _Tp>,
            __unordered_map_hasher<usize, pair<usize, _Tp>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, _Tp>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, _Tp>,
        >::__Cr___emplace_unique_T_790_6c18b(&raw mut (*this).__table_, __x))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_usize_ref<_Args0: Copy>(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut _Tp,
    ) -> pair<
        __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>>,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>>,
            __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>>,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_761e3::<
            __hash_value_type<usize, _Tp>,
            __unordered_map_hasher<usize, pair<usize, _Tp>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, _Tp>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, _Tp>,
        >::__emplace_unique_usize_ref_T_790::<_Args0>(
            &raw mut (*this).__table_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn __Cr_erase_usize_ref_6d37f(this: *mut Self, __k: *const usize) -> usize
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>>,
            __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>,
        >: rt::Destroy,
    {
        __Cr___hash_table_761e3::<
            __hash_value_type<usize, _Tp>,
            __unordered_map_hasher<usize, pair<usize, _Tp>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, _Tp>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, _Tp>,
        >::__erase_unique_usize_ref(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn __Cr_find_usize_ref_ddded(
        this: *mut Self,
        __k: *const usize,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>>::new_T(
            __Cr___hash_table_761e3::<
                __hash_value_type<usize, _Tp>,
                __unordered_map_hasher<usize, pair<usize, _Tp>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
                __unordered_map_equal<usize, pair<usize, _Tp>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
                pair<usize, _Tp>,
            >::__Cr_find_usize_ref_1792_f96d9(&raw mut (*this).__table_, __k),
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_usize_ref_d1561(
        this: *mut Self,
        __k: *const usize,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>>::new_T(
            __Cr___hash_table_761e3::<
                __hash_value_type<usize, _Tp>,
                __unordered_map_hasher<usize, pair<usize, _Tp>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
                __unordered_map_equal<usize, pair<usize, _Tp>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
                pair<usize, _Tp>,
            >::__Cr_find_usize_ref_1792_ad7cb(&raw mut (*this).__table_, __k),
        )
    }

    #[inline]
    pub unsafe fn count_usize_ref(this: *const Self, __k: *const usize) -> usize {
        __Cr___hash_table_761e3::<
            __hash_value_type<usize, _Tp>,
            __unordered_map_hasher<usize, pair<usize, _Tp>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, _Tp>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, _Tp>,
        >::__count_unique_usize_ref(&raw const (*this).__table_, __k)
    }
}

impl<T: Copy, _Tp: Copy> __Cr_unordered_map_1adad<*mut T, _Tp, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_04ffd(
        this: *mut Self,
        __x: *mut pair<*mut T, _Tp>,
    ) -> pair<
        __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>,
            __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_761e3::<
            __hash_value_type<*mut T, _Tp>,
            __unordered_map_hasher<*mut T, pair<*mut T, _Tp>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, _Tp>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, _Tp>,
        >::__Cr___emplace_unique_T_790_0b51f(&raw mut (*this).__table_, __x))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_T_T_1090_45f15(
        this: *mut Self,
        __args: *mut *mut T,
        __args_2: *mut _Tp,
    ) -> pair<
        __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>,
            __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_761e3::<
            __hash_value_type<*mut T, _Tp>,
            __unordered_map_hasher<*mut T, pair<*mut T, _Tp>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, _Tp>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, _Tp>,
        >::__Cr___emplace_unique_T_T_790_bd8f3(
            &raw mut (*this).__table_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_053dd(this: *mut Self, __k: *const *mut T) -> usize
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>,
            __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
        >: rt::Destroy,
    {
        __Cr___hash_table_761e3::<
            __hash_value_type<*mut T, _Tp>,
            __unordered_map_hasher<*mut T, pair<*mut T, _Tp>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, _Tp>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, _Tp>,
        >::__Cr___erase_unique_T_1941_fa1b1(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_f8bb9(this: *mut Self, __k: *const *mut T) -> usize
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>,
            __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
        >: rt::Destroy,
    {
        __Cr___hash_table_761e3::<
            __hash_value_type<*mut T, _Tp>,
            __unordered_map_hasher<*mut T, pair<*mut T, _Tp>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, _Tp>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, _Tp>,
        >::__Cr___erase_unique_T_1941_bd85f(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn __Cr_find_T_b8631(
        this: *mut Self,
        __k: *const *mut T,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>::new_T(__Cr___hash_table_761e3::<__hash_value_type<*mut T, _Tp>, __unordered_map_hasher<*mut T, pair<*mut T, _Tp>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>, __unordered_map_equal<*mut T, pair<*mut T, _Tp>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>, pair<*mut T, _Tp>>::__Cr_find_T_1792_31391(&raw mut (*this).__table_, __k))
    }

    #[inline]
    pub unsafe fn __Cr_find_T_ce133(
        this: *mut Self,
        __k: *const *mut T,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>::new_T(__Cr___hash_table_761e3::<__hash_value_type<*mut T, _Tp>, __unordered_map_hasher<*mut T, pair<*mut T, _Tp>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>, __unordered_map_equal<*mut T, pair<*mut T, _Tp>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>, pair<*mut T, _Tp>>::__Cr_find_T_1792_c26b9(&raw mut (*this).__table_, __k))
    }

    #[inline]
    pub unsafe fn __Cr_find_T_const_cec81(
        this: *const Self,
        __k: *const *mut T,
    ) -> __hash_map_const_iterator<
        __hash_const_iterator<*mut __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>,
    > {
        __hash_map_const_iterator::<
            __hash_const_iterator<*mut __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>,
        >::__Cr_new_T_92fa9(__Cr___hash_table_761e3::<
            __hash_value_type<*mut T, _Tp>,
            __unordered_map_hasher<*mut T, pair<*mut T, _Tp>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, _Tp>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, _Tp>,
        >::__Cr_find_T_const_1813_82c99(&raw const (*this).__table_, __k))
    }
}

impl<T: Copy> __Cr_unordered_map_1adad<*const T, usize, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_insert_T_1080_4b4ab(
        this: *mut Self,
        __x: *mut pair<*const T, usize>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<*mut __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>>,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>>>,
            __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<*mut __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>>,
            >,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_761e3::<
            __hash_value_type<*const T, usize>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, usize>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, usize>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, usize>,
        >::__Cr___emplace_unique_T_790_8260b(&raw mut (*this).__table_, __x))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_T_T_1085(
        this: *mut Self,
        p1: __hash_map_const_iterator<
            __hash_const_iterator<*mut __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>>,
        >,
        __x: *mut pair<*const T, usize>,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>>>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>>>,
            __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>,
        >: rt::Destroy,
    {
        Self::__Cr_insert_T_1080_4b4ab(this, __x).first
    }

    #[inline]
    pub unsafe fn __Cr_find_T_57c8f(
        this: *mut Self,
        __k: *const *const T,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>>>
    {
        __hash_map_iterator::<
            __hash_iterator<*mut __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>>,
        >::new_T(__Cr___hash_table_761e3::<
            __hash_value_type<*const T, usize>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, usize>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, usize>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, usize>,
        >::__Cr_find_T_1792_e13f9(&raw mut (*this).__table_, __k))
    }
}

impl<T: Copy>
    __Cr_unordered_map_1adad<
        i32,
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __Cr_hash_27b25<i32>,
        __Cr_equal_to_7c429<i32>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_1080_e4fbd(
        this: *mut Self,
        __x: *mut pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<
                *mut __hash_node<
                    __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<
                __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    >,
                >,
            >,
            __hash_node<
                __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<
                    *mut __hash_node<
                        __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_761e3::<
            __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__Cr___emplace_unique_T_790_e0ed3(&raw mut (*this).__table_, __x))
    }
}

impl<T: Copy, U: Copy>
    __Cr_unordered_map_1adad<
        *mut T,
        __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
        __Cr_hash_1c9ed<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_T_T_1090_7eeb5<V: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
        __args_2: *mut __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<
                *mut __hash_node<
                    __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                    pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<
                __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                        pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                    >,
                >,
            >,
            __hash_node<
                __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<
                    *mut __hash_node<
                        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                        pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_761e3::<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_hash_1c9ed<*mut T>,
                __Cr_equal_to_7c429<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_equal_to_7c429<*mut T>,
                __Cr_hash_1c9ed<*mut T>,
            >,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >::__Cr___emplace_unique_T_T_790_08993::<V>(
            &raw mut (*this).__table_, __args, __args_2
        ))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_op_index_T_adba9(
        this: *mut Self,
        __k: *const *mut T,
    ) -> *mut __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<
                __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                        pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                    >,
                >,
            >,
            __hash_node<
                __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            >,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_761e3::<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_hash_1c9ed<*mut T>,
                __Cr_equal_to_7c429<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_equal_to_7c429<*mut T>,
                __Cr_hash_1c9ed<*mut T>,
            >,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >::__Cr___emplace_unique_piecewise_construct_t_ref_T_tuple_ref_790_b470b(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut T>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl<T: Copy>
    __Cr_unordered_map_1adad<i32, __Cr_vector_a38e9<T, allocator<T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_i32_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<
                *mut __hash_node<
                    __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<
                __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                        pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                    >,
                >,
            >,
            __hash_node<
                __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<
                    *mut __hash_node<
                        __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                        pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_761e3::<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >::__emplace_unique_i32_ref_T_790(
            &raw mut (*this).__table_, __args, __args_2
        ))
    }
}

impl<_Tp: Copy> __Cr_unordered_map_1adad<u32, _Tp, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_u32_ref(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut _Tp,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>>>, bool>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>>>,
            __hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>,
        >: rt::Destroy,
    {
        pair::<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>>>, bool>::__Cr_new_T_185_9f4a5(__Cr___hash_table_761e3::<__hash_value_type<u32, _Tp>, __unordered_map_hasher<u32, pair<u32, _Tp>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>, __unordered_map_equal<u32, pair<u32, _Tp>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>, pair<u32, _Tp>>::__emplace_unique_u32_ref_T_790(&raw mut (*this).__table_, __args, __args_2))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_u32_ref_a6db5(
        this: *mut Self,
        __k: *const u32,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>>>::new_T(
            __Cr___hash_table_761e3::<
                __hash_value_type<u32, _Tp>,
                __unordered_map_hasher<u32, pair<u32, _Tp>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>,
                __unordered_map_equal<u32, pair<u32, _Tp>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>,
                pair<u32, _Tp>,
            >::find_u32_ref_1792(&raw mut (*this).__table_, __k),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_u32_ref_const_95e81(
        this: *const Self,
        __k: *const u32,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>>>
    {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>>>::__Cr_new_T_92fa9(__Cr___hash_table_761e3::<__hash_value_type<u32, _Tp>, __unordered_map_hasher<u32, pair<u32, _Tp>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>, __unordered_map_equal<u32, pair<u32, _Tp>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>, pair<u32, _Tp>>::__Cr_find_u32_ref_const_1813_d7d45(&raw const (*this).__table_, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_u32_ref_const_0d91d(
        this: *const Self,
        __k: *const u32,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>>>
    {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>>>::__Cr_new_T_92fa9(__Cr___hash_table_761e3::<__hash_value_type<u32, _Tp>, __unordered_map_hasher<u32, pair<u32, _Tp>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>, __unordered_map_equal<u32, pair<u32, _Tp>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>, pair<u32, _Tp>>::__Cr_find_u32_ref_const_1813_fe9e9(&raw const (*this).__table_, __k))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn at_u32_ref(this: *const Self, __k: *const u32) -> *const _Tp {
        let i = Self::__Cr_find_u32_ref_const_95e81(this, __k);
        if __Cr_op_eq_T_T_7a4cb::<u32, _Tp>(i, Self::end_const(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw const (*i.op_arrow()).second
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_unordered_map_1adad<
        Builtin,
        __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __Cr_hash_27b25<i32>,
        __Cr_equal_to_7c429<i32>,
    >
{
    #[inline]
    pub unsafe fn emplace_Builtin_ref(
        this: *mut Self,
        __args: *mut Builtin,
        __args_2: *mut __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<
                *mut __hash_node<
                    __hash_value_type<
                        Builtin,
                        __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                    >,
                    pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<
                __hash_value_type<
                    Builtin,
                    __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                >,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<
                            Builtin,
                            __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                        >,
                        pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                    >,
                >,
            >,
            __hash_node<
                __hash_value_type<
                    Builtin,
                    __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                >,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<
                    *mut __hash_node<
                        __hash_value_type<
                            Builtin,
                            __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                        >,
                        pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_761e3::<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >::__emplace_unique_Builtin_ref_T_790(
            &raw mut (*this).__table_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn __Cr_find_Builtin_ref_d5327(
        this: *mut Self,
        __k: *const Builtin,
    ) -> __hash_map_iterator<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<
                    Builtin,
                    __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                >,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            >,
        >,
    > {
        __hash_map_iterator::<
            __hash_iterator<
                *mut __hash_node<
                    __hash_value_type<
                        Builtin,
                        __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                    >,
                    pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                >,
            >,
        >::new_T(__Cr___hash_table_761e3::<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >::find_Builtin_ref_1792(&raw mut (*this).__table_, __k))
    }

    #[inline]
    pub unsafe fn __Cr_count_Builtin_ref_const_80583(this: *const Self, __k: *const Builtin) -> usize {
        __Cr___hash_table_761e3::<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >::__Cr___count_unique_Builtin_ref_const_1999_d8441(&raw const (*this).__table_, __k)
    }

    pub unsafe fn __Cr_at_Builtin_ref_ad42f(
        this: *mut Self,
        __k: *const Builtin,
    ) -> *mut __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>> {
        let i = Self::__Cr_find_Builtin_ref_d5327(this, __k);
        if __Cr_op_eq_T_T_95895::<
            Builtin,
            __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        >(i, Self::end(this))
        {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_unordered_map_1adad<Tagged_HeapObject, _Tp, Object_Hasher, Object_KeyEqualSafe> {
    #[inline]
    pub unsafe fn emplace_Tagged_HeapObject_ref_T_1090<_Args0: Copy>(
        this: *mut Self,
        __args: *mut Tagged_HeapObject,
        __args_2: *mut _Tp,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<*mut __hash_node<__hash_value_type<Tagged_HeapObject, _Tp>, pair<Tagged_HeapObject, _Tp>>>,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<Tagged_HeapObject, _Tp>, pair<Tagged_HeapObject, _Tp>>,
            __hash_node_destructor<
                allocator<__hash_node<__hash_value_type<Tagged_HeapObject, _Tp>, pair<Tagged_HeapObject, _Tp>>>,
            >,
            __hash_node<__hash_value_type<Tagged_HeapObject, _Tp>, pair<Tagged_HeapObject, _Tp>>,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<
                    *mut __hash_node<__hash_value_type<Tagged_HeapObject, _Tp>, pair<Tagged_HeapObject, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_761e3::<
            __hash_value_type<Tagged_HeapObject, _Tp>,
            __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, _Tp>, Object_Hasher, Object_KeyEqualSafe>,
            __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, _Tp>, Object_KeyEqualSafe, Object_Hasher>,
            pair<Tagged_HeapObject, _Tp>,
        >::__emplace_unique_Tagged_HeapObject_ref_T_790::<_Args0>(
            &raw mut (*this).__table_, __args, __args_2
        ))
    }
}

#[cfg(feature = "v8")]
impl unordered_map_31e9 {
    #[inline]
    pub unsafe fn emplace_Tagged_HeapObject_ref_NativeContextTagInfo_ref_<_Args0: Copy>(
        this: *mut Self,
        __args: *mut Tagged_HeapObject,
        __args_2: *mut V8HeapExplorer_NativeContextTagInfo,
    ) -> pair_8c02 {
        pair_8c02::__Cr_new_T_185_9f4a5(
            __hash_table_485b::__emplace_unique_Tagged_HeapObject_ref_NativeContextTagInfo_ref_::<_Args0>(
                &raw mut (*this).__table_,
                __args,
                __args_2,
            ),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_unordered_map_7b685<OpIndex, ZoneVector<*mut T>, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>> {
    #[inline]
    pub unsafe fn __Cr_emplace_OpIndex_ref_T_1090_77773(
        this: *mut Self,
        __args: *const OpIndex,
        __args_2: *mut ZoneVector<*mut T>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<
                *mut __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            __hash_node_destructor<
                ZoneAllocator<
                    __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
                >,
            >,
            __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<
                    *mut __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_51e7d::<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
            >,
            __unordered_map_equal<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                __Cr_equal_to_7c429<OpIndex>,
                hash<OpIndex>,
            >,
            pair<OpIndex, ZoneVector<*mut T>>,
        >::__Cr___emplace_unique_OpIndex_ref_T_790_50197(
            &raw mut (*this).__table_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn __Cr_emplace_OpIndex_ref_T_1090_84ab9(
        this: *mut Self,
        __args: *mut OpIndex,
        __args_2: *mut ZoneVector<*mut T>,
    ) -> pair<
        __hash_map_iterator<
            __hash_iterator<
                *mut __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            __hash_node_destructor<
                ZoneAllocator<
                    __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
                >,
            >,
            __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
        >: rt::Destroy,
    {
        pair::<
            __hash_map_iterator<
                __hash_iterator<
                    *mut __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_9f4a5(__Cr___hash_table_51e7d::<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
            >,
            __unordered_map_equal<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                __Cr_equal_to_7c429<OpIndex>,
                hash<OpIndex>,
            >,
            pair<OpIndex, ZoneVector<*mut T>>,
        >::__Cr___emplace_unique_OpIndex_ref_T_790_0f591(
            &raw mut (*this).__table_, __args, __args_2
        ))
    }
}

impl<_Tp: Copy> __Cr_unordered_map_1adad<i32, _Tp, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_erase_i32_ref_20905(this: *mut Self, __k: *const i32) -> usize
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>>>,
            __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>,
        >: rt::Destroy,
    {
        __Cr___hash_table_761e3::<
            __hash_value_type<i32, _Tp>,
            __unordered_map_hasher<i32, pair<i32, _Tp>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            __unordered_map_equal<i32, pair<i32, _Tp>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
            pair<i32, _Tp>,
        >::__Cr___erase_unique_i32_ref_1941_71ecf(&raw mut (*this).__table_, __k)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_erase_i32_ref_04f3d(this: *mut Self, __k: *const i32) -> usize
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>>>,
            __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>,
        >: rt::Destroy,
    {
        __Cr___hash_table_761e3::<
            __hash_value_type<i32, _Tp>,
            __unordered_map_hasher<i32, pair<i32, _Tp>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            __unordered_map_equal<i32, pair<i32, _Tp>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
            pair<i32, _Tp>,
        >::__Cr___erase_unique_i32_ref_1941_4368d(&raw mut (*this).__table_, __k)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_i32_ref_d55e1(
        this: *mut Self,
        __k: *const i32,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>>>::new_T(
            __Cr___hash_table_761e3::<
                __hash_value_type<i32, _Tp>,
                __unordered_map_hasher<i32, pair<i32, _Tp>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                __unordered_map_equal<i32, pair<i32, _Tp>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
                pair<i32, _Tp>,
            >::__Cr_find_i32_ref_1792_5b317(&raw mut (*this).__table_, __k),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_i32_ref_9cb8f(
        this: *mut Self,
        __k: *const i32,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>>>::new_T(
            __Cr___hash_table_761e3::<
                __hash_value_type<i32, _Tp>,
                __unordered_map_hasher<i32, pair<i32, _Tp>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                __unordered_map_equal<i32, pair<i32, _Tp>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
                pair<i32, _Tp>,
            >::__Cr_find_i32_ref_1792_8569d(&raw mut (*this).__table_, __k),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_i32_ref_const_65ce9(
        this: *const Self,
        __k: *const i32,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>>>
    {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>>>::__Cr_new_T_92fa9(__Cr___hash_table_761e3::<__hash_value_type<i32, _Tp>, __unordered_map_hasher<i32, pair<i32, _Tp>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>, __unordered_map_equal<i32, pair<i32, _Tp>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>, pair<i32, _Tp>>::__Cr_find_i32_ref_const_1813_52313(&raw const (*this).__table_, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_i32_ref_const_38bc7(
        this: *const Self,
        __k: *const i32,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>>>
    {
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>>>::__Cr_new_T_92fa9(__Cr___hash_table_761e3::<__hash_value_type<i32, _Tp>, __unordered_map_hasher<i32, pair<i32, _Tp>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>, __unordered_map_equal<i32, pair<i32, _Tp>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>, pair<i32, _Tp>>::__Cr_find_i32_ref_const_1813_a2f0f(&raw const (*this).__table_, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_unordered_map_1adad<String16, _Tp, hash_String16, __Cr_equal_to_7c429<String16>> {
    #[inline]
    pub unsafe fn erase_String16_ref(this: *mut Self, __k: *const String16) -> usize
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<String16, _Tp>, pair<String16, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<String16, _Tp>, pair<String16, _Tp>>>>,
            __hash_node<__hash_value_type<String16, _Tp>, pair<String16, _Tp>>,
        >: rt::Destroy,
    {
        __Cr___hash_table_761e3::<
            __hash_value_type<String16, _Tp>,
            __unordered_map_hasher<String16, pair<String16, _Tp>, hash_String16, __Cr_equal_to_7c429<String16>>,
            __unordered_map_equal<String16, pair<String16, _Tp>, __Cr_equal_to_7c429<String16>, hash_String16>,
            pair<String16, _Tp>,
        >::__erase_unique_String16_ref(&raw mut (*this).__table_, __k)
    }

    #[inline]
    pub unsafe fn find_String16_ref(
        this: *mut Self,
        __k: *const String16,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<String16, _Tp>, pair<String16, _Tp>>>>
    {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<String16, _Tp>, pair<String16, _Tp>>>>::new_T(__Cr___hash_table_761e3::<__hash_value_type<String16, _Tp>, __unordered_map_hasher<String16, pair<String16, _Tp>, hash_String16, __Cr_equal_to_7c429<String16>>, __unordered_map_equal<String16, pair<String16, _Tp>, __Cr_equal_to_7c429<String16>, hash_String16>, pair<String16, _Tp>>::find_String16_ref_1792(&raw mut (*this).__table_, __k))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Tp: Copy> __Cr_unordered_map_7b685<*const T, _Tp, hash<*const T>, __Cr_equal_to_7c429<*const T>> {
    #[inline]
    pub unsafe fn __Cr_find_T_e29e3(
        this: *mut Self,
        __k: *const *const T,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, _Tp>, pair<*const T, _Tp>>>>
    {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, _Tp>, pair<*const T, _Tp>>>>::new_T(__Cr___hash_table_51e7d::<__hash_value_type<*const T, _Tp>, __unordered_map_hasher<*const T, pair<*const T, _Tp>, hash<*const T>, __Cr_equal_to_7c429<*const T>>, __unordered_map_equal<*const T, pair<*const T, _Tp>, __Cr_equal_to_7c429<*const T>, hash<*const T>>, pair<*const T, _Tp>>::__Cr_find_T_1792_8c143(&raw mut (*this).__table_, __k))
    }
}

impl<T: Copy, _Tp: Copy>
    __Cr_unordered_map_1adad<*const T, _Tp, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>>
{
    #[inline]
    pub unsafe fn __Cr_find_T_df6a7(
        this: *mut Self,
        __k: *const *const T,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, _Tp>, pair<*const T, _Tp>>>>
    {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, _Tp>, pair<*const T, _Tp>>>>::new_T(__Cr___hash_table_761e3::<__hash_value_type<*const T, _Tp>, __unordered_map_hasher<*const T, pair<*const T, _Tp>, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>>, __unordered_map_equal<*const T, pair<*const T, _Tp>, __Cr_equal_to_7c429<*const T>, __Cr_hash_1c9ed<*const T>>, pair<*const T, _Tp>>::__Cr_find_T_1792_6357d(&raw mut (*this).__table_, __k))
    }

    #[inline]
    pub unsafe fn __Cr_find_T_d7085(
        this: *mut Self,
        __k: *const *const T,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, _Tp>, pair<*const T, _Tp>>>>
    {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, _Tp>, pair<*const T, _Tp>>>>::new_T(__Cr___hash_table_761e3::<__hash_value_type<*const T, _Tp>, __unordered_map_hasher<*const T, pair<*const T, _Tp>, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>>, __unordered_map_equal<*const T, pair<*const T, _Tp>, __Cr_equal_to_7c429<*const T>, __Cr_hash_1c9ed<*const T>>, pair<*const T, _Tp>>::__Cr_find_T_1792_f71eb(&raw mut (*this).__table_, __k))
    }

    #[inline]
    pub unsafe fn __Cr_find_T_const_f1e15(
        this: *const Self,
        __k: *const *const T,
    ) -> __hash_map_const_iterator<
        __hash_const_iterator<*mut __hash_node<__hash_value_type<*const T, _Tp>, pair<*const T, _Tp>>>,
    > {
        __hash_map_const_iterator::<
            __hash_const_iterator<*mut __hash_node<__hash_value_type<*const T, _Tp>, pair<*const T, _Tp>>>,
        >::__Cr_new_T_92fa9(__Cr___hash_table_761e3::<
            __hash_value_type<*const T, _Tp>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, _Tp>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, _Tp>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, _Tp>,
        >::__Cr_find_T_const_1813_f263b(&raw const (*this).__table_, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_unordered_map_7b685<i32, _Tp, hash<i32>, __Cr_equal_to_7c429<i32>> {
    #[inline]
    pub unsafe fn __Cr_find_i32_ref_750c3(
        this: *mut Self,
        __k: *const i32,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<i32, _Tp>, pair<i32, _Tp>>>>::new_T(
            __Cr___hash_table_51e7d::<
                __hash_value_type<i32, _Tp>,
                __unordered_map_hasher<i32, pair<i32, _Tp>, hash<i32>, __Cr_equal_to_7c429<i32>>,
                __unordered_map_equal<i32, pair<i32, _Tp>, __Cr_equal_to_7c429<i32>, hash<i32>>,
                pair<i32, _Tp>,
            >::find_i32_ref(&raw mut (*this).__table_, __k),
        )
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_unordered_map_7b685<u32, _Tp, hash<u32>, __Cr_equal_to_7c429<u32>> {
    #[inline]
    pub unsafe fn __Cr_find_u32_ref_ded03(
        this: *mut Self,
        __k: *const u32,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<u32, _Tp>, pair<u32, _Tp>>>>::new_T(
            __Cr___hash_table_51e7d::<
                __hash_value_type<u32, _Tp>,
                __unordered_map_hasher<u32, pair<u32, _Tp>, hash<u32>, __Cr_equal_to_7c429<u32>>,
                __unordered_map_equal<u32, pair<u32, _Tp>, __Cr_equal_to_7c429<u32>, hash<u32>>,
                pair<u32, _Tp>,
            >::find_u32_ref_1792(&raw mut (*this).__table_, __k),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Tp: Copy> __Cr_unordered_map_7b685<*mut T, _Tp, hash<*mut T>, __Cr_equal_to_7c429<*mut T>> {
    #[inline]
    pub unsafe fn __Cr_find_T_88feb(
        this: *mut Self,
        __k: *const *mut T,
    ) -> __hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>> {
        __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>::new_T(__Cr___hash_table_51e7d::<__hash_value_type<*mut T, _Tp>, __unordered_map_hasher<*mut T, pair<*mut T, _Tp>, hash<*mut T>, __Cr_equal_to_7c429<*mut T>>, __unordered_map_equal<*mut T, pair<*mut T, _Tp>, __Cr_equal_to_7c429<*mut T>, hash<*mut T>>, pair<*mut T, _Tp>>::__Cr_find_T_1792_47945(&raw mut (*this).__table_, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_unordered_map_1adad<Builtin, _Tp, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>> {
    #[inline]
    pub unsafe fn __Cr_count_Builtin_ref_const_d731b(this: *const Self, __k: *const Builtin) -> usize {
        __Cr___hash_table_761e3::<
            __hash_value_type<Builtin, _Tp>,
            __unordered_map_hasher<Builtin, pair<Builtin, _Tp>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, _Tp>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
            pair<Builtin, _Tp>,
        >::__Cr___count_unique_Builtin_ref_const_1999_aab1d(&raw const (*this).__table_, __k)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_unordered_map_7b685<*const T, OpIndex, hash<*const T>, __Cr_equal_to_7c429<*const T>> {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const T) -> *mut OpIndex
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>>,
            >,
            __hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_51e7d::<
            __hash_value_type<*const T, OpIndex>,
            __unordered_map_hasher<*const T, pair<*const T, OpIndex>, hash<*const T>, __Cr_equal_to_7c429<*const T>>,
            __unordered_map_equal<*const T, pair<*const T, OpIndex>, __Cr_equal_to_7c429<*const T>, hash<*const T>>,
            pair<*const T, OpIndex>,
        >::__emplace_unique_piecewise_construct_t_ref(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *const T>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_unordered_map_1adad<*const T, *const BasicBlock, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>>
{
    pub unsafe fn __Cr_op_index_T_dabe3(this: *mut Self, __k: *const *const T) -> *mut *const BasicBlock
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<*const T, *const BasicBlock>, pair<*const T, *const BasicBlock>>,
            __hash_node_destructor<
                allocator<
                    __hash_node<__hash_value_type<*const T, *const BasicBlock>, pair<*const T, *const BasicBlock>>,
                >,
            >,
            __hash_node<__hash_value_type<*const T, *const BasicBlock>, pair<*const T, *const BasicBlock>>,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_761e3::<
            __hash_value_type<*const T, *const BasicBlock>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, *const BasicBlock>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, *const BasicBlock>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, *const BasicBlock>,
        >::__Cr___emplace_unique_piecewise_construct_t_ref_T_tuple_ref_790_12265(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *const T>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_unordered_map_1adad<
        *const BasicBlock,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr_hash_1c9ed<*const BasicBlock>,
        __Cr_equal_to_7c429<*const BasicBlock>,
    >
{
    pub unsafe fn op_index_BasicBlock_ptr_ref(
        this: *mut Self,
        __k: *const *const BasicBlock,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<
                __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                        pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                    >,
                >,
            >,
            __hash_node<
                __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_761e3::<
            __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_1c9ed<*const BasicBlock>,
                __Cr_equal_to_7c429<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<*const BasicBlock>,
                __Cr_hash_1c9ed<*const BasicBlock>,
            >,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        >::__emplace_unique_piecewise_construct_t_ref_tuple_BasicBlock_ptr_(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *const BasicBlock>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl<T: Copy> __Cr_unordered_map_1adad<*const T, i32, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>> {
    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_op_index_T_f7559(this: *mut Self, __k: *const *const T) -> *mut i32
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<*const T, i32>, pair<*const T, i32>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, i32>, pair<*const T, i32>>>>,
            __hash_node<__hash_value_type<*const T, i32>, pair<*const T, i32>>,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_761e3::<
            __hash_value_type<*const T, i32>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, i32>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, i32>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, i32>,
        >::__Cr___emplace_unique_piecewise_construct_t_ref_T_tuple_ref_790_02451(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *const T>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_i32 {
    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_op_index_string_ref_38967(this: *mut Self, __k: *const string) -> *mut i32 {
        &raw mut (*__hash_table_1c7b::__Cr___emplace_unique_piecewise_construct_t_ref_tuple_string_ref_ref__89291(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const string>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __Cr_unordered_map_1adad<string, __Cr_optional_15d95<*mut Binding<T>>, hash_string, __Cr_equal_to_7c429<string>>
{
    pub unsafe fn __Cr_op_index_string_ref_adeb5(
        this: *mut Self,
        __k: *const string,
    ) -> *mut __Cr_optional_15d95<*mut Binding<T>>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<
                __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
                        pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                    >,
                >,
            >,
            __hash_node<
                __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
            >,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_761e3::<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            __unordered_map_hasher<
                string,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                hash_string,
                __Cr_equal_to_7c429<string>,
            >,
            __unordered_map_equal<
                string,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                __Cr_equal_to_7c429<string>,
                hash_string,
            >,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >::__Cr___emplace_unique_piecewise_construct_t_ref_tuple_string_ref_ref__6a565(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const string>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl<T: Copy>
    __Cr_unordered_map_1adad<u32, __Cr_vector_a38e9<T, allocator<T>>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>
{
    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_op_index_u32_ref_8cc31(
        this: *mut Self,
        __k: *const u32,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<
                __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                        pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                    >,
                >,
            >,
            __hash_node<
                __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_761e3::<
            __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                u32,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_27b25<u32>,
                __Cr_equal_to_7c429<u32>,
            >,
            __unordered_map_equal<
                u32,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<u32>,
                __Cr_hash_27b25<u32>,
            >,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        >::__emplace_unique_piecewise_construct_t_ref_tuple_u32_ref_ref_tup(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const u32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl<T: Copy, U: Copy> __Cr_unordered_map_1adad<*mut T, *mut U, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>> {
    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_op_index_T_91e71(this: *mut Self, __k: *const *mut T) -> *mut *mut U
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<*mut T, *mut U>, pair<*mut T, *mut U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, *mut U>, pair<*mut T, *mut U>>>>,
            __hash_node<__hash_value_type<*mut T, *mut U>, pair<*mut T, *mut U>>,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_761e3::<
            __hash_value_type<*mut T, *mut U>,
            __unordered_map_hasher<*mut T, pair<*mut T, *mut U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, *mut U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, *mut U>,
        >::__Cr___emplace_unique_piecewise_construct_t_ref_T_tuple_ref_790_5bae9(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut T>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_unordered_map_1adad<
        String16,
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        hash_String16,
        __Cr_equal_to_7c429<String16>,
    >
{
    pub unsafe fn __Cr_op_index_String16_ref_6bd89(
        this: *mut Self,
        __k: *const String16,
    ) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<
                __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    >,
                >,
            >,
            __hash_node<
                __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_761e3::<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__Cr___emplace_unique_piecewise_construct_t_ref_tuple_String16_ref_re_cc835(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const String16>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl<T: Copy> __Cr_unordered_map_1adad<*mut T, i32, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>> {
    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_op_index_T_60a4f(this: *mut Self, __k: *const *mut T) -> *mut i32
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<*mut T, i32>, pair<*mut T, i32>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, i32>, pair<*mut T, i32>>>>,
            __hash_node<__hash_value_type<*mut T, i32>, pair<*mut T, i32>>,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_761e3::<
            __hash_value_type<*mut T, i32>,
            __unordered_map_hasher<*mut T, pair<*mut T, i32>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, i32>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, i32>,
        >::__Cr___emplace_unique_piecewise_construct_t_ref_T_tuple_ref_790_5cbd3(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut T>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_unordered_map_1adad<i32, Handle<T>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>> {
    pub unsafe fn __Cr_op_index_i32_ref_7e053(this: *mut Self, __k: *mut i32) -> *mut Handle<T>
    where
        __Cr_unique_ptr_b539b<
            __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>>>,
            __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>,
        >: rt::Destroy,
    {
        &raw mut (*__Cr___hash_table_761e3::<
            __hash_value_type<i32, Handle<T>>,
            __unordered_map_hasher<i32, pair<i32, Handle<T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            __unordered_map_equal<i32, pair<i32, Handle<T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
            pair<i32, Handle<T>>,
        >::__Cr___emplace_unique_piecewise_construct_t_ref_tuple_i32_ref_ref_tup_a7f4d(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}
