//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h, third_party/libc++/src/include/__utility/exchange.h, third_party/libc++/src/include/__utility/in_place.h, third_party/libc++/src/include/__utility/integer_sequence.h, third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/swap.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::gen_::src::inspector::protocol::Debugger::Location;
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, Value};
use crate::imports::{assign_move_measure_unit, construct_8, construct_copy_measure_unit, dispose_23};
use crate::include::v8_script;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::LocalVector;
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::lib::{compare, memory};
use crate::lib::compare::{
    Closure, CmpUnspecifiedParam, SYNTH_THREE_WAY_STATIC, cmp_2, eq_strong_ordering_2, gt_strong_ordering_2,
    lt_strong_ordering_2, partial_ordering, weak_ordering,
};
use crate::lib::functional::less;
use crate::lib::hash_table::{
    HashIteratorModule, HashIteratorSourceTextModule, HashIteratorWasmWrapperHandle, HashNodeAbstractCode,
    HashNodeI32I32Pair, HashNodeModuleTypeIndex, HashNodeNativeContextTagInfo, HashNodeNodeI32Pair,
    HashNodeNodeIsizePair, HashNodeNodeValueNode, HashNodePropertyAccessInfo, HashNodeUsizePtr, HashNodeV8DebuggerId,
    HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, HashTableEmplaceUniqueClosureAbstractCode,
    HashTableEmplaceUniqueClosureCodeEntry, HashTableEmplaceUniqueClosureCompilationDependency,
    HashTableEmplaceUniqueClosureDebugSideTable, HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject,
    HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe, HashTableEmplaceUniqueClosureHeapObjectTaggedRef,
    HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId, HashTableEmplaceUniqueClosureI32PairMove,
    HashTableEmplaceUniqueClosureI32PairTuple, HashTableEmplaceUniqueClosureIsizePair,
    HashTableEmplaceUniqueClosureModule, HashTableEmplaceUniqueClosureModuleTypeIndex,
    HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype, HashTableEmplaceUniqueClosureOperation,
    HashTableEmplaceUniqueClosurePropertyAccessTarget, HashTableEmplaceUniqueClosureSourceTextModule,
    HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey, HashTableEmplaceUniqueClosureString16,
    HashTableEmplaceUniqueClosureStringBasicString, HashTableEmplaceUniqueClosureU32I32,
    HashTableEmplaceUniqueClosureU32Vector, HashTableEmplaceUniqueClosureUsizePtr,
    HashTableEmplaceUniqueClosureValueNodeTuple, HashTableEmplaceUniqueClosureWasmWrapperHandleWasmWrapperHandle,
    __hash_iterator,
};
use crate::lib::map::MapV8InspectorSessionImpl;
use crate::lib::memory::{SandboxChars, allocator, default_delete, shared_ptr, unique_ptr, weak_ptr};
use crate::lib::optional::{OptionalMoveBaseNativeModule, nullopt_t, optional, optional_2};
use crate::lib::string::{cmp_str, string};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::DateTimePatternGenerator;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
use crate::lib::tree::{
    TreeIteratorAccessorPair, TreeIteratorAstRawString, TreeIteratorBranchCondition,
    TreeIteratorDefaultForegroundTaskRunner, TreeIteratorF64, TreeIteratorI32I32, TreeIteratorI32Isize,
    TreeIteratorI32ZoneMap, TreeIteratorInlinedAllocation, TreeIteratorInliningTree, TreeIteratorInstructionOperand,
    TreeIteratorMapRefZoneCompactSet, TreeIteratorMapRefZoneVector, TreeIteratorNativeModule, TreeIteratorNodeI32,
    TreeIteratorNodeNode, TreeIteratorNodeU32, TreeIteratorNodeWithType, TreeIteratorScript,
    TreeIteratorSegmentedTableSegment, TreeIteratorSegmentedTableSegment_2, TreeIteratorSegmentedTableSegment_3,
    TreeIteratorSegmentedTableSegment_4, TreeIteratorSourceTextModule, TreeIteratorStoreOp, TreeIteratorU32,
    TreeIteratorUsizePairString, TreeIteratorUsizePairUsize, TreeNodeV8InspectorSessionImpl,
};
use crate::lib::tuple::{
    TupleScript, cmp, get_mut_0_5, get_mut_0_tuple_3, get_mut_1_5, get_mut_1_tuple_3, get_mut_2_tuple_2,
    get_mut_3_tuple_2, get_mut_tuple_ref_2, get_mut_tuple_ref_3, tuple, tuple_0, tuple_1, tuple_1_2,
};
use crate::lib::unordered_map::{CallProbabilities, UnorderedMapBuiltin, UnorderedMapI32String};
use crate::lib::utility::{
    DefaultThreeWayComparatorSlotKind, PairAddressRegion, PairAstModuleRequestTreeIterator,
    PairAstRawStringTreeIterator, PairAstRawStringTreeIterator_2, PairBackingStore, PairBasicBlockTreeIterator,
    PairBasicBlockValueType, PairBlockTreeIterator, PairCodeAssemblerVariableImplTreeIterator,
    PairCodeAssemblerVariableImplValueType, PairCodeAssemblerVariableImplValueTypeVector, PairCodeEntryHashIterator,
    PairCompilationDependencyHashIterator, PairDefaultForegroundTaskRunnerNestability, PairElementsKindTreeIterator,
    PairF64ValueType, PairFn_2, PairHeapObjectHashIterator, PairHeapObjectHeaderTreeIterator,
    PairHeapObjectRefHeapConstant, PairHeapObjectRefTrustedConstant, PairI32ConstI32UnorderedMap,
    PairI32ConstV8ConsoleMessageStorage, PairI32TreeIterator, PairI32ValueTypeBasicBlock,
    PairI32ValueTypeBytecodeGraphBuilderEnvironment, PairI32ValueTypeCaseClause, PairI32ValueTypeContextScopeInfo,
    PairI32ValueTypeI32, PairI32ValueTypeI32UnorderedSet, PairI32ValueTypeInductionVariable,
    PairI32ValueTypeInt32Constant, PairI32ValueTypeJumpInfo, PairI32ValueTypeOsrScopeState,
    PairI32ValueTypePerContextData, PairI32ValueTypePhiMapValue, PairI32ValueTypeSmiConstant,
    PairI32ValueTypeStackSegment, PairI32ValueTypeTaggedIndexConstant, PairI32ValueTypeV8InspectorSessionImpl,
    PairInlinedAllocationTreeIterator, PairInstructionOperandPtr, PairInstructionOperandValueTypeAssessment,
    PairInstructionOperandValueTypeI32, PairIsizeValueTypeIntPtrConstant, PairIsizeValueTypeProtocolPromiseHandler,
    PairIsolateTreeIteratorHeadAndTail, PairIsolateTreeIteratorWasmCompileControls,
    PairJSInliningHeuristicCandidateTreeIterator, PairLabelValueType, PairMemoryChunkTreeIterator,
    PairMoveKeyMigrateMovesDummy, PairMoveKeyUsize, PairNativeModuleCacheKeyConst, PairNativeModuleCacheKeyValueType,
    PairNativeModulePtr, PairNodeValueTypeFieldInfo, PairNodeValueTypeFieldInfo_2,
    PairNodeValueTypeFieldOrElementValue, PairNodeValueTypeNodeVector, PairOpIndexValueTypeOpIndex,
    PairOpIndexValueTypeOpIndexMap, PairOpIndexValueTypeUsize, PairOperationHashIterator, PairPropertyKeyTreeIterator,
    PairRootIndex, PairRpoNumberTreeIterator, PairRpoNumberValueTypeBlockAssessments,
    PairRpoNumberValueTypeDelayedAssessments, PairSlotKindConst, PairSlotKindValueType, PairSmiValueType,
    PairStrValueType, PairString16, PairString16HashNodeHashIterator, PairString16TreeIterator,
    PairString16ValueTypeBreakpointInfo, PairString16ValueTypeDisassemblyCollectorImpl, PairString16ValueTypeLocation,
    PairStringBasicStringCalendar, PairStringBasicStringDateTimePatternGenerator,
    PairStringBasicStringSimpleDateFormat, PairStringHashNodeHashIterator, PairStringTreeIterator,
    PairStringValueTypeCalendar, PairStringValueTypeDateTimePatternGenerator, PairStringValueTypeMeasureUnit,
    PairStringValueTypeOrderedStats, PairStringValueTypePhaseStats, PairStringValueTypeSimpleDateFormat,
    PairStringValueTypeStringBasicString, PairStringValueTypeUsize, PairTopLevelLiveRangeAllocatedOperand,
    PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy,
    PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote, PairTopLevelLiveRangeI32, PairU32ConstU32,
    PairU32HashNodeHashIterator, PairU32HashValueType, PairU32ValueTypeBool, PairU32ValueTypeCompilationPriority,
    PairU32ValueTypeI32, PairU32ValueTypeI8, PairU32ValueTypeMovableLabel, PairU32ValueTypeNameMap,
    PairU32ValueTypeNodeObservation, PairU32ValueTypeString, PairU32ValueTypeU32,
    PairU32ValueTypeU32PairCallTargetVector, PairU32ValueTypeU32PairU8, PairU32ValueTypeUint32Constant,
    PairU32ValueTypeWireBytesRef, PairU8SpanDomainDispatcher, PairU8ValueType, PairUsizeConstI8, PairUsizeTreeIterator,
    PairUsizeValueTypeAllocationNode, PairUsizeValueTypeFloat64Constant, PairUsizeValueTypeHeapConstant,
    PairUsizeValueTypeHoleyFloat64Constant, PairUsizeValueTypeJitAllocation, PairUsizeValueTypeRangeStack,
    PairUsizeValueTypeU32, PairUsizeValueTypeUsize, PairUsizeValueTypeWasmCodePointer, PairUsizeValueTypeWasmCodePtr,
    PairUsizeValueTypeWasmCodeUniquePtr, PairValueNodeTreeIterator, PairValueNodeTupleTreeIterator,
    PairValueNodeValueTypeBoundsCheckInfo, PairValueNodeValueTypeNodeUse, PairValueNodeValueTypeRange,
    PairVariablePtrTreeIterator, PairVariableValueType, PairVoidPtr, PairVoidTreeIterator,
    PairVoidValueTypeHeadAndTail, PairWasmCode, PairWasmCodeHashValueType, PairWasmCodeVector,
    PairWeakCallbackItemTreeIterator, PairZone, PairZoneObject, __default_three_way_comparator,
    __default_three_way_comparator_2, __integer_sequence, __integer_sequence_0, __integer_sequence_2,
    __lazy_compare_result, __priority_tag_0, __priority_tag_1, in_place_index_t, pair, piecewise_construct_t, swap_mut,
};
use crate::lib::vector::vector;
use crate::src::ast::ast::{
    BinaryOperation, Block, Call, CaseClause, Conditional, ConditionalChain, Expression, FunctionLiteral, IfStatement,
    IterationStatement, JumpStatement, NaryOperation, Suspend, SwitchStatement, Throw, TryCatchStatement,
    TryFinallyStatement, VariableProxy,
};
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, BinaryOperationSourceRanges, BlockSourceRanges, CaseClauseSourceRanges,
    ConditionalChainSourceRanges, ConditionalSourceRanges, ExpressionSourceRanges, FunctionLiteralSourceRanges,
    IfStatementSourceRanges, IterationStatementSourceRanges, JumpStatementSourceRanges, NaryOperationSourceRanges,
    SuspendSourceRanges, SwitchStatementSourceRanges, ThrowSourceRanges, TryCatchStatementSourceRanges,
    TryFinallyStatementSourceRanges,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstModuleRequest, SourceTextModuleDescriptorEntry};
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::JumpInfo;
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::tnode::TNode;
use crate::src::common::code_memory_access::{JitAllocation, JitPageReference};
use crate::src::common::globals::WasmCodePointer;
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::{escape_analysis, machine_operator, schedule};
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand, ParallelMove, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::ArchInstResource;
use crate::src::compiler::backend::move_optimizer::{MigrateMovesDummy, MoveKey};
use crate::src::compiler::backend::register_allocator::{
    ChooseOneOfTwoPredecessorStatesDummy, ComputeStateFromManyPredecessorsVote, PhiMapValue, TopLevelLiveRange,
    UsePosition,
};
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, FinalAssessment, PendingAssessment};
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::code_assembler::{CodeAssemblerVariableImpl, ImplComparator};
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::js_inlining_heuristic::{CandidateCompare, JSInliningHeuristicCandidate};
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_origin_table::NodeOrigin;
use crate::src::compiler::persistent_map::PersistentMap;
use crate::src::compiler::simplified_operator::FieldAccess;
use crate::src::compiler::turboshaft::graph;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::OperationStateLiveness;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, Simd128, V};
use crate::src::compiler::turboshaft::operations::{Operation, StoreOp};
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable, SparseOpIndexSideTable};
use crate::src::compiler::turboshaft::types::{Float64Type, Type, Word32Type};
use crate::src::compiler::turboshaft::wasm_revec_reducer::StoreLoadInfo;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
use crate::src::copies::lib::tuple::TupleValueNode;
use crate::src::diagnostics::compilation_statistics::{OrderedStats, PhaseStats};
use crate::src::execution::isolate;
use crate::src::execution::frames::FrameSummary;
use crate::src::execution::futex_emulation::HeadAndTail;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandlePreLinkingSourceTextModule};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::list::List;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::injected_script::ProtocolPromiseHandler;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::interpreter::bytecode_generator::SlotKind;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
use crate::src::maglev::maglev_graph_builder::OsrScopeState;
use crate::src::maglev::maglev_ir::{
    Float64Constant, HeapConstant, HoleyFloat64Constant, InlinedAllocation, Int32Constant, IntPtrConstant,
    LoadFixedArrayElement, PropertyKey, RootConstant, SmiConstant, TaggedIndexConstant, TrustedConstant,
    Uint32Constant, ValueNode, VirtualObject,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckInfo;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessorNodeUse;
use crate::src::maglev::maglev_range::Range;
use crate::src::objects::abstract_code::{AbstractCode, eq};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::cell::Cell;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSMessageObject;
use crate::src::objects::map::Map;
use crate::src::objects::module::Module;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::Representation;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::{AsyncEvaluationOrdinalCompare, SourceTextModule, UnorderedStringSet};
use crate::src::objects::string::{ConsString, InternalizedString, String};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedSmi, TaggedUnion};
use crate::src::objects::union::JSPrototype;
use crate::src::parsing::scanner::ScannerLocation;
use crate::src::profiler::allocation_tracker::{AllocationTrackerScriptData, RangeStack};
use crate::src::profiler::heap_snapshot_generator::NativeContextTagInfo;
use crate::src::profiler::profile_generator::CodeEntry;
use crate::src::profiler::sampling_heap_profiler::AllocationNode;
use crate::src::regexp::regexp_ast::Tree;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::value_type::{HeapType, IndependentHeapType, IndependentValueType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeKind};
use crate::src::wasm::wasm_debug::{CachedDebuggingCode, DebugSideTable};
use crate::src::wasm::wasm_engine::NativeModuleCacheKey;
use crate::src::wasm::wasm_module::{
    CallSiteFeedback, CompilationPriority, NameMap, WasmModuleSignatureStorage, WireBytesRef,
};
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone_compact_set;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{NodeVector, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetI32Allocator;
use crate::third_party::abseil_cpp::absl::container::internal::btree::{ConstBtreeIterator, btree_iterator_2};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::Local;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::tuple_2;

impl __default_three_way_comparator<f64> {
    #[inline]
    pub unsafe fn call(__lhs: f64, __rhs: f64) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator<i32> {
    #[inline]
    pub unsafe fn call(__lhs: i32, __rhs: i32) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator<isize> {
    #[inline]
    pub unsafe fn call(__lhs: isize, __rhs: isize) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator<u8> {
    #[inline]
    pub unsafe fn call(__lhs: u8, __rhs: u8) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator<u32> {
    #[inline]
    pub unsafe fn call(__lhs: u32, __rhs: u32) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator<usize> {
    #[inline]
    pub unsafe fn call(__lhs: usize, __rhs: usize) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_2<*const i8, string> {
    #[inline]
    pub unsafe fn call(__lhs: *const i8, __rhs: *const string) -> i32 {
        let res = cmp_2(CmpUnspecifiedParam { _empty: 0 }, cmp_str(__rhs, __lhs));
        if lt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl DefaultThreeWayComparatorSlotKind {
    #[inline]
    pub unsafe fn call(
        __lhs: *const tuple<SlotKind, i32, *const rt::c_void>,
        __rhs: *const tuple<SlotKind, i32, *const rt::c_void>,
    ) -> i32 {
        let res = cmp(__lhs, __rhs);
        if lt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

#[inline(always)]
pub unsafe fn __exchange_u32(__obj: *mut u32, __new_value: i32) -> u32 {
    let old_value = *__obj;
    *__obj = __new_value as u32;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_loop_info(ret: *mut LoopInfo, __obj: *mut LoopInfo, __new_value: *mut LoopInfo) {
    LoopInfo::construct_move(ret, __obj);
    LoopInfo::assign_move(__obj, __new_value);
}

#[inline]
pub unsafe fn exchange(ret: *mut LoopInfo, __obj: *mut LoopInfo, __new_value: *mut LoopInfo) {
    __exchange_loop_info(ret, __obj, __new_value);
}

pub const IN_PLACE_INDEX_0: in_place_index_t<0> = in_place_index_t::<0> { _empty: 0 };

pub const IN_PLACE_INDEX_1: in_place_index_t<1> = in_place_index_t::<1> { _empty: 0 };

pub const IN_PLACE_INDEX_2: in_place_index_t<2> = in_place_index_t::<2> { _empty: 0 };

pub const IN_PLACE_INDEX_3: in_place_index_t<3> = in_place_index_t::<3> { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_6 {
    pub _empty: u8,
}

impl __lazy_compare_result<less<i32>, Builtin> {
    #[inline]
    pub unsafe fn __less_builtin(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_builtin(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_builtin(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_builtin(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<AsyncEvaluationOrdinalCompare, Handle<SourceTextModule>> {
    #[inline]
    pub unsafe fn __less_async_evaluation_ordinal_compare(this: *const Self) -> bool {
        let result = (*(*this).__comp)
            .call(DirectHandle::from_handle(*(*this).__lhs), DirectHandle::from_handle(*(*this).__rhs));
        result
    }

    #[inline]
    pub unsafe fn __greater_async_evaluation_ordinal_compare(this: *const Self) -> bool {
        let result = (*(*this).__comp)
            .call(DirectHandle::from_handle(*(*this).__rhs), DirectHandle::from_handle(*(*this).__lhs));
        result
    }
}

impl __lazy_compare_result<ImplComparator, *mut CodeAssemblerVariableImpl> {
    #[inline]
    pub unsafe fn __less_impl_comparator(this: *const Self) -> bool {
        let result = ImplComparator::call((*this).__comp, *(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_impl_comparator(this: *const Self) -> bool {
        let result = ImplComparator::call((*this).__comp, *(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<CandidateCompare, JSInliningHeuristicCandidate> {
    #[inline]
    pub unsafe fn __less_candidate_compare(this: *const Self) -> bool {
        let result = CandidateCompare::call((*this).__comp, (*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_candidate_compare(this: *const Self) -> bool {
        let result = CandidateCompare::call((*this).__comp, (*this).__rhs, (*this).__lhs);
        result
    }
}

impl pair<i32, MapV8InspectorSessionImpl> {
    #[inline]
    pub unsafe fn destroy_i32_map(this: *mut Self) {
        MapV8InspectorSessionImpl::destroy_2::<allocator<TreeNodeV8InspectorSessionImpl>>(&raw mut (*this).second);
    }
}

impl pair<string, MeasureUnit> {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        dispose_23(&raw mut (*this).second);
        string::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn construct_with_pc_measure_unit(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const string>,
        __second_args: tuple_0,
    ) {
        Self::construct_with_piecewise_construct_t_measure_unit(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_measure_unit(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        (*this).first = string::new_copy(get_mut_tuple_ref_2(__first_args));
        construct_8(&raw mut (*this).second);
    }
}

impl PairStringBasicStringCalendar {
    #[inline]
    pub unsafe fn destroy_calendar(this: *mut Self) {
        unique_ptr::<Calendar, default_delete<Calendar>>::destroy_calendar(&raw mut (*this).second);
        string::destroy(&raw mut (*this).first);
    }
}

impl PairStringBasicStringDateTimePatternGenerator {
    #[inline]
    pub unsafe fn destroy_date_time_pattern_generator(this: *mut Self) {
        unique_ptr::<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>::destroy_date_time_pattern_generator(&raw mut (*this).second);
        string::destroy(&raw mut (*this).first);
    }
}

impl PairStringBasicStringSimpleDateFormat {
    #[inline]
    pub unsafe fn destroy_simple_date_format(this: *mut Self) {
        unique_ptr::<SimpleDateFormat, default_delete<SimpleDateFormat>>::destroy_simple_date_format(
            &raw mut (*this).second,
        );
        string::destroy(&raw mut (*this).first);
    }
}

impl pair<Builtin, UnorderedMapBuiltin> {
    #[inline]
    pub unsafe fn destroy_i32_unordered_map(this: *mut Self) {
        UnorderedMapBuiltin::destroy_builtin(&raw mut (*this).second);
    }
}

impl pair<Builtin, CallProbabilities> {
    #[inline]
    pub unsafe fn destroy_call_probabilities(this: *mut Self) { CallProbabilities::destroy(&raw mut (*this).second); }
}

impl pair<InstanceType, UnorderedMapI32String> {
    #[inline]
    pub unsafe fn destroy_string_unordered_map(this: *mut Self) {
        UnorderedMapI32String::destroy_5(&raw mut (*this).second);
    }
}

impl pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator> {
    #[inline]
    pub unsafe fn destroy_i32_flat_hash_set(this: *mut Self) {
        FlatHashSetI32Allocator::destroy::<4, _>(&raw mut (*this).second);
    }
}

impl pair<MeasureUnit, MeasureUnit> {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        dispose_23(&raw mut (*this).second);
        dispose_23(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        construct_copy_measure_unit(&raw mut (*this).first, &raw const (*other).first);
        construct_copy_measure_unit(&raw mut (*this).second, &raw const (*other).second);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        construct_8(&raw mut (*this).first);
        construct_8(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn construct_with_u1_measure_unit(this: *mut Self, __u1: *mut MeasureUnit, __u2: *mut MeasureUnit) {
        construct_copy_measure_unit(&raw mut (*this).first, __u1);
        construct_copy_measure_unit(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn assign_move_measure_unit(this: *mut Self, __p: *mut Self) -> *mut Self {
        assign_move_measure_unit(&raw mut (*this).first, &raw mut (*__p).first);
        assign_move_measure_unit(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }
}

impl pair<Global<Context>, *const i8> {
    #[inline]
    pub unsafe fn construct_move_context(this: *mut Self, other: *mut Self) {
        Global::construct_move(&raw mut (*this).first, &raw mut (*other).first);
        (*this).second = (*other).second;
    }
}

impl pair<i32, i32> {
    #[inline]
    pub unsafe fn new_i32() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn with_u1_u32_ref(__u1: u32, __u2: i32) -> Self { Self { first: __u1 as i32, second: __u2 } }

    #[inline]
    pub unsafe fn from_pair_usize(__p: pair<usize, usize>) -> Self {
        Self { first: __p.first as i32, second: __p.second as i32 }
    }
}

impl pair<i32, u32> {
    #[inline]
    pub unsafe fn new_i32() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn assign_move_(this: *mut Self, __p: *mut pair<i32, i32>) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second as u32;
        this
    }
}

impl pair<isize, u32> {
    #[inline]
    pub unsafe fn new_isize() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn with_u1_i32_isize(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as isize, second: __u2 as u32 } }
}

impl pair<u32, u32> {
    #[inline]
    pub unsafe fn new_u32() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn with_u1_i32_u32(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as u32, second: __u2 as u32 } }
}

impl pair<usize, *const i8> {
    #[inline]
    pub unsafe fn new_usize() -> Self { Self { first: 0, second: ptr::null() } }
}

impl pair<usize, u32> {
    #[inline]
    pub unsafe fn new_usize() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn with_u1_i32_usize(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as usize, second: __u2 as u32 } }
}

impl PairFn_2 {
    #[inline]
    pub unsafe fn new_fn() -> Self { Self { first: None, second: ptr::null_mut() } }
}

impl pair<TimeDelta, usize> {
    #[inline]
    pub unsafe fn new_time_delta() -> Self { Self { first: TimeDelta::new(), second: 0 } }
}

impl pair<*mut Call, *mut Scope> {
    #[inline]
    pub unsafe fn new_call() -> Self { Self { first: ptr::null_mut(), second: ptr::null_mut() } }
}

impl pair<*mut VariableProxy, i32> {
    #[inline]
    pub unsafe fn new_variable_proxy() -> Self { Self { first: ptr::null_mut(), second: 0 } }
}

impl pair<WasmModuleSignatureStorage, *const FunctionSig> {
    #[inline]
    pub unsafe fn new_wasm_module_signature_storage() -> Self {
        Self { first: WasmModuleSignatureStorage::new(), second: ptr::null() }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void> {
    #[inline]
    pub unsafe fn new_fn_2() -> Self { Self { first: None, second: ptr::null_mut() } }
}

impl pair<string, string> {
    #[inline]
    pub unsafe fn with_t1_string_basic_string(__t1: *const string, __t2: *const string) -> Self {
        Self { first: string::new_copy(__t1), second: string::new_copy(__t2) }
    }

    #[inline]
    pub unsafe fn with_u1_string_ref_str(__u1: *mut string, __u2: *mut *const i8) -> Self {
        Self { first: string::new_copy(__u1), second: string::with_value(*__u2, rt::zeroed!(allocator<i8>)) }
    }

    #[inline]
    pub unsafe fn with_u1_str_ref(__u1: *const i8, __u2: *mut *const i8) -> Self {
        Self {
            first: string::with_value(__u1, rt::zeroed!(allocator<i8>)),
            second: string::with_value(*__u2, rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn from_pair(__p: *mut pair<*const i8, *const i8>) -> Self {
        Self {
            first: string::with_value((*__p).first, rt::zeroed!(allocator<i8>)),
            second: string::with_value((*__p).second, rt::zeroed!(allocator<i8>)),
        }
    }
}

impl pair<*const i8, i32> {
    #[inline]
    pub unsafe fn with_u1_mutrtcvoid_i32(__u1: *mut *mut rt::c_void, __u2: i32) -> Self {
        Self { first: ptr::null(), second: __u2 }
    }
}

impl pair<i32, OsrScopeState> {
    #[inline]
    pub unsafe fn with_u1_i32_ref(__u1: i32, __u2: *const OsrScopeState) -> Self { Self { first: __u1, second: *__u2 } }
}

impl pair<u8, u8> {
    #[inline]
    pub unsafe fn with_u1_u8(__u1: u8, __u2: i32) -> Self { Self { first: __u1, second: __u2 as u8 } }

    #[inline]
    pub unsafe fn with_u1_i32_u8(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as u8, second: __u2 as u8 } }
}

impl PairU32ConstU32 {
    #[inline]
    pub unsafe fn with_u1_i32_u32_const(__u1: i32, __u2: *mut vector<u32, allocator<u32>>) -> Self {
        Self { first: __u1 as u32, second: vector::new_move(__u2) }
    }
}

impl pair<Handle<Module>, *mut UnorderedStringSet> {
    #[inline]
    pub unsafe fn with_u1_source_text_module(
        __u1: HandlePreLinkingSourceTextModule,
        __u2: *mut *mut rt::c_void,
    ) -> Self {
        Self { first: Handle::from_handle(__u1), second: ptr::null_mut() }
    }
}

impl pair<TaggedHeapObject, NativeContextTagInfo> {
    #[inline]
    pub unsafe fn with_u1_js_prototype(__u1: TaggedUnion<JSPrototype>, __u2: NativeContextTagInfo) -> Self {
        Self { first: __u1.base, second: __u2 }
    }
}

impl pair<PropertyAccessTarget, PropertyAccessInfo> {
    #[inline]
    pub unsafe fn construct_with_u1_property_access_target(
        this: *mut Self,
        __u1: *mut PropertyAccessTarget,
        __u2: *mut PropertyAccessInfo,
    ) {
        (*this).first = *__u1;
        PropertyAccessInfo::construct_copy(&raw mut (*this).second, __u2);
    }
}

impl PairNativeModuleCacheKeyConst {
    #[inline]
    pub unsafe fn with_u1_native_module_cache_key(__u1: *mut NativeModuleCacheKey, __u2: *const nullopt_t) -> Self {
        Self { first: NativeModuleCacheKey::new_copy(__u1), second: optional_2::from_nullopt_t(*__u2) }
    }
}

impl pair<*const WasmCode, UniqueArray<u8>> {
    #[inline]
    pub unsafe fn construct_with_u1_wasm_code(this: *mut Self, __u1: *const WasmCode, __u2: *mut UniqueArray<u8>) {
        (*this).first = __u1;
        UniqueArray::construct(&raw mut (*this).second, __u2);
    }
}

impl pair<i32, String16> {
    #[inline]
    pub unsafe fn with_u1_usize_ref(__u1: usize, __u2: *mut String16) -> Self {
        Self { first: __u1 as i32, second: String16::new_copy(__u2) }
    }
}

impl pair<SandboxChars, u32> {
    #[inline]
    pub unsafe fn with_u1_sandbox_chars(__u1: *mut SandboxChars, __u2: *mut i32) -> Self {
        Self { first: SandboxChars::new_move(__u1), second: *__u2 as u32 }
    }
}

impl PairBackingStore {
    #[inline]
    pub unsafe fn with_u1_mutrtcvoid_message_template(__u1: *mut *mut rt::c_void, __u2: MessageTemplate) -> Self {
        Self { first: unique_ptr::from_mutrtcvoid(ptr::null_mut()), second: optional::from_value_2(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_mutrtcvoid_message_template_move(__u1: *mut *mut rt::c_void, __u2: MessageTemplate) -> Self {
        Self { first: unique_ptr::from_mutrtcvoid(ptr::null_mut()), second: optional::from_value(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_backing_store(
        __u1: *mut unique_ptr<BackingStore, default_delete<BackingStore>>,
        __u2: *const nullopt_t,
    ) -> Self {
        Self {
            first: unique_ptr::new_move(__u1),
            second: optional::<MessageTemplate>::from_nullopt_t_message_template(*__u2),
        }
    }
}

impl pair<usize, usize> {
    #[inline]
    pub unsafe fn with_u1_usize(__u1: usize, __u2: u32) -> Self { Self { first: __u1, second: __u2 as usize } }

    #[inline]
    pub unsafe fn from_pair(__p: pair<i32, i32>) -> Self {
        Self { first: __p.first as usize, second: __p.second as usize }
    }
}

impl pair<DirectHandle<String>, *mut f64> {
    #[inline]
    pub unsafe fn with_u1_internalized_string(__u1: Handle<InternalizedString>, __u2: *mut f64) -> Self {
        Self { first: DirectHandle::from_handle_internalized_string(__u1), second: __u2 }
    }
}

impl pair<Tagged<String>, i32> {
    #[inline]
    pub unsafe fn with_u1_cons_string(__u1: *mut ConsString, __u2: i32) -> Self {
        Self { first: Tagged::from_ptr(__u1 as *const String), second: __u2 }
    }
}

impl pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    #[inline]
    pub unsafe fn with_u1_block(__u1: *mut Block, __u2: *mut BlockSourceRanges) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: &raw mut (*__u2).base.base }
    }

    #[inline]
    pub unsafe fn with_u1_jump_statement(__u1: *mut JumpStatement, __u2: *mut JumpStatementSourceRanges) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: &raw mut (*__u2).base.base }
    }

    #[inline]
    pub unsafe fn with_u1_suspend(__u1: *mut Suspend, __u2: *mut SuspendSourceRanges) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: &raw mut (*__u2).base.base }
    }

    #[inline]
    pub unsafe fn with_u1_switch_statement(__u1: *mut SwitchStatement, __u2: *mut SwitchStatementSourceRanges) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: &raw mut (*__u2).base.base }
    }

    #[inline]
    pub unsafe fn with_u1_throw(__u1: *mut Throw, __u2: *mut ThrowSourceRanges) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: &raw mut (*__u2).base.base }
    }
}

impl pair<ArchInstResource, i8> {
    #[inline]
    pub unsafe fn with_u1_arch_inst_resource(__u1: ArchInstResource, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 as i8 }
    }
}

impl pair<FieldAccess, *mut Node> {
    #[inline]
    pub unsafe fn with_u1_field_access(__u1: *mut FieldAccess, __u2: *mut Node) -> Self {
        Self { first: *__u1, second: __u2 }
    }
}

impl pair<*mut Node, Representation> {
    #[inline]
    pub unsafe fn with_u1_undefined(__u1: TNode<Undefined>, __u2: Representation) -> Self {
        Self { first: __u1.to_node_ptr(), second: __u2 }
    }
}

impl pair<*mut Node, *mut Node> {
    #[inline]
    pub unsafe fn with_u1_effect(__u1: Effect, __u2: Control) -> Self {
        Self { first: __u1.base.to_node_ptr(), second: __u2.base.to_node_ptr() }
    }
}

impl pair<OpIndex, OpIndex> {
    #[inline]
    pub unsafe fn with_u1_simd128(__u1: V<Simd128>, __u2: V<Simd128>) -> Self {
        Self { first: __u1.base, second: __u2.base }
    }
}

impl pair<Type, Type> {
    #[inline]
    pub unsafe fn with_u1_float64_type(__u1: *mut Float64Type, __u2: *mut Float64Type) -> Self {
        Self { first: (*__u1).base, second: (*__u2).base }
    }

    #[inline]
    pub unsafe fn with_u1_word32_type(__u1: *mut Word32Type, __u2: *mut Word32Type) -> Self {
        Self { first: (*__u1).base, second: (*__u2).base }
    }
}

impl pair<*mut ValueNode, *mut VirtualObject> {
    #[inline]
    pub unsafe fn with_u1_inlined_allocation(__u1: *mut InlinedAllocation, __u2: *mut VirtualObject) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base, second: __u2 }
    }
}

impl pair<HeapType, u32> {
    #[inline]
    pub unsafe fn with_u1_independent_heap_type_i32(__u1: IndependentHeapType, __u2: i32) -> Self {
        Self { first: __u1.to_heap_type(), second: __u2 as u32 }
    }

    #[inline]
    pub unsafe fn with_u1_independent_heap_type_u32(__u1: IndependentHeapType, __u2: u32) -> Self {
        Self { first: __u1.to_heap_type(), second: __u2 }
    }
}

impl pair<ValueType, u32> {
    #[inline]
    pub unsafe fn with_u1_independent_heap_type_i32(__u1: IndependentHeapType, __u2: i32) -> Self {
        Self { first: __u1.base.to_value_type(), second: __u2 as u32 }
    }

    #[inline]
    pub unsafe fn with_u1_independent_value_type(__u1: IndependentValueType, __u2: i32) -> Self {
        Self { first: __u1.to_value_type(), second: __u2 as u32 }
    }
}

impl pair<ConstBtreeIterator, ConstBtreeIterator> {
    #[inline]
    pub unsafe fn from_pair(__p: *mut pair<btree_iterator_2, btree_iterator_2>) -> Self {
        Self {
            first: ConstBtreeIterator::from_btree_iterator((*__p).first),
            second: ConstBtreeIterator::from_btree_iterator((*__p).second),
        }
    }
}

impl pair<u32, NameMap> {
    #[inline]
    pub unsafe fn construct_from_pair(this: *mut Self, __p: *mut pair<u32, NameMap>) {
        (*this).first = (*__p).first;
        NameMap::construct_move(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair<Handle<String>, Handle<Object>> {
    #[inline]
    pub unsafe fn from_pair(__p: pair<Handle<String>, Handle<Cell>>) -> Self {
        Self { first: __p.first, second: Handle::from_handle(__p.second) }
    }
}

impl pair<*const PendingAssessment, i32> {
    #[inline]
    pub unsafe fn from_pair(__p: pair<*mut PendingAssessment, i32>) -> Self {
        Self { first: __p.first, second: __p.second }
    }
}

impl pair<MaybeDirectHandle<JSFunction>, DirectHandle<String>> {
    #[inline]
    pub unsafe fn from_pair(__p: pair<Handle<JSFunction>, DirectHandle<String>>) -> Self {
        Self { first: MaybeDirectHandle::from_handle(__p.first), second: __p.second }
    }
}

impl PairString16 {
    #[inline]
    pub unsafe fn construct_from_pair(this: *mut Self, __p: *mut pair<*const i8, *mut rt::c_void>) {
        String16::construct_from_str(&raw mut (*this).first, (*__p).first);
        (*this).second = unique_ptr::from_mutrtcvoid(ptr::null_mut());
    }
}

impl pair<i32, AllocationTrackerScriptData> {
    #[inline]
    pub unsafe fn construct_with_pc_isolate(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut i32>,
        mut __second_args: TupleScript,
    ) {
        Self::construct_with_piecewise_construct_t_allocation_tracker(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_4),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_allocation_tracker(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut i32>,
        __second_args: *mut TupleScript,
        p4: __integer_sequence_0,
        p5: __integer_sequence_4,
    ) {
        (*this).first = *get_mut_tuple_ref_3(__first_args);
        AllocationTrackerScriptData::construct(
            &raw mut (*this).second,
            *get_mut_0_tuple_3(__second_args),
            *get_mut_1_tuple_3(__second_args),
            *get_mut_2_tuple_2(__second_args),
            get_mut_3_tuple_2(__second_args),
        );
    }
}

impl pair<i32, JumpInfo> {
    #[inline]
    pub unsafe fn with_pc_jump_info(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const i32>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_jump_info(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_jump_info(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const i32>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: rt::zeroed!(JumpInfo) }
    }
}

impl pair<string, InstanceType> {
    #[inline]
    pub unsafe fn with_pc_instance_type(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut string>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_instance_type(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_instance_type(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: string::new_move(get_mut_tuple_ref_3(__first_args)), second: 0 }
    }
}

impl pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode> {
    #[inline]
    pub unsafe fn with_pc_value_node(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const pair<*mut ValueNode, *mut ValueNode>>,
        mut __second_args: tuple_1_2<*mut *mut LoadFixedArrayElement>,
    ) -> Self {
        Self::with_piecewise_construct_t_0_load_fixed_array_element(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_0),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_load_fixed_array_element(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const pair<*mut ValueNode, *mut ValueNode>>,
        __second_args: *mut tuple_1_2<*mut *mut LoadFixedArrayElement>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        Self {
            first: *get_mut_tuple_ref_2(__first_args),
            second: &raw mut (**get_mut_tuple_ref_3(__second_args)).base.base.base.base,
        }
    }
}

impl pair<*mut MutablePage, isize> {
    #[inline]
    pub unsafe fn with_pc_isize(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut *mut MutablePage>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_isize(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_isize(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut *mut MutablePage>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3(__first_args), second: 0 }
    }
}

impl pair<usize, i32> {
    #[inline]
    pub unsafe fn assign_usize(this: *mut Self, __p: *const pair<usize, i32>) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl pair<DirectHandle<String>, DirectHandle<Map>> {
    #[inline]
    pub unsafe fn assign_move_(this: *mut Self, __p: *mut pair<Handle<String>, Handle<Map>>) -> *mut Self {
        (*this).first = DirectHandle::from_handle((*__p).first);
        (*this).second = DirectHandle::from_handle((*__p).second);
        this
    }
}

impl PairU8SpanDomainDispatcher {
    #[inline]
    pub unsafe fn swap_u8(this: *mut Self, __p: *mut Self) {
        swap_mut(&raw mut (*this).first, &raw mut (*__p).first);
        memory::swap(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl pair<usize, Global<Context>> {
    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_isolate(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut usize>,
        __second_args: *mut tuple_2<*mut *mut Isolate, *mut Local<Context>>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_2,
    ) -> Self {
        Self {
            first: *get_mut_tuple_ref_3(__first_args),
            second: Global::with_isolate(*get_mut_0_5(__second_args), *get_mut_1_5(__second_args)),
        }
    }
}

impl rt::Destroy for pair<i32, weak_ptr<V8DebuggerBarrier>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<i32, weak_ptr<V8DebuggerBarrier>>) { pair::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>) {
        pair::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>::destroy_i32_flat_hash_set(this)
    }
}

impl rt::Destroy for pair<*const rt::c_void, weak_ptr<BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*const rt::c_void, weak_ptr<BackingStore>>) { pair::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<MeasureUnit, MeasureUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<MeasureUnit, MeasureUnit>) {
        pair::<MeasureUnit, MeasureUnit>::destroy_measure_unit(this)
    }
}

impl rt::Destroy for PairI32ConstI32UnorderedMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairI32ConstI32UnorderedMap) { PairI32ConstI32UnorderedMap::destroy_4(this) }
}

impl rt::Destroy for PairI32ConstV8ConsoleMessageStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairI32ConstV8ConsoleMessageStorage) {
        PairI32ConstV8ConsoleMessageStorage::destroy_4(this)
    }
}

impl rt::Destroy for pair<i32, String16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<i32, String16>) { pair::destroy::<(), 0>(this) }
}

impl rt::Destroy for PairU8SpanDomainDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairU8SpanDomainDispatcher) { PairU8SpanDomainDispatcher::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<string, OrderedStats> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, OrderedStats>) { pair::destroy_3(this) }
}

impl rt::Destroy for pair<string, PhaseStats> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, PhaseStats>) { pair::destroy_3(this) }
}

impl rt::Destroy for pair<SandboxChars, u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SandboxChars, u32>) { pair::destroy_2(this) }
}

impl rt::Destroy for PairBackingStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairBackingStore) { PairBackingStore::destroy_5(this) }
}

impl rt::Destroy for PairWasmCodeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairWasmCodeVector) { PairWasmCodeVector::destroy_3(this) }
}

impl rt::Destroy for pair<u32, NameMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<u32, NameMap>) { pair::destroy::<(), 0>(this) }
}

impl rt::Destroy for PairUsizeConstI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairUsizeConstI8) { PairUsizeConstI8::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>) {
        pair::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for pair<LocalVector<v8_script::Module>, LocalVector<Message>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<LocalVector<v8_script::Module>, LocalVector<Message>>) { pair::destroy_3(this) }
}

impl rt::Destroy for pair<DirectHandleVector<SourceTextModule>, DirectHandleVector<JSMessageObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<DirectHandleVector<SourceTextModule>, DirectHandleVector<JSMessageObject>>) {
        pair::destroy_3(this)
    }
}

impl rt::Destroy for pair<JitPageReference, JitPageReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<JitPageReference, JitPageReference>) { pair::destroy_3(this) }
}

impl rt::Destroy for pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>,
    ) {
        pair::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for PairNativeModulePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairNativeModulePtr) { PairNativeModulePtr::destroy_4(this) }
}

impl rt::Destroy for PairWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairWasmCode) { PairWasmCode::destroy_4(this) }
}

impl rt::Destroy for pair<WasmCompilationResult, WasmCodeKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<WasmCompilationResult, WasmCodeKind>) { pair::destroy_2(this) }
}

impl rt::Destroy for pair<WasmModuleSignatureStorage, *const FunctionSig> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<WasmModuleSignatureStorage, *const FunctionSig>) { pair::destroy_2(this) }
}

impl rt::Destroy for PairDefaultForegroundTaskRunnerNestability {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairDefaultForegroundTaskRunnerNestability) {
        PairDefaultForegroundTaskRunnerNestability::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for PairString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairString16) { PairString16::destroy_3(this) }
}

impl rt::Destroy for pair<String16, *mut Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<String16, *mut Value>) { pair::destroy_2(this) }
}

