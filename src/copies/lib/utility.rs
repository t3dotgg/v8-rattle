//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h, third_party/libc++/src/include/__utility/exchange.h, third_party/libc++/src/include/__utility/in_place.h, third_party/libc++/src/include/__utility/integer_sequence.h, third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/swap.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::gen_::src::inspector::protocol::Protocol::Value;
use crate::imports::{assign_move_measure_unit, construct_8, construct_copy_measure_unit, destroy_24};
use crate::include::v8_isolate;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::Global;
use crate::lib::{compare, memory};
use crate::lib::compare::{
    Closure, CmpUnspecifiedParam, SYNTH_THREE_WAY_STATIC, cmp_2, eq_strong_ordering_2, gt_strong_ordering_2,
    lt_strong_ordering_2, partial_ordering, strong_ordering, weak_ordering,
};
use crate::lib::functional::LessVoid;
use crate::lib::hash_table::{
    HashIteratorI32HashNodePtr, HashIteratorUsizeHashValueTypeHashNodePtr_3,
    HashTableEmplaceUniqueClosureBuiltinBuiltin, HashTableEmplaceUniqueClosureBuiltinBuiltinRef,
    HashTableEmplaceUniqueClosureBuiltinBuiltinRef_2, HashTableEmplaceUniqueClosureBuiltinBuiltin_2,
    HashTableEmplaceUniqueClosureI32TupleI32UnorderedMapUniquePtr,
    HashTableEmplaceUniqueClosureI32TupleI32UnorderedMapUniquePtr_2,
    HashTableEmplaceUniqueClosureNativeModulePtrHashValueType,
    HashTableEmplaceUniqueClosureNativeModulePtrHashValueType_2, HashTableEmplaceUniqueClosureU32MoveTupleU32,
    HashTableEmplaceUniqueClosureU32MoveTupleU32_2, HashTableEmplaceUniqueClosureUsizeHashValueTypeI8,
    HashTableEmplaceUniqueClosureUsizeHashValueTypeI8_2, HashTableEmplaceUniqueClosureUsizeI32,
    HashTableEmplaceUniqueClosureUsizeI32_2, HashTableEmplaceUniqueClosureUsizeRefTuple,
    HashTableEmplaceUniqueClosureUsizeRefTuple_2, HashTableEmplaceUniqueClosureUsizeTupleI8,
    HashTableEmplaceUniqueClosureUsizeTupleI8_2, HashTableEmplaceUniqueClosureVoidPtrHashValueTypeUsize_2,
    HashTableEmplaceUniqueClosureVoidPtrHashValueTypeUsize_3, HashTableEmplaceUniqueClosureWasmCodePtrTuple,
    HashTableEmplaceUniqueClosureWasmCodePtrTuple_2,
};
use crate::lib::map::{LazySynthThreeWayComparatorAssessment, MapV8InspectorSessionImpl};
use crate::lib::memory::{
    UniquePtrBackingStore_2, UniquePtrDictionaryValue, UniquePtrI32UnorderedMap, UniquePtrI8Array,
    UniquePtrLiftoffFrameDescriptionForDeopt, UniquePtrNativeModuleInfo, UniquePtrTask,
    UniquePtrV8ConsoleMessageStorage, allocator, unique_ptr,
};
use crate::lib::optional::{OptionalNativeModule, nullopt_t, optional};
use crate::lib::span::span;
use crate::lib::string::{basic_string, cmp_str};
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::tree::{
    TreeEmplaceHintUniqueClosureString16, TreeEmplaceHintUniqueClosureString16_2,
    TreeEmplaceHintUniqueClosureWasmCodePtrRef, TreeEmplaceHintUniqueClosureWasmCodePtrRef_2,
    TreeEmplaceUniqueClosureCodeAssemblerVariableImplPtrTupleNodePtr,
    TreeEmplaceUniqueClosureCodeAssemblerVariableImplPtrTupleNodePtr_2, TreeEmplaceUniqueClosureI32U8,
    TreeEmplaceUniqueClosureI32U8_2, TreeEmplaceUniqueClosureInstructionOperandValueTypeAssessmentInstructionOperand,
    TreeEmplaceUniqueClosureInstructionOperandValueTypeAssessmentInstructionOperand_2,
    TreeEmplaceUniqueClosureOpIndexValueTypeOpIndexPair, TreeEmplaceUniqueClosureOpIndexValueTypeOpIndexPair_2,
    TreeEmplaceUniqueClosureStringMoveTupleMeasureUnit, TreeEmplaceUniqueClosureStringMoveTupleMeasureUnit_2,
    TreeIteratorAssessment, TreeIteratorMeasureUnit, TreeIteratorNodePtrCodeAssemblerVariableImpl, TreeIteratorOpIndex,
    TreeIteratorString16, TreeIteratorU8, TreeIteratorWasmCodePtr, TreeNodeAssessment, TreeNodeOpIndex,
    TreeNodeV8InspectorSessionImpl,
};
use crate::lib::tuple::{
    TupleContextLocalMove, TupleI32Void, TupleIsolatePtrRef, TupleValueNodePtrPair, cmp, get_0, get_0_tuple_ref_2,
    get_0_tuple_ref_6, get_1_tuple_ref_2, get_1_tuple_ref_5, get_2_tuple_ref_3, get_3_tuple_ref_3, tuple, tuple_5,
};
use crate::lib::unordered_map::{UnorderedMapCallProbability, UnorderedMapI32String};
use crate::lib::utility::{
    DefaultThreeWayComparatorStr, IntegerSequence0_1, IntegerSequence0_3, LazyCompareResultAccessorPair,
    LazyCompareResultBuiltin, LazyCompareResultNativeModuleCacheKey, LazyCompareResultOpIndex,
    LazyCompareResultParallelMove, LazyCompareResultSourceTextModule, LazyCompareResultStoreOp, LazyCompareResultU32,
    PairBackingStoreUniquePtr, PairEphemeronHashTableTaggedConst, PairFn_2, PairFn_5, PairI32ConstV8DebuggerBarrier,
    PairI32HashValueTypeHashNodePtrHashIterator_4, PairI32HashValueTypeHashNodePtrHashIterator_9, PairIsolatePtr,
    PairJSFunctionHandleStringDirectHandle, PairJSFunctionMaybeDirectHandle, PairModuleHandleConst,
    PairModuleLocalVector, PairNativeModulePtrHashValueTypeHashNodePtrHashIterator, PairNodePtr,
    PairOperationStateLiveness, PairSandboxChars, PairSharedFunctionInfoTagged, PairSourceTextModuleDirectHandleVector,
    PairStringBasicStringConstInstanceType, PairStringBasicStringConstMeasureUnit,
    PairStringBasicStringConstOrderedStats, PairStringBasicStringConstPhaseStats,
    PairStringBasicStringConstStringBasicStringConst, PairStringDirectHandleF64, PairStringDirectHandleMap,
    PairStringHandleCell, PairStringHandleConst, PairStringHandleMap, PairStringTagged, PairU32ConstNameMap,
    PairU32ConstU8, PairU32HashValueTypeHashNodePtrHashIterator_4, PairU32MachineType,
    PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNode,
    PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNodeConst, PairU8SpanDomainDispatcher,
    PairUsizeConstContext, PairUsizeHashValueTypeHashNodePtrHashIterator_3, PairValueNodePtrPair,
    PairVoidPtrConstBackingStore, PairVoidPtrHashValueTypeHashNodePtrHashIterator_2, PairWasmCodePtrConst,
    PairWasmCodePtrHashValueTypeHashNodePtrHashIterator, PairWasmModuleSignatureStorage, PriorityTag0, PriorityTag1,
    __default_three_way_comparator, __default_three_way_comparator_2, __integer_sequence, __lazy_compare_result,
    in_place_index_t, pair, piecewise_construct_t, swap_ref,
};
use crate::lib::vector::{VectorU32Allocator, VectorWasmCodePtrAllocator, VectorWellKnownImport};
use crate::src::ast::ast;
use crate::src::ast::ast::{Call, JumpStatement, Suspend, SwitchStatement, Throw, VariableProxy};
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, BlockSourceRanges, JumpStatementSourceRanges, SuspendSourceRanges,
    SwitchStatementSourceRanges, ThrowSourceRanges,
};
use crate::src::ast::scopes::Scope;
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::UniqueArray;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::JumpInfo;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::tnode::TNode;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::code_memory_access::JitPageReference;
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::machine_operator;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::ArchInstResource;
use crate::src::compiler::backend::register_allocator::{
    LiveRange, TopLevelLiveRange, TopLevelLiveRangeComparator, UnhandledLiveRangeOrdering,
};
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, OperandAsKeyLess, PendingAssessment};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::code_assembler::{CodeAssemblerVariableImpl, ImplComparator};
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::js_inlining_heuristic::{CandidateCompare, JSInliningHeuristicCandidate};
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_origin_table::NodeOrigin;
use crate::src::compiler::simplified_operator::FieldAccess;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::loop_finder::BlockCmp;
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType};
use crate::src::execution::frames::FrameSummary;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSetStruct;
use crate::src::heap::list::List;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::string_16::String16;
use crate::src::interpreter::bytecode_generator::SlotKind;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunnerNestability;
use crate::src::maglev::maglev_graph_builder::OsrScopeState;
use crate::src::maglev::maglev_ir::{InlinedAllocation, LoadFixedArrayElement, PropertyKey, ValueNode, VirtualObject};
use crate::src::objects::abstract_code::eq;
use crate::src::objects::cell::Cell;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::module::{Module, ModuleInStateLinkingSourceTextModuleLinked};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::Representation;
use crate::src::objects::script::Script;
use crate::src::objects::source_text_module::{SourceTextModule, UnorderedStringSet};
use crate::src::objects::string::{ConsString, InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedJSPrototype, TaggedSmi};
use crate::src::profiler::allocation_tracker::{AllocationTracker, AllocationTrackerScriptData};
use crate::src::profiler::heap_snapshot_generator::NativeContextTagInfo;
use crate::src::sandbox::sandbox_malloc::SandboxFreeDeleter;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::{HeapType, IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeKind};
use crate::src::wasm::wasm_debug::CachedDebuggingCode;
use crate::src::wasm::wasm_engine::NativeModuleCacheKey;
use crate::src::wasm::wasm_module::{CallSiteFeedback, WasmModuleSignatureStorage};
use crate::src::zone::zone_compact_set;
use crate::src::zone::zone::ZoneObject;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetI32Allocator;
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_iterator;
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

