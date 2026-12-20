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
use crate::include::v8_local_handle::{Local, LocalVector};
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::lib::{compare, memory};
use crate::lib::compare::{
    Closure, CmpUnspecifiedParam, SYNTH_THREE_WAY_STATIC, cmp_2, eq_strong_ordering_2, gt_strong_ordering_2,
    lt_strong_ordering_2, partial_ordering, strong_ordering, weak_ordering,
};
use crate::lib::functional::{LessVoid, less};
use crate::lib::hash_table::{
    HashNodeAbstractCode, HashNodeContext, HashNodeNativeContextTagInfo, HashNodeU32U32, HashNodeUsizeI32,
    HashNodeUsizePtr, HashTableEmplaceUniqueClosureAbstractCode, HashTableEmplaceUniqueClosureBuiltin,
    HashTableEmplaceUniqueClosureBuiltinRef, HashTableEmplaceUniqueClosureDebugSideTable,
    HashTableEmplaceUniqueClosureI32TupleI32UnorderedMap, HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype,
    HashTableEmplaceUniqueClosureNativeModuleHashValueType, HashTableEmplaceUniqueClosureU32I32,
    HashTableEmplaceUniqueClosureU32MoveU32, HashTableEmplaceUniqueClosureU32Vector,
    HashTableEmplaceUniqueClosureUsizeHashValueTypeI8, HashTableEmplaceUniqueClosureUsizeI32,
    HashTableEmplaceUniqueClosureUsizePtr, HashTableEmplaceUniqueClosureUsizeRefTuple,
    HashTableEmplaceUniqueClosureUsizeTupleI8, HashTableEmplaceUniqueClosureWasmCodeTuple, __hash_iterator,
};
use crate::lib::map::MapV8InspectorSessionImpl;
use crate::lib::memory::{SandboxChars, allocator, default_delete, shared_ptr, unique_ptr, weak_ptr};
use crate::lib::optional::{OptionalMoveBaseNativeModule, nullopt_t, optional, optional_2};
use crate::lib::span::span;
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
    get_mut_3_tuple_2, get_mut_tuple_ref_2, get_mut_tuple_ref_3, tuple, tuple_0, tuple_1, tuple_1_2, tuple_2,
};
use crate::lib::unordered_map::{CallProbabilities, UnorderedMapBuiltin, UnorderedMapI32String};
use crate::lib::utility::{
    DefaultThreeWayComparatorSlotKind, PairAddressRegion, PairAstModuleRequestTreeIterator,
    PairAstRawStringTreeIterator, PairAstRawStringTreeIterator_2, PairBackingStore, PairBasicBlockTreeIterator,
    PairBasicBlockValueType, PairBlockTreeIterator, PairCodeAssemblerVariableImplTreeIterator,
    PairCodeAssemblerVariableImplValueType, PairCodeAssemblerVariableImplValueTypeVector,
    PairDefaultForegroundTaskRunnerNestability, PairElementsKindTreeIterator, PairF64ValueType, PairFn_2,
    PairHeapObjectHeaderTreeIterator, PairHeapObjectRefHeapConstant, PairHeapObjectRefTrustedConstant,
    PairI32ConstI32UnorderedMap, PairI32ConstV8ConsoleMessageStorage, PairI32HashNodeHashIterator,
    PairI32HashValueType, PairI32TreeIterator, PairI32ValueTypeBasicBlock,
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
    PairNativeModuleHashIteratorHashValueType, PairNativeModulePtr, PairNodeValueTypeFieldInfo,
    PairNodeValueTypeFieldInfo_2, PairNodeValueTypeFieldOrElementValue, PairNodeValueTypeNodeVector,
    PairOpIndexValueTypeOpIndex, PairOpIndexValueTypeOpIndexMap, PairOpIndexValueTypeUsize,
    PairPropertyKeyTreeIterator, PairRootIndex, PairRpoNumberTreeIterator, PairRpoNumberValueTypeBlockAssessments,
    PairRpoNumberValueTypeDelayedAssessments, PairSlotKindConst, PairSlotKindValueType, PairSmiValueType,
    PairStrValueType, PairString16, PairString16TreeIterator, PairString16ValueTypeBreakpointInfo,
    PairString16ValueTypeDisassemblyCollectorImpl, PairString16ValueTypeLocation, PairStringBasicStringCalendar,
    PairStringBasicStringDateTimePatternGenerator, PairStringBasicStringSimpleDateFormat, PairStringTreeIterator,
    PairStringValueTypeCalendar, PairStringValueTypeDateTimePatternGenerator, PairStringValueTypeMeasureUnit,
    PairStringValueTypeOrderedStats, PairStringValueTypePhaseStats, PairStringValueTypeSimpleDateFormat,
    PairStringValueTypeStringBasicString, PairStringValueTypeUsize, PairTopLevelLiveRangeAllocatedOperand,
    PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy,
    PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote, PairTopLevelLiveRangeI32, PairU32ConstU32,
    PairU32HashNodeHashIterator, PairU32HashValueType, PairU32ValueTypeBool, PairU32ValueTypeCompilationPriority,
    PairU32ValueTypeI32, PairU32ValueTypeI8, PairU32ValueTypeMovableLabel, PairU32ValueTypeNameMap,
    PairU32ValueTypeNodeObservation, PairU32ValueTypeString, PairU32ValueTypeU32,
    PairU32ValueTypeU32PairCallTargetVector, PairU32ValueTypeU32PairU8, PairU32ValueTypeUint32Constant,
    PairU32ValueTypeWireBytesRef, PairU8SpanDomainDispatcher, PairU8ValueType, PairUsizeConstI8,
    PairUsizeHashValueType, PairUsizeTreeIterator, PairUsizeValueTypeAllocationNode, PairUsizeValueTypeFloat64Constant,
    PairUsizeValueTypeHeapConstant, PairUsizeValueTypeHoleyFloat64Constant, PairUsizeValueTypeJitAllocation,
    PairUsizeValueTypeRangeStack, PairUsizeValueTypeU32, PairUsizeValueTypeUsize, PairUsizeValueTypeWasmCodePointer,
    PairUsizeValueTypeWasmCodePtr, PairUsizeValueTypeWasmCodeUniquePtr, PairValueNodeTreeIterator,
    PairValueNodeTupleTreeIterator, PairValueNodeValueTypeBoundsCheckInfo, PairValueNodeValueTypeNodeUse,
    PairValueNodeValueTypeRange, PairVariablePtrTreeIterator, PairVariableValueType, PairVoidPtr, PairVoidTreeIterator,
    PairVoidValueTypeHeadAndTail, PairWasmCode, PairWasmCodeHashValueType, PairWasmCodeVector,
    PairWeakCallbackItemTreeIterator, PairZone, PairZoneObject, __default_three_way_comparator,
    __default_three_way_comparator_2, __integer_sequence, __integer_sequence_0, __integer_sequence_2,
    __lazy_compare_result, __priority_tag_0, __priority_tag_1, in_place_index_t, pair, piecewise_construct_t, swap_mut,
};
use crate::lib::vector::vector;
use crate::src::ast::{ast, variables};
use crate::src::ast::ast::{
    BinaryOperation, Call, CaseClause, Conditional, ConditionalChain, Expression, FunctionLiteral, IfStatement,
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
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::JumpInfo;
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::tnode::TNode;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::code_memory_access::{JitAllocation, JitPageReference};
use crate::src::common::globals::WasmCodePointer;
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::{machine_operator, schedule};
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand, ParallelMove, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::ArchInstResource;
use crate::src::compiler::backend::move_optimizer::{MigrateMovesDummy, MoveKey};
use crate::src::compiler::backend::register_allocator::{
    ChooseOneOfTwoPredecessorStatesDummy, ComputeStateFromManyPredecessorsVote, DelayedInsertionMapCompare, LiveRange,
    PhiMapValue, TopLevelLiveRange, TopLevelLiveRangeComparator, UnhandledLiveRangeOrdering, UsePosition,
};
use crate::src::compiler::backend::register_allocator_verifier::{
    Assessment, FinalAssessment, OperandAsKeyLess, PendingAssessment,
};
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::code_assembler::{CodeAssemblerVariableImpl, ImplComparator};
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::js_inlining_heuristic::{CandidateCompare, JSInliningHeuristicCandidate};
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_origin_table::NodeOrigin;
use crate::src::compiler::persistent_map::PersistentMap;
use crate::src::compiler::simplified_operator::FieldAccess;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::OperationStateLiveness;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, Simd128, V};
use crate::src::compiler::turboshaft::loop_finder::BlockCmp;
use crate::src::compiler::turboshaft::operations::StoreOp;
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable, SparseOpIndexSideTable};
use crate::src::compiler::turboshaft::types::{Float64Type, Type, Word32Type};
use crate::src::compiler::turboshaft::wasm_revec_reducer::{StoreInfoCompare, StoreLoadInfo};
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
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSetStruct;
use crate::src::heap::list::List;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::injected_script::ProtocolPromiseHandler;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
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
use crate::src::objects::module::{InState_2, Module, ModuleStatus};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::Representation;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::{AsyncEvaluationOrdinalCompare, SourceTextModule, UnorderedStringSet};
use crate::src::objects::string::{ConsString, InternalizedString, String};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedSmi, TaggedUnion};
use crate::src::objects::union::JSPrototype;
use crate::src::parsing::scanner::ScannerLocation;
use crate::src::profiler::allocation_tracker::{AllocationTracker, AllocationTrackerScriptData, RangeStack};
use crate::src::profiler::heap_snapshot_generator::NativeContextTagInfo;
use crate::src::profiler::sampling_heap_profiler::AllocationNode;
use crate::src::regexp::regexp_ast::{CharacterClassStringLess, Tree};
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::value_type::{HeapType, IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeKind};
use crate::src::wasm::wasm_debug::{CachedDebuggingCode, DebugSideTable};
use crate::src::wasm::wasm_engine::NativeModuleCacheKey;
use crate::src::wasm::wasm_module::{
    CallSiteFeedback, CompilationPriority, NameMap, WasmModuleSignatureStorage, WireBytesRef,
};
use crate::src::zone::zone_compact_set;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{NodeVector, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetI32Allocator;
use crate::third_party::abseil_cpp::absl::container::internal::btree::{ConstBtreeIterator, btree_iterator_2};
use crate::third_party::inspector_protocol::crdtp::dispatch::DomainDispatcher;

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
        let res = cmp::<SlotKind, i32, *const rt::c_void, strong_ordering>(__lhs, __rhs);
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

impl __lazy_compare_result<TopLevelLiveRangeComparator, *mut TopLevelLiveRange> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<OldToNewRememberedSetStruct, WeakCallbackItem> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<less<i32>, Builtin> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_builtin(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_builtin(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<less<OpIndex>, OpIndex> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<less<NativeModuleCacheKey>, NativeModuleCacheKey> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_2((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_2((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, ElementsKind> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_elements_kind(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_elements_kind(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, Tagged<AccessorPair>> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_accessor_pair(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_accessor_pair(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, TaggedSmi> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_smi(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_smi(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, HeapObjectRef> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_heap_object_ref(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_heap_object_ref(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, MapRef> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_map_ref(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_map_ref(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, RpoNumber> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_rpo_number(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_rpo_number(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, Variable> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_variable(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_variable(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, OpIndex> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_op_index(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_op_index(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, PropertyKey> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_property_key(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_property_key(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<StartAddressLess, AddressRegion> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<AsyncEvaluationOrdinalCompare, Handle<SourceTextModule>> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(
            DirectHandle::<SourceTextModule>::from_handle(*(*this).__lhs),
            DirectHandle::<SourceTextModule>::from_handle(*(*this).__rhs),
        );
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(
            DirectHandle::<SourceTextModule>::from_handle(*(*this).__rhs),
            DirectHandle::<SourceTextModule>::from_handle(*(*this).__lhs),
        );
        result
    }
}

impl __lazy_compare_result<ImplComparator, *mut CodeAssemblerVariableImpl> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = ImplComparator::call((*this).__comp, *(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = ImplComparator::call((*this).__comp, *(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<DelayedInsertionMapCompare, pair<*mut ParallelMove, InstructionOperand>> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<CandidateCompare, JSInliningHeuristicCandidate> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = CandidateCompare::call((*this).__comp, (*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = CandidateCompare::call((*this).__comp, (*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<UnhandledLiveRangeOrdering, *mut LiveRange> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<OperandAsKeyLess, InstructionOperand> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<BlockCmp, *const Block> {
    #[inline]
    pub unsafe fn __less_block_cmp(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_block_cmp(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<StoreInfoCompare, StoreLoadInfo<StoreOp>> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<CharacterClassStringLess, ConstVector<u32>> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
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
        (*this).first = string::new_copy(get_mut_tuple_ref_2::<string>(__first_args));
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
        FlatHashSetI32Allocator::destroy::<4, 4>(&raw mut (*this).second);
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
        Global::<Context>::construct_move(&raw mut (*this).first, &raw mut (*other).first);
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
    pub unsafe fn new_usize() -> Self { Self { first: 0, second: std::ptr::null::<i8>() } }
}

impl pair<usize, u32> {
    #[inline]
    pub unsafe fn new_usize() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn with_u1_i32_usize(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as usize, second: __u2 as u32 } }
}

impl PairFn_2 {
    #[inline]
    pub unsafe fn new_fn() -> Self { Self { first: None, second: std::ptr::null_mut::<rt::c_void>() } }
}

impl pair<TimeDelta, usize> {
    #[inline]
    pub unsafe fn new_time_delta() -> Self { Self { first: TimeDelta::new(), second: 0 } }
}

impl pair<*mut Call, *mut Scope> {
    #[inline]
    pub unsafe fn new_call() -> Self {
        Self { first: std::ptr::null_mut::<Call>(), second: std::ptr::null_mut::<Scope>() }
    }
}

impl pair<*mut VariableProxy, i32> {
    #[inline]
    pub unsafe fn new_variable_proxy() -> Self { Self { first: std::ptr::null_mut::<VariableProxy>(), second: 0 } }
}

impl pair<WasmModuleSignatureStorage, *const FunctionSig> {
    #[inline]
    pub unsafe fn new_wasm_module_signature_storage() -> Self {
        Self { first: WasmModuleSignatureStorage::new(), second: std::ptr::null::<FunctionSig>() }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void> {
    #[inline]
    pub unsafe fn new_fn_2() -> Self { Self { first: None, second: std::ptr::null_mut::<rt::c_void>() } }
}

impl pair<string, string> {
    #[inline]
    pub unsafe fn with_t1_string_basic_string(__t1: *const string, __t2: *const string) -> Self {
        Self { first: string::new_copy(__t1), second: string::new_copy(__t2) }
    }

    #[inline]
    pub unsafe fn with_u1_string_ref_str(__u1: *mut string, __u2: *mut *const i8) -> Self {
        Self { first: string::new_copy(__u1), second: string::with_s(*__u2, rt::zeroed!(allocator<i8>)) }
    }

    #[inline]
    pub unsafe fn with_u1_str_ref(__u1: *const i8, __u2: *mut *const i8) -> Self {
        Self {
            first: string::with_s(__u1, rt::zeroed!(allocator<i8>)),
            second: string::with_s(*__u2, rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn from_pair(__p: *mut pair<*const i8, *const i8>) -> Self {
        Self {
            first: string::with_s((*__p).first, rt::zeroed!(allocator<i8>)),
            second: string::with_s((*__p).second, rt::zeroed!(allocator<i8>)),
        }
    }
}

impl pair<*const i8, i32> {
    #[inline]
    pub unsafe fn with_u1_mutrtcvoid_i32(__u1: *mut *mut rt::c_void, __u2: i32) -> Self {
        Self { first: std::ptr::null::<i8>(), second: __u2 }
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
        Self { first: __u1 as u32, second: vector::<u32, allocator<u32>>::new_move(__u2) }
    }
}

impl pair<Handle<Module>, *mut UnorderedStringSet> {
    #[inline]
    pub unsafe fn with_u1_source_text_module(
        __u1: HandlePreLinkingSourceTextModule,
        __u2: *mut *mut rt::c_void,
    ) -> Self {
        Self {
            first: Handle::<Module>::from_handle::<
                InState_2<
                    SourceTextModule,
                    { ModuleStatus::PreLinking as i32 },
                    { ModuleStatus::Linking as i32 },
                    { ModuleStatus::Linked as i32 },
                >,
            >(__u1),
            second: std::ptr::null_mut::<UnorderedStringSet>(),
        }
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
        Self {
            first: NativeModuleCacheKey::new_copy(__u1),
            second: optional_2::<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>::from_nullopt_t(*__u2),
        }
    }
}

impl pair<*const WasmCode, UniqueArray<u8>> {
    #[inline]
    pub unsafe fn construct_with_u1_wasm_code(this: *mut Self, __u1: *const WasmCode, __u2: *mut UniqueArray<u8>) {
        (*this).first = __u1;
        <UniqueArray<u8>>::construct(&raw mut (*this).second, __u2);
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
        Self {
            first: unique_ptr::<BackingStore, default_delete<BackingStore>>::from_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >()),
            second: optional::<MessageTemplate>::from_v_2(__u2),
        }
    }

    #[inline]
    pub unsafe fn with_u1_mutrtcvoid_message_template_move(__u1: *mut *mut rt::c_void, __u2: MessageTemplate) -> Self {
        Self {
            first: unique_ptr::<BackingStore, default_delete<BackingStore>>::from_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >()),
            second: optional::<MessageTemplate>::from_v(__u2),
        }
    }

    #[inline]
    pub unsafe fn with_u1_backing_store(
        __u1: *mut unique_ptr<BackingStore, default_delete<BackingStore>>,
        __u2: *const nullopt_t,
    ) -> Self {
        Self {
            first: unique_ptr::<BackingStore, default_delete<BackingStore>>::new_move(__u1),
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
        Self { first: DirectHandle::<String>::from_handle_internalized_string(__u1), second: __u2 }
    }
}

impl pair<Tagged<String>, i32> {
    #[inline]
    pub unsafe fn with_u1_cons_string(__u1: *mut ConsString, __u2: i32) -> Self {
        Self { first: <Tagged<String>>::from_ptr(__u1 as *const String), second: __u2 }
    }
}

impl pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    #[inline]
    pub unsafe fn with_u1_block(__u1: *mut ast::Block, __u2: *mut BlockSourceRanges) -> Self {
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
        Self { first: __p.first, second: Handle::<Object>::from_handle::<Cell>(__p.second) }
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
        Self { first: MaybeDirectHandle::<JSFunction>::from_handle::<JSFunction>(__p.first), second: __p.second }
    }
}

impl PairString16 {
    #[inline]
    pub unsafe fn construct_from_pair(this: *mut Self, __p: *mut pair<*const i8, *mut rt::c_void>) {
        String16::construct_from_str(&raw mut (*this).first, (*__p).first);
        (*this).second =
            unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::from_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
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
        (*this).first = *get_mut_tuple_ref_3::<i32>(__first_args);
        AllocationTrackerScriptData::construct(
            &raw mut (*this).second,
            *get_mut_0_tuple_3::<
                *mut Tagged<Script>,
                *mut *mut isolate::Isolate,
                *mut *mut AllocationTracker,
                *const DisallowGarbageCollection,
            >(__second_args),
            *get_mut_1_tuple_3::<
                *mut Tagged<Script>,
                *mut *mut isolate::Isolate,
                *mut *mut AllocationTracker,
                *const DisallowGarbageCollection,
            >(__second_args),
            *get_mut_2_tuple_2::<
                *mut Tagged<Script>,
                *mut *mut isolate::Isolate,
                *mut *mut AllocationTracker,
                *const DisallowGarbageCollection,
            >(__second_args),
            get_mut_3_tuple_2::<
                *mut Tagged<Script>,
                *mut *mut isolate::Isolate,
                *mut *mut AllocationTracker,
                *const DisallowGarbageCollection,
            >(__second_args),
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
        Self { first: *get_mut_tuple_ref_2::<i32>(__first_args), second: rt::zeroed!(JumpInfo) }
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
        Self { first: string::new_move(get_mut_tuple_ref_3::<string>(__first_args)), second: 0 }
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
            first: *get_mut_tuple_ref_2::<pair<*mut ValueNode, *mut ValueNode>>(__first_args),
            second: &raw mut (**get_mut_tuple_ref_3::<*mut LoadFixedArrayElement>(__second_args)).base.base.base.base,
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
        Self { first: *get_mut_tuple_ref_3::<*mut MutablePage>(__first_args), second: 0 }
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
        (*this).first = DirectHandle::<String>::from_handle((*__p).first);
        (*this).second = DirectHandle::<Map>::from_handle((*__p).second);
        this
    }
}

impl PairU8SpanDomainDispatcher {
    #[inline]
    pub unsafe fn swap_u8(this: *mut Self, __p: *mut Self) {
        swap_mut::<span<u8, *const u8>>(&raw mut (*this).first, &raw mut (*__p).first);
        memory::swap::<DomainDispatcher>(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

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
            first: *get_mut_tuple_ref_3::<usize>(__first_args),
            second: Global::<Context>::with_isolate(
                *get_mut_0_5::<*mut Isolate, Local<Context>>(__second_args),
                *get_mut_1_5::<*mut Isolate, Local<Context>>(__second_args),
            ),
        }
    }
}

impl rt::Destroy for pair<i32, weak_ptr<V8DebuggerBarrier>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<i32, weak_ptr<V8DebuggerBarrier>>) {
        pair::<i32, weak_ptr<V8DebuggerBarrier>>::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>) {
        pair::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>::destroy_i32_flat_hash_set(this)
    }
}

impl rt::Destroy for pair<*const rt::c_void, weak_ptr<BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*const rt::c_void, weak_ptr<BackingStore>>) {
        pair::<*const rt::c_void, weak_ptr<BackingStore>>::destroy::<(), 0>(this)
    }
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
    unsafe fn destroy(this: *mut pair<i32, String16>) { pair::<i32, String16>::destroy::<(), 0>(this) }
}

impl rt::Destroy for PairU8SpanDomainDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairU8SpanDomainDispatcher) { PairU8SpanDomainDispatcher::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<string, OrderedStats> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, OrderedStats>) { pair::<string, OrderedStats>::destroy_3(this) }
}

impl rt::Destroy for pair<string, PhaseStats> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, PhaseStats>) { pair::<string, PhaseStats>::destroy_3(this) }
}

impl rt::Destroy for pair<SandboxChars, u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SandboxChars, u32>) { pair::<SandboxChars, u32>::destroy_2(this) }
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
    unsafe fn destroy(this: *mut pair<u32, NameMap>) { pair::<u32, NameMap>::destroy::<(), 0>(this) }
}

impl rt::Destroy for PairUsizeConstI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairUsizeConstI8) { PairUsizeConstI8::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>) {
        pair::<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for pair<LocalVector<v8_script::Module>, LocalVector<Message>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<LocalVector<v8_script::Module>, LocalVector<Message>>) {
        pair::<LocalVector<v8_script::Module>, LocalVector<Message>>::destroy_3(this)
    }
}

impl rt::Destroy for pair<DirectHandleVector<SourceTextModule>, DirectHandleVector<JSMessageObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<DirectHandleVector<SourceTextModule>, DirectHandleVector<JSMessageObject>>) {
        pair::<DirectHandleVector<SourceTextModule>, DirectHandleVector<JSMessageObject>>::destroy_3(this)
    }
}

impl rt::Destroy for pair<JitPageReference, JitPageReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<JitPageReference, JitPageReference>) {
        pair::<JitPageReference, JitPageReference>::destroy_3(this)
    }
}

impl rt::Destroy for pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>,
    ) {
        pair::<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>::destroy::<(), 0>(
            this,
        )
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
    unsafe fn destroy(this: *mut pair<WasmCompilationResult, WasmCodeKind>) {
        pair::<WasmCompilationResult, WasmCodeKind>::destroy_2(this)
    }
}

impl rt::Destroy for pair<WasmModuleSignatureStorage, *const FunctionSig> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<WasmModuleSignatureStorage, *const FunctionSig>) {
        pair::<WasmModuleSignatureStorage, *const FunctionSig>::destroy_2(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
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
    unsafe fn destroy(this: *mut pair<String16, *mut Value>) { pair::<String16, *mut Value>::destroy_2(this) }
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
    pair::<*const i8, *mut rt::c_void>::with_u1_ref_mutrtcvoid(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_usize(__t1: usize, __t2: *const NodeOrigin) -> pair<usize, NodeOrigin> {
    pair::<usize, NodeOrigin>::with_t1_2(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_u32(ret: *mut pair<u32, NameMap>, __t1: u32, __t2: *mut NameMap) {
    pair::<u32, NameMap>::construct_with_u1::<*mut NameMap, 0>(ret, __t1, __t2);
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
    p2: impl Fn(*const *mut ZoneObject, *mut *mut ast::Block, *mut *mut BlockSourceRanges) -> PairZoneObject + Copy,
    __without_key: impl Fn(*mut *mut ast::Block, *mut *mut BlockSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut ast::Block,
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

pub unsafe fn __try_key_extraction_impl_block(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *const Block, *const *const Block) -> PairBlockTreeIterator + Copy,
    p3: impl Fn(*const *const Block) -> PairBlockTreeIterator + Copy,
    __arg: *const *const Block,
) -> PairBlockTreeIterator {
    __with_key(__arg, __arg)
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

pub unsafe fn __try_key_extraction_impl_closure(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureBuiltin,
    p3: impl Fn(Builtin) -> PairI32HashNodeHashIterator + Copy,
    __arg: *const Builtin,
) -> PairI32HashNodeHashIterator {
    HashTableEmplaceUniqueClosureBuiltin::call_builtin(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_ref(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureBuiltinRef,
    p3: impl Fn(Builtin) -> PairI32HashNodeHashIterator + Copy,
    __arg: *mut Builtin,
) -> PairI32HashNodeHashIterator {
    HashTableEmplaceUniqueClosureBuiltinRef::call_builtin_ref(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_builtin(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const Builtin, *mut Builtin) -> PairI32TreeIterator + Copy,
    p3: impl Fn(Builtin) -> PairI32TreeIterator + Copy,
    __arg: *mut Builtin,
) -> PairI32TreeIterator {
    __with_key(__arg, __arg)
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

pub unsafe fn __try_key_extraction_impl_variable(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut variables::Variable, *mut *mut variables::Variable) -> PairVariablePtrTreeIterator
    + Copy,
    p3: impl Fn(*mut variables::Variable) -> PairVariablePtrTreeIterator + Copy,
    __arg: *mut *mut variables::Variable,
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

pub unsafe fn __try_key_extraction_impl_closure_usize(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeI8,
    p3: impl Fn(*mut PairUsizeConstI8) -> PairUsizeHashValueType + Copy,
    __arg: *mut PairUsizeConstI8,
) -> PairUsizeHashValueType {
    HashTableEmplaceUniqueClosureUsizeHashValueTypeI8::call_usize_pair(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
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

pub unsafe fn __try_key_extraction_impl_closure_native_module(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureNativeModuleHashValueType,
    p3: impl Fn(*mut PairNativeModulePtr) -> PairNativeModuleHashIteratorHashValueType + Copy,
    __arg: *mut PairNativeModulePtr,
) -> PairNativeModuleHashIteratorHashValueType {
    HashTableEmplaceUniqueClosureNativeModuleHashValueType::call_native_module(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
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

pub unsafe fn __try_key_extraction_impl_with_arg2_i32_ref_i32_hash_value_type(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureUsizeI32,
    p3: impl Fn(i32, usize) -> pair<__hash_iterator<*mut HashNodeUsizeI32>, bool> + Copy,
    __arg1: *mut i32,
    __arg2: *mut usize,
) -> pair<__hash_iterator<*mut HashNodeUsizeI32>, bool> {
    HashTableEmplaceUniqueClosureUsizeI32::call_i32(&raw const __with_key, __arg1, __arg1, __arg2)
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

pub unsafe fn __try_key_extraction_impl_with_arg2_i32_ref_i32_value_type(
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
    __with_key: impl Fn(*const Variable, *const Variable, *const *mut Node) -> PairVariableValueType + Copy,
    p3: impl Fn(*const Variable, *const *mut Node) -> PairVariableValueType + Copy,
    __arg1: *const Variable,
    __arg2: *const *mut Node,
) -> PairVariableValueType {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_node_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const Variable, *mut Variable, *mut *mut Node) -> PairVariableValueType + Copy,
    p3: impl Fn(*mut Variable, *mut *mut Node) -> PairVariableValueType + Copy,
    __arg1: *mut Variable,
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

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_wasm_code(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureWasmCodeTuple,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *const WasmCode>,
        *mut tuple_0,
    ) -> PairWasmCodeHashValueType
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *const WasmCode>,
    __tuple2: *mut tuple_0,
) -> PairWasmCodeHashValueType {
    HashTableEmplaceUniqueClosureWasmCodeTuple::call_piecewise_construct_t(
        &raw const __with_key,
        get_mut_tuple_ref_2::<*const WasmCode>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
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
    __with_key(get_mut_tuple_ref_2::<f64>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_i32(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureI32TupleI32UnorderedMap,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32HashValueType + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: *mut tuple_0,
) -> PairI32HashValueType {
    HashTableEmplaceUniqueClosureI32TupleI32UnorderedMap::call_piecewise_construct_t(
        &raw const __with_key,
        get_mut_tuple_ref_2::<i32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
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
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1_2<*mut i32>, tuple_0) -> PairI32ValueTypeI32 + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut i32>, tuple_0) -> PairI32ValueTypeI32 + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut i32>,
    __tuple2: tuple_0,
) -> PairI32ValueTypeI32 {
    __with_key(get_mut_tuple_ref_3::<i32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_3::<i32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_3::<i32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_3::<pair<i32, String16>>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_3::<pair<i32, String16>>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<pair<usize, usize>>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_3::<pair<usize, usize>>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<string>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<string>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<string>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<string>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_u32(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureU32MoveU32,
    p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut u32>, tuple_0) -> pair<__hash_iterator<*mut HashNodeU32U32>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut u32>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeU32U32>, bool> {
    HashTableEmplaceUniqueClosureU32MoveU32::call(
        &raw const __with_key,
        get_mut_tuple_ref_3::<u32>(__tuple1),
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
    __with_key(get_mut_tuple_ref_3::<u32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<u32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<u32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<u32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<u32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_4(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, piecewise_construct_t, *mut tuple_1<*const u32>, tuple_0) -> PairU32ValueTypeU32 + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const u32>, tuple_0) -> PairU32ValueTypeU32 + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const u32>,
    __tuple2: tuple_0,
) -> PairU32ValueTypeU32 {
    __with_key(get_mut_tuple_ref_2::<u32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_3::<u32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_3::<u32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_usize_tuple(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureUsizeTupleI8,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const usize>, *mut tuple_0) -> PairUsizeHashValueType + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const usize>,
    __tuple2: *mut tuple_0,
) -> PairUsizeHashValueType {
    HashTableEmplaceUniqueClosureUsizeTupleI8::call_piecewise_construct_t(
        &raw const __with_key,
        get_mut_tuple_ref_2::<usize>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_usize_ref(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureUsizeRefTuple,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut usize>,
        *mut tuple_2<*mut *mut Isolate, *mut Local<Context>>,
    ) -> pair<__hash_iterator<*mut HashNodeContext>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut usize>,
    __tuple2: *mut tuple_2<*mut *mut Isolate, *mut Local<Context>>,
) -> pair<__hash_iterator<*mut HashNodeContext>, bool> {
    HashTableEmplaceUniqueClosureUsizeRefTuple::call::<()>(
        &raw const __with_key,
        get_mut_tuple_ref_3::<usize>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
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
    __with_key(get_mut_tuple_ref_2::<usize>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<*mut Isolate>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<*mut Isolate>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<*mut Label>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<TaggedSmi>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<*mut schedule::BasicBlock>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<*mut CodeAssemblerVariableImpl>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<*mut CodeAssemblerVariableImpl>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<InstructionOperand>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<*mut Node>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<*mut Node>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<RpoNumber>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_3::<RpoNumber>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<RpoNumber>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<*mut TopLevelLiveRange>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<OpIndex>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<OpIndex>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<OpIndex>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<*mut InlinedAllocation>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<String16>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<String16>(__tuple1), __pc, __tuple1, __tuple2)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_closure_u16(
    __with_key: impl Fn(*const u16, *const u16) + Copy,
    __without_key: impl Fn(u16) + Copy,
    __args: *const u16,
) {
    __try_key_extraction_impl_u16(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_string_move(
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

pub unsafe fn __try_key_extraction_closure_str(
    __with_key: impl Fn(*const string, *mut pair<*const i8, *const i8>) -> PairStringValueTypeStringBasicString + Copy,
    __without_key: impl Fn(*mut pair<*const i8, *const i8>) -> PairStringValueTypeStringBasicString + Copy,
    __args: *mut pair<*const i8, *const i8>,
) -> PairStringValueTypeStringBasicString {
    __try_key_extraction_impl_priority_tag(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_page_memory_region(
    __with_key: impl Fn(*const *const u8, *mut *mut u8, *mut *mut PageMemoryRegion) -> PairStrValueType + Copy,
    __without_key: impl Fn(*mut u8, *mut PageMemoryRegion) -> PairStrValueType + Copy,
    __args: *mut u8,
    __args_2: *mut PageMemoryRegion,
) -> PairStrValueType {
    __try_key_extraction_impl_page_memory_region(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_source_text_module_descriptor_entry_ref(
    __with_key: impl Fn(
        *const *const AstRawString,
        *mut *const AstRawString,
        *mut *mut SourceTextModuleDescriptorEntry,
    ) -> PairAstRawStringTreeIterator_2
    + Copy,
    __without_key: impl Fn(
        *mut *const AstRawString,
        *mut *mut SourceTextModuleDescriptorEntry,
    ) -> PairAstRawStringTreeIterator_2
    + Copy,
    __args: *mut *const AstRawString,
    __args_2: *mut *mut SourceTextModuleDescriptorEntry,
) -> PairAstRawStringTreeIterator_2 {
    __try_key_extraction_impl_with_arg2_source_text_module_descriptor_entry_ref(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_source_text_module_descriptor_entry(
    __with_key: impl Fn(
        *const *const AstRawString,
        *const *const AstRawString,
        *mut *const SourceTextModuleDescriptorEntry,
    ) -> PairAstRawStringTreeIterator
    + Copy,
    __without_key: impl Fn(
        *const *const AstRawString,
        *mut *const SourceTextModuleDescriptorEntry,
    ) -> PairAstRawStringTreeIterator
    + Copy,
    __args: *const *const AstRawString,
    __args_2: *mut *const SourceTextModuleDescriptorEntry,
) -> PairAstRawStringTreeIterator {
    __try_key_extraction_impl_with_arg2_source_text_module_descriptor_entry(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_ast_raw_string(
    __with_key: impl Fn(
        *const *const AstRawString,
        *mut pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    ) -> PairAstRawStringTreeIterator
    + Copy,
    __without_key: impl Fn(
        *mut pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    ) -> PairAstRawStringTreeIterator
    + Copy,
    __args: *mut pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
) -> PairAstRawStringTreeIterator {
    __try_key_extraction_impl_ast_raw_string(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_ast_raw_string_2(
    __with_key: impl Fn(
        *const *const AstRawString,
        *mut pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
    ) -> pair<TreeIteratorAstRawString, bool>
    + Copy,
    __without_key: impl Fn(
        *mut pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
    ) -> pair<TreeIteratorAstRawString, bool>
    + Copy,
    __args: *mut pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
) -> pair<TreeIteratorAstRawString, bool> {
    __try_key_extraction_impl_ast_raw_string_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_memory_chunk(
    __with_key: impl Fn(*const *const MemoryChunk, *mut *const MemoryChunk) -> PairMemoryChunkTreeIterator + Copy,
    __without_key: impl Fn(*const MemoryChunk) -> PairMemoryChunkTreeIterator + Copy,
    __args: *mut *const MemoryChunk,
) -> PairMemoryChunkTreeIterator {
    __try_key_extraction_impl_memory_chunk(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_ast_module_request(
    __with_key: impl Fn(*const *const AstModuleRequest, *mut *const AstModuleRequest) -> PairAstModuleRequestTreeIterator
    + Copy,
    __without_key: impl Fn(*mut *const AstModuleRequest) -> PairAstModuleRequestTreeIterator + Copy,
    __args: *mut *const AstModuleRequest,
) -> PairAstModuleRequestTreeIterator {
    __try_key_extraction_impl_ast_module_request(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_block(
    __with_key: impl Fn(*const *const Block, *const *const Block) -> PairBlockTreeIterator + Copy,
    __without_key: impl Fn(*const *const Block) -> PairBlockTreeIterator + Copy,
    __args: *const *const Block,
) -> PairBlockTreeIterator {
    __try_key_extraction_impl_block(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_wasm_code(
    __with_key: HashTableEmplaceUniqueClosureWasmCodeTuple,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *const WasmCode>,
        *mut tuple_0,
    ) -> PairWasmCodeHashValueType
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *const WasmCode>,
    __args_3: *mut tuple_0,
) -> PairWasmCodeHashValueType {
    __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_wasm_code(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_wasm_code_ptr_wasm_code(
    __with_key: HashTableEmplaceUniqueClosureDebugSideTable,
    __without_key: impl Fn(
        *mut *mut WasmCode,
        *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
    ) -> PairWasmCodeHashValueType
    + Copy,
    __args: *mut *mut WasmCode,
    __args_2: *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
) -> PairWasmCodeHashValueType {
    __try_key_extraction_impl_wasm_code(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_mutrtcvoid(
    __with_key: impl Fn(*const *mut *const rt::c_void, *mut *mut *const rt::c_void, *mut *mut rt::c_void) -> PairVoidPtr
    + Copy,
    __without_key: impl Fn(*mut *const rt::c_void, *mut *mut rt::c_void) -> PairVoidPtr + Copy,
    __args: *mut *mut *const rt::c_void,
    __args_2: *mut *mut rt::c_void,
) -> PairVoidPtr {
    __try_key_extraction_impl_with_arg2_mutrtcvoid(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_heap_object_header_move(
    __with_key: impl Fn(*const *mut HeapObjectHeader, *mut *mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator + Copy,
    __without_key: impl Fn(*mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator + Copy,
    __args: *mut *mut HeapObjectHeader,
) -> PairHeapObjectHeaderTreeIterator {
    __try_key_extraction_impl_heap_object_header_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_heap_object_header(
    __with_key: impl Fn(*const *mut HeapObjectHeader, *const *mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator
    + Copy,
    __without_key: impl Fn(*mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator + Copy,
    __args: *const *mut HeapObjectHeader,
) -> PairHeapObjectHeaderTreeIterator {
    __try_key_extraction_impl_heap_object_header(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_weak_callback_item(
    __with_key: impl Fn(*const WeakCallbackItem, *const WeakCallbackItem) -> PairWeakCallbackItemTreeIterator + Copy,
    __without_key: impl Fn(WeakCallbackItem) -> PairWeakCallbackItemTreeIterator + Copy,
    __args: *const WeakCallbackItem,
) -> PairWeakCallbackItemTreeIterator {
    __try_key_extraction_impl_weak_callback_item(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_f64(
    __with_key: impl Fn(
        *const f64,
        *const piecewise_construct_t,
        *mut tuple_1<*const f64>,
        *mut tuple_0,
    ) -> PairF64ValueType
    + Copy,
    __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const f64>, *mut tuple_0) -> PairF64ValueType + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const f64>,
    __args_3: *mut tuple_0,
) -> PairF64ValueType {
    __try_key_extraction_impl_piecewise_construct_t_f64(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_i32(
    __with_key: HashTableEmplaceUniqueClosureI32TupleI32UnorderedMap,
    __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32HashValueType
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: *mut tuple_0,
) -> PairI32HashValueType {
    __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_i32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_ref_closure(
    __with_key: HashTableEmplaceUniqueClosureUsizeI32,
    __without_key: impl Fn(i32, usize) -> pair<__hash_iterator<*mut HashNodeUsizeI32>, bool> + Copy,
    __args: *mut i32,
    __args_2: *mut usize,
) -> pair<__hash_iterator<*mut HashNodeUsizeI32>, bool> {
    __try_key_extraction_impl_with_arg2_i32_ref_i32_hash_value_type(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_node_persistent_map_i32(
    __with_key: impl Fn(
        *const i32,
        *const i32,
        *const PersistentMap<*mut Node, FieldOrElementValue>,
    ) -> pair<TreeIteratorNodeI32, bool>
    + Copy,
    __without_key: impl Fn(
        *const i32,
        *const PersistentMap<*mut Node, FieldOrElementValue>,
    ) -> pair<TreeIteratorNodeI32, bool>
    + Copy,
    __args: *const i32,
    __args_2: *const PersistentMap<*mut Node, FieldOrElementValue>,
) -> pair<TreeIteratorNodeI32, bool> {
    __try_key_extraction_impl_with_arg2_node_persistent_map_i32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_i32_ref_i32(
    __with_key: impl Fn(*const i32, *const i32, *mut i32) -> PairI32ValueTypeI32 + Copy,
    __without_key: impl Fn(*const i32, *mut i32) -> PairI32ValueTypeI32 + Copy,
    __args: *const i32,
    __args_2: *mut i32,
) -> PairI32ValueTypeI32 {
    __try_key_extraction_impl_with_arg2_i32_ref_i32_value_type(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_i32_tuple_tuple_4(
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeJumpInfo
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeJumpInfo + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: tuple_0,
) -> PairI32ValueTypeJumpInfo {
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_4(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_tuple_tuple_3(
    __with_key: impl Fn(
        *const i32,
        piecewise_construct_t,
        *mut tuple_1<*const i32>,
        tuple_0,
    ) -> PairI32ValueTypeV8InspectorSessionImpl
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeV8InspectorSessionImpl
    + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: tuple_0,
) -> PairI32ValueTypeV8InspectorSessionImpl {
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_8(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_tuple_tuple_2(
    __with_key: impl Fn(
        *const i32,
        piecewise_construct_t,
        *mut tuple_1<*const i32>,
        tuple_0,
    ) -> PairI32ValueTypeStackSegment
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeStackSegment + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: tuple_0,
) -> PairI32ValueTypeStackSegment {
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_tuple_tuple_6(
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeI32UnorderedSet
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeI32UnorderedSet
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: *mut tuple_0,
) -> PairI32ValueTypeI32UnorderedSet {
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_3(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_tuple_tuple_5(
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypePerContextData
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypePerContextData
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: *mut tuple_0,
) -> PairI32ValueTypePerContextData {
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_7(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_tuple_tuple_8(
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeBytecodeGraphBuilderEnvironment
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeBytecodeGraphBuilderEnvironment
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: *mut tuple_0,
) -> PairI32ValueTypeBytecodeGraphBuilderEnvironment {
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_6(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_tuple_tuple(
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeI32
    + Copy,
    __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeI32
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: *mut tuple_0,
) -> PairI32ValueTypeI32 {
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_tuple_tuple_7(
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> pair<TreeIteratorI32ZoneMap, bool>
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> pair<TreeIteratorI32ZoneMap, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: *mut tuple_0,
) -> pair<TreeIteratorI32ZoneMap, bool> {
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_5(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_tuple_i32(
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_1_2<*mut i32>,
    ) -> PairI32ValueTypeI32
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_1_2<*mut i32>,
    ) -> PairI32ValueTypeI32
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: *mut tuple_1_2<*mut i32>,
) -> PairI32ValueTypeI32 {
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_i32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_move_2(
    __with_key: impl Fn(
        *const i32,
        piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        tuple_0,
    ) -> pair<TreeIteratorScript, bool>
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1_2<*mut i32>, tuple_0) -> pair<TreeIteratorScript, bool> + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut i32>,
    __args_3: tuple_0,
) -> pair<TreeIteratorScript, bool> {
    __try_key_extraction_impl_piecewise_construct_t_i32_move_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_move(
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1_2<*mut i32>, tuple_0) -> PairI32ValueTypeI32 + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1_2<*mut i32>, tuple_0) -> PairI32ValueTypeI32 + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut i32>,
    __args_3: tuple_0,
) -> PairI32ValueTypeI32 {
    __try_key_extraction_impl_piecewise_construct_t_i32_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_move_3(
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeInductionVariable
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeInductionVariable
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut i32>,
    __args_3: *mut tuple_0,
) -> PairI32ValueTypeInductionVariable {
    __try_key_extraction_impl_piecewise_construct_t_i32_move_3(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_osr_scope_state(
    __with_key: impl Fn(*const i32, *mut i32, *const OsrScopeState) -> PairI32ValueTypeOsrScopeState + Copy,
    __without_key: impl Fn(*mut i32, *const OsrScopeState) -> PairI32ValueTypeOsrScopeState + Copy,
    __args: *mut i32,
    __args_2: *const OsrScopeState,
) -> PairI32ValueTypeOsrScopeState {
    __try_key_extraction_impl_with_arg2_osr_scope_state(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_node_persistent_map_ref_i32(
    __with_key: impl Fn(
        *const i32,
        *mut i32,
        *mut PersistentMap<*mut Node, FieldOrElementValue>,
    ) -> pair<TreeIteratorNodeI32, bool>
    + Copy,
    __without_key: impl Fn(*mut i32, *mut PersistentMap<*mut Node, FieldOrElementValue>) -> pair<TreeIteratorNodeI32, bool>
    + Copy,
    __args: *mut i32,
    __args_2: *mut PersistentMap<*mut Node, FieldOrElementValue>,
) -> pair<TreeIteratorNodeI32, bool> {
    __try_key_extraction_impl_with_arg2_node_persistent_map_ref_i32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_int32_constant(
    __with_key: impl Fn(*const i32, *mut i32, *mut *mut Int32Constant) -> PairI32ValueTypeInt32Constant + Copy,
    __without_key: impl Fn(*mut i32, *mut *mut Int32Constant) -> PairI32ValueTypeInt32Constant + Copy,
    __args: *mut i32,
    __args_2: *mut *mut Int32Constant,
) -> PairI32ValueTypeInt32Constant {
    __try_key_extraction_impl_with_arg2_int32_constant(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_smi_constant(
    __with_key: impl Fn(*const i32, *mut i32, *mut *mut SmiConstant) -> PairI32ValueTypeSmiConstant + Copy,
    __without_key: impl Fn(*mut i32, *mut *mut SmiConstant) -> PairI32ValueTypeSmiConstant + Copy,
    __args: *mut i32,
    __args_2: *mut *mut SmiConstant,
) -> PairI32ValueTypeSmiConstant {
    __try_key_extraction_impl_with_arg2_smi_constant(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_tagged_index_constant(
    __with_key: impl Fn(*const i32, *mut i32, *mut *mut TaggedIndexConstant) -> PairI32ValueTypeTaggedIndexConstant + Copy,
    __without_key: impl Fn(*mut i32, *mut *mut TaggedIndexConstant) -> PairI32ValueTypeTaggedIndexConstant + Copy,
    __args: *mut i32,
    __args_2: *mut *mut TaggedIndexConstant,
) -> PairI32ValueTypeTaggedIndexConstant {
    __try_key_extraction_impl_with_arg2_tagged_index_constant(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_i32(
    __with_key: impl Fn(*const i32, *mut pair<i32, *mut CaseClause>) -> PairI32ValueTypeCaseClause + Copy,
    __without_key: impl Fn(pair<i32, *mut CaseClause>) -> PairI32ValueTypeCaseClause + Copy,
    __args: *mut pair<i32, *mut CaseClause>,
) -> PairI32ValueTypeCaseClause {
    __try_key_extraction_impl_i32(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_i32_2(
    __with_key: impl Fn(*const i32, *mut pair<i32, *mut schedule::BasicBlock>) -> PairI32ValueTypeBasicBlock + Copy,
    __without_key: impl Fn(*mut pair<i32, *mut schedule::BasicBlock>) -> PairI32ValueTypeBasicBlock + Copy,
    __args: *mut pair<i32, *mut schedule::BasicBlock>,
) -> PairI32ValueTypeBasicBlock {
    __try_key_extraction_impl_i32_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_i32_3(
    __with_key: impl Fn(*const i32, *mut pair<i32, ContextScopeInfo>) -> PairI32ValueTypeContextScopeInfo + Copy,
    __without_key: impl Fn(*mut pair<i32, ContextScopeInfo>) -> PairI32ValueTypeContextScopeInfo + Copy,
    __args: *mut pair<i32, ContextScopeInfo>,
) -> PairI32ValueTypeContextScopeInfo {
    __try_key_extraction_impl_i32_4(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_i32_4(
    __with_key: impl Fn(*const i32, *mut pair<i32, *mut PhiMapValue>) -> PairI32ValueTypePhiMapValue + Copy,
    __without_key: impl Fn(*mut pair<i32, *mut PhiMapValue>) -> PairI32ValueTypePhiMapValue + Copy,
    __args: *mut pair<i32, *mut PhiMapValue>,
) -> PairI32ValueTypePhiMapValue {
    __try_key_extraction_impl_i32_3(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_i32(
    __with_key: impl Fn(*const i32, *mut u32, *mut i32) -> PairI32ValueTypeI32 + Copy,
    __without_key: impl Fn(*mut u32, *mut i32) -> PairI32ValueTypeI32 + Copy,
    __args: *mut u32,
    __args_2: *mut i32,
) -> PairI32ValueTypeI32 {
    __try_key_extraction_impl_i32_priority_tag(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_int_ptr_constant(
    __with_key: impl Fn(*const isize, *mut isize, *mut *mut IntPtrConstant) -> PairIsizeValueTypeIntPtrConstant + Copy,
    __without_key: impl Fn(*mut isize, *mut *mut IntPtrConstant) -> PairIsizeValueTypeIntPtrConstant + Copy,
    __args: *mut isize,
    __args_2: *mut *mut IntPtrConstant,
) -> PairIsizeValueTypeIntPtrConstant {
    __try_key_extraction_impl_with_arg2_int_ptr_constant(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_protocol_promise_handler(
    __with_key: impl Fn(
        *const isize,
        *mut isize,
        *mut *mut ProtocolPromiseHandler,
    ) -> PairIsizeValueTypeProtocolPromiseHandler
    + Copy,
    __without_key: impl Fn(*mut isize, *mut *mut ProtocolPromiseHandler) -> PairIsizeValueTypeProtocolPromiseHandler + Copy,
    __args: *mut isize,
    __args_2: *mut *mut ProtocolPromiseHandler,
) -> PairIsizeValueTypeProtocolPromiseHandler {
    __try_key_extraction_impl_with_arg2_protocol_promise_handler(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_i32_pair_tuple(
    __with_key: impl Fn(
        *const pair<i32, String16>,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut pair<i32, String16>>,
        *mut tuple_0,
    ) -> pair<TreeIteratorI32I32, bool>
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut pair<i32, String16>>,
        *mut tuple_0,
    ) -> pair<TreeIteratorI32I32, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut pair<i32, String16>>,
    __args_3: *mut tuple_0,
) -> pair<TreeIteratorI32I32, bool> {
    __try_key_extraction_impl_piecewise_construct_t_i32_pair_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_pair_f64(
    __with_key: impl Fn(
        *const pair<i32, String16>,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut pair<i32, String16>>,
        *mut tuple_1_2<*mut f64>,
    ) -> pair<TreeIteratorF64, bool>
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut pair<i32, String16>>,
        *mut tuple_1_2<*mut f64>,
    ) -> pair<TreeIteratorF64, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut pair<i32, String16>>,
    __args_3: *mut tuple_1_2<*mut f64>,
) -> pair<TreeIteratorF64, bool> {
    __try_key_extraction_impl_piecewise_construct_t_i32_pair_f64(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_isize(
    __with_key: impl Fn(*const pair<isize, isize>, *mut pair<pair<isize, isize>, i32>) -> pair<TreeIteratorI32Isize, bool>
    + Copy,
    __without_key: impl Fn(*mut pair<pair<isize, isize>, i32>) -> pair<TreeIteratorI32Isize, bool> + Copy,
    __args: *mut pair<pair<isize, isize>, i32>,
) -> pair<TreeIteratorI32Isize, bool> {
    __try_key_extraction_impl_isize(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_pair_tuple(
    __with_key: impl Fn(
        *const pair<usize, usize>,
        piecewise_construct_t,
        *mut tuple_1<*const pair<usize, usize>>,
        tuple_0,
    ) -> pair<TreeIteratorU32, bool>
    + Copy,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1<*const pair<usize, usize>>,
        tuple_0,
    ) -> pair<TreeIteratorU32, bool>
    + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const pair<usize, usize>>,
    __args_3: tuple_0,
) -> pair<TreeIteratorU32, bool> {
    __try_key_extraction_impl_piecewise_construct_t_usize_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_usize_pair_move(
    __with_key: impl Fn(
        *const pair<usize, usize>,
        piecewise_construct_t,
        *mut tuple_1_2<*mut pair<usize, usize>>,
        tuple_0,
    ) -> pair<TreeIteratorU32, bool>
    + Copy,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1_2<*mut pair<usize, usize>>,
        tuple_0,
    ) -> pair<TreeIteratorU32, bool>
    + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut pair<usize, usize>>,
    __args_3: tuple_0,
) -> pair<TreeIteratorU32, bool> {
    __try_key_extraction_impl_piecewise_construct_t_usize_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_shared_function_info(
    __with_key: HashTableEmplaceUniqueClosureAbstractCode,
    __without_key: impl Fn(
        Tagged<SharedFunctionInfo>,
        Tagged<AbstractCode>,
    ) -> pair<__hash_iterator<*mut HashNodeAbstractCode>, bool>
    + Copy,
    __args: Tagged<SharedFunctionInfo>,
    __args_2: Tagged<AbstractCode>,
) -> pair<__hash_iterator<*mut HashNodeAbstractCode>, bool> {
    __try_key_extraction_impl_shared_function_info(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_branch_condition(
    __with_key: impl Fn(
        *const pair<*mut Node, usize>,
        *const pair<*mut Node, usize>,
        *const BranchCondition,
    ) -> pair<TreeIteratorBranchCondition, bool>
    + Copy,
    __without_key: impl Fn(*const pair<*mut Node, usize>, *const BranchCondition) -> pair<TreeIteratorBranchCondition, bool>
    + Copy,
    __args: *const pair<*mut Node, usize>,
    __args_2: *const BranchCondition,
) -> pair<TreeIteratorBranchCondition, bool> {
    __try_key_extraction_impl_with_arg2_branch_condition(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_node_with_type(
    __with_key: impl Fn(
        *const pair<*mut Node, usize>,
        *const pair<*mut Node, usize>,
        *const NodeWithType,
    ) -> pair<TreeIteratorNodeWithType, bool>
    + Copy,
    __without_key: impl Fn(*const pair<*mut Node, usize>, *const NodeWithType) -> pair<TreeIteratorNodeWithType, bool>
    + Copy,
    __args: *const pair<*mut Node, usize>,
    __args_2: *const NodeWithType,
) -> pair<TreeIteratorNodeWithType, bool> {
    __try_key_extraction_impl_with_arg2_node_with_type(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_branch_condition_ref(
    __with_key: impl Fn(
        *const pair<*mut Node, usize>,
        *mut pair<*mut Node, usize>,
        *mut BranchCondition,
    ) -> pair<TreeIteratorBranchCondition, bool>
    + Copy,
    __without_key: impl Fn(*mut pair<*mut Node, usize>, *mut BranchCondition) -> pair<TreeIteratorBranchCondition, bool>
    + Copy,
    __args: *mut pair<*mut Node, usize>,
    __args_2: *mut BranchCondition,
) -> pair<TreeIteratorBranchCondition, bool> {
    __try_key_extraction_impl_with_arg2_branch_condition_ref(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_node_with_type_ref(
    __with_key: impl Fn(
        *const pair<*mut Node, usize>,
        *mut pair<*mut Node, usize>,
        *mut NodeWithType,
    ) -> pair<TreeIteratorNodeWithType, bool>
    + Copy,
    __without_key: impl Fn(*mut pair<*mut Node, usize>, *mut NodeWithType) -> pair<TreeIteratorNodeWithType, bool> + Copy,
    __args: *mut pair<*mut Node, usize>,
    __args_2: *mut NodeWithType,
) -> pair<TreeIteratorNodeWithType, bool> {
    __try_key_extraction_impl_with_arg2_node_with_type_ref(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_parallel_move(
    __with_key: impl Fn(
        *const pair<*mut ParallelMove, InstructionOperand>,
        *mut pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
    ) -> pair<TreeIteratorInstructionOperand, bool>
    + Copy,
    __without_key: impl Fn(
        *mut pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
    ) -> pair<TreeIteratorInstructionOperand, bool>
    + Copy,
    __args: *mut pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
) -> pair<TreeIteratorInstructionOperand, bool> {
    __try_key_extraction_impl_parallel_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_native_module(
    __with_key: impl Fn(
        *const shared_ptr<NativeModule>,
        *mut shared_ptr<NativeModule>,
    ) -> pair<TreeIteratorNativeModule, bool>
    + Copy,
    __without_key: impl Fn(*mut shared_ptr<NativeModule>) -> pair<TreeIteratorNativeModule, bool> + Copy,
    __args: *mut shared_ptr<NativeModule>,
) -> pair<TreeIteratorNativeModule, bool> {
    __try_key_extraction_impl_native_module(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_tuple_5(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeDateTimePatternGenerator
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeDateTimePatternGenerator
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeDateTimePatternGenerator {
    __try_key_extraction_impl_piecewise_construct_t_string_3(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string_tuple_4(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeSimpleDateFormat
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeSimpleDateFormat
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeSimpleDateFormat {
    __try_key_extraction_impl_piecewise_construct_t_string_4(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string_tuple(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeUsize
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeUsize
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeUsize {
    __try_key_extraction_impl_piecewise_construct_t_string_5(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string_tuple_3(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCalendar
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCalendar
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeCalendar {
    __try_key_extraction_impl_piecewise_construct_t_string_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string_tuple_2(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> pair<TreeIteratorUsizePairString, bool>
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> pair<TreeIteratorUsizePairString, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> pair<TreeIteratorUsizePairString, bool> {
    __try_key_extraction_impl_piecewise_construct_t_string(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_string(
    __with_key: impl Fn(*const string, *const string) -> PairStringTreeIterator + Copy,
    __without_key: impl Fn(*const string) -> PairStringTreeIterator + Copy,
    __args: *const string,
) -> PairStringTreeIterator {
    __try_key_extraction_impl_string_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_string_pair(
    __with_key: impl Fn(*const string, *mut pair<string, string>) -> PairStringValueTypeStringBasicString + Copy,
    __without_key: impl Fn(*mut pair<string, string>) -> PairStringValueTypeStringBasicString + Copy,
    __args: *mut pair<string, string>,
) -> PairStringValueTypeStringBasicString {
    __try_key_extraction_impl_string_3(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_string_pair_2(
    __with_key: impl Fn(*const string, *mut PairStringBasicStringCalendar) -> PairStringValueTypeCalendar + Copy,
    __without_key: impl Fn(*mut PairStringBasicStringCalendar) -> PairStringValueTypeCalendar + Copy,
    __args: *mut PairStringBasicStringCalendar,
) -> PairStringValueTypeCalendar {
    __try_key_extraction_impl_string_5(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_string_pair_3(
    __with_key: impl Fn(
        *const string,
        *mut PairStringBasicStringDateTimePatternGenerator,
    ) -> PairStringValueTypeDateTimePatternGenerator
    + Copy,
    __without_key: impl Fn(
        *mut PairStringBasicStringDateTimePatternGenerator,
    ) -> PairStringValueTypeDateTimePatternGenerator
    + Copy,
    __args: *mut PairStringBasicStringDateTimePatternGenerator,
) -> PairStringValueTypeDateTimePatternGenerator {
    __try_key_extraction_impl_string_6(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_string_pair_4(
    __with_key: impl Fn(*const string, *mut PairStringBasicStringSimpleDateFormat) -> PairStringValueTypeSimpleDateFormat
    + Copy,
    __without_key: impl Fn(*mut PairStringBasicStringSimpleDateFormat) -> PairStringValueTypeSimpleDateFormat + Copy,
    __args: *mut PairStringBasicStringSimpleDateFormat,
) -> PairStringValueTypeSimpleDateFormat {
    __try_key_extraction_impl_string_7(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_string_pair_5(
    __with_key: impl Fn(*const string, *mut pair<string, string>) -> PairStringValueTypeStringBasicString + Copy,
    __without_key: impl Fn(*mut pair<string, string>) -> PairStringValueTypeStringBasicString + Copy,
    __args: *mut pair<string, string>,
) -> PairStringValueTypeStringBasicString {
    __try_key_extraction_impl_string_4(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_string_pair_6(
    __with_key: impl Fn(*const string, *mut pair<string, OrderedStats>) -> PairStringValueTypeOrderedStats + Copy,
    __without_key: impl Fn(*mut pair<string, OrderedStats>) -> PairStringValueTypeOrderedStats + Copy,
    __args: *mut pair<string, OrderedStats>,
) -> PairStringValueTypeOrderedStats {
    __try_key_extraction_impl_string_8(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_string_pair_7(
    __with_key: impl Fn(*const string, *mut pair<string, PhaseStats>) -> PairStringValueTypePhaseStats + Copy,
    __without_key: impl Fn(*mut pair<string, PhaseStats>) -> PairStringValueTypePhaseStats + Copy,
    __args: *mut pair<string, PhaseStats>,
) -> PairStringValueTypePhaseStats {
    __try_key_extraction_impl_string_9(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_string_view(
    __with_key: impl Fn(*const string_view, *const string_view) + Copy,
    __without_key: impl Fn(string_view) + Copy,
    __args: *const string_view,
) {
    __try_key_extraction_impl_string_view(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_closure_slot_kind(
    __with_key: impl Fn(*const tuple<SlotKind, i32, *const rt::c_void>, *mut PairSlotKindConst) -> PairSlotKindValueType
    + Copy,
    __without_key: impl Fn(*mut PairSlotKindConst) -> PairSlotKindValueType + Copy,
    __args: *mut PairSlotKindConst,
) -> PairSlotKindValueType {
    __try_key_extraction_impl_slot_kind(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_value_node_tuple(
    __with_key: impl Fn(*const TupleValueNode, *const TupleValueNode) -> PairValueNodeTupleTreeIterator + Copy,
    __without_key: impl Fn(*const TupleValueNode) -> PairValueNodeTupleTreeIterator + Copy,
    __args: *const TupleValueNode,
) -> PairValueNodeTupleTreeIterator {
    __try_key_extraction_impl_value_node_tuple_value_node(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_closure_value_node_tuple_2(
    __with_key: impl Fn(*const TupleValueNode, *const TupleValueNode) + Copy,
    __without_key: impl Fn(*const TupleValueNode) + Copy,
    __args: *const TupleValueNode,
) {
    __try_key_extraction_impl_value_node_tuple_void(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_i32_u8(
    __with_key: impl Fn(*const u8, *mut u8, *mut i32) -> PairU8ValueType + Copy,
    __without_key: impl Fn(u8, i32) -> PairU8ValueType + Copy,
    __args: *mut u8,
    __args_2: *mut i32,
) -> PairU8ValueType {
    __try_key_extraction_impl_with_arg2_i32_u8(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_i32_u32_u32(
    __with_key: HashTableEmplaceUniqueClosureU32Vector,
    __without_key: impl Fn(*const i32, *mut vector<u32, allocator<u32>>) -> PairU32HashValueType + Copy,
    __args: *const i32,
    __args_2: *mut vector<u32, allocator<u32>>,
) -> PairU32HashValueType {
    __try_key_extraction_impl_i32_u32(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_u32(
    __with_key: HashTableEmplaceUniqueClosureU32MoveU32,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1_2<*mut u32>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeU32U32>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut u32>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeU32U32>, bool> {
    __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_u32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_ref_i32_ref(
    __with_key: HashTableEmplaceUniqueClosureU32I32,
    __without_key: impl Fn(i32) -> PairU32HashNodeHashIterator + Copy,
    __args: i32,
) -> PairU32HashNodeHashIterator {
    __try_key_extraction_impl_i32_ref(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_u32_usize(
    __with_key: HashTableEmplaceUniqueClosureUsizePtr,
    __without_key: impl Fn(i32, *mut usize) -> pair<__hash_iterator<*mut HashNodeUsizePtr>, bool> + Copy,
    __args: i32,
    __args_2: *mut usize,
) -> pair<__hash_iterator<*mut HashNodeUsizePtr>, bool> {
    __try_key_extraction_impl_i32_usize(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_u32_tuple_tuple(
    __with_key: impl Fn(*const u32, piecewise_construct_t, *mut tuple_1<*const u32>, tuple_0) -> PairU32ValueTypeU32 + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const u32>, tuple_0) -> PairU32ValueTypeU32 + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const u32>,
    __args_3: tuple_0,
) -> PairU32ValueTypeU32 {
    __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_4(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_u32_tuple_tuple_3(
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeString
    + Copy,
    __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairU32ValueTypeString
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const u32>,
    __args_3: *mut tuple_0,
) -> PairU32ValueTypeString {
    __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_u32_tuple_tuple_4(
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeU32PairCallTargetVector
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeU32PairCallTargetVector
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const u32>,
    __args_3: *mut tuple_0,
) -> PairU32ValueTypeU32PairCallTargetVector {
    __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_3(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_u32_tuple_tuple_2(
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeU32PairU8
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeU32PairU8
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const u32>,
    __args_3: *mut tuple_0,
) -> PairU32ValueTypeU32PairU8 {
    __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_u32_tuple_usize(
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_1_2<*mut usize>,
    ) -> PairU32ValueTypeI8
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_1_2<*mut usize>,
    ) -> PairU32ValueTypeI8
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const u32>,
    __args_3: *mut tuple_1_2<*mut usize>,
) -> PairU32ValueTypeI8 {
    __try_key_extraction_impl_piecewise_construct_t_u32_tuple_usize(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_u32_move_3(
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut u32>,
        *mut tuple_0,
    ) -> pair<TreeIteratorInliningTree, bool>
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut u32>,
        *mut tuple_0,
    ) -> pair<TreeIteratorInliningTree, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut u32>,
    __args_3: *mut tuple_0,
) -> pair<TreeIteratorInliningTree, bool> {
    __try_key_extraction_impl_piecewise_construct_t_u32_move_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_u32_move(
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeBool
    + Copy,
    __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut u32>, *mut tuple_0) -> PairU32ValueTypeBool
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut u32>,
    __args_3: *mut tuple_0,
) -> PairU32ValueTypeBool {
    __try_key_extraction_impl_piecewise_construct_t_u32_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_u32_move_2(
    __with_key: impl Fn(
        *const u32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeNodeObservation
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut u32>,
        *mut tuple_0,
    ) -> PairU32ValueTypeNodeObservation
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut u32>,
    __args_3: *mut tuple_0,
) -> PairU32ValueTypeNodeObservation {
    __try_key_extraction_impl_piecewise_construct_t_u32_move_3(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_node_persistent_map_u32(
    __with_key: impl Fn(
        *const u32,
        *const u32,
        *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeU32, bool>
    + Copy,
    __without_key: impl Fn(
        *const u32,
        *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeU32, bool>
    + Copy,
    __args: *const u32,
    __args_2: *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
) -> pair<TreeIteratorNodeU32, bool> {
    __try_key_extraction_impl_with_arg2_node_persistent_map_u32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_u32_pair(
    __with_key: impl Fn(*const u32, *mut pair<u32, i32>) -> PairU32ValueTypeI32 + Copy,
    __without_key: impl Fn(pair<u32, i32>) -> PairU32ValueTypeI32 + Copy,
    __args: *mut pair<u32, i32>,
) -> PairU32ValueTypeI32 {
    __try_key_extraction_impl_u32_pair(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_u32_pair_2(
    __with_key: impl Fn(*const u32, *mut pair<u32, u32>) -> PairU32ValueTypeU32 + Copy,
    __without_key: impl Fn(pair<u32, u32>) -> PairU32ValueTypeU32 + Copy,
    __args: *mut pair<u32, u32>,
) -> PairU32ValueTypeU32 {
    __try_key_extraction_impl_u32_pair_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_u32_pair_3(
    __with_key: impl Fn(*const u32, *mut pair<u32, NameMap>) -> PairU32ValueTypeNameMap + Copy,
    __without_key: impl Fn(*mut pair<u32, NameMap>) -> PairU32ValueTypeNameMap + Copy,
    __args: *mut pair<u32, NameMap>,
) -> PairU32ValueTypeNameMap {
    __try_key_extraction_impl_u32_pair_3(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_u32_pair_4(
    __with_key: impl Fn(*const u32, *mut pair<u32, WireBytesRef>) -> PairU32ValueTypeWireBytesRef + Copy,
    __without_key: impl Fn(pair<u32, WireBytesRef>) -> PairU32ValueTypeWireBytesRef + Copy,
    __args: *mut pair<u32, WireBytesRef>,
) -> PairU32ValueTypeWireBytesRef {
    __try_key_extraction_impl_u32_pair_4(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_bool(
    __with_key: impl Fn(*const u32, *mut u32, *mut bool) -> PairU32ValueTypeBool + Copy,
    __without_key: impl Fn(*mut u32, *mut bool) -> PairU32ValueTypeBool + Copy,
    __args: *mut u32,
    __args_2: *mut bool,
) -> PairU32ValueTypeBool {
    __try_key_extraction_impl_with_arg2_bool(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_u32_u32(
    __with_key: impl Fn(*const u32, *mut u32, *mut u32) -> PairU32ValueTypeU32 + Copy,
    __without_key: impl Fn(u32, u32) -> PairU32ValueTypeU32 + Copy,
    __args: *mut u32,
    __args_2: *mut u32,
) -> PairU32ValueTypeU32 {
    __try_key_extraction_impl_with_arg2_u32_u32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_inlining_tree(
    __with_key: impl Fn(*const u32, *mut u32, *mut Vector<*mut InliningTree>) -> pair<TreeIteratorInliningTree, bool> + Copy,
    __without_key: impl Fn(*mut u32, *mut Vector<*mut InliningTree>) -> pair<TreeIteratorInliningTree, bool> + Copy,
    __args: *mut u32,
    __args_2: *mut Vector<*mut InliningTree>,
) -> pair<TreeIteratorInliningTree, bool> {
    __try_key_extraction_impl_with_arg2_inlining_tree(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_zone_ref(
    __with_key: impl Fn(*const u32, *mut u32, *mut *mut Zone) -> PairU32ValueTypeMovableLabel + Copy,
    __without_key: impl Fn(*mut u32, *mut *mut Zone) -> PairU32ValueTypeMovableLabel + Copy,
    __args: *mut u32,
    __args_2: *mut *mut Zone,
) -> PairU32ValueTypeMovableLabel {
    __try_key_extraction_impl_with_arg2_zone_ref(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_node_persistent_map_ref_u32(
    __with_key: impl Fn(
        *const u32,
        *mut u32,
        *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeU32, bool>
    + Copy,
    __without_key: impl Fn(
        *mut u32,
        *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeU32, bool>
    + Copy,
    __args: *mut u32,
    __args_2: *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
) -> pair<TreeIteratorNodeU32, bool> {
    __try_key_extraction_impl_with_arg2_node_persistent_map_ref_u32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_uint32_constant(
    __with_key: impl Fn(*const u32, *mut u32, *mut *mut Uint32Constant) -> PairU32ValueTypeUint32Constant + Copy,
    __without_key: impl Fn(*mut u32, *mut *mut Uint32Constant) -> PairU32ValueTypeUint32Constant + Copy,
    __args: *mut u32,
    __args_2: *mut *mut Uint32Constant,
) -> PairU32ValueTypeUint32Constant {
    __try_key_extraction_impl_with_arg2_uint32_constant(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_compilation_priority(
    __with_key: impl Fn(*const u32, *mut u32, *mut CompilationPriority) -> PairU32ValueTypeCompilationPriority + Copy,
    __without_key: impl Fn(u32, CompilationPriority) -> PairU32ValueTypeCompilationPriority + Copy,
    __args: *mut u32,
    __args_2: *mut CompilationPriority,
) -> PairU32ValueTypeCompilationPriority {
    __try_key_extraction_impl_with_arg2_compilation_priority(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_usize_tuple(
    __with_key: HashTableEmplaceUniqueClosureUsizeTupleI8,
    __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const usize>, *mut tuple_0) -> PairUsizeHashValueType
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const usize>,
    __args_3: *mut tuple_0,
) -> PairUsizeHashValueType {
    __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_usize_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_usize_ref(
    __with_key: HashTableEmplaceUniqueClosureUsizeRefTuple,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut usize>,
        *mut tuple_2<*mut *mut Isolate, *mut Local<Context>>,
    ) -> pair<__hash_iterator<*mut HashNodeContext>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut usize>,
    __args_3: *mut tuple_2<*mut *mut Isolate, *mut Local<Context>>,
) -> pair<__hash_iterator<*mut HashNodeContext>, bool> {
    __try_key_extraction_impl_piecewise_construct_t_piecewise_construct_t_usize_ref(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_usize_pair(
    __with_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeI8,
    __without_key: impl Fn(*mut PairUsizeConstI8) -> PairUsizeHashValueType + Copy,
    __args: *mut PairUsizeConstI8,
) -> PairUsizeHashValueType {
    __try_key_extraction_impl_closure_usize(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_tuple(
    __with_key: impl Fn(*const usize, piecewise_construct_t, *mut tuple_1<*const usize>, tuple_0) -> PairUsizeValueTypeU32
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const usize>, tuple_0) -> PairUsizeValueTypeU32 + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const usize>,
    __args_3: tuple_0,
) -> PairUsizeValueTypeU32 {
    __try_key_extraction_impl_piecewise_construct_t_usize(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_usize(
    __with_key: impl Fn(*const usize, *const usize) -> PairUsizeTreeIterator + Copy,
    __without_key: impl Fn(usize) -> PairUsizeTreeIterator + Copy,
    __args: *const usize,
) -> PairUsizeTreeIterator {
    __try_key_extraction_impl_usize(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_usize_move(
    __with_key: impl Fn(*const usize, *mut pair<usize, RangeStack>) -> PairUsizeValueTypeRangeStack + Copy,
    __without_key: impl Fn(*mut pair<usize, RangeStack>) -> PairUsizeValueTypeRangeStack + Copy,
    __args: *mut pair<usize, RangeStack>,
) -> PairUsizeValueTypeRangeStack {
    __try_key_extraction_impl_usize_move_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_usize_move_2(
    __with_key: impl Fn(*const usize, *mut pair<usize, WasmCodePointer>) -> PairUsizeValueTypeWasmCodePointer + Copy,
    __without_key: impl Fn(pair<usize, WasmCodePointer>) -> PairUsizeValueTypeWasmCodePointer + Copy,
    __args: *mut pair<usize, WasmCodePointer>,
) -> PairUsizeValueTypeWasmCodePointer {
    __try_key_extraction_impl_usize_move_3(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_usize_move_3(
    __with_key: impl Fn(
        *const usize,
        *mut pair<usize, pair<usize, *mut NativeModule>>,
    ) -> pair<TreeIteratorUsizePairUsize, bool>
    + Copy,
    __without_key: impl Fn(*mut pair<usize, pair<usize, *mut NativeModule>>) -> pair<TreeIteratorUsizePairUsize, bool>
    + Copy,
    __args: *mut pair<usize, pair<usize, *mut NativeModule>>,
) -> pair<TreeIteratorUsizePairUsize, bool> {
    __try_key_extraction_impl_usize_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_allocation_node(
    __with_key: impl Fn(
        *const usize,
        *mut usize,
        *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>,
    ) -> PairUsizeValueTypeAllocationNode
    + Copy,
    __without_key: impl Fn(
        *mut usize,
        *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>,
    ) -> PairUsizeValueTypeAllocationNode
    + Copy,
    __args: *mut usize,
    __args_2: *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>,
) -> PairUsizeValueTypeAllocationNode {
    __try_key_extraction_impl_with_arg2_allocation_node(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_usize_ref(
    __with_key: impl Fn(*const usize, *mut usize, *mut usize) -> PairUsizeValueTypeUsize + Copy,
    __without_key: impl Fn(usize, usize) -> PairUsizeValueTypeUsize + Copy,
    __args: *mut usize,
    __args_2: *mut usize,
) -> PairUsizeValueTypeUsize {
    __try_key_extraction_impl_with_arg2_usize(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_jit_allocation(
    __with_key: impl Fn(*const usize, *mut usize, *mut JitAllocation) -> PairUsizeValueTypeJitAllocation + Copy,
    __without_key: impl Fn(*mut usize, *mut JitAllocation) -> PairUsizeValueTypeJitAllocation + Copy,
    __args: *mut usize,
    __args_2: *mut JitAllocation,
) -> PairUsizeValueTypeJitAllocation {
    __try_key_extraction_impl_with_arg2_jit_allocation(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_float64_constant(
    __with_key: impl Fn(*const usize, *mut usize, *mut *mut Float64Constant) -> PairUsizeValueTypeFloat64Constant + Copy,
    __without_key: impl Fn(*mut usize, *mut *mut Float64Constant) -> PairUsizeValueTypeFloat64Constant + Copy,
    __args: *mut usize,
    __args_2: *mut *mut Float64Constant,
) -> PairUsizeValueTypeFloat64Constant {
    __try_key_extraction_impl_with_arg2_float64_constant(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_heap_constant_usize(
    __with_key: impl Fn(*const usize, *mut usize, *mut *mut HeapConstant) -> PairUsizeValueTypeHeapConstant + Copy,
    __without_key: impl Fn(*mut usize, *mut *mut HeapConstant) -> PairUsizeValueTypeHeapConstant + Copy,
    __args: *mut usize,
    __args_2: *mut *mut HeapConstant,
) -> PairUsizeValueTypeHeapConstant {
    __try_key_extraction_impl_with_arg2_heap_constant_usize(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_holey_float64_constant(
    __with_key: impl Fn(*const usize, *mut usize, *mut *mut HoleyFloat64Constant) -> PairUsizeValueTypeHoleyFloat64Constant
    + Copy,
    __without_key: impl Fn(*mut usize, *mut *mut HoleyFloat64Constant) -> PairUsizeValueTypeHoleyFloat64Constant + Copy,
    __args: *mut usize,
    __args_2: *mut *mut HoleyFloat64Constant,
) -> PairUsizeValueTypeHoleyFloat64Constant {
    __try_key_extraction_impl_with_arg2_holey_float64_constant(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_jit_allocation_ref(
    __with_key: impl Fn(*const usize, *const usize, *mut JitAllocation) -> PairUsizeValueTypeJitAllocation + Copy,
    __without_key: impl Fn(*const usize, *mut JitAllocation) -> PairUsizeValueTypeJitAllocation + Copy,
    __args: *const usize,
    __args_2: *mut JitAllocation,
) -> PairUsizeValueTypeJitAllocation {
    __try_key_extraction_impl_with_arg2_jit_allocation_ref(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_wasm_code_unique_ptr(
    __with_key: impl Fn(
        *const usize,
        *mut usize,
        *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
    ) -> PairUsizeValueTypeWasmCodeUniquePtr
    + Copy,
    __without_key: impl Fn(
        *mut usize,
        *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
    ) -> PairUsizeValueTypeWasmCodeUniquePtr
    + Copy,
    __args: *mut usize,
    __args_2: *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
) -> PairUsizeValueTypeWasmCodeUniquePtr {
    __try_key_extraction_impl_with_arg2_wasm_code_unique_ptr(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_wasm_code_ptr_usize(
    __with_key: impl Fn(*const usize, *mut usize, *mut *mut WasmCode) -> PairUsizeValueTypeWasmCodePtr + Copy,
    __without_key: impl Fn(usize, *mut WasmCode) -> PairUsizeValueTypeWasmCodePtr + Copy,
    __args: *mut usize,
    __args_2: *mut *mut WasmCode,
) -> PairUsizeValueTypeWasmCodePtr {
    __try_key_extraction_impl_with_arg2_wasm_code_ptr(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_usize_ref(
    __with_key: impl Fn(*const usize, *mut pair<usize, JitAllocation>) + Copy,
    __without_key: impl Fn(*mut pair<usize, JitAllocation>) + Copy,
    __args: *mut pair<usize, JitAllocation>,
) {
    __try_key_extraction_impl_usize_ref(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_isolate(
    __with_key: impl Fn(
        *const *mut Isolate,
        piecewise_construct_t,
        *mut tuple_1<*const *mut Isolate>,
        tuple_0,
    ) -> PairIsolateTreeIteratorWasmCompileControls
    + Copy,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1<*const *mut Isolate>,
        tuple_0,
    ) -> PairIsolateTreeIteratorWasmCompileControls
    + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut Isolate>,
    __args_3: tuple_0,
) -> PairIsolateTreeIteratorWasmCompileControls {
    __try_key_extraction_impl_piecewise_construct_t_isolate_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_isolate_2(
    __with_key: impl Fn(
        *const *mut Isolate,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Isolate>,
        *mut tuple_0,
    ) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool>
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Isolate>,
        *mut tuple_0,
    ) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut Isolate>,
    __args_3: *mut tuple_0,
) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> {
    __try_key_extraction_impl_piecewise_construct_t_isolate(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_isolate_move(
    __with_key: impl Fn(
        *const *mut Isolate,
        *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
    ) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool>
    + Copy,
    __without_key: impl Fn(
        *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
    ) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool>
    + Copy,
    __args: *mut pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> {
    __try_key_extraction_impl_isolate_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_address_region(
    __with_key: impl Fn(*const AddressRegion, *const AddressRegion) -> PairAddressRegion + Copy,
    __without_key: impl Fn(AddressRegion) -> PairAddressRegion + Copy,
    __args: *const AddressRegion,
) -> PairAddressRegion {
    __try_key_extraction_impl_address_region(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_address_region_move(
    __with_key: impl Fn(*const AddressRegion, *mut AddressRegion) -> PairAddressRegion + Copy,
    __without_key: impl Fn(AddressRegion) -> PairAddressRegion + Copy,
    __args: *mut AddressRegion,
) -> PairAddressRegion {
    __try_key_extraction_impl_address_region_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_u32_vector(
    __with_key: impl Fn(*const ConstVector<u32>, *mut pair<ConstVector<u32>, *mut Tree>) + Copy,
    __without_key: impl Fn(*mut pair<ConstVector<u32>, *mut Tree>) + Copy,
    __args: *mut pair<ConstVector<u32>, *mut Tree>,
) {
    __try_key_extraction_impl_u32_vector(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_builtin(
    __with_key: HashTableEmplaceUniqueClosureBuiltin,
    __without_key: impl Fn(Builtin) -> PairI32HashNodeHashIterator + Copy,
    __args: *const Builtin,
) -> PairI32HashNodeHashIterator {
    __try_key_extraction_impl_closure(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_builtin_ref(
    __with_key: HashTableEmplaceUniqueClosureBuiltinRef,
    __without_key: impl Fn(Builtin) -> PairI32HashNodeHashIterator + Copy,
    __args: *mut Builtin,
) -> PairI32HashNodeHashIterator {
    __try_key_extraction_impl_closure_ref(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_builtin(
    __with_key: impl Fn(*const Builtin, *mut Builtin) -> PairI32TreeIterator + Copy,
    __without_key: impl Fn(Builtin) -> PairI32TreeIterator + Copy,
    __args: *mut Builtin,
) -> PairI32TreeIterator {
    __try_key_extraction_impl_builtin(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_elements_kind(
    __with_key: impl Fn(*const ElementsKind, *const ElementsKind) -> PairElementsKindTreeIterator + Copy,
    __without_key: impl Fn(ElementsKind) -> PairElementsKindTreeIterator + Copy,
    __args: *const ElementsKind,
) -> PairElementsKindTreeIterator {
    __try_key_extraction_impl_elements_kind_elements_kind(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_closure_elements_kind_move(
    __with_key: impl Fn(*const ElementsKind, *mut ElementsKind) -> PairElementsKindTreeIterator + Copy,
    __without_key: impl Fn(ElementsKind) -> PairElementsKindTreeIterator + Copy,
    __args: *mut ElementsKind,
) -> PairElementsKindTreeIterator {
    __try_key_extraction_impl_elements_kind_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_elements_kind_2(
    __with_key: impl Fn(*const ElementsKind, *const ElementsKind) + Copy,
    __without_key: impl Fn(ElementsKind) + Copy,
    __args: *const ElementsKind,
) {
    __try_key_extraction_impl_elements_kind_void(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_closure_source_text_module(
    __with_key: impl Fn(
        *const Handle<SourceTextModule>,
        *mut Handle<SourceTextModule>,
    ) -> pair<TreeIteratorSourceTextModule, bool>
    + Copy,
    __without_key: impl Fn(*mut Handle<SourceTextModule>) -> pair<TreeIteratorSourceTextModule, bool> + Copy,
    __args: *mut Handle<SourceTextModule>,
) -> pair<TreeIteratorSourceTextModule, bool> {
    __try_key_extraction_impl_source_text_module(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_isolate(
    __with_key: impl Fn(
        *const *mut isolate::Isolate,
        *const pair<*mut isolate::Isolate, HeadAndTail>,
    ) -> PairIsolateTreeIteratorHeadAndTail
    + Copy,
    __without_key: impl Fn(*const pair<*mut isolate::Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail + Copy,
    __args: *const pair<*mut isolate::Isolate, HeadAndTail>,
) -> PairIsolateTreeIteratorHeadAndTail {
    __try_key_extraction_impl_isolate(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_isolate_move_2(
    __with_key: impl Fn(
        *const *mut isolate::Isolate,
        *mut pair<*mut isolate::Isolate, HeadAndTail>,
    ) -> PairIsolateTreeIteratorHeadAndTail
    + Copy,
    __without_key: impl Fn(*mut pair<*mut isolate::Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail + Copy,
    __args: *mut pair<*mut isolate::Isolate, HeadAndTail>,
) -> PairIsolateTreeIteratorHeadAndTail {
    __try_key_extraction_impl_isolate_move_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_label(
    __with_key: impl Fn(
        *const *mut Label,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Label>,
        *mut tuple_0,
    ) -> PairLabelValueType
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Label>,
        *mut tuple_0,
    ) -> PairLabelValueType
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut Label>,
    __args_3: *mut tuple_0,
) -> PairLabelValueType {
    __try_key_extraction_impl_piecewise_construct_t_label(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_root_constant(
    __with_key: impl Fn(*const RootIndex, *mut RootIndex, *mut *mut RootConstant) -> PairRootIndex + Copy,
    __without_key: impl Fn(*mut RootIndex, *mut *mut RootConstant) -> PairRootIndex + Copy,
    __args: *mut RootIndex,
    __args_2: *mut *mut RootConstant,
) -> PairRootIndex {
    __try_key_extraction_impl_with_arg2_root_constant(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_segmented_table_segment(
    __with_key: impl Fn(
        *const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
        *const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    ) -> pair<TreeIteratorSegmentedTableSegment, bool>
    + Copy,
    __without_key: impl Fn(
        SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    ) -> pair<TreeIteratorSegmentedTableSegment, bool>
    + Copy,
    __args: *const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
) -> pair<TreeIteratorSegmentedTableSegment, bool> {
    __try_key_extraction_impl_segmented_table_segment(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_segmented_table_segment_2(
    __with_key: impl Fn(
        *const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
        *const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    ) -> pair<TreeIteratorSegmentedTableSegment_2, bool>
    + Copy,
    __without_key: impl Fn(
        SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    ) -> pair<TreeIteratorSegmentedTableSegment_2, bool>
    + Copy,
    __args: *const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
) -> pair<TreeIteratorSegmentedTableSegment_2, bool> {
    __try_key_extraction_impl_segmented_table_segment_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_closure_segmented_table_segment_3(
    __with_key: impl Fn(
        *const SegmentedTableSegment<JSDispatchEntry, 536870912>,
        *const SegmentedTableSegment<JSDispatchEntry, 536870912>,
    ) -> pair<TreeIteratorSegmentedTableSegment_3, bool>
    + Copy,
    __without_key: impl Fn(
        SegmentedTableSegment<JSDispatchEntry, 536870912>,
    ) -> pair<TreeIteratorSegmentedTableSegment_3, bool>
    + Copy,
    __args: *const SegmentedTableSegment<JSDispatchEntry, 536870912>,
) -> pair<TreeIteratorSegmentedTableSegment_3, bool> {
    __try_key_extraction_impl_segmented_table_segment_3(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_closure_segmented_table_segment_4(
    __with_key: impl Fn(
        *const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
        *const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    ) -> pair<TreeIteratorSegmentedTableSegment_4, bool>
    + Copy,
    __without_key: impl Fn(
        SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    ) -> pair<TreeIteratorSegmentedTableSegment_4, bool>
    + Copy,
    __args: *const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
) -> pair<TreeIteratorSegmentedTableSegment_4, bool> {
    __try_key_extraction_impl_segmented_table_segment_4(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_closure_accessor_pair(
    __with_key: impl Fn(*const Tagged<AccessorPair>, *const Tagged<AccessorPair>) -> pair<TreeIteratorAccessorPair, bool>
    + Copy,
    __without_key: impl Fn(Tagged<AccessorPair>) -> pair<TreeIteratorAccessorPair, bool> + Copy,
    __args: *const Tagged<AccessorPair>,
) -> pair<TreeIteratorAccessorPair, bool> {
    __try_key_extraction_impl_accessor_pair(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_js_prototype(
    __with_key: HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype,
    __without_key: impl Fn(
        TaggedUnion<JSPrototype>,
        NativeContextTagInfo,
    ) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool>
    + Copy,
    __args: TaggedUnion<JSPrototype>,
    __args_2: NativeContextTagInfo,
) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> {
    __try_key_extraction_impl_js_prototype(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_smi(
    __with_key: impl Fn(
        *const TaggedSmi,
        *const piecewise_construct_t,
        *mut tuple_1<*const TaggedSmi>,
        *mut tuple_0,
    ) -> PairSmiValueType
    + Copy,
    __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const TaggedSmi>, *mut tuple_0) -> PairSmiValueType
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const TaggedSmi>,
    __args_3: *mut tuple_0,
) -> PairSmiValueType {
    __try_key_extraction_impl_piecewise_construct_t_smi(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_u32_smi(
    __with_key: impl Fn(*const TaggedSmi, *mut TaggedSmi, *mut u32) -> PairSmiValueType + Copy,
    __without_key: impl Fn(*mut TaggedSmi, *mut u32) -> PairSmiValueType + Copy,
    __args: *mut TaggedSmi,
    __args_2: *mut u32,
) -> PairSmiValueType {
    __try_key_extraction_impl_with_arg2_u32_smi(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_variable(
    __with_key: impl Fn(*const *mut variables::Variable, *mut *mut variables::Variable) -> PairVariablePtrTreeIterator
    + Copy,
    __without_key: impl Fn(*mut variables::Variable) -> PairVariablePtrTreeIterator + Copy,
    __args: *mut *mut variables::Variable,
) -> PairVariablePtrTreeIterator {
    __try_key_extraction_impl_variable(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_zone(
    __with_key: impl Fn(*const *mut Zone, *mut pair<*mut Zone, usize>) -> PairZone + Copy,
    __without_key: impl Fn(pair<*mut Zone, usize>) -> PairZone + Copy,
    __args: *mut pair<*mut Zone, usize>,
) -> PairZone {
    __try_key_extraction_impl_zone(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_binary_operation_source_ranges(
    __with_key: impl Fn(
        *const *mut ZoneObject,
        *mut *mut BinaryOperation,
        *mut *mut BinaryOperationSourceRanges,
    ) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut BinaryOperation, *mut *mut BinaryOperationSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut BinaryOperation,
    __args_2: *mut *mut BinaryOperationSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_binary_operation_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_block_source_ranges(
    __with_key: impl Fn(*const *mut ZoneObject, *mut *mut ast::Block, *mut *mut BlockSourceRanges) -> PairZoneObject + Copy,
    __without_key: impl Fn(*mut *mut ast::Block, *mut *mut BlockSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut ast::Block,
    __args_2: *mut *mut BlockSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_block_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_case_clause_source_ranges(
    __with_key: impl Fn(*const *mut ZoneObject, *mut *mut CaseClause, *mut *mut CaseClauseSourceRanges) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut CaseClause, *mut *mut CaseClauseSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut CaseClause,
    __args_2: *mut *mut CaseClauseSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_case_clause_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_conditional_source_ranges(
    __with_key: impl Fn(*const *mut ZoneObject, *mut *mut Conditional, *mut *mut ConditionalSourceRanges) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut Conditional, *mut *mut ConditionalSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut Conditional,
    __args_2: *mut *mut ConditionalSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_conditional_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_conditional_chain_source_ranges(
    __with_key: impl Fn(
        *const *mut ZoneObject,
        *mut *mut ConditionalChain,
        *mut *mut ConditionalChainSourceRanges,
    ) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut ConditionalChain, *mut *mut ConditionalChainSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut ConditionalChain,
    __args_2: *mut *mut ConditionalChainSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_conditional_chain_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_expression_source_ranges(
    __with_key: impl Fn(*const *mut ZoneObject, *mut *mut Expression, *mut *mut ExpressionSourceRanges) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut Expression, *mut *mut ExpressionSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut Expression,
    __args_2: *mut *mut ExpressionSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_expression_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_function_literal_source_ranges(
    __with_key: impl Fn(
        *const *mut ZoneObject,
        *mut *mut FunctionLiteral,
        *mut *mut FunctionLiteralSourceRanges,
    ) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut FunctionLiteral, *mut *mut FunctionLiteralSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut FunctionLiteral,
    __args_2: *mut *mut FunctionLiteralSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_function_literal_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_if_statement_source_ranges(
    __with_key: impl Fn(*const *mut ZoneObject, *mut *mut IfStatement, *mut *mut IfStatementSourceRanges) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut IfStatement, *mut *mut IfStatementSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut IfStatement,
    __args_2: *mut *mut IfStatementSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_if_statement_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_iteration_statement_source_ranges(
    __with_key: impl Fn(
        *const *mut ZoneObject,
        *mut *mut IterationStatement,
        *mut *mut IterationStatementSourceRanges,
    ) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut IterationStatement, *mut *mut IterationStatementSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut IterationStatement,
    __args_2: *mut *mut IterationStatementSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_iteration_statement_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_jump_statement_source_ranges(
    __with_key: impl Fn(
        *const *mut ZoneObject,
        *mut *mut JumpStatement,
        *mut *mut JumpStatementSourceRanges,
    ) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut JumpStatement, *mut *mut JumpStatementSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut JumpStatement,
    __args_2: *mut *mut JumpStatementSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_jump_statement_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_nary_operation_source_ranges(
    __with_key: impl Fn(
        *const *mut ZoneObject,
        *mut *mut NaryOperation,
        *mut *mut NaryOperationSourceRanges,
    ) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut NaryOperation, *mut *mut NaryOperationSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut NaryOperation,
    __args_2: *mut *mut NaryOperationSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_nary_operation_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_suspend_source_ranges(
    __with_key: impl Fn(*const *mut ZoneObject, *mut *mut Suspend, *mut *mut SuspendSourceRanges) -> PairZoneObject + Copy,
    __without_key: impl Fn(*mut *mut Suspend, *mut *mut SuspendSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut Suspend,
    __args_2: *mut *mut SuspendSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_suspend_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_switch_statement_source_ranges(
    __with_key: impl Fn(
        *const *mut ZoneObject,
        *mut *mut SwitchStatement,
        *mut *mut SwitchStatementSourceRanges,
    ) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut SwitchStatement, *mut *mut SwitchStatementSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut SwitchStatement,
    __args_2: *mut *mut SwitchStatementSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_switch_statement_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_throw_source_ranges(
    __with_key: impl Fn(*const *mut ZoneObject, *mut *mut Throw, *mut *mut ThrowSourceRanges) -> PairZoneObject + Copy,
    __without_key: impl Fn(*mut *mut Throw, *mut *mut ThrowSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut Throw,
    __args_2: *mut *mut ThrowSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_throw_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_try_catch_statement_source_ranges(
    __with_key: impl Fn(
        *const *mut ZoneObject,
        *mut *mut TryCatchStatement,
        *mut *mut TryCatchStatementSourceRanges,
    ) -> PairZoneObject
    + Copy,
    __without_key: impl Fn(*mut *mut TryCatchStatement, *mut *mut TryCatchStatementSourceRanges) -> PairZoneObject + Copy,
    __args: *mut *mut TryCatchStatement,
    __args_2: *mut *mut TryCatchStatementSourceRanges,
) -> PairZoneObject {
    __try_key_extraction_impl_try_catch_statement_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_try_finally_statement_source_ranges(
    __with_key: impl Fn(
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
    __try_key_extraction_impl_try_finally_statement_source_ranges(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_move_key(
    __with_key: impl Fn(*const MoveKey, *mut pair<MoveKey, MigrateMovesDummy>) -> PairMoveKeyMigrateMovesDummy + Copy,
    __without_key: impl Fn(*mut pair<MoveKey, MigrateMovesDummy>) -> PairMoveKeyMigrateMovesDummy + Copy,
    __args: *mut pair<MoveKey, MigrateMovesDummy>,
) -> PairMoveKeyMigrateMovesDummy {
    __try_key_extraction_impl_move_key(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_move_key_2(
    __with_key: impl Fn(*const MoveKey, *mut pair<MoveKey, usize>) -> PairMoveKeyUsize + Copy,
    __without_key: impl Fn(*mut pair<MoveKey, usize>) -> PairMoveKeyUsize + Copy,
    __args: *mut pair<MoveKey, usize>,
) -> PairMoveKeyUsize {
    __try_key_extraction_impl_move_key_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_migrate_moves_dummy(
    __with_key: impl Fn(*const MoveKey, *mut MoveKey, *mut MigrateMovesDummy) -> PairMoveKeyMigrateMovesDummy + Copy,
    __without_key: impl Fn(*mut MoveKey, *mut MigrateMovesDummy) -> PairMoveKeyMigrateMovesDummy + Copy,
    __args: *mut MoveKey,
    __args_2: *mut MigrateMovesDummy,
) -> PairMoveKeyMigrateMovesDummy {
    __try_key_extraction_impl_with_arg2_migrate_moves_dummy(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_i32_move_key(
    __with_key: impl Fn(*const MoveKey, *mut MoveKey, *mut i32) -> PairMoveKeyUsize + Copy,
    __without_key: impl Fn(*mut MoveKey, *mut i32) -> PairMoveKeyUsize + Copy,
    __args: *mut MoveKey,
    __args_2: *mut i32,
) -> PairMoveKeyUsize {
    __try_key_extraction_impl_with_arg2_i32_move_key(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_basic_block(
    __with_key: impl Fn(
        *const *mut schedule::BasicBlock,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut schedule::BasicBlock>,
        *mut tuple_0,
    ) -> PairBasicBlockValueType
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut schedule::BasicBlock>,
        *mut tuple_0,
    ) -> PairBasicBlockValueType
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut schedule::BasicBlock>,
    __args_3: *mut tuple_0,
) -> PairBasicBlockValueType {
    __try_key_extraction_impl_piecewise_construct_t_basic_block(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_code_assembler_variable_impl_2(
    __with_key: impl Fn(
        *const *mut CodeAssemblerVariableImpl,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut CodeAssemblerVariableImpl>,
        *mut tuple_0,
    ) -> PairCodeAssemblerVariableImplValueTypeVector
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut CodeAssemblerVariableImpl>,
        *mut tuple_0,
    ) -> PairCodeAssemblerVariableImplValueTypeVector
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut CodeAssemblerVariableImpl>,
    __args_3: *mut tuple_0,
) -> PairCodeAssemblerVariableImplValueTypeVector {
    __try_key_extraction_impl_piecewise_construct_t_code_assembler_variable_impl(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_code_assembler_variable_impl(
    __with_key: impl Fn(
        *const *mut CodeAssemblerVariableImpl,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut CodeAssemblerVariableImpl>,
        *mut tuple_0,
    ) -> PairCodeAssemblerVariableImplValueType
    + Copy,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1<*const *mut CodeAssemblerVariableImpl>,
        tuple_0,
    ) -> PairCodeAssemblerVariableImplValueType
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut CodeAssemblerVariableImpl>,
    __args_3: *mut tuple_0,
) -> PairCodeAssemblerVariableImplValueType {
    __try_key_extraction_impl_piecewise_construct_t_code_assembler_variable_impl_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_code_assembler_variable_impl(
    __with_key: impl Fn(
        *const *mut CodeAssemblerVariableImpl,
        *const *mut CodeAssemblerVariableImpl,
    ) -> PairCodeAssemblerVariableImplTreeIterator
    + Copy,
    __without_key: impl Fn(*const *mut CodeAssemblerVariableImpl) -> PairCodeAssemblerVariableImplTreeIterator + Copy,
    __args: *const *mut CodeAssemblerVariableImpl,
) -> PairCodeAssemblerVariableImplTreeIterator {
    __try_key_extraction_impl_code_assembler_variable_impl(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_heap_constant_heap_object_ref(
    __with_key: impl Fn(*const HeapObjectRef, *mut HeapObjectRef, *mut *mut HeapConstant) -> PairHeapObjectRefHeapConstant
    + Copy,
    __without_key: impl Fn(*mut HeapObjectRef, *mut *mut HeapConstant) -> PairHeapObjectRefHeapConstant + Copy,
    __args: *mut HeapObjectRef,
    __args_2: *mut *mut HeapConstant,
) -> PairHeapObjectRefHeapConstant {
    __try_key_extraction_impl_with_arg2_heap_constant_heap_object_ref(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_trusted_constant(
    __with_key: impl Fn(
        *const HeapObjectRef,
        *mut HeapObjectRef,
        *mut *mut TrustedConstant,
    ) -> PairHeapObjectRefTrustedConstant
    + Copy,
    __without_key: impl Fn(*mut HeapObjectRef, *mut *mut TrustedConstant) -> PairHeapObjectRefTrustedConstant + Copy,
    __args: *mut HeapObjectRef,
    __args_2: *mut *mut TrustedConstant,
) -> PairHeapObjectRefTrustedConstant {
    __try_key_extraction_impl_with_arg2_trusted_constant(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_instruction_operand_ptr(
    __with_key: impl Fn(
        *const *mut InstructionOperand,
        *mut pair<*mut InstructionOperand, *mut UsePosition>,
    ) -> PairInstructionOperandPtr
    + Copy,
    __without_key: impl Fn(*mut pair<*mut InstructionOperand, *mut UsePosition>) -> PairInstructionOperandPtr + Copy,
    __args: *mut pair<*mut InstructionOperand, *mut UsePosition>,
) -> PairInstructionOperandPtr {
    __try_key_extraction_impl_instruction_operand_pair(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_instruction_operand_pair(
    __with_key: impl Fn(
        *const InstructionOperand,
        *const pair<InstructionOperand, *mut Assessment>,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    __without_key: impl Fn(*const pair<InstructionOperand, *mut Assessment>) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    __args: *const pair<InstructionOperand, *mut Assessment>,
) -> PairInstructionOperandValueTypeAssessment {
    __try_key_extraction_impl_instruction_operand_instruction_operand(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_instruction_operand(
    __with_key: impl Fn(
        *const InstructionOperand,
        *const piecewise_construct_t,
        *mut tuple_1<*const InstructionOperand>,
        *mut tuple_0,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const InstructionOperand>,
        *mut tuple_0,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const InstructionOperand>,
    __args_3: *mut tuple_0,
) -> PairInstructionOperandValueTypeAssessment {
    __try_key_extraction_impl_piecewise_construct_t_instruction_operand(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_instruction_operand_pair_move(
    __with_key: impl Fn(*const InstructionOperand, *mut pair<InstructionOperand, i32>) -> PairInstructionOperandValueTypeI32
    + Copy,
    __without_key: impl Fn(*mut pair<InstructionOperand, i32>) -> PairInstructionOperandValueTypeI32 + Copy,
    __args: *mut pair<InstructionOperand, i32>,
) -> PairInstructionOperandValueTypeI32 {
    __try_key_extraction_impl_instruction_operand_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_instruction_operand_pair_move_2(
    __with_key: impl Fn(
        *const InstructionOperand,
        *mut pair<InstructionOperand, *mut Assessment>,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    __without_key: impl Fn(*mut pair<InstructionOperand, *mut Assessment>) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    __args: *mut pair<InstructionOperand, *mut Assessment>,
) -> PairInstructionOperandValueTypeAssessment {
    __try_key_extraction_impl_instruction_operand_move_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_closure_instruction_operand_pair_move_3(
    __with_key: impl Fn(
        *const InstructionOperand,
        *mut pair<InstructionOperand, *mut FinalAssessment>,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    __without_key: impl Fn(*mut pair<InstructionOperand, *mut FinalAssessment>) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    __args: *mut pair<InstructionOperand, *mut FinalAssessment>,
) -> PairInstructionOperandValueTypeAssessment {
    __try_key_extraction_impl_instruction_operand_move_3(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_closure_instruction_operand_pair_move_4(
    __with_key: impl Fn(
        *const InstructionOperand,
        *mut pair<InstructionOperand, *mut PendingAssessment>,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    __without_key: impl Fn(
        *mut pair<InstructionOperand, *mut PendingAssessment>,
    ) -> PairInstructionOperandValueTypeAssessment
    + Copy,
    __args: *mut pair<InstructionOperand, *mut PendingAssessment>,
) -> PairInstructionOperandValueTypeAssessment {
    __try_key_extraction_impl_instruction_operand_move_4(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_closure_instruction_operand_pair_2(
    __with_key: impl Fn(*const InstructionOperand, *const pair<InstructionOperand, *mut Assessment>) + Copy,
    __without_key: impl Fn(*const pair<InstructionOperand, *mut Assessment>) + Copy,
    __args: *const pair<InstructionOperand, *mut Assessment>,
) {
    __try_key_extraction_impl_instruction_operand_void(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    );
}

pub unsafe fn __try_key_extraction_closure_instruction_operand(
    __with_key: impl Fn(*const InstructionOperand, *const InstructionOperand) + Copy,
    __without_key: impl Fn(*const InstructionOperand) + Copy,
    __args: *const InstructionOperand,
) {
    __try_key_extraction_impl_instruction_operand(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_closure_js_inlining_heuristic_candidate(
    __with_key: impl Fn(
        *const JSInliningHeuristicCandidate,
        *const JSInliningHeuristicCandidate,
    ) -> PairJSInliningHeuristicCandidateTreeIterator
    + Copy,
    __without_key: impl Fn(*const JSInliningHeuristicCandidate) -> PairJSInliningHeuristicCandidateTreeIterator + Copy,
    __args: *const JSInliningHeuristicCandidate,
) -> PairJSInliningHeuristicCandidateTreeIterator {
    __try_key_extraction_impl_js_inlining_heuristic_candidate(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_closure_map_ref(
    __with_key: impl Fn(*const MapRef, *mut pair<MapRef, ZoneVector<MapRef>>) -> pair<TreeIteratorMapRefZoneVector, bool>
    + Copy,
    __without_key: impl Fn(*mut pair<MapRef, ZoneVector<MapRef>>) -> pair<TreeIteratorMapRefZoneVector, bool> + Copy,
    __args: *mut pair<MapRef, ZoneVector<MapRef>>,
) -> pair<TreeIteratorMapRefZoneVector, bool> {
    __try_key_extraction_impl_map_ref(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_node_tuple(
    __with_key: impl Fn(
        *const *mut Node,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Node>,
        *mut tuple_0,
    ) -> PairNodeValueTypeFieldInfo_2
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Node>,
        *mut tuple_0,
    ) -> PairNodeValueTypeFieldInfo_2
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut Node>,
    __args_3: *mut tuple_0,
) -> PairNodeValueTypeFieldInfo_2 {
    __try_key_extraction_impl_piecewise_construct_t_node_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_node_tuple_2(
    __with_key: impl Fn(
        *const *mut Node,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Node>,
        *mut tuple_0,
    ) -> pair<TreeIteratorMapRefZoneCompactSet, bool>
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Node>,
        *mut tuple_0,
    ) -> pair<TreeIteratorMapRefZoneCompactSet, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut Node>,
    __args_3: *mut tuple_0,
) -> pair<TreeIteratorMapRefZoneCompactSet, bool> {
    __try_key_extraction_impl_piecewise_construct_t_node(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_node_move(
    __with_key: impl Fn(
        *const *mut Node,
        *mut pair<*mut Node, ZoneCompactSet<MapRef>>,
    ) -> pair<TreeIteratorMapRefZoneCompactSet, bool>
    + Copy,
    __without_key: impl Fn(*mut pair<*mut Node, ZoneCompactSet<MapRef>>) -> pair<TreeIteratorMapRefZoneCompactSet, bool>
    + Copy,
    __args: *mut pair<*mut Node, ZoneCompactSet<MapRef>>,
) -> pair<TreeIteratorMapRefZoneCompactSet, bool> {
    __try_key_extraction_impl_node_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_node_move_2(
    __with_key: impl Fn(*const *mut Node, *mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2
    + Copy,
    __without_key: impl Fn(*mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2 + Copy,
    __args: *mut pair<*mut Node, LoadEliminationFieldInfo>,
) -> PairNodeValueTypeFieldInfo_2 {
    __try_key_extraction_impl_node_move_3(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_node_ref(
    __with_key: impl Fn(
        *const *mut Node,
        *mut pair<*mut Node, ZoneCompactSet<MapRef>>,
    ) -> pair<TreeIteratorMapRefZoneCompactSet, bool>
    + Copy,
    __without_key: impl Fn(*mut pair<*mut Node, ZoneCompactSet<MapRef>>) -> pair<TreeIteratorMapRefZoneCompactSet, bool>
    + Copy,
    __args: *mut pair<*mut Node, ZoneCompactSet<MapRef>>,
) -> pair<TreeIteratorMapRefZoneCompactSet, bool> {
    __try_key_extraction_impl_node_ref(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_node_move_3(
    __with_key: impl Fn(*const *mut Node, *mut pair<*mut Node, NodeVector>) -> PairNodeValueTypeNodeVector + Copy,
    __without_key: impl Fn(*mut pair<*mut Node, NodeVector>) -> PairNodeValueTypeNodeVector + Copy,
    __args: *mut pair<*mut Node, NodeVector>,
) -> PairNodeValueTypeNodeVector {
    __try_key_extraction_impl_node_move_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_node_ref_2(
    __with_key: impl Fn(*const *mut Node, *mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2
    + Copy,
    __without_key: impl Fn(*mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2 + Copy,
    __args: *mut pair<*mut Node, LoadEliminationFieldInfo>,
) -> PairNodeValueTypeFieldInfo_2 {
    __try_key_extraction_impl_node_ref_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_field_info_ref(
    __with_key: impl Fn(*const *mut Node, *mut *mut Node, *mut CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo
    + Copy,
    __without_key: impl Fn(*mut *mut Node, *mut CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo + Copy,
    __args: *mut *mut Node,
    __args_2: *mut CsaLoadEliminationFieldInfo,
) -> PairNodeValueTypeFieldInfo {
    __try_key_extraction_impl_with_arg2_field_info_ref(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_node_persistent_map_ref_node(
    __with_key: impl Fn(
        *const *mut Node,
        *mut *mut Node,
        *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeNode, bool>
    + Copy,
    __without_key: impl Fn(
        *mut *mut Node,
        *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeNode, bool>
    + Copy,
    __args: *mut *mut Node,
    __args_2: *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
) -> pair<TreeIteratorNodeNode, bool> {
    __try_key_extraction_impl_with_arg2_node_persistent_map_ref_node(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_field_or_element_value_ref(
    __with_key: impl Fn(*const *mut Node, *mut *mut Node, *mut FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue
    + Copy,
    __without_key: impl Fn(*mut *mut Node, *mut FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue + Copy,
    __args: *mut *mut Node,
    __args_2: *mut FieldOrElementValue,
) -> PairNodeValueTypeFieldOrElementValue {
    __try_key_extraction_impl_with_arg2_field_or_element_value_ref(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_field_info(
    __with_key: impl Fn(
        *const *mut Node,
        *const *mut Node,
        *const CsaLoadEliminationFieldInfo,
    ) -> PairNodeValueTypeFieldInfo
    + Copy,
    __without_key: impl Fn(*const *mut Node, *const CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo + Copy,
    __args: *const *mut Node,
    __args_2: *const CsaLoadEliminationFieldInfo,
) -> PairNodeValueTypeFieldInfo {
    __try_key_extraction_impl_with_arg2_field_info(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_node_persistent_map_node(
    __with_key: impl Fn(
        *const *mut Node,
        *const *mut Node,
        *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeNode, bool>
    + Copy,
    __without_key: impl Fn(
        *const *mut Node,
        *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    ) -> pair<TreeIteratorNodeNode, bool>
    + Copy,
    __args: *const *mut Node,
    __args_2: *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
) -> pair<TreeIteratorNodeNode, bool> {
    __try_key_extraction_impl_with_arg2_node_persistent_map_node(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_field_or_element_value(
    __with_key: impl Fn(
        *const *mut Node,
        *const *mut Node,
        *const FieldOrElementValue,
    ) -> PairNodeValueTypeFieldOrElementValue
    + Copy,
    __without_key: impl Fn(*const *mut Node, *const FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue + Copy,
    __args: *const *mut Node,
    __args_2: *const FieldOrElementValue,
) -> PairNodeValueTypeFieldOrElementValue {
    __try_key_extraction_impl_with_arg2_field_or_element_value(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_rpo_number_tuple_2(
    __with_key: impl Fn(
        *const RpoNumber,
        *const piecewise_construct_t,
        *mut tuple_1<*const RpoNumber>,
        *mut tuple_0,
    ) -> PairRpoNumberValueTypeDelayedAssessments
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const RpoNumber>,
        *mut tuple_0,
    ) -> PairRpoNumberValueTypeDelayedAssessments
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const RpoNumber>,
    __args_3: *mut tuple_0,
) -> PairRpoNumberValueTypeDelayedAssessments {
    __try_key_extraction_impl_piecewise_construct_t_rpo_number_tuple_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_rpo_number_tuple(
    __with_key: impl Fn(
        *const RpoNumber,
        *const piecewise_construct_t,
        *mut tuple_1<*const RpoNumber>,
        *mut tuple_0,
    ) -> PairRpoNumberValueTypeBlockAssessments
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const RpoNumber>,
        *mut tuple_0,
    ) -> PairRpoNumberValueTypeBlockAssessments
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const RpoNumber>,
    __args_3: *mut tuple_0,
) -> PairRpoNumberValueTypeBlockAssessments {
    __try_key_extraction_impl_piecewise_construct_t_rpo_number_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_rpo_number_move(
    __with_key: impl Fn(
        *const RpoNumber,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut RpoNumber>,
        *mut tuple_0,
    ) -> PairRpoNumberValueTypeBlockAssessments
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut RpoNumber>,
        *mut tuple_0,
    ) -> PairRpoNumberValueTypeBlockAssessments
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut RpoNumber>,
    __args_3: *mut tuple_0,
) -> PairRpoNumberValueTypeBlockAssessments {
    __try_key_extraction_impl_piecewise_construct_t_rpo_number_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_rpo_number(
    __with_key: impl Fn(*const RpoNumber, *const RpoNumber) -> PairRpoNumberTreeIterator + Copy,
    __without_key: impl Fn(*const RpoNumber) -> PairRpoNumberTreeIterator + Copy,
    __args: *const RpoNumber,
) -> PairRpoNumberTreeIterator {
    __try_key_extraction_impl_rpo_number(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_rpo_number_move(
    __with_key: impl Fn(*const RpoNumber, *mut RpoNumber) -> PairRpoNumberTreeIterator + Copy,
    __without_key: impl Fn(RpoNumber) -> PairRpoNumberTreeIterator + Copy,
    __args: *mut RpoNumber,
) -> PairRpoNumberTreeIterator {
    __try_key_extraction_impl_rpo_number_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_top_level_live_range(
    __with_key: impl Fn(
        *const *mut TopLevelLiveRange,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut TopLevelLiveRange>,
        *mut tuple_1_2<*mut i32>,
    ) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut TopLevelLiveRange>,
        *mut tuple_1_2<*mut i32>,
    ) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut TopLevelLiveRange>,
    __args_3: *mut tuple_1_2<*mut i32>,
) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote {
    __try_key_extraction_impl_piecewise_construct_t_top_level_live_range(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_top_level_live_range(
    __with_key: impl Fn(
        *const *mut TopLevelLiveRange,
        *mut pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
    ) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy
    + Copy,
    __without_key: impl Fn(
        *mut pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
    ) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy
    + Copy,
    __args: *mut pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy {
    __try_key_extraction_impl_top_level_live_range(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_top_level_live_range_2(
    __with_key: impl Fn(
        *const *mut TopLevelLiveRange,
        *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    ) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote
    + Copy,
    __without_key: impl Fn(
        *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    ) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote
    + Copy,
    __args: *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote {
    __try_key_extraction_impl_top_level_live_range_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_top_level_live_range_3(
    __with_key: impl Fn(*const *mut TopLevelLiveRange, *mut pair<*mut TopLevelLiveRange, i32>) -> PairTopLevelLiveRangeI32
    + Copy,
    __without_key: impl Fn(*mut pair<*mut TopLevelLiveRange, i32>) -> PairTopLevelLiveRangeI32 + Copy,
    __args: *mut pair<*mut TopLevelLiveRange, i32>,
) -> PairTopLevelLiveRangeI32 {
    __try_key_extraction_impl_top_level_live_range_3(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_choose_one_of_two_predecessor_states_dummy(
    __with_key: impl Fn(
        *const *mut TopLevelLiveRange,
        *mut *mut TopLevelLiveRange,
        *mut ChooseOneOfTwoPredecessorStatesDummy,
    ) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy
    + Copy,
    __without_key: impl Fn(
        *mut *mut TopLevelLiveRange,
        *mut ChooseOneOfTwoPredecessorStatesDummy,
    ) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy
    + Copy,
    __args: *mut *mut TopLevelLiveRange,
    __args_2: *mut ChooseOneOfTwoPredecessorStatesDummy,
) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy {
    __try_key_extraction_impl_with_arg2_choose_one_of_two_predecessor_states_dummy(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_allocated_operand(
    __with_key: impl Fn(
        *const *mut TopLevelLiveRange,
        *mut *mut TopLevelLiveRange,
        *mut *mut AllocatedOperand,
    ) -> PairTopLevelLiveRangeAllocatedOperand
    + Copy,
    __without_key: impl Fn(*mut *mut TopLevelLiveRange, *mut *mut AllocatedOperand) -> PairTopLevelLiveRangeAllocatedOperand
    + Copy,
    __args: *mut *mut TopLevelLiveRange,
    __args_2: *mut *mut AllocatedOperand,
) -> PairTopLevelLiveRangeAllocatedOperand {
    __try_key_extraction_impl_with_arg2_allocated_operand(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_i32_top_level_live_range(
    __with_key: impl Fn(*const *mut TopLevelLiveRange, *mut *mut TopLevelLiveRange, *mut i32) -> PairTopLevelLiveRangeI32
    + Copy,
    __without_key: impl Fn(*mut *mut TopLevelLiveRange, *mut i32) -> PairTopLevelLiveRangeI32 + Copy,
    __args: *mut *mut TopLevelLiveRange,
    __args_2: *mut i32,
) -> PairTopLevelLiveRangeI32 {
    __try_key_extraction_impl_with_arg2_i32_top_level_live_range(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_i32_ref_top_level_live_range(
    __with_key: impl Fn(*const *mut TopLevelLiveRange, *const *mut TopLevelLiveRange, *mut i32) -> PairTopLevelLiveRangeI32
    + Copy,
    __without_key: impl Fn(*const *mut TopLevelLiveRange, *mut i32) -> PairTopLevelLiveRangeI32 + Copy,
    __args: *const *mut TopLevelLiveRange,
    __args_2: *mut i32,
) -> PairTopLevelLiveRangeI32 {
    __try_key_extraction_impl_with_arg2_i32_ref_top_level_live_range(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_node(
    __with_key: impl Fn(*const Variable, *const Variable, *const *mut Node) -> PairVariableValueType + Copy,
    __without_key: impl Fn(*const Variable, *const *mut Node) -> PairVariableValueType + Copy,
    __args: *const Variable,
    __args_2: *const *mut Node,
) -> PairVariableValueType {
    __try_key_extraction_impl_with_arg2_node(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_node_ref(
    __with_key: impl Fn(*const Variable, *mut Variable, *mut *mut Node) -> PairVariableValueType + Copy,
    __without_key: impl Fn(*mut Variable, *mut *mut Node) -> PairVariableValueType + Copy,
    __args: *mut Variable,
    __args_2: *mut *mut Node,
) -> PairVariableValueType {
    __try_key_extraction_impl_with_arg2_node_ref(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_op_index(
    __with_key: impl Fn(*const OpIndex, *const pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex + Copy,
    __without_key: impl Fn(pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex + Copy,
    __args: *const pair<OpIndex, OpIndex>,
) -> PairOpIndexValueTypeOpIndex {
    __try_key_extraction_impl_op_index(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_op_index(
    __with_key: impl Fn(
        *const OpIndex,
        piecewise_construct_t,
        *mut tuple_1<*const OpIndex>,
        tuple_0,
    ) -> PairOpIndexValueTypeOpIndex
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const OpIndex>, tuple_0) -> PairOpIndexValueTypeOpIndex + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const OpIndex>,
    __args_3: tuple_0,
) -> PairOpIndexValueTypeOpIndex {
    __try_key_extraction_impl_piecewise_construct_t_op_index_3(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_op_index_2(
    __with_key: impl Fn(
        *const OpIndex,
        *const piecewise_construct_t,
        *mut tuple_1<*const OpIndex>,
        *mut tuple_0,
    ) -> PairOpIndexValueTypeUsize
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const OpIndex>,
        *mut tuple_0,
    ) -> PairOpIndexValueTypeUsize
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const OpIndex>,
    __args_3: *mut tuple_0,
) -> PairOpIndexValueTypeUsize {
    __try_key_extraction_impl_piecewise_construct_t_op_index(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_op_index_3(
    __with_key: impl Fn(
        *const OpIndex,
        *const piecewise_construct_t,
        *mut tuple_1<*const OpIndex>,
        *mut tuple_0,
    ) -> PairOpIndexValueTypeOpIndexMap
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const OpIndex>,
        *mut tuple_0,
    ) -> PairOpIndexValueTypeOpIndexMap
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const OpIndex>,
    __args_3: *mut tuple_0,
) -> PairOpIndexValueTypeOpIndexMap {
    __try_key_extraction_impl_piecewise_construct_t_op_index_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_op_index_move(
    __with_key: impl Fn(*const OpIndex, *mut pair<OpIndex, usize>) -> PairOpIndexValueTypeUsize + Copy,
    __without_key: impl Fn(*mut pair<OpIndex, usize>) -> PairOpIndexValueTypeUsize + Copy,
    __args: *mut pair<OpIndex, usize>,
) -> PairOpIndexValueTypeUsize {
    __try_key_extraction_impl_op_index_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_op_index_move_2(
    __with_key: impl Fn(*const OpIndex, *mut pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex + Copy,
    __without_key: impl Fn(pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex + Copy,
    __args: *mut pair<OpIndex, OpIndex>,
) -> PairOpIndexValueTypeOpIndex {
    __try_key_extraction_impl_op_index_move_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_store_op(
    __with_key: impl Fn(*const StoreLoadInfo<StoreOp>, *const StoreLoadInfo<StoreOp>) -> pair<TreeIteratorStoreOp, bool>
    + Copy,
    __without_key: impl Fn(*const StoreLoadInfo<StoreOp>) -> pair<TreeIteratorStoreOp, bool> + Copy,
    __args: *const StoreLoadInfo<StoreOp>,
) -> pair<TreeIteratorStoreOp, bool> {
    __try_key_extraction_impl_store_op(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_basic_block_move(
    __with_key: impl Fn(*const *mut BasicBlock, *mut *mut BasicBlock) -> PairBasicBlockTreeIterator + Copy,
    __without_key: impl Fn(*mut BasicBlock) -> PairBasicBlockTreeIterator + Copy,
    __args: *mut *mut BasicBlock,
) -> PairBasicBlockTreeIterator {
    __try_key_extraction_impl_basic_block_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_basic_block(
    __with_key: impl Fn(*const *mut BasicBlock, *const *mut BasicBlock) + Copy,
    __without_key: impl Fn(*mut BasicBlock) + Copy,
    __args: *const *mut BasicBlock,
) {
    __try_key_extraction_impl_basic_block(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_inlined_allocation(
    __with_key: impl Fn(
        *const *mut InlinedAllocation,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut InlinedAllocation>,
        *mut tuple_1_2<*mut *mut Zone>,
    ) -> pair<TreeIteratorInlinedAllocation, bool>
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut InlinedAllocation>,
        *mut tuple_1_2<*mut *mut Zone>,
    ) -> pair<TreeIteratorInlinedAllocation, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut InlinedAllocation>,
    __args_3: *mut tuple_1_2<*mut *mut Zone>,
) -> pair<TreeIteratorInlinedAllocation, bool> {
    __try_key_extraction_impl_piecewise_construct_t_inlined_allocation(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_zone(
    __with_key: impl Fn(
        *const *mut InlinedAllocation,
        *mut *mut InlinedAllocation,
        *mut *mut Zone,
    ) -> pair<TreeIteratorInlinedAllocation, bool>
    + Copy,
    __without_key: impl Fn(*mut *mut InlinedAllocation, *mut *mut Zone) -> pair<TreeIteratorInlinedAllocation, bool> + Copy,
    __args: *mut *mut InlinedAllocation,
    __args_2: *mut *mut Zone,
) -> pair<TreeIteratorInlinedAllocation, bool> {
    __try_key_extraction_impl_with_arg2_zone(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_closure_inlined_allocation(
    __with_key: impl Fn(*const *mut InlinedAllocation, *const *mut InlinedAllocation) -> PairInlinedAllocationTreeIterator
    + Copy,
    __without_key: impl Fn(*const *mut InlinedAllocation) -> PairInlinedAllocationTreeIterator + Copy,
    __args: *const *mut InlinedAllocation,
) -> PairInlinedAllocationTreeIterator {
    __try_key_extraction_impl_inlined_allocation_inlined_allocation(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_closure_inlined_allocation_2(
    __with_key: impl Fn(*const *mut InlinedAllocation, *const *mut InlinedAllocation) + Copy,
    __without_key: impl Fn(*const *mut InlinedAllocation) + Copy,
    __args: *const *mut InlinedAllocation,
) {
    __try_key_extraction_impl_inlined_allocation_void(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_closure_property_key(
    __with_key: impl Fn(*const PropertyKey, *const PropertyKey) -> PairPropertyKeyTreeIterator + Copy,
    __without_key: impl Fn(*const PropertyKey) -> PairPropertyKeyTreeIterator + Copy,
    __args: *const PropertyKey,
) -> PairPropertyKeyTreeIterator {
    __try_key_extraction_impl_property_key_property_key(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_closure_property_key_move(
    __with_key: impl Fn(*const PropertyKey, *mut PropertyKey) -> PairPropertyKeyTreeIterator + Copy,
    __without_key: impl Fn(*mut PropertyKey) -> PairPropertyKeyTreeIterator + Copy,
    __args: *mut PropertyKey,
) -> PairPropertyKeyTreeIterator {
    __try_key_extraction_impl_property_key_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_property_key_2(
    __with_key: impl Fn(*const PropertyKey, *const PropertyKey) + Copy,
    __without_key: impl Fn(*const PropertyKey) + Copy,
    __args: *const PropertyKey,
) {
    __try_key_extraction_impl_property_key_void(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_closure_value_node_pair(
    __with_key: impl Fn(
        *const *mut ValueNode,
        *mut pair<*mut ValueNode, BoundsCheckInfo>,
    ) -> PairValueNodeValueTypeBoundsCheckInfo
    + Copy,
    __without_key: impl Fn(*mut pair<*mut ValueNode, BoundsCheckInfo>) -> PairValueNodeValueTypeBoundsCheckInfo + Copy,
    __args: *mut pair<*mut ValueNode, BoundsCheckInfo>,
) -> PairValueNodeValueTypeBoundsCheckInfo {
    __try_key_extraction_impl_value_node(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_node_use(
    __with_key: impl Fn(
        *const *mut ValueNode,
        *mut *mut ValueNode,
        *mut LiveRangeAndNextUseProcessorNodeUse,
    ) -> PairValueNodeValueTypeNodeUse
    + Copy,
    __without_key: impl Fn(*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse) -> PairValueNodeValueTypeNodeUse + Copy,
    __args: *mut *mut ValueNode,
    __args_2: *mut LiveRangeAndNextUseProcessorNodeUse,
) -> PairValueNodeValueTypeNodeUse {
    __try_key_extraction_impl_with_arg2_node_use(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_value_node_move(
    __with_key: impl Fn(*const *mut ValueNode, *mut *mut ValueNode) -> PairValueNodeTreeIterator + Copy,
    __without_key: impl Fn(*mut *mut ValueNode) -> PairValueNodeTreeIterator + Copy,
    __args: *mut *mut ValueNode,
) -> PairValueNodeTreeIterator {
    __try_key_extraction_impl_value_node_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_range(
    __with_key: impl Fn(*const *mut ValueNode, *const *mut ValueNode, *mut Range) -> PairValueNodeValueTypeRange + Copy,
    __without_key: impl Fn(*const *mut ValueNode, *mut Range) -> PairValueNodeValueTypeRange + Copy,
    __args: *const *mut ValueNode,
    __args_2: *mut Range,
) -> PairValueNodeValueTypeRange {
    __try_key_extraction_impl_with_arg2_range(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_value_node(
    __with_key: impl Fn(*const *mut ValueNode, *const *mut ValueNode) -> PairValueNodeTreeIterator + Copy,
    __without_key: impl Fn(*const *mut ValueNode) -> PairValueNodeTreeIterator + Copy,
    __args: *const *mut ValueNode,
) -> PairValueNodeTreeIterator {
    __try_key_extraction_impl_value_node_value_node(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_value_node_2(
    __with_key: impl Fn(*const *mut ValueNode, *const *mut ValueNode) + Copy,
    __without_key: impl Fn(*const *mut ValueNode) + Copy,
    __args: *const *mut ValueNode,
) {
    __try_key_extraction_impl_value_node_void(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_native_module_ptr(
    __with_key: HashTableEmplaceUniqueClosureNativeModuleHashValueType,
    __without_key: impl Fn(*mut PairNativeModulePtr) -> PairNativeModuleHashIteratorHashValueType + Copy,
    __args: *mut PairNativeModulePtr,
) -> PairNativeModuleHashIteratorHashValueType {
    __try_key_extraction_impl_closure_native_module(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_native_module_weak_ptr(
    __with_key: impl Fn(
        *const NativeModuleCacheKey,
        *const NativeModuleCacheKey,
        *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
    ) -> PairNativeModuleCacheKeyValueType
    + Copy,
    __without_key: impl Fn(
        *const NativeModuleCacheKey,
        *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
    ) -> PairNativeModuleCacheKeyValueType
    + Copy,
    __args: *const NativeModuleCacheKey,
    __args_2: *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
) -> PairNativeModuleCacheKeyValueType {
    __try_key_extraction_impl_with_arg2_native_module(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_nullopt_t(
    __with_key: impl Fn(
        *const NativeModuleCacheKey,
        *mut NativeModuleCacheKey,
        *const nullopt_t,
    ) -> PairNativeModuleCacheKeyValueType
    + Copy,
    __without_key: impl Fn(*mut NativeModuleCacheKey, *const nullopt_t) -> PairNativeModuleCacheKeyValueType + Copy,
    __args: *mut NativeModuleCacheKey,
    __args_2: *const nullopt_t,
) -> PairNativeModuleCacheKeyValueType {
    __try_key_extraction_impl_with_arg2_nullopt_t(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_string16_2(
    __with_key: impl Fn(
        *const String16,
        *const piecewise_construct_t,
        *mut tuple_1<*const String16>,
        *mut tuple_0,
    ) -> PairString16ValueTypeDisassemblyCollectorImpl
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const String16>,
        *mut tuple_0,
    ) -> PairString16ValueTypeDisassemblyCollectorImpl
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const String16>,
    __args_3: *mut tuple_0,
) -> PairString16ValueTypeDisassemblyCollectorImpl {
    __try_key_extraction_impl_piecewise_construct_t_string16(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string16(
    __with_key: impl Fn(
        *const String16,
        *const piecewise_construct_t,
        *mut tuple_1<*const String16>,
        *mut tuple_0,
    ) -> PairString16ValueTypeBreakpointInfo
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const String16>,
        *mut tuple_0,
    ) -> PairString16ValueTypeBreakpointInfo
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const String16>,
    __args_3: *mut tuple_0,
) -> PairString16ValueTypeBreakpointInfo {
    __try_key_extraction_impl_piecewise_construct_t_string16_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_location(
    __with_key: impl Fn(
        *const String16,
        *const String16,
        *mut unique_ptr<Location, default_delete<Location>>,
    ) -> PairString16ValueTypeLocation
    + Copy,
    __without_key: impl Fn(
        *const String16,
        *mut unique_ptr<Location, default_delete<Location>>,
    ) -> PairString16ValueTypeLocation
    + Copy,
    __args: *const String16,
    __args_2: *mut unique_ptr<Location, default_delete<Location>>,
) -> PairString16ValueTypeLocation {
    __try_key_extraction_impl_with_arg2_location(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_closure_string16(
    __with_key: impl Fn(*const String16, *const String16) -> PairString16TreeIterator + Copy,
    __without_key: impl Fn(*const String16) -> PairString16TreeIterator + Copy,
    __args: *const String16,
) -> PairString16TreeIterator {
    __try_key_extraction_impl_string16(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_void_pair(
    __with_key: impl Fn(*const *mut rt::c_void, *const pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail
    + Copy,
    __without_key: impl Fn(*const pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail + Copy,
    __args: *const pair<*mut rt::c_void, HeadAndTail>,
) -> PairVoidValueTypeHeadAndTail {
    __try_key_extraction_impl_void_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_void_move(
    __with_key: impl Fn(*const *mut rt::c_void, *mut pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail
    + Copy,
    __without_key: impl Fn(*mut pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail + Copy,
    __args: *mut pair<*mut rt::c_void, HeadAndTail>,
) -> PairVoidValueTypeHeadAndTail {
    __try_key_extraction_impl_void_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_void_ptr(
    __with_key: impl Fn(*const *mut rt::c_void, *const *mut rt::c_void) -> PairVoidTreeIterator + Copy,
    __without_key: impl Fn(*mut rt::c_void) -> PairVoidTreeIterator + Copy,
    __args: *const *mut rt::c_void,
) -> PairVoidTreeIterator {
    __try_key_extraction_impl_void(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/utility.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