// [pairs.spec], specialized algorithms

#[inline]
pub unsafe fn eq_i8(__x: pair<i8, i8>, __y: pair<i8, i8>) -> bool { __x.first == __y.first && __x.second == __y.second }

#[inline]
pub unsafe fn eq_f64(__x: pair<f64, f64>, __y: pair<f64, f64>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_f32(__x: pair<f32, f32>, __y: pair<f32, f32>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_i32(__x: pair<i32, i8>, __y: pair<i32, i8>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_isize_i8(__x: pair<isize, i8>, __y: pair<isize, i8>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_isize_isize(__x: pair<isize, isize>, __y: pair<isize, isize>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_u32_machine_type(
    __x: pair<u32, *const ZoneVector<MachineType>>,
    __y: pair<u32, *const ZoneVector<MachineType>>,
) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_u32_i32(__x: pair<u32, i32>, __y: pair<u32, i32>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_shared_function_info(
    __x: pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
    __y: pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
) -> bool {
    __x.first.base.base.eq(__y.first.base.base) && eq(__x.second, __y.second)
}

#[inline]
pub unsafe fn eq_node(__x: pair<*mut Node, usize>, __y: pair<*mut Node, usize>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_node_const_map_ref(
    __x: pair<*mut Node, ZoneCompactSet<MapRef>>,
    __y: pair<*mut Node, ZoneCompactSet<MapRef>>,
) -> bool {
    __x.first == __y.first && zone_compact_set::eq(__x.second, __y.second)
}

#[inline]
pub unsafe fn eq_node_const_field_info(
    __x: *const pair<*mut Node, LoadEliminationFieldInfo>,
    __y: *const pair<*mut Node, LoadEliminationFieldInfo>,
) -> bool {
    (*__x).first == (*__y).first && LoadEliminationFieldInfo::eq(&raw const (*__x).second, &raw const (*__y).second)
}

#[inline]
pub unsafe fn eq_store_representation(
    __x: *const pair<StoreRepresentation, StoreRepresentation>,
    __y: *const pair<StoreRepresentation, StoreRepresentation>,
) -> bool {
    machine_operator::eq_store_representation((*__x).first, (*__y).first)
        && machine_operator::eq_store_representation((*__x).second, (*__y).second)
}

#[inline]
pub unsafe fn eq_op_index(__x: pair<OpIndex, i32>, __y: pair<OpIndex, i32>) -> bool {
    __x.first.eq(__y.first) && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_value_node(
    __x: pair<*mut ValueNode, *mut ValueNode>,
    __y: pair<*mut ValueNode, *mut ValueNode>,
) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_string16(__x: *const PairString16, __y: *const PairString16) -> bool {
    String16::eq(&raw const (*__x).first, &raw const (*__y).first)
        && crate::src::copies::lib::memory::eq((*__x).second, (*__y).second)
}

#[inline]
pub unsafe fn cmp_f64(__x: pair<f64, u32>, __y: pair<f64, u32>) -> partial_ordering {
    let c = Closure::call_f64(SYNTH_THREE_WAY_STATIC.p(), __x.first, __y.first);
    if !compare::eq(c, CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Closure::call_u32(SYNTH_THREE_WAY_STATIC.p(), __x.second, __y.second).to_partial_ordering()
}

#[inline]
pub unsafe fn cmp_i32(__x: *const pair<i32, String16>, __y: *const pair<i32, String16>) -> weak_ordering {
    let c = Closure::call_i32(SYNTH_THREE_WAY_STATIC.p(), (*__x).first, (*__y).first);
    if !eq_strong_ordering_2(c, CmpUnspecifiedParam { _empty: 0 }) {
        return c.to_weak_ordering_2();
    }
    Closure::call_string16(SYNTH_THREE_WAY_STATIC.p(), &raw const (*__x).second, &raw const (*__y).second)
}

#[inline]
pub unsafe fn swap(__x: *mut PairU8SpanDomainDispatcher, __y: *mut PairU8SpanDomainDispatcher) {
    PairU8SpanDomainDispatcher::swap_u8(__x, __y);
}

#[inline]
pub unsafe fn make_pair_str(__t1: *const i8, __t2: *mut *mut rt::c_void) -> pair<*const i8, *mut rt::c_void> {
    pair::with_u1_ref_mutrtcvoid(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_usize(__t1: usize, __t2: *const NodeOrigin) -> pair<usize, NodeOrigin> {
    pair::with_t1_2(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_u32(ret: *mut pair<u32, NameMap>, __t1: u32, __t2: *mut NameMap) {
    pair::construct_with_u1::<_, 0>(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_field_access(__t1: *mut FieldAccess, __t2: *mut Node) -> pair<FieldAccess, *mut Node> {
    pair::<FieldAccess, *mut Node>::with_u1_field_access(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_string16(
    ret: *mut PairString16,
    __t1: *mut String16,
    __t2: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
) {
    *ret = PairString16::with_u1_ref_move(__t1, __t2);
}

#[inline]
pub unsafe fn swap_mut_call_site_feedback(
    __x: *mut UniqueArray<CallSiteFeedback>,
    __y: *mut UniqueArray<CallSiteFeedback>,
) {
    rt::object!(
        UniqueArray<CallSiteFeedback>,
        t = <UniqueArray<CallSiteFeedback>>::construct_from_call_site_feedback(__x)
    );
    <UniqueArray<CallSiteFeedback>>::assign_2(__x, __y);
    <UniqueArray<CallSiteFeedback>>::assign_2(__y, t);
}

#[inline]
pub unsafe fn swap_mut_frame_summary(__x: *mut FrameSummary, __y: *mut FrameSummary) {
    rt::scoped!(FrameSummary, t = *__x);
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_mut_mutable_page(__x: *mut List<MutablePage>, __y: *mut List<MutablePage>) {
    let mut t = List::<MutablePage>::new_move(__x);
    List::<MutablePage>::assign_move(__x, __y);
    List::<MutablePage>::assign_move(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_mut_cached_debugging_code(__x: *mut CachedDebuggingCode, __y: *mut CachedDebuggingCode) {
    rt::object!(t = CachedDebuggingCode::construct_move(__x));
    CachedDebuggingCode::assign_move(__x, __y);
    CachedDebuggingCode::assign_move(__y, t);
}

pub unsafe fn __try_key_extraction_impl_priority_tag(
    p1: __priority_tag_0,
    p2: impl Fn(*const string, *mut pair<*const i8, *const i8>) -> PairStringValueTypeStringBasicString + Copy,
    __without_key: impl Fn(*mut pair<*const i8, *const i8>) -> PairStringValueTypeStringBasicString + Copy,
    __args: *mut pair<*const i8, *const i8>,
) -> PairStringValueTypeStringBasicString {
    __without_key(__args)
}

pub unsafe fn __try_key_extraction_impl_string(
    p1: __priority_tag_0,
    p2: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeMeasureUnit
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeMeasureUnit
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeMeasureUnit {
    __without_key(__args, __args_2, __args_3)
}

pub unsafe fn __try_key_extraction_impl_page_memory_region(
    p1: __priority_tag_0,
    p2: impl Fn(*const *const u8, *mut *mut u8, *mut *mut PageMemoryRegion) -> PairStrValueType + Copy,
    __without_key: impl Fn(*mut u8, *mut PageMemoryRegion) -> PairStrValueType + Copy,
    __args: *mut u8,
    __args_2: *mut PageMemoryRegion,
) -> PairStrValueType {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_wasm_code(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureDebugSideTable,
    __without_key: impl Fn(
        *mut *mut WasmCode,
        *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
    ) -> PairWasmCodeHashValueType
    + Copy,
    __args: *mut *mut WasmCode,
    __args_2: *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
) -> PairWasmCodeHashValueType {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_i32_priority_tag(
    p1: __priority_tag_0,
    p2: impl Fn(*const i32, *mut u32, *mut i32) -> PairI32ValueTypeI32 + Copy,
    __without_key: impl Fn(*mut u32, *mut i32) -> PairI32ValueTypeI32 + Copy,
    __args: *mut u32,
    __args_2: *mut i32,
) -> PairI32ValueTypeI32 {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_shared_function_info(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureAbstractCode,
    __without_key: impl Fn(
        Tagged<SharedFunctionInfo>,
        Tagged<AbstractCode>,
    ) -> pair<__hash_iterator<*mut HashNodeAbstractCode>, bool>
    + Copy,
    __args: Tagged<SharedFunctionInfo>,
    __args_2: Tagged<AbstractCode>,
) -> pair<__hash_iterator<*mut HashNodeAbstractCode>, bool> {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_i32_u32(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureU32Vector,
    __without_key: impl Fn(*const i32, *mut vector<u32, allocator<u32>>) -> PairU32HashValueType + Copy,
    __args: *const i32,
    __args_2: *mut vector<u32, allocator<u32>>,
) -> PairU32HashValueType {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_i32_usize(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureUsizePtr,
    __without_key: impl Fn(i32, *mut usize) -> pair<__hash_iterator<*mut HashNodeUsizePtr>, bool> + Copy,
    __args: i32,
    __args_2: *mut usize,
) -> pair<__hash_iterator<*mut HashNodeUsizePtr>, bool> {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_i32_ref(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureU32I32,
    __without_key: impl Fn(i32) -> PairU32HashNodeHashIterator + Copy,
    __args: i32,
) -> PairU32HashNodeHashIterator {
    __without_key(__args)
}

pub unsafe fn __try_key_extraction_impl_js_prototype(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype,
    __without_key: impl Fn(
        TaggedUnion<JSPrototype>,
        NativeContextTagInfo,
    ) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool>
    + Copy,
    __args: TaggedUnion<JSPrototype>,
    __args_2: NativeContextTagInfo,
) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_binary_operation_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(*const *mut ZoneObject, *mut *mut BinaryOperation, *mut *mut BinaryOperationSourceRanges) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut BinaryOperation, *mut *mut BinaryOperationSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut BinaryOperation,
    __args_2: *mut *mut BinaryOperationSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_block_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(*const *mut ZoneObject, *mut *mut Block, *mut *mut BlockSourceRanges) -> PairZoneObject + Copy,
    __without_key: impl Fn(*mut *mut Block, *mut *mut BlockSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut Block,
    __args_2: *mut *mut BlockSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_case_clause_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(*const *mut ZoneObject, *mut *mut CaseClause, *mut *mut CaseClauseSourceRanges) -> PairZoneObject + Copy,
    __without_key: impl Fn(*mut *mut CaseClause, *mut *mut CaseClauseSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut CaseClause,
    __args_2: *mut *mut CaseClauseSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_conditional_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(*const *mut ZoneObject, *mut *mut Conditional, *mut *mut ConditionalSourceRanges) -> PairZoneObject + Copy,
    __without_key: impl Fn(*mut *mut Conditional, *mut *mut ConditionalSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut Conditional,
    __args_2: *mut *mut ConditionalSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_conditional_chain_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(
        *const *mut ZoneObject,
        *mut *mut ConditionalChain,
        *mut *mut ConditionalChainSourceRanges,
    ) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut ConditionalChain, *mut *mut ConditionalChainSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut ConditionalChain,
    __args_2: *mut *mut ConditionalChainSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_expression_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(*const *mut ZoneObject, *mut *mut Expression, *mut *mut ExpressionSourceRanges) -> PairZoneObject + Copy,
    __without_key: impl Fn(*mut *mut Expression, *mut *mut ExpressionSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut Expression,
    __args_2: *mut *mut ExpressionSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_function_literal_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(*const *mut ZoneObject, *mut *mut FunctionLiteral, *mut *mut FunctionLiteralSourceRanges) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut FunctionLiteral, *mut *mut FunctionLiteralSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut FunctionLiteral,
    __args_2: *mut *mut FunctionLiteralSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_if_statement_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(*const *mut ZoneObject, *mut *mut IfStatement, *mut *mut IfStatementSourceRanges) -> PairZoneObject + Copy,
    __without_key: impl Fn(*mut *mut IfStatement, *mut *mut IfStatementSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut IfStatement,
    __args_2: *mut *mut IfStatementSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_iteration_statement_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(
        *const *mut ZoneObject,
        *mut *mut IterationStatement,
        *mut *mut IterationStatementSourceRanges,
    ) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut IterationStatement, *mut *mut IterationStatementSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut IterationStatement,
    __args_2: *mut *mut IterationStatementSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_jump_statement_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(*const *mut ZoneObject, *mut *mut JumpStatement, *mut *mut JumpStatementSourceRanges) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut JumpStatement, *mut *mut JumpStatementSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut JumpStatement,
    __args_2: *mut *mut JumpStatementSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_nary_operation_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(*const *mut ZoneObject, *mut *mut NaryOperation, *mut *mut NaryOperationSourceRanges) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut NaryOperation, *mut *mut NaryOperationSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut NaryOperation,
    __args_2: *mut *mut NaryOperationSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_suspend_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(*const *mut ZoneObject, *mut *mut Suspend, *mut *mut SuspendSourceRanges) -> PairZoneObject + Copy,
    __without_key: impl Fn(*mut *mut Suspend, *mut *mut SuspendSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut Suspend,
    __args_2: *mut *mut SuspendSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_switch_statement_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(*const *mut ZoneObject, *mut *mut SwitchStatement, *mut *mut SwitchStatementSourceRanges) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut SwitchStatement, *mut *mut SwitchStatementSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut SwitchStatement,
    __args_2: *mut *mut SwitchStatementSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_throw_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(*const *mut ZoneObject, *mut *mut Throw, *mut *mut ThrowSourceRanges) -> PairZoneObject + Copy,
    __without_key: impl Fn(*mut *mut Throw, *mut *mut ThrowSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut Throw,
    __args_2: *mut *mut ThrowSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_try_catch_statement_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(
        *const *mut ZoneObject,
        *mut *mut TryCatchStatement,
        *mut *mut TryCatchStatementSourceRanges,
    ) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut TryCatchStatement, *mut *mut TryCatchStatementSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut TryCatchStatement,
    __args_2: *mut *mut TryCatchStatementSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_try_finally_statement_source_ranges(
    p1: __priority_tag_0,
    p2: impl Fn(
        *const *mut ZoneObject,
        *mut *mut TryFinallyStatement,
        *mut *mut TryFinallyStatementSourceRanges,
    ) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut TryFinallyStatement, *mut *mut TryFinallyStatementSourceRanges) -> PairZoneObject
    + Copy,
    __args: *mut *mut TryFinallyStatement,
    __args_2: *mut *mut TryFinallyStatementSourceRanges,
) -> PairZoneObject {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_u16(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u16, *const u16) + Copy,
    p3: impl Fn(u16) + Copy,
    __arg: *const u16,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_memory_chunk(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *const MemoryChunk, *mut *const MemoryChunk) -> PairMemoryChunkTreeIterator + Copy,
    p3: impl Fn(*const MemoryChunk) -> PairMemoryChunkTreeIterator + Copy,
    __arg: *mut *const MemoryChunk,
) -> PairMemoryChunkTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_ast_module_request(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *const AstModuleRequest, *mut *const AstModuleRequest) -> PairAstModuleRequestTreeIterator
    + Copy,
    p3: impl Fn(*mut *const AstModuleRequest) -> PairAstModuleRequestTreeIterator + Copy,
    __arg: *mut *const AstModuleRequest,
) -> PairAstModuleRequestTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_compilation_dependency(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureCompilationDependency,
    p3: impl Fn(*const *const CompilationDependency) -> PairCompilationDependencyHashIterator + Copy,
    __arg: *const *const CompilationDependency,
) -> PairCompilationDependencyHashIterator {
    HashTableEmplaceUniqueClosureCompilationDependency::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_block(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *const graph::Block, *const *const graph::Block) -> PairBlockTreeIterator + Copy,
    p3: impl Fn(*const *const graph::Block) -> PairBlockTreeIterator + Copy,
    __arg: *const *const graph::Block,
) -> PairBlockTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_operation(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureOperation,
    p3: impl Fn(*mut *const Operation) -> PairOperationHashIterator + Copy,
    __arg: *mut *const Operation,
) -> PairOperationHashIterator {
    HashTableEmplaceUniqueClosureOperation::call::<*mut *const Operation, Operation>(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_heap_object_header_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut HeapObjectHeader, *mut *mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator + Copy,
    p3: impl Fn(*mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator + Copy,
    __arg: *mut *mut HeapObjectHeader,
) -> PairHeapObjectHeaderTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_heap_object_header(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut HeapObjectHeader, *const *mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator
    + Copy,
    p3: impl Fn(*mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator + Copy,
    __arg: *const *mut HeapObjectHeader,
) -> PairHeapObjectHeaderTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_weak_callback_item(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const WeakCallbackItem, *const WeakCallbackItem) -> PairWeakCallbackItemTreeIterator + Copy,
    p3: impl Fn(WeakCallbackItem) -> PairWeakCallbackItemTreeIterator + Copy,
    __arg: *const WeakCallbackItem,
) -> PairWeakCallbackItemTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_native_module(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const shared_ptr<NativeModule>,
        *mut shared_ptr<NativeModule>,
    ) -> pair<TreeIteratorNativeModule, bool>
    + Copy,
    p3: impl Fn(*mut shared_ptr<NativeModule>) -> pair<TreeIteratorNativeModule, bool> + Copy,
    __arg: *mut shared_ptr<NativeModule>,
) -> pair<TreeIteratorNativeModule, bool> {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_wasm_wrapper_handle(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureWasmWrapperHandleWasmWrapperHandle,
    p3: impl Fn(*mut shared_ptr<WasmWrapperHandle>) -> pair<HashIteratorWasmWrapperHandle, bool> + Copy,
    __arg: *mut shared_ptr<WasmWrapperHandle>,
) -> pair<HashIteratorWasmWrapperHandle, bool> {
    HashTableEmplaceUniqueClosureWasmWrapperHandleWasmWrapperHandle::call::<
        shared_ptr<WasmWrapperHandle>,
        *mut shared_ptr<WasmWrapperHandle>,
    >(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_string(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureStringBasicString,
    p3: impl Fn(*const string) -> PairStringHashNodeHashIterator + Copy,
    __arg: *const string,
) -> PairStringHashNodeHashIterator {
    HashTableEmplaceUniqueClosureStringBasicString::call_string::<*const string>(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *const string) -> PairStringTreeIterator + Copy,
    p3: impl Fn(*const string) -> PairStringTreeIterator + Copy,
    __arg: *const string,
) -> PairStringTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_view(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string_view, *const string_view) + Copy,
    p3: impl Fn(string_view) + Copy,
    __arg: *const string_view,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_value_node_tuple_value_node(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const TupleValueNode, *const TupleValueNode) -> PairValueNodeTupleTreeIterator + Copy,
    p3: impl Fn(*const TupleValueNode) -> PairValueNodeTupleTreeIterator + Copy,
    __arg: *const TupleValueNode,
) -> PairValueNodeTupleTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_value_node_tuple_void(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const TupleValueNode, *const TupleValueNode) + Copy,
    p3: impl Fn(*const TupleValueNode) + Copy,
    __arg: *const TupleValueNode,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_usize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *const usize) -> PairUsizeTreeIterator + Copy,
    p3: impl Fn(usize) -> PairUsizeTreeIterator + Copy,
    __arg: *const usize,
) -> PairUsizeTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_address_region(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const AddressRegion, *const AddressRegion) -> PairAddressRegion + Copy,
    p3: impl Fn(AddressRegion) -> PairAddressRegion + Copy,
    __arg: *const AddressRegion,
) -> PairAddressRegion {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_address_region_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const AddressRegion, *mut AddressRegion) -> PairAddressRegion + Copy,
    p3: impl Fn(AddressRegion) -> PairAddressRegion + Copy,
    __arg: *mut AddressRegion,
) -> PairAddressRegion {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_builtin(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const Builtin, *mut Builtin) -> PairI32TreeIterator + Copy,
    p3: impl Fn(Builtin) -> PairI32TreeIterator + Copy,
    __arg: *mut Builtin,
) -> PairI32TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_code_entry(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureCodeEntry,
    p3: impl Fn(*mut CodeEntry) -> PairCodeEntryHashIterator + Copy,
    __arg: *const *mut CodeEntry,
) -> PairCodeEntryHashIterator {
    HashTableEmplaceUniqueClosureCodeEntry::call_code_entry(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_elements_kind_elements_kind(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const ElementsKind, *const ElementsKind) -> PairElementsKindTreeIterator + Copy,
    p3: impl Fn(ElementsKind) -> PairElementsKindTreeIterator + Copy,
    __arg: *const ElementsKind,
) -> PairElementsKindTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_elements_kind_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const ElementsKind, *mut ElementsKind) -> PairElementsKindTreeIterator + Copy,
    p3: impl Fn(ElementsKind) -> PairElementsKindTreeIterator + Copy,
    __arg: *mut ElementsKind,
) -> PairElementsKindTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_elements_kind_void(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const ElementsKind, *const ElementsKind) + Copy,
    p3: impl Fn(ElementsKind) + Copy,
    __arg: *const ElementsKind,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_closure_module(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureModule,
    p3: impl Fn(*mut Handle<Module>) -> pair<HashIteratorModule, bool> + Copy,
    __arg: *mut Handle<Module>,
) -> pair<HashIteratorModule, bool> {
    HashTableEmplaceUniqueClosureModule::call_handle(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_source_text_module(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const Handle<SourceTextModule>,
        *mut Handle<SourceTextModule>,
    ) -> pair<TreeIteratorSourceTextModule, bool>
    + Copy,
    p3: impl Fn(*mut Handle<SourceTextModule>) -> pair<TreeIteratorSourceTextModule, bool> + Copy,
    __arg: *mut Handle<SourceTextModule>,
) -> pair<TreeIteratorSourceTextModule, bool> {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_segmented_table_segment(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
        *const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    ) -> pair<TreeIteratorSegmentedTableSegment, bool>
    + Copy,
    p3: impl Fn(SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>) -> pair<TreeIteratorSegmentedTableSegment, bool>
    + Copy,
    __arg: *const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
) -> pair<TreeIteratorSegmentedTableSegment, bool> {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_segmented_table_segment_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
        *const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    ) -> pair<TreeIteratorSegmentedTableSegment_2, bool>
    + Copy,
    p3: impl Fn(
        SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    ) -> pair<TreeIteratorSegmentedTableSegment_2, bool>
    + Copy,
    __arg: *const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
) -> pair<TreeIteratorSegmentedTableSegment_2, bool> {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_segmented_table_segment_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const SegmentedTableSegment<JSDispatchEntry, 536870912>,
        *const SegmentedTableSegment<JSDispatchEntry, 536870912>,
    ) -> pair<TreeIteratorSegmentedTableSegment_3, bool>
    + Copy,
    p3: impl Fn(SegmentedTableSegment<JSDispatchEntry, 536870912>) -> pair<TreeIteratorSegmentedTableSegment_3, bool> + Copy,
    __arg: *const SegmentedTableSegment<JSDispatchEntry, 536870912>,
) -> pair<TreeIteratorSegmentedTableSegment_3, bool> {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_segmented_table_segment_4(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
        *const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    ) -> pair<TreeIteratorSegmentedTableSegment_4, bool>
    + Copy,
    p3: impl Fn(
        SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    ) -> pair<TreeIteratorSegmentedTableSegment_4, bool>
    + Copy,
    __arg: *const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
) -> pair<TreeIteratorSegmentedTableSegment_4, bool> {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_accessor_pair(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const Tagged<AccessorPair>, *const Tagged<AccessorPair>) -> pair<TreeIteratorAccessorPair, bool>
    + Copy,
    p3: impl Fn(Tagged<AccessorPair>) -> pair<TreeIteratorAccessorPair, bool> + Copy,
    __arg: *const Tagged<AccessorPair>,
) -> pair<TreeIteratorAccessorPair, bool> {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_heap_object(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject,
    p3: impl Fn(TaggedHeapObject) -> PairHeapObjectHashIterator + Copy,
    __arg: *const TaggedHeapObject,
) -> PairHeapObjectHashIterator {
    HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject::call_heap_object(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_heap_object_2(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe,
    p3: impl Fn(TaggedHeapObject) -> PairHeapObjectHashIterator + Copy,
    __arg: *const TaggedHeapObject,
) -> PairHeapObjectHashIterator {
    HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe::call_heap_object(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_heap_object_ref(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureHeapObjectTaggedRef,
    p3: impl Fn(TaggedHeapObject) -> PairHeapObjectHashIterator + Copy,
    __arg: *mut TaggedHeapObject,
) -> PairHeapObjectHashIterator {
    HashTableEmplaceUniqueClosureHeapObjectTaggedRef::call_heap_object(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_source_text_module(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureSourceTextModule,
    p3: impl Fn(*const Tagged<SourceTextModule>) -> pair<HashIteratorSourceTextModule, bool> + Copy,
    __arg: *const Tagged<SourceTextModule>,
) -> pair<HashIteratorSourceTextModule, bool> {
    HashTableEmplaceUniqueClosureSourceTextModule::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_variable(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut Variable, *mut *mut Variable) -> PairVariablePtrTreeIterator + Copy,
    p3: impl Fn(*mut Variable) -> PairVariablePtrTreeIterator + Copy,
    __arg: *mut *mut Variable,
) -> PairVariablePtrTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_code_assembler_variable_impl(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut CodeAssemblerVariableImpl,
        *const *mut CodeAssemblerVariableImpl,
    ) -> PairCodeAssemblerVariableImplTreeIterator
    + Copy,
    p3: impl Fn(*const *mut CodeAssemblerVariableImpl) -> PairCodeAssemblerVariableImplTreeIterator + Copy,
    __arg: *const *mut CodeAssemblerVariableImpl,
) -> PairCodeAssemblerVariableImplTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_instruction_operand(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const InstructionOperand, *const InstructionOperand) + Copy,
    p3: impl Fn(*const InstructionOperand) + Copy,
    __arg: *const InstructionOperand,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_js_inlining_heuristic_candidate(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const JSInliningHeuristicCandidate,
        *const JSInliningHeuristicCandidate,
    ) -> PairJSInliningHeuristicCandidateTreeIterator
    + Copy,
    p3: impl Fn(*const JSInliningHeuristicCandidate) -> PairJSInliningHeuristicCandidateTreeIterator + Copy,
    __arg: *const JSInliningHeuristicCandidate,
) -> PairJSInliningHeuristicCandidateTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_rpo_number(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const RpoNumber, *const RpoNumber) -> PairRpoNumberTreeIterator + Copy,
    p3: impl Fn(*const RpoNumber) -> PairRpoNumberTreeIterator + Copy,
    __arg: *const RpoNumber,
) -> PairRpoNumberTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_rpo_number_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const RpoNumber, *mut RpoNumber) -> PairRpoNumberTreeIterator + Copy,
    p3: impl Fn(RpoNumber) -> PairRpoNumberTreeIterator + Copy,
    __arg: *mut RpoNumber,
) -> PairRpoNumberTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_store_op(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const StoreLoadInfo<StoreOp>, *const StoreLoadInfo<StoreOp>) -> pair<TreeIteratorStoreOp, bool>
    + Copy,
    p3: impl Fn(*const StoreLoadInfo<StoreOp>) -> pair<TreeIteratorStoreOp, bool> + Copy,
    __arg: *const StoreLoadInfo<StoreOp>,
) -> pair<TreeIteratorStoreOp, bool> {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_basic_block_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut BasicBlock, *mut *mut BasicBlock) -> PairBasicBlockTreeIterator + Copy,
    p3: impl Fn(*mut BasicBlock) -> PairBasicBlockTreeIterator + Copy,
    __arg: *mut *mut BasicBlock,
) -> PairBasicBlockTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_basic_block(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut BasicBlock, *const *mut BasicBlock) + Copy,
    p3: impl Fn(*mut BasicBlock) + Copy,
    __arg: *const *mut BasicBlock,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_inlined_allocation_inlined_allocation(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut InlinedAllocation, *const *mut InlinedAllocation) -> PairInlinedAllocationTreeIterator
    + Copy,
    p3: impl Fn(*const *mut InlinedAllocation) -> PairInlinedAllocationTreeIterator + Copy,
    __arg: *const *mut InlinedAllocation,
) -> PairInlinedAllocationTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_inlined_allocation_void(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut InlinedAllocation, *const *mut InlinedAllocation) + Copy,
    p3: impl Fn(*const *mut InlinedAllocation) + Copy,
    __arg: *const *mut InlinedAllocation,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_property_key_property_key(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const PropertyKey, *const PropertyKey) -> PairPropertyKeyTreeIterator + Copy,
    p3: impl Fn(*const PropertyKey) -> PairPropertyKeyTreeIterator + Copy,
    __arg: *const PropertyKey,
) -> PairPropertyKeyTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_property_key_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const PropertyKey, *mut PropertyKey) -> PairPropertyKeyTreeIterator + Copy,
    p3: impl Fn(*mut PropertyKey) -> PairPropertyKeyTreeIterator + Copy,
    __arg: *mut PropertyKey,
) -> PairPropertyKeyTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_property_key_void(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const PropertyKey, *const PropertyKey) + Copy,
    p3: impl Fn(*const PropertyKey) + Copy,
    __arg: *const PropertyKey,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_value_node_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut ValueNode, *mut *mut ValueNode) -> PairValueNodeTreeIterator + Copy,
    p3: impl Fn(*mut *mut ValueNode) -> PairValueNodeTreeIterator + Copy,
    __arg: *mut *mut ValueNode,
) -> PairValueNodeTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_value_node_value_node(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut ValueNode, *const *mut ValueNode) -> PairValueNodeTreeIterator + Copy,
    p3: impl Fn(*const *mut ValueNode) -> PairValueNodeTreeIterator + Copy,
    __arg: *const *mut ValueNode,
) -> PairValueNodeTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_value_node_void(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut ValueNode, *const *mut ValueNode) + Copy,
    p3: impl Fn(*const *mut ValueNode) + Copy,
    __arg: *const *mut ValueNode,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_closure_string16(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureString16,
    p3: impl Fn(*const String16) -> PairString16HashNodeHashIterator + Copy,
    __arg: *const String16,
) -> PairString16HashNodeHashIterator {
    HashTableEmplaceUniqueClosureString16::call_4::<String16, *const String16>(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string16(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const String16, *const String16) -> PairString16TreeIterator + Copy,
    p3: impl Fn(*const String16) -> PairString16TreeIterator + Copy,
    __arg: *const String16,
) -> PairString16TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_void(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut rt::c_void, *const *mut rt::c_void) -> PairVoidTreeIterator + Copy,
    p3: impl Fn(*mut rt::c_void) -> PairVoidTreeIterator + Copy,
    __arg: *const *mut rt::c_void,
) -> PairVoidTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_ast_raw_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *const AstRawString,
        *mut pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    ) -> PairAstRawStringTreeIterator
    + Copy,
    p3: impl Fn(*mut pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>) -> PairAstRawStringTreeIterator
    + Copy,
    __arg: *mut pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
) -> PairAstRawStringTreeIterator {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_ast_raw_string_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *const AstRawString,
        *mut pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
    ) -> pair<TreeIteratorAstRawString, bool>
    + Copy,
    p3: impl Fn(
        *mut pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
    ) -> pair<TreeIteratorAstRawString, bool>
    + Copy,
    __arg: *mut pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
) -> pair<TreeIteratorAstRawString, bool> {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_i32(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId,
    p3: impl Fn(*mut pair<i32, V8DebuggerId>) -> pair<__hash_iterator<*mut HashNodeV8DebuggerId>, bool> + Copy,
    __arg: *mut pair<i32, V8DebuggerId>,
) -> pair<__hash_iterator<*mut HashNodeV8DebuggerId>, bool> {
    HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId::call_i32(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut pair<i32, *mut CaseClause>) -> PairI32ValueTypeCaseClause + Copy,
    p3: impl Fn(pair<i32, *mut CaseClause>) -> PairI32ValueTypeCaseClause + Copy,
    __arg: *mut pair<i32, *mut CaseClause>,
) -> PairI32ValueTypeCaseClause {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut pair<i32, *mut schedule::BasicBlock>) -> PairI32ValueTypeBasicBlock + Copy,
    p3: impl Fn(*mut pair<i32, *mut schedule::BasicBlock>) -> PairI32ValueTypeBasicBlock + Copy,
    __arg: *mut pair<i32, *mut schedule::BasicBlock>,
) -> PairI32ValueTypeBasicBlock {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut pair<i32, *mut PhiMapValue>) -> PairI32ValueTypePhiMapValue + Copy,
    p3: impl Fn(*mut pair<i32, *mut PhiMapValue>) -> PairI32ValueTypePhiMapValue + Copy,
    __arg: *mut pair<i32, *mut PhiMapValue>,
) -> PairI32ValueTypePhiMapValue {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32_4(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut pair<i32, ContextScopeInfo>) -> PairI32ValueTypeContextScopeInfo + Copy,
    p3: impl Fn(*mut pair<i32, ContextScopeInfo>) -> PairI32ValueTypeContextScopeInfo + Copy,
    __arg: *mut pair<i32, ContextScopeInfo>,
) -> PairI32ValueTypeContextScopeInfo {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_isize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const pair<isize, isize>, *mut pair<pair<isize, isize>, i32>) -> pair<TreeIteratorI32Isize, bool>
    + Copy,
    p3: impl Fn(*mut pair<pair<isize, isize>, i32>) -> pair<TreeIteratorI32Isize, bool> + Copy,
    __arg: *mut pair<pair<isize, isize>, i32>,
) -> pair<TreeIteratorI32Isize, bool> {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_parallel_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const pair<*mut ParallelMove, InstructionOperand>,
        *mut pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
    ) -> pair<TreeIteratorInstructionOperand, bool>
    + Copy,
    p3: impl Fn(
        *mut pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
    ) -> pair<TreeIteratorInstructionOperand, bool>
    + Copy,
    __arg: *mut pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
) -> pair<TreeIteratorInstructionOperand, bool> {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut pair<string, string>) -> PairStringValueTypeStringBasicString + Copy,
    p3: impl Fn(*mut pair<string, string>) -> PairStringValueTypeStringBasicString + Copy,
    __arg: *mut pair<string, string>,
) -> PairStringValueTypeStringBasicString {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_4(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut pair<string, string>) -> PairStringValueTypeStringBasicString + Copy,
    p3: impl Fn(*mut pair<string, string>) -> PairStringValueTypeStringBasicString + Copy,
    __arg: *mut pair<string, string>,
) -> PairStringValueTypeStringBasicString {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_5(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut PairStringBasicStringCalendar) -> PairStringValueTypeCalendar + Copy,
    p3: impl Fn(*mut PairStringBasicStringCalendar) -> PairStringValueTypeCalendar + Copy,
    __arg: *mut PairStringBasicStringCalendar,
) -> PairStringValueTypeCalendar {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_6(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *mut PairStringBasicStringDateTimePatternGenerator,
    ) -> PairStringValueTypeDateTimePatternGenerator
    + Copy,
    p3: impl Fn(*mut PairStringBasicStringDateTimePatternGenerator) -> PairStringValueTypeDateTimePatternGenerator + Copy,
    __arg: *mut PairStringBasicStringDateTimePatternGenerator,
) -> PairStringValueTypeDateTimePatternGenerator {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_7(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut PairStringBasicStringSimpleDateFormat) -> PairStringValueTypeSimpleDateFormat
    + Copy,
    p3: impl Fn(*mut PairStringBasicStringSimpleDateFormat) -> PairStringValueTypeSimpleDateFormat + Copy,
    __arg: *mut PairStringBasicStringSimpleDateFormat,
) -> PairStringValueTypeSimpleDateFormat {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_8(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut pair<string, OrderedStats>) -> PairStringValueTypeOrderedStats + Copy,
    p3: impl Fn(*mut pair<string, OrderedStats>) -> PairStringValueTypeOrderedStats + Copy,
    __arg: *mut pair<string, OrderedStats>,
) -> PairStringValueTypeOrderedStats {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_9(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut pair<string, PhaseStats>) -> PairStringValueTypePhaseStats + Copy,
    p3: impl Fn(*mut pair<string, PhaseStats>) -> PairStringValueTypePhaseStats + Copy,
    __arg: *mut pair<string, PhaseStats>,
) -> PairStringValueTypePhaseStats {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_slot_kind(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const tuple<SlotKind, i32, *const rt::c_void>, *mut PairSlotKindConst) -> PairSlotKindValueType
    + Copy,
    p3: impl Fn(*mut PairSlotKindConst) -> PairSlotKindValueType + Copy,
    __arg: *mut PairSlotKindConst,
) -> PairSlotKindValueType {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_u32_pair(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut pair<u32, i32>) -> PairU32ValueTypeI32 + Copy,
    p3: impl Fn(pair<u32, i32>) -> PairU32ValueTypeI32 + Copy,
    __arg: *mut pair<u32, i32>,
) -> PairU32ValueTypeI32 {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_u32_pair_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut pair<u32, u32>) -> PairU32ValueTypeU32 + Copy,
    p3: impl Fn(pair<u32, u32>) -> PairU32ValueTypeU32 + Copy,
    __arg: *mut pair<u32, u32>,
) -> PairU32ValueTypeU32 {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_u32_pair_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut pair<u32, NameMap>) -> PairU32ValueTypeNameMap + Copy,
    p3: impl Fn(*mut pair<u32, NameMap>) -> PairU32ValueTypeNameMap + Copy,
    __arg: *mut pair<u32, NameMap>,
) -> PairU32ValueTypeNameMap {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_u32_pair_4(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut pair<u32, WireBytesRef>) -> PairU32ValueTypeWireBytesRef + Copy,
    p3: impl Fn(pair<u32, WireBytesRef>) -> PairU32ValueTypeWireBytesRef + Copy,
    __arg: *mut pair<u32, WireBytesRef>,
) -> PairU32ValueTypeWireBytesRef {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_usize_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const usize,
        *mut pair<usize, pair<usize, *mut NativeModule>>,
    ) -> pair<TreeIteratorUsizePairUsize, bool>
    + Copy,
    p3: impl Fn(*mut pair<usize, pair<usize, *mut NativeModule>>) -> pair<TreeIteratorUsizePairUsize, bool> + Copy,
    __arg: *mut pair<usize, pair<usize, *mut NativeModule>>,
) -> pair<TreeIteratorUsizePairUsize, bool> {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_usize_move_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut pair<usize, RangeStack>) -> PairUsizeValueTypeRangeStack + Copy,
    p3: impl Fn(*mut pair<usize, RangeStack>) -> PairUsizeValueTypeRangeStack + Copy,
    __arg: *mut pair<usize, RangeStack>,
) -> PairUsizeValueTypeRangeStack {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_usize_move_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut pair<usize, WasmCodePointer>) -> PairUsizeValueTypeWasmCodePointer + Copy,
    p3: impl Fn(pair<usize, WasmCodePointer>) -> PairUsizeValueTypeWasmCodePointer + Copy,
    __arg: *mut pair<usize, WasmCodePointer>,
) -> PairUsizeValueTypeWasmCodePointer {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_usize_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut pair<usize, JitAllocation>) + Copy,
    p3: impl Fn(*mut pair<usize, JitAllocation>) + Copy,
    __arg: *mut pair<usize, JitAllocation>,
) {
    __with_key(&raw const (*__arg).first, __arg);
}

pub unsafe fn __try_key_extraction_impl_isolate_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Isolate,
        *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
    ) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool>
    + Copy,
    p3: impl Fn(
        *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
    ) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool>
    + Copy,
    __arg: *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_u32_vector(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const ConstVector<u32>, *mut pair<ConstVector<u32>, *mut Tree>) + Copy,
    p3: impl Fn(*mut pair<ConstVector<u32>, *mut Tree>) + Copy,
    __arg: *mut pair<ConstVector<u32>, *mut Tree>,
) {
    __with_key(&raw const (*__arg).first, __arg);
}

pub unsafe fn __try_key_extraction_impl_isolate(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut isolate::Isolate,
        *const pair<*mut isolate::Isolate, HeadAndTail>,
    ) -> PairIsolateTreeIteratorHeadAndTail
    + Copy,
    p3: impl Fn(*const pair<*mut isolate::Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail + Copy,
    __arg: *const pair<*mut isolate::Isolate, HeadAndTail>,
) -> PairIsolateTreeIteratorHeadAndTail {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_isolate_move_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut isolate::Isolate,
        *mut pair<*mut isolate::Isolate, HeadAndTail>,
    ) -> PairIsolateTreeIteratorHeadAndTail
    + Copy,
    p3: impl Fn(*mut pair<*mut isolate::Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail + Copy,
    __arg: *mut pair<*mut isolate::Isolate, HeadAndTail>,
) -> PairIsolateTreeIteratorHeadAndTail {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_zone(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut Zone, *mut pair<*mut Zone, usize>) -> PairZone + Copy,
    p3: impl Fn(pair<*mut Zone, usize>) -> PairZone + Copy,
    __arg: *mut pair<*mut Zone, usize>,
) -> PairZone {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_move_key(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const MoveKey, *mut pair<MoveKey, MigrateMovesDummy>) -> PairMoveKeyMigrateMovesDummy + Copy,
    p3: impl Fn(*mut pair<MoveKey, MigrateMovesDummy>) -> PairMoveKeyMigrateMovesDummy + Copy,
    __arg: *mut pair<MoveKey, MigrateMovesDummy>,
) -> PairMoveKeyMigrateMovesDummy {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_move_key_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const MoveKey, *mut pair<MoveKey, usize>) -> PairMoveKeyUsize + Copy,
    p3: impl Fn(*mut pair<MoveKey, usize>) -> PairMoveKeyUsize + Copy,
    __arg: *mut pair<MoveKey, usize>,
) -> PairMoveKeyUsize {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_instruction_operand_pair(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut InstructionOperand,
        *mut pair<*mut InstructionOperand, *mut UsePosition>,
    ) -> PairInstructionOperandPtr
    + Copy,
    p3: impl Fn(*mut pair<*mut InstructionOperand, *mut UsePosition>) -> PairInstructionOperandPtr + Copy,
    __arg: *mut pair<*mut InstructionOperand, *mut UsePosition>,
) -> PairInstructionOperandPtr {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_instruction_operand_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const InstructionOperand, *mut pair<InstructionOperand, i32>) -> PairInstructionOperandValueTypeI32
    + Copy,
    p3: impl Fn(*mut pair<InstructionOperand, i32>) -> PairInstructionOperandValueTypeI32 + Copy,
    __arg: *mut pair<InstructionOperand, i32>,
) -> PairInstructionOperandValueTypeI32 {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_instruction_operand_instruction_operand(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const InstructionOperand,
        *const pair<InstructionOperand, *mut Assessment>,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    p3: impl Fn(*const pair<InstructionOperand, *mut Assessment>) -> PairInstructionOperandValueTypeAssessment + Copy,
    __arg: *const pair<InstructionOperand, *mut Assessment>,
) -> PairInstructionOperandValueTypeAssessment {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_instruction_operand_move_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const InstructionOperand,
        *mut pair<InstructionOperand, *mut Assessment>,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    p3: impl Fn(*mut pair<InstructionOperand, *mut Assessment>) -> PairInstructionOperandValueTypeAssessment + Copy,
    __arg: *mut pair<InstructionOperand, *mut Assessment>,
) -> PairInstructionOperandValueTypeAssessment {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_instruction_operand_move_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const InstructionOperand,
        *mut pair<InstructionOperand, *mut FinalAssessment>,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    p3: impl Fn(*mut pair<InstructionOperand, *mut FinalAssessment>) -> PairInstructionOperandValueTypeAssessment + Copy,
    __arg: *mut pair<InstructionOperand, *mut FinalAssessment>,
) -> PairInstructionOperandValueTypeAssessment {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_instruction_operand_move_4(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const InstructionOperand,
        *mut pair<InstructionOperand, *mut PendingAssessment>,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    p3: impl Fn(*mut pair<InstructionOperand, *mut PendingAssessment>) -> PairInstructionOperandValueTypeAssessment + Copy,
    __arg: *mut pair<InstructionOperand, *mut PendingAssessment>,
) -> PairInstructionOperandValueTypeAssessment {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_instruction_operand_void(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const InstructionOperand, *const pair<InstructionOperand, *mut Assessment>) + Copy,
    p3: impl Fn(*const pair<InstructionOperand, *mut Assessment>) + Copy,
    __arg: *const pair<InstructionOperand, *mut Assessment>,
) {
    __with_key(&raw const (*__arg).first, __arg);
}

pub unsafe fn __try_key_extraction_impl_map_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const MapRef, *mut pair<MapRef, ZoneVector<MapRef>>) -> pair<TreeIteratorMapRefZoneVector, bool>
    + Copy,
    p3: impl Fn(*mut pair<MapRef, ZoneVector<MapRef>>) -> pair<TreeIteratorMapRefZoneVector, bool> + Copy,
    __arg: *mut pair<MapRef, ZoneVector<MapRef>>,
) -> pair<TreeIteratorMapRefZoneVector, bool> {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_node_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Node,
        *mut pair<*mut Node, ZoneCompactSet<MapRef>>,
    ) -> pair<TreeIteratorMapRefZoneCompactSet, bool>
    + Copy,
    p3: impl Fn(*mut pair<*mut Node, ZoneCompactSet<MapRef>>) -> pair<TreeIteratorMapRefZoneCompactSet, bool> + Copy,
    __arg: *mut pair<*mut Node, ZoneCompactSet<MapRef>>,
) -> pair<TreeIteratorMapRefZoneCompactSet, bool> {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_node_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Node,
        *mut pair<*mut Node, ZoneCompactSet<MapRef>>,
    ) -> pair<TreeIteratorMapRefZoneCompactSet, bool>
    + Copy,
    p3: impl Fn(*mut pair<*mut Node, ZoneCompactSet<MapRef>>) -> pair<TreeIteratorMapRefZoneCompactSet, bool> + Copy,
    __arg: *mut pair<*mut Node, ZoneCompactSet<MapRef>>,
) -> pair<TreeIteratorMapRefZoneCompactSet, bool> {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_node_move_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut Node, *mut pair<*mut Node, NodeVector>) -> PairNodeValueTypeNodeVector + Copy,
    p3: impl Fn(*mut pair<*mut Node, NodeVector>) -> PairNodeValueTypeNodeVector + Copy,
    __arg: *mut pair<*mut Node, NodeVector>,
) -> PairNodeValueTypeNodeVector {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_node_move_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut Node, *mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2
    + Copy,
    p3: impl Fn(*mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2 + Copy,
    __arg: *mut pair<*mut Node, LoadEliminationFieldInfo>,
) -> PairNodeValueTypeFieldInfo_2 {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_node_ref_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut Node, *mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2
    + Copy,
    p3: impl Fn(*mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2 + Copy,
    __arg: *mut pair<*mut Node, LoadEliminationFieldInfo>,
) -> PairNodeValueTypeFieldInfo_2 {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_property_access_target(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosurePropertyAccessTarget,
    p3: impl Fn(
        *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
    ) -> pair<__hash_iterator<*mut HashNodePropertyAccessInfo>, bool>
    + Copy,
    __arg: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
) -> pair<__hash_iterator<*mut HashNodePropertyAccessInfo>, bool> {
    HashTableEmplaceUniqueClosurePropertyAccessTarget::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_top_level_live_range(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut TopLevelLiveRange,
        *mut pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
    ) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy
    + Copy,
    p3: impl Fn(
        *mut pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
    ) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy
    + Copy,
    __arg: *mut pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_top_level_live_range_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut TopLevelLiveRange,
        *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    ) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote
    + Copy,
    p3: impl Fn(
        *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    ) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote
    + Copy,
    __arg: *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_top_level_live_range_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut TopLevelLiveRange, *mut pair<*mut TopLevelLiveRange, i32>) -> PairTopLevelLiveRangeI32
    + Copy,
    p3: impl Fn(*mut pair<*mut TopLevelLiveRange, i32>) -> PairTopLevelLiveRangeI32 + Copy,
    __arg: *mut pair<*mut TopLevelLiveRange, i32>,
) -> PairTopLevelLiveRangeI32 {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_op_index_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const OpIndex, *mut pair<OpIndex, usize>) -> PairOpIndexValueTypeUsize + Copy,
    p3: impl Fn(*mut pair<OpIndex, usize>) -> PairOpIndexValueTypeUsize + Copy,
    __arg: *mut pair<OpIndex, usize>,
) -> PairOpIndexValueTypeUsize {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_op_index(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const OpIndex, *const pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex + Copy,
    p3: impl Fn(pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex + Copy,
    __arg: *const pair<OpIndex, OpIndex>,
) -> PairOpIndexValueTypeOpIndex {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_op_index_move_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const OpIndex, *mut pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex + Copy,
    p3: impl Fn(pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex + Copy,
    __arg: *mut pair<OpIndex, OpIndex>,
) -> PairOpIndexValueTypeOpIndex {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_value_node(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut ValueNode,
        *mut pair<*mut ValueNode, BoundsCheckInfo>,
    ) -> PairValueNodeValueTypeBoundsCheckInfo
    + Copy,
    p3: impl Fn(*mut pair<*mut ValueNode, BoundsCheckInfo>) -> PairValueNodeValueTypeBoundsCheckInfo + Copy,
    __arg: *mut pair<*mut ValueNode, BoundsCheckInfo>,
) -> PairValueNodeValueTypeBoundsCheckInfo {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_void_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut rt::c_void, *const pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail
    + Copy,
    p3: impl Fn(*const pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail + Copy,
    __arg: *const pair<*mut rt::c_void, HeadAndTail>,
) -> PairVoidValueTypeHeadAndTail {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_void_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut rt::c_void, *mut pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail
    + Copy,
    p3: impl Fn(*mut pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail + Copy,
    __arg: *mut pair<*mut rt::c_void, HeadAndTail>,
) -> PairVoidValueTypeHeadAndTail {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_source_text_module_descriptor_entry(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *const AstRawString,
        *const *const AstRawString,
        *mut *const SourceTextModuleDescriptorEntry,
    ) -> PairAstRawStringTreeIterator
    + Copy,
    p3: impl Fn(*const *const AstRawString, *mut *const SourceTextModuleDescriptorEntry) -> PairAstRawStringTreeIterator
    + Copy,
    __arg1: *const *const AstRawString,
    __arg2: *mut *const SourceTextModuleDescriptorEntry,
) -> PairAstRawStringTreeIterator {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_source_text_module_descriptor_entry_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *const AstRawString,
        *mut *const AstRawString,
        *mut *mut SourceTextModuleDescriptorEntry,
    ) -> PairAstRawStringTreeIterator_2
    + Copy,
    p3: impl Fn(*mut *const AstRawString, *mut *mut SourceTextModuleDescriptorEntry) -> PairAstRawStringTreeIterator_2
    + Copy,
    __arg1: *mut *const AstRawString,
    __arg2: *mut *mut SourceTextModuleDescriptorEntry,
) -> PairAstRawStringTreeIterator_2 {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_mutrtcvoid(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut *const rt::c_void, *mut *mut *const rt::c_void, *mut *mut rt::c_void) -> PairVoidPtr
    + Copy,
    p3: impl Fn(*mut *const rt::c_void, *mut *mut rt::c_void) -> PairVoidPtr + Copy,
    __arg1: *mut *mut *const rt::c_void,
    __arg2: *mut *mut rt::c_void,
) -> PairVoidPtr {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_osr_scope_state(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut i32, *const OsrScopeState) -> PairI32ValueTypeOsrScopeState + Copy,
    p3: impl Fn(*mut i32, *const OsrScopeState) -> PairI32ValueTypeOsrScopeState + Copy,
    __arg1: *mut i32,
    __arg2: *const OsrScopeState,
) -> PairI32ValueTypeOsrScopeState {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_i32_ref_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *const i32, *mut i32) -> PairI32ValueTypeI32 + Copy,
    p3: impl Fn(*const i32, *mut i32) -> PairI32ValueTypeI32 + Copy,
    __arg1: *const i32,
    __arg2: *mut i32,
) -> PairI32ValueTypeI32 {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_node_persistent_map_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const i32,
        *const PersistentMap<*mut Node, FieldOrElementValue>,
    ) -> pair<TreeIteratorNodeI32, bool>
    + Copy,
    p3: impl Fn(*const i32, *const PersistentMap<*mut Node, FieldOrElementValue>) -> pair<TreeIteratorNodeI32, bool> + Copy,
    __arg1: *const i32,
    __arg2: *const PersistentMap<*mut Node, FieldOrElementValue>,
) -> pair<TreeIteratorNodeI32, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_node_persistent_map_ref_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *mut i32,
        *mut PersistentMap<*mut Node, FieldOrElementValue>,
    ) -> pair<TreeIteratorNodeI32, bool>
    + Copy,
    p3: impl Fn(*mut i32, *mut PersistentMap<*mut Node, FieldOrElementValue>) -> pair<TreeIteratorNodeI32, bool> + Copy,
    __arg1: *mut i32,
    __arg2: *mut PersistentMap<*mut Node, FieldOrElementValue>,
) -> pair<TreeIteratorNodeI32, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_int32_constant(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut i32, *mut *mut Int32Constant) -> PairI32ValueTypeInt32Constant + Copy,
    p3: impl Fn(*mut i32, *mut *mut Int32Constant) -> PairI32ValueTypeInt32Constant + Copy,
    __arg1: *mut i32,
    __arg2: *mut *mut Int32Constant,
) -> PairI32ValueTypeInt32Constant {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_smi_constant(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut i32, *mut *mut SmiConstant) -> PairI32ValueTypeSmiConstant + Copy,
    p3: impl Fn(*mut i32, *mut *mut SmiConstant) -> PairI32ValueTypeSmiConstant + Copy,
    __arg1: *mut i32,
    __arg2: *mut *mut SmiConstant,
) -> PairI32ValueTypeSmiConstant {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_tagged_index_constant(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut i32, *mut *mut TaggedIndexConstant) -> PairI32ValueTypeTaggedIndexConstant + Copy,
    p3: impl Fn(*mut i32, *mut *mut TaggedIndexConstant) -> PairI32ValueTypeTaggedIndexConstant + Copy,
    __arg1: *mut i32,
    __arg2: *mut *mut TaggedIndexConstant,
) -> PairI32ValueTypeTaggedIndexConstant {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_protocol_promise_handler(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const isize,
        *mut isize,
        *mut *mut ProtocolPromiseHandler,
    ) -> PairIsizeValueTypeProtocolPromiseHandler
    + Copy,
    p3: impl Fn(*mut isize, *mut *mut ProtocolPromiseHandler) -> PairIsizeValueTypeProtocolPromiseHandler + Copy,
    __arg1: *mut isize,
    __arg2: *mut *mut ProtocolPromiseHandler,
) -> PairIsizeValueTypeProtocolPromiseHandler {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_int_ptr_constant(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const isize, *mut isize, *mut *mut IntPtrConstant) -> PairIsizeValueTypeIntPtrConstant + Copy,
    p3: impl Fn(*mut isize, *mut *mut IntPtrConstant) -> PairIsizeValueTypeIntPtrConstant + Copy,
    __arg1: *mut isize,
    __arg2: *mut *mut IntPtrConstant,
) -> PairIsizeValueTypeIntPtrConstant {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_branch_condition(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const pair<*mut Node, usize>,
        *const pair<*mut Node, usize>,
        *const BranchCondition,
    ) -> pair<TreeIteratorBranchCondition, bool>
    + Copy,
    p3: impl Fn(*const pair<*mut Node, usize>, *const BranchCondition) -> pair<TreeIteratorBranchCondition, bool> + Copy,
    __arg1: *const pair<*mut Node, usize>,
    __arg2: *const BranchCondition,
) -> pair<TreeIteratorBranchCondition, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_branch_condition_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const pair<*mut Node, usize>,
        *mut pair<*mut Node, usize>,
        *mut BranchCondition,
    ) -> pair<TreeIteratorBranchCondition, bool>
    + Copy,
    p3: impl Fn(*mut pair<*mut Node, usize>, *mut BranchCondition) -> pair<TreeIteratorBranchCondition, bool> + Copy,
    __arg1: *mut pair<*mut Node, usize>,
    __arg2: *mut BranchCondition,
) -> pair<TreeIteratorBranchCondition, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_node_with_type(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const pair<*mut Node, usize>,
        *const pair<*mut Node, usize>,
        *const NodeWithType,
    ) -> pair<TreeIteratorNodeWithType, bool>
    + Copy,
    p3: impl Fn(*const pair<*mut Node, usize>, *const NodeWithType) -> pair<TreeIteratorNodeWithType, bool> + Copy,
    __arg1: *const pair<*mut Node, usize>,
    __arg2: *const NodeWithType,
) -> pair<TreeIteratorNodeWithType, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_node_with_type_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const pair<*mut Node, usize>,
        *mut pair<*mut Node, usize>,
        *mut NodeWithType,
    ) -> pair<TreeIteratorNodeWithType, bool>
    + Copy,
    p3: impl Fn(*mut pair<*mut Node, usize>, *mut NodeWithType) -> pair<TreeIteratorNodeWithType, bool> + Copy,
    __arg1: *mut pair<*mut Node, usize>,
    __arg2: *mut NodeWithType,
) -> pair<TreeIteratorNodeWithType, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_i32_u8(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u8, *mut u8, *mut i32) -> PairU8ValueType + Copy,
    p3: impl Fn(u8, i32) -> PairU8ValueType + Copy,
    __arg1: *mut u8,
    __arg2: *mut i32,
) -> PairU8ValueType {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_bool(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut u32, *mut bool) -> PairU32ValueTypeBool + Copy,
    p3: impl Fn(*mut u32, *mut bool) -> PairU32ValueTypeBool + Copy,
    __arg1: *mut u32,
    __arg2: *mut bool,
) -> PairU32ValueTypeBool {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_u32_u32(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut u32, *mut u32) -> PairU32ValueTypeU32 + Copy,
    p3: impl Fn(u32, u32) -> PairU32ValueTypeU32 + Copy,
    __arg1: *mut u32,
    __arg2: *mut u32,
) -> PairU32ValueTypeU32 {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_inlining_tree(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut u32, *mut Vector<*mut InliningTree>) -> pair<TreeIteratorInliningTree, bool> + Copy,
    p3: impl Fn(*mut u32, *mut Vector<*mut InliningTree>) -> pair<TreeIteratorInliningTree, bool> + Copy,
    __arg1: *mut u32,
    __arg2: *mut Vector<*mut InliningTree>,
) -> pair<TreeIteratorInliningTree, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_node_persistent_map_u32(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const u32,
        *const u32,
        *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeU32, bool>
    + Copy,
    p3: impl Fn(*const u32, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeU32, bool>
    + Copy,
    __arg1: *const u32,
    __arg2: *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
) -> pair<TreeIteratorNodeU32, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_node_persistent_map_ref_u32(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const u32,
        *mut u32,
        *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeU32, bool>
    + Copy,
    p3: impl Fn(*mut u32, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeU32, bool>
    + Copy,
    __arg1: *mut u32,
    __arg2: *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
) -> pair<TreeIteratorNodeU32, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_uint32_constant(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut u32, *mut *mut Uint32Constant) -> PairU32ValueTypeUint32Constant + Copy,
    p3: impl Fn(*mut u32, *mut *mut Uint32Constant) -> PairU32ValueTypeUint32Constant + Copy,
    __arg1: *mut u32,
    __arg2: *mut *mut Uint32Constant,
) -> PairU32ValueTypeUint32Constant {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_zone_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut u32, *mut *mut Zone) -> PairU32ValueTypeMovableLabel + Copy,
    p3: impl Fn(*mut u32, *mut *mut Zone) -> PairU32ValueTypeMovableLabel + Copy,
    __arg1: *mut u32,
    __arg2: *mut *mut Zone,
) -> PairU32ValueTypeMovableLabel {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_compilation_priority(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut u32, *mut CompilationPriority) -> PairU32ValueTypeCompilationPriority + Copy,
    p3: impl Fn(u32, CompilationPriority) -> PairU32ValueTypeCompilationPriority + Copy,
    __arg1: *mut u32,
    __arg2: *mut CompilationPriority,
) -> PairU32ValueTypeCompilationPriority {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_allocation_node(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const usize,
        *mut usize,
        *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>,
    ) -> PairUsizeValueTypeAllocationNode
    + Copy,
    p3: impl Fn(
        *mut usize,
        *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>,
    ) -> PairUsizeValueTypeAllocationNode
    + Copy,
    __arg1: *mut usize,
    __arg2: *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>,
) -> PairUsizeValueTypeAllocationNode {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_wasm_code_unique_ptr(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const usize,
        *mut usize,
        *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
    ) -> PairUsizeValueTypeWasmCodeUniquePtr
    + Copy,
    p3: impl Fn(*mut usize, *mut unique_ptr<WasmCode, default_delete<WasmCode>>) -> PairUsizeValueTypeWasmCodeUniquePtr
    + Copy,
    __arg1: *mut usize,
    __arg2: *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
) -> PairUsizeValueTypeWasmCodeUniquePtr {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_usize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut usize, *mut usize) -> PairUsizeValueTypeUsize + Copy,
    p3: impl Fn(usize, usize) -> PairUsizeValueTypeUsize + Copy,
    __arg1: *mut usize,
    __arg2: *mut usize,
) -> PairUsizeValueTypeUsize {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_jit_allocation(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut usize, *mut JitAllocation) -> PairUsizeValueTypeJitAllocation + Copy,
    p3: impl Fn(*mut usize, *mut JitAllocation) -> PairUsizeValueTypeJitAllocation + Copy,
    __arg1: *mut usize,
    __arg2: *mut JitAllocation,
) -> PairUsizeValueTypeJitAllocation {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_jit_allocation_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *const usize, *mut JitAllocation) -> PairUsizeValueTypeJitAllocation + Copy,
    p3: impl Fn(*const usize, *mut JitAllocation) -> PairUsizeValueTypeJitAllocation + Copy,
    __arg1: *const usize,
    __arg2: *mut JitAllocation,
) -> PairUsizeValueTypeJitAllocation {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_float64_constant(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut usize, *mut *mut Float64Constant) -> PairUsizeValueTypeFloat64Constant + Copy,
    p3: impl Fn(*mut usize, *mut *mut Float64Constant) -> PairUsizeValueTypeFloat64Constant + Copy,
    __arg1: *mut usize,
    __arg2: *mut *mut Float64Constant,
) -> PairUsizeValueTypeFloat64Constant {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_heap_constant_usize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut usize, *mut *mut HeapConstant) -> PairUsizeValueTypeHeapConstant + Copy,
    p3: impl Fn(*mut usize, *mut *mut HeapConstant) -> PairUsizeValueTypeHeapConstant + Copy,
    __arg1: *mut usize,
    __arg2: *mut *mut HeapConstant,
) -> PairUsizeValueTypeHeapConstant {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_holey_float64_constant(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut usize, *mut *mut HoleyFloat64Constant) -> PairUsizeValueTypeHoleyFloat64Constant
    + Copy,
    p3: impl Fn(*mut usize, *mut *mut HoleyFloat64Constant) -> PairUsizeValueTypeHoleyFloat64Constant + Copy,
    __arg1: *mut usize,
    __arg2: *mut *mut HoleyFloat64Constant,
) -> PairUsizeValueTypeHoleyFloat64Constant {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_wasm_code_ptr(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut usize, *mut *mut WasmCode) -> PairUsizeValueTypeWasmCodePtr + Copy,
    p3: impl Fn(usize, *mut WasmCode) -> PairUsizeValueTypeWasmCodePtr + Copy,
    __arg1: *mut usize,
    __arg2: *mut *mut WasmCode,
) -> PairUsizeValueTypeWasmCodePtr {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_root_constant(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const RootIndex, *mut RootIndex, *mut *mut RootConstant) -> PairRootIndex + Copy,
    p3: impl Fn(*mut RootIndex, *mut *mut RootConstant) -> PairRootIndex + Copy,
    __arg1: *mut RootIndex,
    __arg2: *mut *mut RootConstant,
) -> PairRootIndex {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_function_sig(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureModuleTypeIndex,
    p3: impl Fn(*const FunctionSig, *mut ModuleTypeIndex) -> pair<__hash_iterator<*mut HashNodeModuleTypeIndex>, bool>
    + Copy,
    __arg1: *const FunctionSig,
    __arg2: *mut ModuleTypeIndex,
) -> pair<__hash_iterator<*mut HashNodeModuleTypeIndex>, bool> {
    HashTableEmplaceUniqueClosureModuleTypeIndex::call_function_sig(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_u32_smi(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const TaggedSmi, *mut TaggedSmi, *mut u32) -> PairSmiValueType + Copy,
    p3: impl Fn(*mut TaggedSmi, *mut u32) -> PairSmiValueType + Copy,
    __arg1: *mut TaggedSmi,
    __arg2: *mut u32,
) -> PairSmiValueType {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_migrate_moves_dummy(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const MoveKey, *mut MoveKey, *mut MigrateMovesDummy) -> PairMoveKeyMigrateMovesDummy + Copy,
    p3: impl Fn(*mut MoveKey, *mut MigrateMovesDummy) -> PairMoveKeyMigrateMovesDummy + Copy,
    __arg1: *mut MoveKey,
    __arg2: *mut MigrateMovesDummy,
) -> PairMoveKeyMigrateMovesDummy {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_i32_move_key(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const MoveKey, *mut MoveKey, *mut i32) -> PairMoveKeyUsize + Copy,
    p3: impl Fn(*mut MoveKey, *mut i32) -> PairMoveKeyUsize + Copy,
    __arg1: *mut MoveKey,
    __arg2: *mut i32,
) -> PairMoveKeyUsize {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_heap_constant_heap_object_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const HeapObjectRef, *mut HeapObjectRef, *mut *mut HeapConstant) -> PairHeapObjectRefHeapConstant
    + Copy,
    p3: impl Fn(*mut HeapObjectRef, *mut *mut HeapConstant) -> PairHeapObjectRefHeapConstant + Copy,
    __arg1: *mut HeapObjectRef,
    __arg2: *mut *mut HeapConstant,
) -> PairHeapObjectRefHeapConstant {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_trusted_constant(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const HeapObjectRef,
        *mut HeapObjectRef,
        *mut *mut TrustedConstant,
    ) -> PairHeapObjectRefTrustedConstant
    + Copy,
    p3: impl Fn(*mut HeapObjectRef, *mut *mut TrustedConstant) -> PairHeapObjectRefTrustedConstant + Copy,
    __arg1: *mut HeapObjectRef,
    __arg2: *mut *mut TrustedConstant,
) -> PairHeapObjectRefTrustedConstant {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_field_info_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut Node, *mut *mut Node, *mut CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo
    + Copy,
    p3: impl Fn(*mut *mut Node, *mut CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo + Copy,
    __arg1: *mut *mut Node,
    __arg2: *mut CsaLoadEliminationFieldInfo,
) -> PairNodeValueTypeFieldInfo {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_field_info(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Node,
        *const *mut Node,
        *const CsaLoadEliminationFieldInfo,
    ) -> PairNodeValueTypeFieldInfo
    + Copy,
    p3: impl Fn(*const *mut Node, *const CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo + Copy,
    __arg1: *const *mut Node,
    __arg2: *const CsaLoadEliminationFieldInfo,
) -> PairNodeValueTypeFieldInfo {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_node_persistent_map_ref_node(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Node,
        *mut *mut Node,
        *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeNode, bool>
    + Copy,
    p3: impl Fn(
        *mut *mut Node,
        *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeNode, bool>
    + Copy,
    __arg1: *mut *mut Node,
    __arg2: *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
) -> pair<TreeIteratorNodeNode, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_node_persistent_map_node(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Node,
        *const *mut Node,
        *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeNode, bool>
    + Copy,
    p3: impl Fn(
        *const *mut Node,
        *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeNode, bool>
    + Copy,
    __arg1: *const *mut Node,
    __arg2: *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
) -> pair<TreeIteratorNodeNode, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_field_or_element_value_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut Node, *mut *mut Node, *mut FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue
    + Copy,
    p3: impl Fn(*mut *mut Node, *mut FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue + Copy,
    __arg1: *mut *mut Node,
    __arg2: *mut FieldOrElementValue,
) -> PairNodeValueTypeFieldOrElementValue {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_field_or_element_value(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Node,
        *const *mut Node,
        *const FieldOrElementValue,
    ) -> PairNodeValueTypeFieldOrElementValue
    + Copy,
    p3: impl Fn(*const *mut Node, *const FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue + Copy,
    __arg1: *const *mut Node,
    __arg2: *const FieldOrElementValue,
) -> PairNodeValueTypeFieldOrElementValue {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_choose_one_of_two_predecessor_states_dummy(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut TopLevelLiveRange,
        *mut *mut TopLevelLiveRange,
        *mut ChooseOneOfTwoPredecessorStatesDummy,
    ) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy
    + Copy,
    p3: impl Fn(
        *mut *mut TopLevelLiveRange,
        *mut ChooseOneOfTwoPredecessorStatesDummy,
    ) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy
    + Copy,
    __arg1: *mut *mut TopLevelLiveRange,
    __arg2: *mut ChooseOneOfTwoPredecessorStatesDummy,
) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_i32_top_level_live_range(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut TopLevelLiveRange, *mut *mut TopLevelLiveRange, *mut i32) -> PairTopLevelLiveRangeI32
    + Copy,
    p3: impl Fn(*mut *mut TopLevelLiveRange, *mut i32) -> PairTopLevelLiveRangeI32 + Copy,
    __arg1: *mut *mut TopLevelLiveRange,
    __arg2: *mut i32,
) -> PairTopLevelLiveRangeI32 {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_i32_ref_top_level_live_range(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut TopLevelLiveRange, *const *mut TopLevelLiveRange, *mut i32) -> PairTopLevelLiveRangeI32
    + Copy,
    p3: impl Fn(*const *mut TopLevelLiveRange, *mut i32) -> PairTopLevelLiveRangeI32 + Copy,
    __arg1: *const *mut TopLevelLiveRange,
    __arg2: *mut i32,
) -> PairTopLevelLiveRangeI32 {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_allocated_operand(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut TopLevelLiveRange,
        *mut *mut TopLevelLiveRange,
        *mut *mut AllocatedOperand,
    ) -> PairTopLevelLiveRangeAllocatedOperand
    + Copy,
    p3: impl Fn(*mut *mut TopLevelLiveRange, *mut *mut AllocatedOperand) -> PairTopLevelLiveRangeAllocatedOperand + Copy,
    __arg1: *mut *mut TopLevelLiveRange,
    __arg2: *mut *mut AllocatedOperand,
) -> PairTopLevelLiveRangeAllocatedOperand {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_node(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const escape_analysis::Variable,
        *const escape_analysis::Variable,
        *const *mut Node,
    ) -> PairVariableValueType
    + Copy,
    p3: impl Fn(*const escape_analysis::Variable, *const *mut Node) -> PairVariableValueType + Copy,
    __arg1: *const escape_analysis::Variable,
    __arg2: *const *mut Node,
) -> PairVariableValueType {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_node_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const escape_analysis::Variable,
        *mut escape_analysis::Variable,
        *mut *mut Node,
    ) -> PairVariableValueType
    + Copy,
    p3: impl Fn(*mut escape_analysis::Variable, *mut *mut Node) -> PairVariableValueType + Copy,
    __arg1: *mut escape_analysis::Variable,
    __arg2: *mut *mut Node,
) -> PairVariableValueType {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_zone(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut InlinedAllocation,
        *mut *mut InlinedAllocation,
        *mut *mut Zone,
    ) -> pair<TreeIteratorInlinedAllocation, bool>
    + Copy,
    p3: impl Fn(*mut *mut InlinedAllocation, *mut *mut Zone) -> pair<TreeIteratorInlinedAllocation, bool> + Copy,
    __arg1: *mut *mut InlinedAllocation,
    __arg2: *mut *mut Zone,
) -> pair<TreeIteratorInlinedAllocation, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_node_use(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut ValueNode,
        *mut *mut ValueNode,
        *mut LiveRangeAndNextUseProcessorNodeUse,
    ) -> PairValueNodeValueTypeNodeUse
    + Copy,
    p3: impl Fn(*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse) -> PairValueNodeValueTypeNodeUse + Copy,
    __arg1: *mut *mut ValueNode,
    __arg2: *mut LiveRangeAndNextUseProcessorNodeUse,
) -> PairValueNodeValueTypeNodeUse {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_range(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut ValueNode, *const *mut ValueNode, *mut Range) -> PairValueNodeValueTypeRange + Copy,
    p3: impl Fn(*const *mut ValueNode, *mut Range) -> PairValueNodeValueTypeRange + Copy,
    __arg1: *const *mut ValueNode,
    __arg2: *mut Range,
) -> PairValueNodeValueTypeRange {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_native_module(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const NativeModuleCacheKey,
        *const NativeModuleCacheKey,
        *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
    ) -> PairNativeModuleCacheKeyValueType
    + Copy,
    p3: impl Fn(
        *const NativeModuleCacheKey,
        *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
    ) -> PairNativeModuleCacheKeyValueType
    + Copy,
    __arg1: *const NativeModuleCacheKey,
    __arg2: *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
) -> PairNativeModuleCacheKeyValueType {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_nullopt_t(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const NativeModuleCacheKey,
        *mut NativeModuleCacheKey,
        *const nullopt_t,
    ) -> PairNativeModuleCacheKeyValueType
    + Copy,
    p3: impl Fn(*mut NativeModuleCacheKey, *const nullopt_t) -> PairNativeModuleCacheKeyValueType + Copy,
    __arg1: *mut NativeModuleCacheKey,
    __arg2: *const nullopt_t,
) -> PairNativeModuleCacheKeyValueType {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_location(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const String16,
        *const String16,
        *mut unique_ptr<Location, default_delete<Location>>,
    ) -> PairString16ValueTypeLocation
    + Copy,
    p3: impl Fn(*const String16, *mut unique_ptr<Location, default_delete<Location>>) -> PairString16ValueTypeLocation
    + Copy,
    __arg1: *const String16,
    __arg2: *mut unique_ptr<Location, default_delete<Location>>,
) -> PairString16ValueTypeLocation {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_f64(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const f64,
        *const piecewise_construct_t,
        *mut tuple_1<*const f64>,
        *mut tuple_0,
    ) -> PairF64ValueType
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const f64>, *mut tuple_0) -> PairF64ValueType + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const f64>,
    __tuple2: *mut tuple_0,
) -> PairF64ValueType {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        piecewise_construct_t,
        *mut tuple_1<*const i32>,
        tuple_0,
    ) -> PairI32ValueTypeStackSegment
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeStackSegment + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: tuple_0,
) -> PairI32ValueTypeStackSegment {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeI32
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeI32 + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: *mut tuple_0,
) -> PairI32ValueTypeI32 {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_tuple_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_1_2<*mut i32>,
    ) -> PairI32ValueTypeI32
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_1_2<*mut i32>) -> PairI32ValueTypeI32
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: *mut tuple_1_2<*mut i32>,
) -> PairI32ValueTypeI32 {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1_2<*mut i32>, tuple_0) -> PairI32ValueTypeI32 + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut i32>, tuple_0) -> PairI32ValueTypeI32 + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut i32>,
    __tuple2: tuple_0,
) -> PairI32ValueTypeI32 {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeI32UnorderedSet
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeI32UnorderedSet
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: *mut tuple_0,
) -> PairI32ValueTypeI32UnorderedSet {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_move_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        tuple_0,
    ) -> pair<TreeIteratorScript, bool>
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut i32>, tuple_0) -> pair<TreeIteratorScript, bool> + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut i32>,
    __tuple2: tuple_0,
) -> pair<TreeIteratorScript, bool> {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_4(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeJumpInfo
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeJumpInfo + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: tuple_0,
) -> PairI32ValueTypeJumpInfo {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_5(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> pair<TreeIteratorI32ZoneMap, bool>
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> pair<TreeIteratorI32ZoneMap, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: *mut tuple_0,
) -> pair<TreeIteratorI32ZoneMap, bool> {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_6(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeBytecodeGraphBuilderEnvironment
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeBytecodeGraphBuilderEnvironment
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: *mut tuple_0,
) -> PairI32ValueTypeBytecodeGraphBuilderEnvironment {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_move_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeInductionVariable
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0) -> PairI32ValueTypeInductionVariable
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut i32>,
    __tuple2: *mut tuple_0,
) -> PairI32ValueTypeInductionVariable {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_7(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypePerContextData
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypePerContextData
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: *mut tuple_0,
) -> PairI32ValueTypePerContextData {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_8(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        piecewise_construct_t,
        *mut tuple_1<*const i32>,
        tuple_0,
    ) -> PairI32ValueTypeV8InspectorSessionImpl
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeV8InspectorSessionImpl + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: tuple_0,
) -> PairI32ValueTypeV8InspectorSessionImpl {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_i32_tuple(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureI32PairTuple,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const pair<i32, i8>>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeI32Pair>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const pair<i32, i8>>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeNodeI32Pair>, bool> {
    HashTableEmplaceUniqueClosureI32PairTuple::call_i32(
        &raw const __with_key,
        get_mut_tuple_ref_2(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_i32_move(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureI32PairMove,
    p3: impl Fn(
        piecewise_construct_t,
        tuple_1_2<*mut pair<i32, i32>>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32Pair>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut pair<i32, i32>>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeI32I32Pair>, bool> {
    HashTableEmplaceUniqueClosureI32PairMove::call_tuple_move(
        &raw const __with_key,
        get_mut_tuple_ref_3(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_pair_f64(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const pair<i32, String16>,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut pair<i32, String16>>,
        *mut tuple_1_2<*mut f64>,
    ) -> pair<TreeIteratorF64, bool>
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut pair<i32, String16>>,
        *mut tuple_1_2<*mut f64>,
    ) -> pair<TreeIteratorF64, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut pair<i32, String16>>,
    __tuple2: *mut tuple_1_2<*mut f64>,
) -> pair<TreeIteratorF64, bool> {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_pair_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const pair<i32, String16>,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut pair<i32, String16>>,
        *mut tuple_0,
    ) -> pair<TreeIteratorI32I32, bool>
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut pair<i32, String16>>,
        *mut tuple_0,
    ) -> pair<TreeIteratorI32I32, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut pair<i32, String16>>,
    __tuple2: *mut tuple_0,
) -> pair<TreeIteratorI32I32, bool> {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_isize(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureIsizePair,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const pair<isize, i8>>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeIsizePair>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const pair<isize, i8>>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeNodeIsizePair>, bool> {
    HashTableEmplaceUniqueClosureIsizePair::call_isize(
        &raw const __with_key,
        get_mut_tuple_ref_2(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_usize_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const pair<usize, usize>,
        piecewise_construct_t,
        *mut tuple_1<*const pair<usize, usize>>,
        tuple_0,
    ) -> pair<TreeIteratorU32, bool>
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const pair<usize, usize>>, tuple_0) -> pair<TreeIteratorU32, bool> + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const pair<usize, usize>>,
    __tuple2: tuple_0,
) -> pair<TreeIteratorU32, bool> {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_usize_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const pair<usize, usize>,
        piecewise_construct_t,
        *mut tuple_1_2<*mut pair<usize, usize>>,
        tuple_0,
    ) -> pair<TreeIteratorU32, bool>
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut pair<usize, usize>>, tuple_0) -> pair<TreeIteratorU32, bool> + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut pair<usize, usize>>,
    __tuple2: tuple_0,
) -> pair<TreeIteratorU32, bool> {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> pair<TreeIteratorUsizePairString, bool>
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> pair<TreeIteratorUsizePairString, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> pair<TreeIteratorUsizePairString, bool> {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCalendar
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeCalendar
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeCalendar {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeDateTimePatternGenerator
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeDateTimePatternGenerator
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeDateTimePatternGenerator {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_4(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeSimpleDateFormat
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeSimpleDateFormat
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeSimpleDateFormat {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_5(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeUsize
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeUsize + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeUsize {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_value_node(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureValueNodeTuple,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const TupleValueNode>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeValueNode>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const TupleValueNode>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeNodeValueNode>, bool> {
    HashTableEmplaceUniqueClosureValueNodeTuple::call_value_node(
        &raw const __with_key,
        get_mut_tuple_ref_2(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_u32_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeBool
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut u32>, *mut tuple_0) -> PairU32ValueTypeBool + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut u32>,
    __tuple2: *mut tuple_0,
) -> PairU32ValueTypeBool {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeString
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairU32ValueTypeString + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const u32>,
    __tuple2: *mut tuple_0,
) -> PairU32ValueTypeString {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeU32PairU8
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairU32ValueTypeU32PairU8 + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const u32>,
    __tuple2: *mut tuple_0,
) -> PairU32ValueTypeU32PairU8 {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeU32PairCallTargetVector
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeU32PairCallTargetVector
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const u32>,
    __tuple2: *mut tuple_0,
) -> PairU32ValueTypeU32PairCallTargetVector {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_u32_tuple_usize(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_1_2<*mut usize>,
    ) -> PairU32ValueTypeI8
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_1_2<*mut usize>) -> PairU32ValueTypeI8
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const u32>,
    __tuple2: *mut tuple_1_2<*mut usize>,
) -> PairU32ValueTypeI8 {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_4(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, piecewise_construct_t, *mut tuple_1<*const u32>, tuple_0) -> PairU32ValueTypeU32 + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const u32>, tuple_0) -> PairU32ValueTypeU32 + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const u32>,
    __tuple2: tuple_0,
) -> PairU32ValueTypeU32 {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_u32_move_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut u32>,
        *mut tuple_0,
    ) -> pair<TreeIteratorInliningTree, bool>
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut u32>,
        *mut tuple_0,
    ) -> pair<TreeIteratorInliningTree, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut u32>,
    __tuple2: *mut tuple_0,
) -> pair<TreeIteratorInliningTree, bool> {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_u32_move_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeNodeObservation
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut u32>, *mut tuple_0) -> PairU32ValueTypeNodeObservation
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut u32>,
    __tuple2: *mut tuple_0,
) -> PairU32ValueTypeNodeObservation {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_usize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, piecewise_construct_t, *mut tuple_1<*const usize>, tuple_0) -> PairUsizeValueTypeU32
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const usize>, tuple_0) -> PairUsizeValueTypeU32 + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const usize>,
    __tuple2: tuple_0,
) -> PairUsizeValueTypeU32 {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_isolate(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Isolate,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Isolate>,
        *mut tuple_0,
    ) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool>
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Isolate>,
        *mut tuple_0,
    ) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut Isolate>,
    __tuple2: *mut tuple_0,
) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_isolate_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Isolate,
        piecewise_construct_t,
        *mut tuple_1<*const *mut Isolate>,
        tuple_0,
    ) -> PairIsolateTreeIteratorWasmCompileControls
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const *mut Isolate>, tuple_0) -> PairIsolateTreeIteratorWasmCompileControls
    + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut Isolate>,
    __tuple2: tuple_0,
) -> PairIsolateTreeIteratorWasmCompileControls {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_label(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Label,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Label>,
        *mut tuple_0,
    ) -> PairLabelValueType
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut Label>, *mut tuple_0) -> PairLabelValueType + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut Label>,
    __tuple2: *mut tuple_0,
) -> PairLabelValueType {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_smi(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const TaggedSmi,
        *const piecewise_construct_t,
        *mut tuple_1<*const TaggedSmi>,
        *mut tuple_0,
    ) -> PairSmiValueType
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const TaggedSmi>, *mut tuple_0) -> PairSmiValueType + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const TaggedSmi>,
    __tuple2: *mut tuple_0,
) -> PairSmiValueType {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_basic_block(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut schedule::BasicBlock,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut schedule::BasicBlock>,
        *mut tuple_0,
    ) -> PairBasicBlockValueType
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut schedule::BasicBlock>,
        *mut tuple_0,
    ) -> PairBasicBlockValueType
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut schedule::BasicBlock>,
    __tuple2: *mut tuple_0,
) -> PairBasicBlockValueType {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_code_assembler_variable_impl(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut CodeAssemblerVariableImpl,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut CodeAssemblerVariableImpl>,
        *mut tuple_0,
    ) -> PairCodeAssemblerVariableImplValueTypeVector
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut CodeAssemblerVariableImpl>,
        *mut tuple_0,
    ) -> PairCodeAssemblerVariableImplValueTypeVector
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut CodeAssemblerVariableImpl>,
    __tuple2: *mut tuple_0,
) -> PairCodeAssemblerVariableImplValueTypeVector {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_code_assembler_variable_impl_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut CodeAssemblerVariableImpl,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut CodeAssemblerVariableImpl>,
        *mut tuple_0,
    ) -> PairCodeAssemblerVariableImplValueType
    + Copy,
    p3: impl Fn(
        piecewise_construct_t,
        tuple_1<*const *mut CodeAssemblerVariableImpl>,
        tuple_0,
    ) -> PairCodeAssemblerVariableImplValueType
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut CodeAssemblerVariableImpl>,
    __tuple2: *mut tuple_0,
) -> PairCodeAssemblerVariableImplValueType {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_instruction_operand(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const InstructionOperand,
        *const piecewise_construct_t,
        *mut tuple_1<*const InstructionOperand>,
        *mut tuple_0,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const InstructionOperand>,
        *mut tuple_0,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const InstructionOperand>,
    __tuple2: *mut tuple_0,
) -> PairInstructionOperandValueTypeAssessment {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_node(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Node,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Node>,
        *mut tuple_0,
    ) -> pair<TreeIteratorMapRefZoneCompactSet, bool>
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Node>,
        *mut tuple_0,
    ) -> pair<TreeIteratorMapRefZoneCompactSet, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut Node>,
    __tuple2: *mut tuple_0,
) -> pair<TreeIteratorMapRefZoneCompactSet, bool> {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_node_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Node,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Node>,
        *mut tuple_0,
    ) -> PairNodeValueTypeFieldInfo_2
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut Node>, *mut tuple_0) -> PairNodeValueTypeFieldInfo_2
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut Node>,
    __tuple2: *mut tuple_0,
) -> PairNodeValueTypeFieldInfo_2 {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_rpo_number_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const RpoNumber,
        *const piecewise_construct_t,
        *mut tuple_1<*const RpoNumber>,
        *mut tuple_0,
    ) -> PairRpoNumberValueTypeBlockAssessments
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const RpoNumber>,
        *mut tuple_0,
    ) -> PairRpoNumberValueTypeBlockAssessments
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const RpoNumber>,
    __tuple2: *mut tuple_0,
) -> PairRpoNumberValueTypeBlockAssessments {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_rpo_number_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const RpoNumber,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut RpoNumber>,
        *mut tuple_0,
    ) -> PairRpoNumberValueTypeBlockAssessments
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut RpoNumber>,
        *mut tuple_0,
    ) -> PairRpoNumberValueTypeBlockAssessments
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut RpoNumber>,
    __tuple2: *mut tuple_0,
) -> PairRpoNumberValueTypeBlockAssessments {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_rpo_number_tuple_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const RpoNumber,
        *const piecewise_construct_t,
        *mut tuple_1<*const RpoNumber>,
        *mut tuple_0,
    ) -> PairRpoNumberValueTypeDelayedAssessments
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const RpoNumber>,
        *mut tuple_0,
    ) -> PairRpoNumberValueTypeDelayedAssessments
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const RpoNumber>,
    __tuple2: *mut tuple_0,
) -> PairRpoNumberValueTypeDelayedAssessments {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_top_level_live_range(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut TopLevelLiveRange,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut TopLevelLiveRange>,
        *mut tuple_1_2<*mut i32>,
    ) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut TopLevelLiveRange>,
        *mut tuple_1_2<*mut i32>,
    ) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut TopLevelLiveRange>,
    __tuple2: *mut tuple_1_2<*mut i32>,
) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_op_index(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const OpIndex,
        *const piecewise_construct_t,
        *mut tuple_1<*const OpIndex>,
        *mut tuple_0,
    ) -> PairOpIndexValueTypeUsize
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const OpIndex>, *mut tuple_0) -> PairOpIndexValueTypeUsize
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const OpIndex>,
    __tuple2: *mut tuple_0,
) -> PairOpIndexValueTypeUsize {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_op_index_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const OpIndex,
        *const piecewise_construct_t,
        *mut tuple_1<*const OpIndex>,
        *mut tuple_0,
    ) -> PairOpIndexValueTypeOpIndexMap
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const OpIndex>, *mut tuple_0) -> PairOpIndexValueTypeOpIndexMap
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const OpIndex>,
    __tuple2: *mut tuple_0,
) -> PairOpIndexValueTypeOpIndexMap {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_op_index_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const OpIndex,
        piecewise_construct_t,
        *mut tuple_1<*const OpIndex>,
        tuple_0,
    ) -> PairOpIndexValueTypeOpIndex
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const OpIndex>, tuple_0) -> PairOpIndexValueTypeOpIndex + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const OpIndex>,
    __tuple2: tuple_0,
) -> PairOpIndexValueTypeOpIndex {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_inlined_allocation(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut InlinedAllocation,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut InlinedAllocation>,
        *mut tuple_1_2<*mut *mut Zone>,
    ) -> pair<TreeIteratorInlinedAllocation, bool>
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut InlinedAllocation>,
        *mut tuple_1_2<*mut *mut Zone>,
    ) -> pair<TreeIteratorInlinedAllocation, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut InlinedAllocation>,
    __tuple2: *mut tuple_1_2<*mut *mut Zone>,
) -> pair<TreeIteratorInlinedAllocation, bool> {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_stack_entry_wrapper_cache_key(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const StackEntryWrapperCacheKey>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const StackEntryWrapperCacheKey>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>, bool> {
    HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey::call_stack_entry_wrapper_cache_key(
        &raw const __with_key,
        get_mut_tuple_ref_2(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string16(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const String16,
        *const piecewise_construct_t,
        *mut tuple_1<*const String16>,
        *mut tuple_0,
    ) -> PairString16ValueTypeDisassemblyCollectorImpl
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const String16>,
        *mut tuple_0,
    ) -> PairString16ValueTypeDisassemblyCollectorImpl
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const String16>,
    __tuple2: *mut tuple_0,
) -> PairString16ValueTypeDisassemblyCollectorImpl {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string16_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const String16,
        *const piecewise_construct_t,
        *mut tuple_1<*const String16>,
        *mut tuple_0,
    ) -> PairString16ValueTypeBreakpointInfo
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const String16>,
        *mut tuple_0,
    ) -> PairString16ValueTypeBreakpointInfo
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const String16>,
    __tuple2: *mut tuple_0,
) -> PairString16ValueTypeBreakpointInfo {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_string_const(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeMeasureUnit
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeMeasureUnit
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeMeasureUnit {
    __try_key_extraction_impl_string(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_compilation_dependency(
    __with_key: HashTableEmplaceUniqueClosureCompilationDependency,
    __without_key: impl Fn(*const *const CompilationDependency) -> PairCompilationDependencyHashIterator + Copy,
    __args: *const *const CompilationDependency,
) -> PairCompilationDependencyHashIterator {
    __try_key_extraction_impl_closure_compilation_dependency(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_operation(
    __with_key: HashTableEmplaceUniqueClosureOperation,
    __without_key: impl Fn(*mut *const Operation) -> PairOperationHashIterator + Copy,
    __args: *mut *const Operation,
) -> PairOperationHashIterator {
    __try_key_extraction_impl_closure_operation(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32(
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId,
    __without_key: impl Fn(*mut pair<i32, V8DebuggerId>) -> pair<__hash_iterator<*mut HashNodeV8DebuggerId>, bool> + Copy,
    __args: *mut pair<i32, V8DebuggerId>,
) -> pair<__hash_iterator<*mut HashNodeV8DebuggerId>, bool> {
    __try_key_extraction_impl_closure_i32(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_pair_tuple(
    __with_key: HashTableEmplaceUniqueClosureI32PairTuple,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const pair<i32, i8>>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeI32Pair>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const pair<i32, i8>>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeNodeI32Pair>, bool> {
    __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_i32_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_pair_move(
    __with_key: HashTableEmplaceUniqueClosureI32PairMove,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1_2<*mut pair<i32, i32>>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32Pair>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut pair<i32, i32>>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeI32I32Pair>, bool> {
    __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_i32_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_isize(
    __with_key: HashTableEmplaceUniqueClosureIsizePair,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const pair<isize, i8>>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeIsizePair>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const pair<isize, i8>>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeNodeIsizePair>, bool> {
    __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_isize(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_wasm_wrapper_handle(
    __with_key: HashTableEmplaceUniqueClosureWasmWrapperHandleWasmWrapperHandle,
    __without_key: impl Fn(*mut shared_ptr<WasmWrapperHandle>) -> pair<HashIteratorWasmWrapperHandle, bool> + Copy,
    __args: *mut shared_ptr<WasmWrapperHandle>,
) -> pair<HashIteratorWasmWrapperHandle, bool> {
    __try_key_extraction_impl_closure_wasm_wrapper_handle(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_string_emplace_unique_closure(
    __with_key: HashTableEmplaceUniqueClosureStringBasicString,
    __without_key: impl Fn(*const string) -> PairStringHashNodeHashIterator + Copy,
    __args: *const string,
) -> PairStringHashNodeHashIterator {
    __try_key_extraction_impl_closure_string(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_string(
    __with_key: impl Fn(*const string, *mut pair<string, string>) -> PairStringValueTypeStringBasicString + Copy,
    __without_key: impl Fn(*mut pair<string, string>) -> PairStringValueTypeStringBasicString + Copy,
    __args: *mut pair<string, string>,
) -> PairStringValueTypeStringBasicString {
    __try_key_extraction_impl_string_4(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_value_node(
    __with_key: HashTableEmplaceUniqueClosureValueNodeTuple,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const TupleValueNode>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeNodeValueNode>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const TupleValueNode>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeNodeValueNode>, bool> {
    __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_value_node(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_code_entry(
    __with_key: HashTableEmplaceUniqueClosureCodeEntry,
    __without_key: impl Fn(*mut CodeEntry) -> PairCodeEntryHashIterator + Copy,
    __args: *const *mut CodeEntry,
) -> PairCodeEntryHashIterator {
    __try_key_extraction_impl_closure_code_entry(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_module(
    __with_key: HashTableEmplaceUniqueClosureModule,
    __without_key: impl Fn(*mut Handle<Module>) -> pair<HashIteratorModule, bool> + Copy,
    __args: *mut Handle<Module>,
) -> pair<HashIteratorModule, bool> {
    __try_key_extraction_impl_closure_module(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_function_sig(
    __with_key: HashTableEmplaceUniqueClosureModuleTypeIndex,
    __without_key: impl Fn(
        *const FunctionSig,
        *mut ModuleTypeIndex,
    ) -> pair<__hash_iterator<*mut HashNodeModuleTypeIndex>, bool>
    + Copy,
    __args: *const FunctionSig,
    __args_2: *mut ModuleTypeIndex,
) -> pair<__hash_iterator<*mut HashNodeModuleTypeIndex>, bool> {
    __try_key_extraction_impl_with_arg2_function_sig(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_heap_object(
    __with_key: HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject,
    __without_key: impl Fn(TaggedHeapObject) -> PairHeapObjectHashIterator + Copy,
    __args: *const TaggedHeapObject,
) -> PairHeapObjectHashIterator {
    __try_key_extraction_impl_closure_heap_object(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_heap_object_2(
    __with_key: HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe,
    __without_key: impl Fn(TaggedHeapObject) -> PairHeapObjectHashIterator + Copy,
    __args: *const TaggedHeapObject,
) -> PairHeapObjectHashIterator {
    __try_key_extraction_impl_closure_heap_object_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_heap_object_ref(
    __with_key: HashTableEmplaceUniqueClosureHeapObjectTaggedRef,
    __without_key: impl Fn(TaggedHeapObject) -> PairHeapObjectHashIterator + Copy,
    __args: *mut TaggedHeapObject,
) -> PairHeapObjectHashIterator {
    __try_key_extraction_impl_closure_heap_object_ref(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_source_text_module(
    __with_key: HashTableEmplaceUniqueClosureSourceTextModule,
    __without_key: impl Fn(*const Tagged<SourceTextModule>) -> pair<HashIteratorSourceTextModule, bool> + Copy,
    __args: *const Tagged<SourceTextModule>,
) -> pair<HashIteratorSourceTextModule, bool> {
    __try_key_extraction_impl_closure_source_text_module(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_property_access_target(
    __with_key: HashTableEmplaceUniqueClosurePropertyAccessTarget,
    __without_key: impl Fn(
        *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
    ) -> pair<__hash_iterator<*mut HashNodePropertyAccessInfo>, bool>
    + Copy,
    __args: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
) -> pair<__hash_iterator<*mut HashNodePropertyAccessInfo>, bool> {
    __try_key_extraction_impl_closure_property_access_target(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_stack_entry_wrapper_cache_key(
    __with_key: HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const StackEntryWrapperCacheKey>,
        *mut tuple_0,
    )
        -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const StackEntryWrapperCacheKey>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>, bool> {
    __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_stack_entry_wrapper_cache_key(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string16(
    __with_key: HashTableEmplaceUniqueClosureString16,
    __without_key: impl Fn(*const String16) -> PairString16HashNodeHashIterator + Copy,
    __args: *const String16,
) -> PairString16HashNodeHashIterator {
    __try_key_extraction_impl_closure_string16(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/utility.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