impl DefaultThreeWayComparatorStr {
    #[inline]
    pub unsafe fn call_str(__lhs: *const i8, __rhs: *const basic_string<i8>) -> i32 {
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

impl __default_three_way_comparator_2<TupleI32Void, TupleI32Void> {
    #[inline]
    pub unsafe fn call_slot_kind(__lhs: *const TupleI32Void, __rhs: *const TupleI32Void) -> i32 {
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
pub struct IntegerSequence0_1_2_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_1_2_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_1_2_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_1_2_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_1_2_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_1_2_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_1_2_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_1_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequenceUsize1_6_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequenceUsize1_6_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequenceUsize1_6_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequenceUsize1_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequenceUsize1_6_5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequenceUsize1 {
    pub _empty: u8,
}

impl __lazy_compare_result<TopLevelLiveRangeComparator, *mut TopLevelLiveRange> {
    #[inline]
    pub unsafe fn __less_top_level_live_range(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_top_level_live_range(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<OldToNewRememberedSetStruct, WeakCallbackItem> {
    #[inline]
    pub unsafe fn __less_weak_callback_item(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_weak_callback_item(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl LazyCompareResultBuiltin {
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

impl LazyCompareResultOpIndex {
    #[inline]
    pub unsafe fn __less_op_index(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_op_index(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_op_index(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_op_index(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl LazyCompareResultNativeModuleCacheKey {
    #[inline]
    pub unsafe fn __less_native_module_cache_key(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_3((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_native_module_cache_key(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_3((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, ElementsKind> {
    #[inline]
    pub unsafe fn __less_elements_kind(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_elements_kind(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_elements_kind(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_elements_kind(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl LazyCompareResultAccessorPair {
    #[inline]
    pub unsafe fn __less_accessor_pair(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_accessor_pair(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_accessor_pair(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_accessor_pair(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, TaggedSmi> {
    #[inline]
    pub unsafe fn __less_smi(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_smi(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_smi(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_smi(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, HeapObjectRef> {
    #[inline]
    pub unsafe fn __less_heap_object_ref(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_heap_object_ref(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_heap_object_ref(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_heap_object_ref(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, MapRef> {
    #[inline]
    pub unsafe fn __less_map_ref(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_map_ref(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_map_ref(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_map_ref(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, RpoNumber> {
    #[inline]
    pub unsafe fn __less_rpo_number(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_rpo_number(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_rpo_number(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_rpo_number(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, Variable> {
    #[inline]
    pub unsafe fn __less_variable(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_variable(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_variable(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_variable(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, OpIndex> {
    #[inline]
    pub unsafe fn __less_op_index(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_op_index(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_op_index(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_op_index(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, PropertyKey> {
    #[inline]
    pub unsafe fn __less_property_key(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_property_key(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_property_key(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_property_key(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<StartAddressLess, AddressRegion> {
    #[inline]
    pub unsafe fn __less_address_region(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_address_region(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl LazyCompareResultSourceTextModule {
    #[inline]
    pub unsafe fn __less_source_text_module(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(
            DirectHandle::<SourceTextModule>::from_handle(*(*this).__lhs),
            DirectHandle::<SourceTextModule>::from_handle(*(*this).__rhs),
        );
        result
    }

    #[inline]
    pub unsafe fn __greater_source_text_module(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(
            DirectHandle::<SourceTextModule>::from_handle(*(*this).__rhs),
            DirectHandle::<SourceTextModule>::from_handle(*(*this).__lhs),
        );
        result
    }
}

impl __lazy_compare_result<ImplComparator, *mut CodeAssemblerVariableImpl> {
    #[inline]
    pub unsafe fn __less_code_assembler_variable_impl(this: *const Self) -> bool {
        let result = ImplComparator::call((*this).__comp, *(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_code_assembler_variable_impl(this: *const Self) -> bool {
        let result = ImplComparator::call((*this).__comp, *(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl LazyCompareResultParallelMove {
    #[inline]
    pub unsafe fn __less_parallel_move(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_parallel_move(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<CandidateCompare, JSInliningHeuristicCandidate> {
    #[inline]
    pub unsafe fn __less_js_inlining_heuristic_candidate(this: *const Self) -> bool {
        let result = CandidateCompare::call((*this).__comp, (*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_js_inlining_heuristic_candidate(this: *const Self) -> bool {
        let result = CandidateCompare::call((*this).__comp, (*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<UnhandledLiveRangeOrdering, *mut LiveRange> {
    #[inline]
    pub unsafe fn __less_live_range(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_live_range(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<OperandAsKeyLess, InstructionOperand> {
    #[inline]
    pub unsafe fn __less_instruction_operand(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_instruction_operand(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<BlockCmp, *const Block> {
    #[inline]
    pub unsafe fn __less_block(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_block(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl LazyCompareResultStoreOp {
    #[inline]
    pub unsafe fn __less_store_op(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_store_op(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__rhs, (*this).__lhs);
        result
    }
}

impl LazyCompareResultU32 {
    #[inline]
    pub unsafe fn __less_u32(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_u32(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl pair<i32, MapV8InspectorSessionImpl> {
    #[inline]
    pub unsafe fn destroy_i32_map(this: *mut Self) {
        MapV8InspectorSessionImpl::destroy_4::<allocator<TreeNodeV8InspectorSessionImpl>>(&raw mut (*this).second);
    }
}

impl PairStringBasicStringConstMeasureUnit {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        destroy_24(&raw mut (*this).second);
        <basic_string<i8>>::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn construct_with_pc_measure_unit(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const basic_string<i8>>,
        __second_args: tuple_5,
    ) {
        Self::construct_with_piecewise_construct_t_measure_unit(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_measure_unit(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const basic_string<i8>>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, get_0::<*const basic_string<i8>>(__first_args));
        construct_8(&raw mut (*this).second);
    }
}

impl pair<Builtin, UnorderedMapCallProbability> {
    #[inline]
    pub unsafe fn destroy_call_probabilities(this: *mut Self) {
        UnorderedMapCallProbability::destroy(&raw mut (*this).second);
    }
}

impl pair<InstanceType, UnorderedMapI32String> {
    #[inline]
    pub unsafe fn destroy_string_unordered_map(this: *mut Self) {
        UnorderedMapI32String::destroy_6(&raw mut (*this).second);
    }
}

impl PairEphemeronHashTableTaggedConst {
    #[inline]
    pub unsafe fn destroy_i32_flat_hash_set(this: *mut Self) {
        FlatHashSetI32Allocator::destroy_3::<4, 4>(&raw mut (*this).second);
    }
}

impl pair<MeasureUnit, MeasureUnit> {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        destroy_24(&raw mut (*this).second);
        destroy_24(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn construct_copy_measure_unit(this: *mut Self, p1: *const Self) {
        construct_copy_measure_unit(&raw mut (*this).first, &raw const (*p1).first);
        construct_copy_measure_unit(&raw mut (*this).second, &raw const (*p1).second);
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

impl pair<JitPageReference, JitPageReference> {
    #[inline]
    pub unsafe fn new_move_jit_page_reference(p1: *mut Self) -> Self {
        Self {
            first: JitPageReference::new_move(&raw mut (*p1).first),
            second: JitPageReference::new_move(&raw mut (*p1).second),
        }
    }
}

impl PairWasmModuleSignatureStorage {
    #[inline]
    pub unsafe fn new_move_wasm_module_signature_storage(p1: *mut Self) -> Self {
        Self { first: WasmModuleSignatureStorage::new_move(&raw mut (*p1).first), second: (*p1).second }
    }

    #[inline]
    pub unsafe fn new_wasm_module_signature_storage() -> Self {
        Self { first: WasmModuleSignatureStorage::new(), second: std::ptr::null::<Signature<ValueType>>() }
    }
}

impl pair<i32, i32> {
    #[inline]
    pub unsafe fn new_i32() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn with_u1_u32_ref(__u1: u32, __u2: i32) -> Self { Self { first: __u1 as i32, second: __u2 } }

    #[inline]
    pub unsafe fn from_pair_move_usize(__p: pair<usize, usize>) -> Self {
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

impl PairFn_5 {
    #[inline]
    pub unsafe fn new_fn() -> Self { Self { first: None, second: std::ptr::null_mut::<rt::c_void>() } }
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

impl PairStringBasicStringConstStringBasicStringConst {
    #[inline]
    pub unsafe fn construct_with_u1_str_ref_string(this: *mut Self, __u1: *mut basic_string<i8>, __u2: *mut *const i8) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, __u1);
        <basic_string<i8>>::construct_with_s(&raw mut (*this).second, *__u2, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn construct_with_u1_str_ref_str(this: *mut Self, __u1: *const i8, __u2: *mut *const i8) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, __u1, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(&raw mut (*this).second, *__u2, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn construct_from_pair_str(this: *mut Self, __p: *mut pair<*const i8, *const i8>) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, (*__p).first, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(&raw mut (*this).second, (*__p).second, rt::zeroed!(allocator<i8>));
    }
}

impl pair<u8, u8> {
    #[inline]
    pub unsafe fn with_u1_u8(__u1: u8, __u2: i32) -> Self { Self { first: __u1, second: __u2 as u8 } }

    #[inline]
    pub unsafe fn with_u1_i32_u8(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as u8, second: __u2 as u8 } }
}

impl pair<u32, VectorU32Allocator> {
    #[inline]
    pub unsafe fn with_u1_i32_u32_const(__u1: i32, __u2: *mut VectorU32Allocator) -> Self {
        Self { first: __u1 as u32, second: VectorU32Allocator::new_move(__u2) }
    }
}

impl PairModuleHandleConst {
    #[inline]
    pub unsafe fn with_u1_source_text_module(
        __u1: Handle<ModuleInStateLinkingSourceTextModuleLinked>,
        __u2: *mut *mut rt::c_void,
    ) -> Self {
        Self {
            first: Handle::<Module>::from_handle::<ModuleInStateLinkingSourceTextModuleLinked>(__u1),
            second: std::ptr::null_mut::<UnorderedStringSet>(),
        }
    }
}

impl pair<TaggedHeapObject, NativeContextTagInfo> {
    #[inline]
    pub unsafe fn with_u1_js_prototype(__u1: TaggedJSPrototype, __u2: NativeContextTagInfo) -> Self {
        Self { first: __u1.base, second: __u2 }
    }
}

impl pair<PropertyAccessTarget, PropertyAccessInfo> {
    #[inline]
    pub unsafe fn construct_with_u1_property_access_info(
        this: *mut Self,
        __u1: *mut PropertyAccessTarget,
        __u2: *mut PropertyAccessInfo,
    ) {
        (*this).first = *__u1;
        PropertyAccessInfo::construct_copy(&raw mut (*this).second, __u2);
    }
}

impl pair<NativeModuleCacheKey, OptionalNativeModule> {
    #[inline]
    pub unsafe fn construct_with_u1_nullopt_t(
        this: *mut Self,
        __u1: *mut NativeModuleCacheKey,
        __u2: *const nullopt_t,
    ) {
        NativeModuleCacheKey::construct_copy(&raw mut (*this).first, __u1);
        (*this).second = OptionalNativeModule::from_nullopt_t(*__u2);
    }
}

impl PairWasmCodePtrConst {
    #[inline]
    pub unsafe fn construct_with_u1_u8(this: *mut Self, __u1: *const WasmCode, __u2: *mut UniqueArray<u8>) {
        (*this).first = __u1;
        <UniqueArray<u8>>::construct(&raw mut (*this).second, __u2);
    }
}

impl pair<i32, String16> {
    #[inline]
    pub unsafe fn construct_with_u1_string16(this: *mut Self, __u1: usize, __u2: *mut String16) {
        (*this).first = __u1 as i32;
        String16::construct_copy(&raw mut (*this).second, __u2);
    }
}

impl PairSandboxChars {
    #[inline]
    pub unsafe fn with_u1_sandbox_chars(__u1: *mut unique_ptr<u8, SandboxFreeDeleter>, __u2: *mut i32) -> Self {
        Self { first: unique_ptr::<u8, SandboxFreeDeleter>::new_move(__u1), second: *__u2 as u32 }
    }
}

impl PairBackingStoreUniquePtr {
    #[inline]
    pub unsafe fn with_u1_mutrtcvoid_message_template_message_template(
        __u1: *mut *mut rt::c_void,
        __u2: MessageTemplate,
    ) -> Self {
        Self {
            first: UniquePtrBackingStore_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            second: optional::<MessageTemplate>::from_v_2(__u2),
        }
    }

    #[inline]
    pub unsafe fn with_u1_mutrtcvoid_message_template_message_template_move(
        __u1: *mut *mut rt::c_void,
        __u2: MessageTemplate,
    ) -> Self {
        Self {
            first: UniquePtrBackingStore_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            second: optional::<MessageTemplate>::from_v(__u2),
        }
    }

    #[inline]
    pub unsafe fn with_u1_backing_store(__u1: *mut UniquePtrBackingStore_2, __u2: *const nullopt_t) -> Self {
        Self {
            first: UniquePtrBackingStore_2::new_move(__u1),
            second: optional::<MessageTemplate>::from_nullopt_t_message_template(*__u2),
        }
    }
}

impl pair<usize, usize> {
    #[inline]
    pub unsafe fn with_u1_usize(__u1: usize, __u2: u32) -> Self { Self { first: __u1, second: __u2 as usize } }

    #[inline]
    pub unsafe fn from_pair_move_i32(__p: pair<i32, i32>) -> Self {
        Self { first: __p.first as usize, second: __p.second as usize }
    }
}

impl PairStringDirectHandleF64 {
    #[inline]
    pub unsafe fn with_u1_internalized_string(__u1: Handle<InternalizedString>, __u2: *mut f64) -> Self {
        Self { first: DirectHandle::<String>::from_handle_internalized_string(__u1), second: __u2 }
    }
}

impl PairStringTagged {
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
    pub unsafe fn with_u1_simd128(__u1: V<WordWithBits<128>>, __u2: V<WordWithBits<128>>) -> Self {
        Self { first: __u1.base, second: __u2.base }
    }
}

impl pair<Type, Type> {
    #[inline]
    pub unsafe fn with_u1_float64_type(__u1: *mut FloatType<64>, __u2: *mut FloatType<64>) -> Self {
        Self { first: (*__u1).base, second: (*__u2).base }
    }

    #[inline]
    pub unsafe fn with_u1_word32_type(__u1: *mut WordType<32>, __u2: *mut WordType<32>) -> Self {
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

impl pair<String16, UniquePtrDictionaryValue> {
    #[inline]
    pub unsafe fn construct_with_u1_dictionary_value(
        this: *mut Self,
        __u1: *mut String16,
        __u2: *mut UniquePtrDictionaryValue,
    ) {
        String16::construct_copy(&raw mut (*this).first, __u1);
        (*this).second = UniquePtrDictionaryValue::new_move(__u2);
    }

    #[inline]
    pub unsafe fn construct_from_pair_mutrtcvoid(this: *mut Self, __p: *mut pair<*const i8, *mut rt::c_void>) {
        String16::construct_from_str(&raw mut (*this).first, (*__p).first);
        (*this).second = UniquePtrDictionaryValue::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
}

impl PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNodeConst {
    #[inline]
    pub unsafe fn from_pair_move_u32_map_params_impl_btree_node_btree_iterator(
        __p: *mut PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNode,
    ) -> Self {
        Self {
            first: <btree_iterator<*const PairU32ConstU8>>::from_btree_iterator((*__p).first),
            second: <btree_iterator<*const PairU32ConstU8>>::from_btree_iterator((*__p).second),
        }
    }
}

impl PairStringHandleConst {
    #[inline]
    pub unsafe fn from_pair_move_cell(__p: PairStringHandleCell) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<Cell>(__p.second) }
    }
}

impl pair<*const PendingAssessment, i32> {
    #[inline]
    pub unsafe fn from_pair_move_i32(__p: pair<*mut PendingAssessment, i32>) -> Self {
        Self { first: __p.first, second: __p.second }
    }
}

impl PairJSFunctionMaybeDirectHandle {
    #[inline]
    pub unsafe fn from_pair_move_string_direct_handle(__p: PairJSFunctionHandleStringDirectHandle) -> Self {
        Self { first: MaybeDirectHandle::<JSFunction>::from_handle::<JSFunction>(__p.first), second: __p.second }
    }
}

impl pair<i32, AllocationTrackerScriptData> {
    #[inline]
    pub unsafe fn construct_with_pc_isolate(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut i32>,
        mut __second_args: TupleIsolatePtrRef,
    ) {
        Self::construct_with_piecewise_construct_t_allocation_tracker(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(IntegerSequence0_1_2_2),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_allocation_tracker(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut i32>,
        __second_args: *mut TupleIsolatePtrRef,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_1_2_2,
    ) {
        (*this).first = *get_0::<*mut i32>(__first_args);
        AllocationTrackerScriptData::construct(
            &raw mut (*this).second,
            *get_0_tuple_ref_6::<
                *mut Tagged<Script>,
                *mut *mut Isolate,
                *mut *mut AllocationTracker,
                *const PerThreadAssertScopeEmpty<false>,
            >(__second_args),
            *get_1_tuple_ref_5::<
                *mut Tagged<Script>,
                *mut *mut Isolate,
                *mut *mut AllocationTracker,
                *const PerThreadAssertScopeEmpty<false>,
            >(__second_args),
            *get_2_tuple_ref_3::<
                *mut Tagged<Script>,
                *mut *mut Isolate,
                *mut *mut AllocationTracker,
                *const PerThreadAssertScopeEmpty<false>,
            >(__second_args),
            get_3_tuple_ref_3::<
                *mut Tagged<Script>,
                *mut *mut Isolate,
                *mut *mut AllocationTracker,
                *const PerThreadAssertScopeEmpty<false>,
            >(__second_args),
        );
    }
}

impl pair<i32, JumpInfo> {
    #[inline]
    pub unsafe fn with_pc_i32(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const i32>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_i32(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_i32(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const i32>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*const i32>(__first_args), second: rt::zeroed!(JumpInfo) }
    }
}

impl PairStringBasicStringConstInstanceType {
    #[inline]
    pub unsafe fn construct_with_pc_instance_type(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut basic_string<i8>>,
        __second_args: tuple_5,
    ) {
        Self::construct_with_piecewise_construct_t_instance_type(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_instance_type(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut basic_string<i8>>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) {
        <basic_string<i8>>::construct_move(&raw mut (*this).first, get_0::<*mut basic_string<i8>>(__first_args));
        (*this).second = 0;
    }
}

impl PairUsizeConstContext {
    #[inline]
    pub unsafe fn with_pc_usize_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut usize>,
        mut __second_args: TupleContextLocalMove,
    ) -> Self {
        Self::with_piecewise_construct_t_usize_ref(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(IntegerSequence0_1),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_usize_ref(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut usize>,
        __second_args: *mut TupleContextLocalMove,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_1,
    ) -> Self {
        Self {
            first: *get_0::<*mut usize>(__first_args),
            second: Global::<Context>::with_isolate(
                *get_0_tuple_ref_2::<*mut *mut v8_isolate::Isolate, *mut Local<Context>>(__second_args),
                *get_1_tuple_ref_2::<*mut *mut v8_isolate::Isolate, *mut Local<Context>>(__second_args),
            ),
        }
    }
}

impl PairValueNodePtrPair {
    #[inline]
    pub unsafe fn with_pc_value_node(
        __pc: piecewise_construct_t,
        mut __first_args: TupleValueNodePtrPair,
        mut __second_args: tuple<*mut *mut LoadFixedArrayElement>,
    ) -> Self {
        Self::with_piecewise_construct_t_value_node(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(IntegerSequence0_3),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_value_node(
        p1: piecewise_construct_t,
        __first_args: *mut TupleValueNodePtrPair,
        __second_args: *mut tuple<*mut *mut LoadFixedArrayElement>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) -> Self {
        Self {
            first: *get_0::<*const pair<*mut ValueNode, *mut ValueNode>>(__first_args),
            second: &raw mut (**get_0::<*mut *mut LoadFixedArrayElement>(__second_args)).base.base.base.base,
        }
    }
}

impl pair<*mut MutablePage, isize> {
    #[inline]
    pub unsafe fn with_pc_mutable_page(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut *mut MutablePage>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_mutable_page(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_mutable_page(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut *mut MutablePage>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*mut *mut MutablePage>(__first_args), second: 0 }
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

impl PairStringDirectHandleMap {
    #[inline]
    pub unsafe fn assign_move_(this: *mut Self, __p: *mut PairStringHandleMap) -> *mut Self {
        (*this).first = DirectHandle::<String>::from_handle((*__p).first);
        (*this).second = DirectHandle::<Map>::from_handle((*__p).second);
        this
    }
}

impl PairU8SpanDomainDispatcher {
    #[inline]
    pub unsafe fn swap_u8(this: *mut Self, __p: *mut Self) {
        swap_ref::<span<u8, *const u8>>(&raw mut (*this).first, &raw mut (*__p).first);
        memory::swap::<DomainDispatcher>(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl rt::Destroy for PairI32ConstV8DebuggerBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairI32ConstV8DebuggerBarrier) {
        PairI32ConstV8DebuggerBarrier::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for PairEphemeronHashTableTaggedConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairEphemeronHashTableTaggedConst) {
        PairEphemeronHashTableTaggedConst::destroy_i32_flat_hash_set(this)
    }
}

impl rt::Destroy for PairVoidPtrConstBackingStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairVoidPtrConstBackingStore) { PairVoidPtrConstBackingStore::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<MeasureUnit, MeasureUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<MeasureUnit, MeasureUnit>) {
        pair::<MeasureUnit, MeasureUnit>::destroy_measure_unit(this)
    }
}

impl rt::Destroy for pair<i32, UniquePtrI32UnorderedMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<i32, UniquePtrI32UnorderedMap>) {
        pair::<i32, UniquePtrI32UnorderedMap>::destroy_2(this)
    }
}

impl rt::Destroy for pair<i32, UniquePtrV8ConsoleMessageStorage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<i32, UniquePtrV8ConsoleMessageStorage>) {
        pair::<i32, UniquePtrV8ConsoleMessageStorage>::destroy_2(this)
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

impl rt::Destroy for PairStringBasicStringConstOrderedStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstOrderedStats) {
        PairStringBasicStringConstOrderedStats::destroy_6(this)
    }
}

impl rt::Destroy for PairStringBasicStringConstPhaseStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstPhaseStats) {
        PairStringBasicStringConstPhaseStats::destroy_6(this)
    }
}

impl rt::Destroy for PairSandboxChars {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairSandboxChars) { PairSandboxChars::destroy_4(this) }
}

impl rt::Destroy for PairBackingStoreUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairBackingStoreUniquePtr) { PairBackingStoreUniquePtr::destroy_13(this) }
}

impl rt::Destroy for pair<VectorWasmCodePtrAllocator, VectorWellKnownImport> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<VectorWasmCodePtrAllocator, VectorWellKnownImport>) {
        pair::<VectorWasmCodePtrAllocator, VectorWellKnownImport>::destroy_6(this)
    }
}

impl rt::Destroy for PairU32ConstNameMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairU32ConstNameMap) { PairU32ConstNameMap::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<usize, UniquePtrI8Array> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<usize, UniquePtrI8Array>) {
        pair::<usize, UniquePtrI8Array>::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for PairIsolatePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairIsolatePtr) { PairIsolatePtr::destroy::<(), 0>(this) }
}

impl rt::Destroy for PairModuleLocalVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairModuleLocalVector) { PairModuleLocalVector::destroy_6(this) }
}

impl rt::Destroy for PairSourceTextModuleDirectHandleVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairSourceTextModuleDirectHandleVector) {
        PairSourceTextModuleDirectHandleVector::destroy_6(this)
    }
}

impl rt::Destroy for pair<JitPageReference, JitPageReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<JitPageReference, JitPageReference>) {
        pair::<JitPageReference, JitPageReference>::destroy_6(this)
    }
}

impl rt::Destroy for PairOperationStateLiveness {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairOperationStateLiveness) { PairOperationStateLiveness::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<*mut NativeModule, UniquePtrNativeModuleInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*mut NativeModule, UniquePtrNativeModuleInfo>) {
        pair::<*mut NativeModule, UniquePtrNativeModuleInfo>::destroy_2(this)
    }
}

impl rt::Destroy for pair<*mut WasmCode, UniquePtrLiftoffFrameDescriptionForDeopt> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*mut WasmCode, UniquePtrLiftoffFrameDescriptionForDeopt>) {
        pair::<*mut WasmCode, UniquePtrLiftoffFrameDescriptionForDeopt>::destroy_2(this)
    }
}

impl rt::Destroy for pair<WasmCompilationResult, WasmCodeKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<WasmCompilationResult, WasmCodeKind>) {
        pair::<WasmCompilationResult, WasmCodeKind>::destroy_4(this)
    }
}

impl rt::Destroy for PairWasmModuleSignatureStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairWasmModuleSignatureStorage) { PairWasmModuleSignatureStorage::destroy_4(this) }
}

impl rt::Destroy for pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>) {
        pair::<DefaultForegroundTaskRunnerNestability, UniquePtrTask>::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for pair<String16, UniquePtrDictionaryValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<String16, UniquePtrDictionaryValue>) {
        pair::<String16, UniquePtrDictionaryValue>::destroy_6(this)
    }
}

impl rt::Destroy for pair<String16, *mut Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<String16, *mut Value>) { pair::<String16, *mut Value>::destroy_4(this) }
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
pub unsafe fn eq_u32_machine_type(__x: PairU32MachineType, __y: PairU32MachineType) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_u32_i32(__x: pair<u32, i32>, __y: pair<u32, i32>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_shared_function_info(__x: PairSharedFunctionInfoTagged, __y: PairSharedFunctionInfoTagged) -> bool {
    __x.first.base.base.eq(__y.first.base.base) && eq(__x.second, __y.second)
}

#[inline]
pub unsafe fn eq_node_ptr(__x: pair<*mut Node, usize>, __y: pair<*mut Node, usize>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_node_ptr_const_map_ref(__x: PairNodePtr, __y: PairNodePtr) -> bool {
    __x.first == __y.first && zone_compact_set::eq(__x.second, __y.second)
}

#[inline]
pub unsafe fn eq_node_ptr_const_field_info(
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
pub unsafe fn eq_string16(
    __x: *const pair<String16, UniquePtrDictionaryValue>,
    __y: *const pair<String16, UniquePtrDictionaryValue>,
) -> bool {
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
    pair::<usize, NodeOrigin>::with_t1_check_pair_construction(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_field_access(__t1: *mut FieldAccess, __t2: *mut Node) -> pair<FieldAccess, *mut Node> {
    pair::<FieldAccess, *mut Node>::with_u1_field_access(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_wasm_module_signature_storage(
    ret: *mut PairWasmModuleSignatureStorage,
    __t1: *mut WasmModuleSignatureStorage,
    __t2: *mut *const Signature<ValueType>,
) {
    *ret = PairWasmModuleSignatureStorage::with_u1_move(__t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string16(
    ret: *mut pair<String16, UniquePtrDictionaryValue>,
    __t1: *mut String16,
    __t2: *mut UniquePtrDictionaryValue,
) {
    pair::<String16, UniquePtrDictionaryValue>::construct_with_u1_dictionary_value(ret, __t1, __t2);
}

#[inline]
pub unsafe fn swap_ref_call_site_feedback(
    __x: *mut UniqueArray<CallSiteFeedback>,
    __y: *mut UniqueArray<CallSiteFeedback>,
) {
    rt::object!(
        UniqueArray<CallSiteFeedback>,
        t = <UniqueArray<CallSiteFeedback>>::construct_from_call_site_feedback(__x)
    );
    <UniqueArray<CallSiteFeedback>>::assign_3(__x, __y);
    <UniqueArray<CallSiteFeedback>>::assign_3(__y, t);
}

#[inline]
pub unsafe fn swap_ref_frame_summary(__x: *mut FrameSummary, __y: *mut FrameSummary) {
    rt::scoped!(FrameSummary, t = *__x);
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ref_mutable_page(__x: *mut List<MutablePage>, __y: *mut List<MutablePage>) {
    let mut t = List::<MutablePage>::new_move(__x);
    List::<MutablePage>::assign_move(__x, __y);
    List::<MutablePage>::assign_move(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_ref_cached_debugging_code(__x: *mut CachedDebuggingCode, __y: *mut CachedDebuggingCode) {
    rt::object!(t = CachedDebuggingCode::construct_move(__x));
    CachedDebuggingCode::assign_move(__x, __y);
    CachedDebuggingCode::assign_move(__y, t);
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t(
    p1: PriorityTag0,
    p2: TreeEmplaceUniqueClosureStringMoveTupleMeasureUnit,
    __without_key: TreeEmplaceUniqueClosureStringMoveTupleMeasureUnit_2,
    __args: *const piecewise_construct_t,
    __args_5: *mut tuple<*const basic_string<i8>>,
    __args_6: *mut tuple_5,
) -> pair<TreeIteratorMeasureUnit, bool> {
    TreeEmplaceUniqueClosureStringMoveTupleMeasureUnit_2::call(&raw const __without_key, __args, __args_5, __args_6)
}

pub unsafe fn __try_key_extraction_impl_builtin(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureBuiltinBuiltin,
    p3: HashTableEmplaceUniqueClosureBuiltinBuiltin_2,
    __arg: *const Builtin,
) -> pair<HashIteratorI32HashNodePtr, bool> {
    HashTableEmplaceUniqueClosureBuiltinBuiltin::call_builtin(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_builtin_ref(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureBuiltinBuiltinRef,
    p3: HashTableEmplaceUniqueClosureBuiltinBuiltinRef_2,
    __arg: *mut Builtin,
) -> pair<HashIteratorI32HashNodePtr, bool> {
    HashTableEmplaceUniqueClosureBuiltinBuiltinRef::call_builtin(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string16(
    p1: PriorityTag1,
    __with_key: TreeEmplaceHintUniqueClosureString16,
    p3: TreeEmplaceHintUniqueClosureString16_2,
    __arg: *const String16,
) -> pair<TreeIteratorString16, bool> {
    TreeEmplaceHintUniqueClosureString16::call::<String16, *const String16>(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_void(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureVoidPtrHashValueTypeUsize_2,
    p3: HashTableEmplaceUniqueClosureVoidPtrHashValueTypeUsize_3,
    __arg: *mut pair<*const rt::c_void, usize>,
) -> PairVoidPtrHashValueTypeHashNodePtrHashIterator_2 {
    HashTableEmplaceUniqueClosureVoidPtrHashValueTypeUsize_2::call_void(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_usize(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeI8,
    p3: HashTableEmplaceUniqueClosureUsizeHashValueTypeI8_2,
    __arg: *mut pair<usize, UniquePtrI8Array>,
) -> PairUsizeHashValueTypeHashNodePtrHashIterator_3 {
    HashTableEmplaceUniqueClosureUsizeHashValueTypeI8::call_usize___hash_value_type(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_instruction_operand(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureInstructionOperandValueTypeAssessmentInstructionOperand,
    p3: TreeEmplaceUniqueClosureInstructionOperandValueTypeAssessmentInstructionOperand_2,
    __arg: *const pair<InstructionOperand, *mut Assessment>,
) -> pair<TreeIteratorAssessment, bool> {
    TreeEmplaceUniqueClosureInstructionOperandValueTypeAssessmentInstructionOperand::call_5::<
        InstructionOperand,
        TreeNodeAssessment,
        LazySynthThreeWayComparatorAssessment,
        (),
    >(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_op_index(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureOpIndexValueTypeOpIndexPair,
    p3: TreeEmplaceUniqueClosureOpIndexValueTypeOpIndexPair_2,
    __arg: *const pair<OpIndex, OpIndex>,
) -> pair<TreeIteratorOpIndex, bool> {
    TreeEmplaceUniqueClosureOpIndexValueTypeOpIndexPair::call::<OpIndex, TreeNodeOpIndex, (), ()>(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_native_module(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureNativeModulePtrHashValueType,
    p3: HashTableEmplaceUniqueClosureNativeModulePtrHashValueType_2,
    __arg: *mut pair<*mut NativeModule, UniquePtrNativeModuleInfo>,
) -> PairNativeModulePtrHashValueTypeHashNodePtrHashIterator {
    HashTableEmplaceUniqueClosureNativeModulePtrHashValueType::call_native_module(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_with_arg2_i32(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureUsizeI32,
    p3: HashTableEmplaceUniqueClosureUsizeI32_2,
    __arg1: *mut i32,
    __arg2: *mut usize,
) -> PairI32HashValueTypeHashNodePtrHashIterator_9 {
    HashTableEmplaceUniqueClosureUsizeI32::call_usize_2(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_u8(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureI32U8,
    p3: TreeEmplaceUniqueClosureI32U8_2,
    __arg1: *mut u8,
    __arg2: *mut i32,
) -> pair<TreeIteratorU8, bool> {
    TreeEmplaceUniqueClosureI32U8::call_u8(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_usize(
    p1: PriorityTag1,
    __with_key: TreeEmplaceHintUniqueClosureWasmCodePtrRef,
    p3: TreeEmplaceHintUniqueClosureWasmCodePtrRef_2,
    __arg1: *mut usize,
    __arg2: *mut *mut WasmCode,
) -> pair<TreeIteratorWasmCodePtr, bool> {
    TreeEmplaceHintUniqueClosureWasmCodePtrRef::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_tuple_wasm_code(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureWasmCodePtrTuple,
    p3: HashTableEmplaceUniqueClosureWasmCodePtrTuple_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const *const WasmCode>,
    __tuple2: *mut tuple_5,
) -> PairWasmCodePtrHashValueTypeHashNodePtrHashIterator {
    HashTableEmplaceUniqueClosureWasmCodePtrTuple::call_wasm_code(
        &raw const __with_key,
        get_0::<*const *const WasmCode>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_tuple_i32(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureI32TupleI32UnorderedMapUniquePtr,
    p3: HashTableEmplaceUniqueClosureI32TupleI32UnorderedMapUniquePtr_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const i32>,
    __tuple2: *mut tuple_5,
) -> PairI32HashValueTypeHashNodePtrHashIterator_4 {
    HashTableEmplaceUniqueClosureI32TupleI32UnorderedMapUniquePtr::call_i32_tuple(
        &raw const __with_key,
        get_0::<*const i32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_tuple_u32(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureU32MoveTupleU32,
    p3: HashTableEmplaceUniqueClosureU32MoveTupleU32_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*mut u32>,
    __tuple2: *mut tuple_5,
) -> PairU32HashValueTypeHashNodePtrHashIterator_4 {
    HashTableEmplaceUniqueClosureU32MoveTupleU32::call_piecewise_construct_t_u32(
        &raw const __with_key,
        get_0::<*mut u32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_tuple_usize_tuple(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureUsizeTupleI8,
    p3: HashTableEmplaceUniqueClosureUsizeTupleI8_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const usize>,
    __tuple2: *mut tuple_5,
) -> PairUsizeHashValueTypeHashNodePtrHashIterator_3 {
    HashTableEmplaceUniqueClosureUsizeTupleI8::call_usize(
        &raw const __with_key,
        get_0::<*const usize>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_tuple_usize_ref_tuple(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureUsizeRefTuple,
    p3: HashTableEmplaceUniqueClosureUsizeRefTuple_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*mut usize>,
    __tuple2: *mut TupleContextLocalMove,
) -> pair<HashIteratorUsizeHashValueTypeHashNodePtr_3, bool> {
    HashTableEmplaceUniqueClosureUsizeRefTuple::call_piecewise_construct_t_usize_tuple_move(
        &raw const __with_key,
        get_0::<*mut usize>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_tuple_code_assembler_variable_impl(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureCodeAssemblerVariableImplPtrTupleNodePtr,
    p3: TreeEmplaceUniqueClosureCodeAssemblerVariableImplPtrTupleNodePtr_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const *mut CodeAssemblerVariableImpl>,
    __tuple2: *mut tuple_5,
) -> pair<TreeIteratorNodePtrCodeAssemblerVariableImpl, bool> {
    TreeEmplaceUniqueClosureCodeAssemblerVariableImplPtrTupleNodePtr::call_piecewise_construct_t(
        &raw const __with_key,
        get_0::<*const *mut CodeAssemblerVariableImpl>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_string(
    __with_key: TreeEmplaceUniqueClosureStringMoveTupleMeasureUnit,
    __without_key: TreeEmplaceUniqueClosureStringMoveTupleMeasureUnit_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const basic_string<i8>>,
    __args_5: *mut tuple_5,
) -> pair<TreeIteratorMeasureUnit, bool> {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t(
        PriorityTag0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_wasm_code(
    __with_key: HashTableEmplaceUniqueClosureWasmCodePtrTuple,
    __without_key: HashTableEmplaceUniqueClosureWasmCodePtrTuple_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const *const WasmCode>,
    __args_5: *mut tuple_5,
) -> PairWasmCodePtrHashValueTypeHashNodePtrHashIterator {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_tuple_wasm_code(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_void(
    __with_key: HashTableEmplaceUniqueClosureVoidPtrHashValueTypeUsize_2,
    __without_key: HashTableEmplaceUniqueClosureVoidPtrHashValueTypeUsize_3,
    __args: *mut pair<*const rt::c_void, usize>,
) -> PairVoidPtrHashValueTypeHashNodePtrHashIterator_2 {
    __try_key_extraction_impl_emplace_unique_closure_void(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_piecewise_construct_t(
    __with_key: HashTableEmplaceUniqueClosureI32TupleI32UnorderedMapUniquePtr,
    __without_key: HashTableEmplaceUniqueClosureI32TupleI32UnorderedMapUniquePtr_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const i32>,
    __args_5: *mut tuple_5,
) -> PairI32HashValueTypeHashNodePtrHashIterator_4 {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_tuple_i32(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_i32(
    __with_key: HashTableEmplaceUniqueClosureUsizeI32,
    __without_key: HashTableEmplaceUniqueClosureUsizeI32_2,
    __args: *mut i32,
    __args_4: *mut usize,
) -> PairI32HashValueTypeHashNodePtrHashIterator_9 {
    __try_key_extraction_impl_with_arg2_i32(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_u8(
    __with_key: TreeEmplaceUniqueClosureI32U8,
    __without_key: TreeEmplaceUniqueClosureI32U8_2,
    __args: *mut u8,
    __args_4: *mut i32,
) -> pair<TreeIteratorU8, bool> {
    __try_key_extraction_impl_with_arg2_u8(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_u32(
    __with_key: HashTableEmplaceUniqueClosureU32MoveTupleU32,
    __without_key: HashTableEmplaceUniqueClosureU32MoveTupleU32_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*mut u32>,
    __args_5: *mut tuple_5,
) -> PairU32HashValueTypeHashNodePtrHashIterator_4 {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_tuple_u32(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_usize_usize_tuple(
    __with_key: HashTableEmplaceUniqueClosureUsizeTupleI8,
    __without_key: HashTableEmplaceUniqueClosureUsizeTupleI8_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const usize>,
    __args_5: *mut tuple_5,
) -> PairUsizeHashValueTypeHashNodePtrHashIterator_3 {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_tuple_usize_tuple(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_usize_usize_ref_tuple(
    __with_key: HashTableEmplaceUniqueClosureUsizeRefTuple,
    __without_key: HashTableEmplaceUniqueClosureUsizeRefTuple_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*mut usize>,
    __args_5: *mut TupleContextLocalMove,
) -> pair<HashIteratorUsizeHashValueTypeHashNodePtr_3, bool> {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_tuple_usize_ref_tuple(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_usize_emplace_unique_closure(
    __with_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeI8,
    __without_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeI8_2,
    __args: *mut pair<usize, UniquePtrI8Array>,
) -> PairUsizeHashValueTypeHashNodePtrHashIterator_3 {
    __try_key_extraction_impl_emplace_unique_closure_usize(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_wasm_code(
    __with_key: TreeEmplaceHintUniqueClosureWasmCodePtrRef,
    __without_key: TreeEmplaceHintUniqueClosureWasmCodePtrRef_2,
    __args: *mut usize,
    __args_4: *mut *mut WasmCode,
) -> pair<TreeIteratorWasmCodePtr, bool> {
    __try_key_extraction_impl_with_arg2_usize(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_builtin_builtin(
    __with_key: HashTableEmplaceUniqueClosureBuiltinBuiltin,
    __without_key: HashTableEmplaceUniqueClosureBuiltinBuiltin_2,
    __args: *const Builtin,
) -> pair<HashIteratorI32HashNodePtr, bool> {
    __try_key_extraction_impl_builtin(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_builtin_builtin_ref(
    __with_key: HashTableEmplaceUniqueClosureBuiltinBuiltinRef,
    __without_key: HashTableEmplaceUniqueClosureBuiltinBuiltinRef_2,
    __args: *mut Builtin,
) -> pair<HashIteratorI32HashNodePtr, bool> {
    __try_key_extraction_impl_builtin_ref(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_code_assembler_variable_impl(
    __with_key: TreeEmplaceUniqueClosureCodeAssemblerVariableImplPtrTupleNodePtr,
    __without_key: TreeEmplaceUniqueClosureCodeAssemblerVariableImplPtrTupleNodePtr_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const *mut CodeAssemblerVariableImpl>,
    __args_5: *mut tuple_5,
) -> pair<TreeIteratorNodePtrCodeAssemblerVariableImpl, bool> {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_tuple_code_assembler_variable_impl(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_instruction_operand(
    __with_key: TreeEmplaceUniqueClosureInstructionOperandValueTypeAssessmentInstructionOperand,
    __without_key: TreeEmplaceUniqueClosureInstructionOperandValueTypeAssessmentInstructionOperand_2,
    __args: *const pair<InstructionOperand, *mut Assessment>,
) -> pair<TreeIteratorAssessment, bool> {
    __try_key_extraction_impl_emplace_unique_closure_instruction_operand(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_op_index(
    __with_key: TreeEmplaceUniqueClosureOpIndexValueTypeOpIndexPair,
    __without_key: TreeEmplaceUniqueClosureOpIndexValueTypeOpIndexPair_2,
    __args: *const pair<OpIndex, OpIndex>,
) -> pair<TreeIteratorOpIndex, bool> {
    __try_key_extraction_impl_emplace_unique_closure_op_index(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_native_module(
    __with_key: HashTableEmplaceUniqueClosureNativeModulePtrHashValueType,
    __without_key: HashTableEmplaceUniqueClosureNativeModulePtrHashValueType_2,
    __args: *mut pair<*mut NativeModule, UniquePtrNativeModuleInfo>,
) -> PairNativeModulePtrHashValueTypeHashNodePtrHashIterator {
    __try_key_extraction_impl_emplace_unique_closure_native_module(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_string16(
    __with_key: TreeEmplaceHintUniqueClosureString16,
    __without_key: TreeEmplaceHintUniqueClosureString16_2,
    __args: *const String16,
) -> pair<TreeIteratorString16, bool> {
    __try_key_extraction_impl_string16(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}
