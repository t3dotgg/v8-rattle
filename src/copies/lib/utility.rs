//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h, third_party/libc++/src/include/__utility/exchange.h, third_party/libc++/src/include/__utility/in_place.h, third_party/libc++/src/include/__utility/integer_sequence.h, third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/swap.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, Value};
use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
use crate::imports::{assign_move_measure_unit, construct_8, construct_copy_measure_unit, dispose_23};
use crate::include::v8_isolate;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::{Local, LocalVector};
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::{compare, memory};
use crate::lib::array::array;
use crate::lib::compare::{
    CmpUnspecifiedParam, SYNTH_THREE_WAY_STATIC, cmp_2, eq_strong_ordering_2, gt_strong_ordering_2,
    lt_strong_ordering_2, partial_ordering, weak_ordering,
};
use crate::lib::functional::{HashPtr, less};
use crate::lib::hash_table::{
    HashNodeAbstractCode, HashNodeModuleTypeIndex, HashNodeNativeContextTagInfo, HashNodeNodeI32Pair,
    HashNodeNodeIsizePair, HashNodeNodeValueNode, HashNodePropertyPreview, HashNodeUsizePtr, HashNodeV8DebuggerId,
    HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, HashTableEmplaceUniqueClosureAbstractCode,
    HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId, HashTableEmplaceUniqueClosureI32PairTuple,
    HashTableEmplaceUniqueClosureIsizePair, HashTableEmplaceUniqueClosureModuleTypeIndex,
    HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype,
    HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey, HashTableEmplaceUniqueClosureString16Move,
    HashTableEmplaceUniqueClosureU32I32, HashTableEmplaceUniqueClosureUsizePtr, HashTableEmplaceUniqueClosureValueNode,
    __hash_iterator,
};
use crate::lib::map::MapV8InspectorSessionImpl;
use crate::lib::memory::{SandboxChars, allocator, default_delete, shared_ptr, unique_ptr, weak_ptr};
use crate::lib::optional::{OptionalMoveBaseNativeModule, OptionalMoveBasePendingSplice_2, optional, optional_2};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::{cmp_str, string};
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::tree::TreeNodeV8InspectorSessionImpl;
use crate::lib::tuple::{
    TupleScript, get_mut_0_2, get_mut_0_tuple_2, get_mut_1_2, get_mut_1_tuple_2, get_mut_2_tuple_2, get_mut_3_tuple_2,
    get_mut_tuple_ref_2, tuple, tuple_0, tuple_1, tuple_2, tuple_3,
};
use crate::lib::unordered_map::CallProbabilities;
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::{
    DefaultThreeWayComparatorI32, PairBackingStore, PairDefaultForegroundTaskRunnerNestability, PairFn_2,
    PairI32ConstI32UnorderedMap, PairI32ConstV8ConsoleMessageStorage, PairNativeModuleCacheKeyConst,
    PairNativeModulePtr, PairOpIndexConst, PairPropertyKey, PairString16, PairStringBasicStringFlag,
    PairStringValueTypeMeasureUnit, PairTaskRunner, PairU32ConstU32, PairU32HashNodeHashIterator,
    PairU8SpanDomainDispatcher, PairUsizeConstI8, PairWasmCode, PairWasmCodeVector, __default_three_way_comparator,
    __default_three_way_comparator_2, __default_three_way_comparator_4, __integer_sequence, __integer_sequence_0,
    __integer_sequence_2, __lazy_compare_result, __priority_tag_0, __priority_tag_1, in_place_index_t, pair,
    piecewise_construct_t, swap_mut,
};
use crate::lib::vector::vector;
use crate::src::ast::ast;
use crate::src::ast::ast::{JumpStatement, Suspend, SwitchStatement, Throw, VariableProxy};
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, BlockSourceRanges, JumpStatementSourceRanges, SuspendSourceRanges,
    SwitchStatementSourceRanges, ThrowSourceRanges,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstModuleRequest, AstRawStringComparer, ModuleRequestComparer};
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::{CallTargetVector, SmallVector};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::bigint::bigint::Digits;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::tnode::TNode;
use crate::src::common::code_memory_access::JitPageReference;
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::machine_operator;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::{InstructionOperand, ParallelMove};
use crate::src::compiler::backend::instruction_scheduler::ArchInstResource;
use crate::src::compiler::backend::register_allocator::{
    ComputeStateFromManyPredecessorsVote, DelayedInsertionMapCompare, TopLevelLiveRange, TopLevelLiveRangeComparator,
};
use crate::src::compiler::backend::register_allocator_verifier::OperandAsKeyLess;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::code_assembler::{CodeAssemblerVariableImpl, ImplComparator};
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::js_inlining_heuristic::{CandidateCompare, JSInliningHeuristicCandidate};
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_matchers::{Float32Matcher, Float64Matcher, HeapObjectMatcher};
use crate::src::compiler::node_origin_table::NodeOrigin;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::OperationStateLiveness;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, Simd128, V};
use crate::src::compiler::turboshaft::loop_finder::BlockCmp;
use crate::src::compiler::turboshaft::operations::StoreOp;
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable, SparseOpIndexSideTable};
use crate::src::compiler::turboshaft::types::{Float64Type, Type, Word32Type};
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseData;
use crate::src::compiler::turboshaft::wasm_revec_reducer::{StoreInfoCompare, StoreLoadInfo};
use crate::src::copies::base::small_vector::{INLINE_SIZE_2, INLINE_SIZE_32, INLINE_SIZE_4};
use crate::src::copies::lib::array::cmp;
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_coverage::SharedFunctionInfoAndCount;
use crate::src::diagnostics::compilation_statistics::{OrderedStats, PhaseStats};
use crate::src::execution::frames::FrameSummary;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandlePreLinkingSourceTextModule, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSetStruct;
use crate::src::heap::list::List;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::V8ConsoleMessageStoragePerContextData;
use crate::src::inspector::v8_debugger_agent_impl::BreakpointInfo;
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::interpreter::bytecode_generator::SlotKind;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
use crate::src::maglev::maglev_code_generator::GapMoveTargetsRegister;
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
use crate::src::maglev::maglev_ir::{InlinedAllocation, LoadFixedArrayElement, ValueNode};
use crate::src::maglev::maglev_kna_map::KnaMap;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::UsedNode;
use crate::src::maglev::maglev_reducer::PendingSplice;
use crate::src::objects::module;
use crate::src::objects::abstract_code::{AbstractCode, eq};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::cell::Cell;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSMessageObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::Representation;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::{AsyncEvaluationOrdinalCompare, SourceTextModule, UnorderedStringSet};
use crate::src::objects::string::{ConsString, InternalizedString, String};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
use crate::src::objects::union::JSPrototype;
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
use crate::src::profiler::allocation_tracker::AllocationTrackerScriptData;
use crate::src::profiler::heap_snapshot_generator::NativeContextTagInfo;
use crate::src::regexp::regexp_ast::{CharacterClassStringLess, CharacterRange};
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::{HeapType, IndependentHeapType, IndependentValueType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeKind};
use crate::src::wasm::wasm_debug::{CachedDebuggingCode, PerIsolateDebugData};
use crate::src::wasm::wasm_engine::{CodeToLogPerModule, NativeModuleCacheKey};
use crate::src::wasm::wasm_module::{CallSiteFeedback, FunctionTypeFeedback, NameMap, WasmModuleSignatureStorage};
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
use crate::src::zone::zone_compact_set;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneVector};
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetHeapObjectHeader, FlatHashSetI32Allocator};
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_iterator;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use rt::{Place as _, Ptr, Text as _};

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

impl __default_three_way_comparator_2<Ptr<i8>, string> {
    #[inline]
    pub unsafe fn call_str(__lhs: Ptr<i8>, __rhs: Ptr<string>) -> i32 {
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

impl __default_three_way_comparator_4 {
    #[inline]
    pub unsafe fn call_usize(__lhs: Ptr<array<usize, 4>>, __rhs: Ptr<array<usize, 4>>) -> i32 {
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

impl DefaultThreeWayComparatorI32 {
    #[inline]
    pub unsafe fn call_slot_kind(
        __lhs: Ptr<tuple<SlotKind, i32, Ptr<rt::c_void>>>,
        __rhs: Ptr<tuple<SlotKind, i32, Ptr<rt::c_void>>>,
    ) -> i32 {
        let res = crate::lib::tuple::cmp(__lhs, __rhs);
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
pub unsafe fn __exchange_pending_splice(
    ret: Ptr<optional<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>>,
    __obj: Ptr<optional<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>>,
    __new_value: Ptr<optional<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>>,
) {
    ret.construct_move(__obj);
    let _old_value = rt::guard(ret);
    __obj.assign_move(__new_value);
    core::mem::forget(_old_value);
}

#[inline(always)]
pub unsafe fn __exchange_u32(__obj: Ptr<u32>, __new_value: i32) -> u32 {
    let old_value = *__obj;
    *__obj.m() = __new_value as u32;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_loop_info(ret: Ptr<LoopInfo>, __obj: Ptr<LoopInfo>, __new_value: Ptr<LoopInfo>) {
    ret.construct_move(__obj);
    __obj.assign_move(__new_value);
}

#[inline(always)]
pub unsafe fn __exchange_gap_move_targets(
    ret: Ptr<GapMoveTargetsRegister>,
    __obj: Ptr<GapMoveTargetsRegister>,
    __new_value: Ptr<GapMoveTargetsRegister>,
) {
    ret.construct_move(__obj);
    let _old_value = rt::guard(ret);
    __obj.assign_move(__new_value);
    core::mem::forget(_old_value);
}

#[inline(always)]
pub unsafe fn __exchange_used_node(__obj: Ptr<UsedNode>, __new_value: Ptr<UsedNode>) -> UsedNode {
    let old_value = *__obj;
    *__obj.m() = *__new_value;
    old_value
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

impl __lazy_compare_result<TopLevelLiveRangeComparator, Ptr<TopLevelLiveRange>> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<OldToNewRememberedSetStruct, WeakCallbackItem> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<less<i32>, Builtin> {
    #[inline]
    pub unsafe fn __less_builtin(&self) -> bool {
        let result = self.__comp.call_builtin(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_builtin(&self) -> bool {
        let result = self.__comp.call_builtin(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<less<NativeModuleCacheKey>, NativeModuleCacheKey> {
    #[inline]
    pub unsafe fn __less_native_module_cache_key(&self) -> bool {
        let result = self.__comp.call(self.__lhs, self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_native_module_cache_key(&self) -> bool {
        let result = self.__comp.call(self.__rhs, self.__lhs);
        result
    }
}

impl __lazy_compare_result<StartAddressLess, AddressRegion> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<ImportAttributesKeyComparer, Ptr<AstRawString>> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<AsyncEvaluationOrdinalCompare, Handle_2<SourceTextModule>> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(DirectHandle::from_handle(*self.__lhs), DirectHandle::from_handle(*self.__rhs));
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(DirectHandle::from_handle(*self.__rhs), DirectHandle::from_handle(*self.__lhs));
        result
    }
}

impl __lazy_compare_result<AstRawStringComparer, Ptr<AstRawString>> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<ModuleRequestComparer, Ptr<AstModuleRequest>> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<ImplComparator, Ptr<CodeAssemblerVariableImpl>> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<DelayedInsertionMapCompare, pair<Ptr<ParallelMove>, InstructionOperand>> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<CandidateCompare, JSInliningHeuristicCandidate> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(self.__lhs, self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(self.__rhs, self.__lhs);
        result
    }
}

impl __lazy_compare_result<OperandAsKeyLess, InstructionOperand> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(self.__lhs, self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(self.__rhs, self.__lhs);
        result
    }
}

impl __lazy_compare_result<BlockCmp, Ptr<Block>> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<StoreInfoCompare, StoreLoadInfo<StoreOp>> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(self.__lhs, self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(self.__rhs, self.__lhs);
        result
    }
}

impl __lazy_compare_result<CharacterClassStringLess, Vector<u32>> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl pair<i32, MapV8InspectorSessionImpl> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy_3::<allocator<TreeNodeV8InspectorSessionImpl>>(); }
}

impl pair<i32, SetI32AllocatorI32> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy_2(); }

    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: i32, __u2: Ptr<SetI32AllocatorI32>) {
        self.m().first = __u1;
        self.second.construct_move(__u2);
    }
}

impl pair<i32, UnorderedSetI32EqualTo> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }
}

impl pair<i32, AllocationTrackerScriptData> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn construct_with_pc_i32(
        &self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<Ptr<i32>>,
        mut __second_args: TupleScript,
    ) {
        self.construct_with_piecewise_construct_t(
            __pc,
            __first_args.p(),
            __second_args.p(),
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_4),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<i32>>>,
        __second_args: Ptr<TupleScript>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_4,
    ) {
        self.m().first = *get_mut_tuple_ref_2(__first_args);
        self.second.construct(
            *get_mut_0_tuple_2(__second_args),
            *get_mut_1_tuple_2(__second_args),
            *get_mut_2_tuple_2(__second_args),
            get_mut_3_tuple_2(__second_args),
        );
    }
}

impl pair<i32, V8ConsoleMessageStoragePerContextData> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<i32>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        self.m().first = *get_mut_tuple_ref_2(__first_args);
        self.m().second = rt::zeroed!(V8ConsoleMessageStoragePerContextData);
        self.second.construct();
    }
}

impl pair<string, MeasureUnit> {
    #[inline]
    pub unsafe fn destroy_measure_unit(&self) {
        dispose_23(self.second.p().raw());
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<string>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        self.m().first = string::new_copy(get_mut_tuple_ref_2(__first_args));
        construct_8(self.second.p().raw());
    }
}

impl PairStringBasicStringFlag {
    #[inline]
    pub unsafe fn destroy_flag(&self) {
        self.second.destroy();
        self.first.destroy();
    }
}

impl pair<u32, BranchHintMap> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: u32, __u2: Ptr<BranchHintMap>) {
        self.m().first = __u1;
        self.second.construct_move(__u2);
    }
}

impl pair<u32, FunctionTypeFeedback> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: u32, __u2: Ptr<FunctionTypeFeedback>) {
        self.m().first = __u1;
        self.second.construct_move(__u2);
    }
}

impl pair<Builtin, CallProbabilities> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy_2(); }
}

impl pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy::<4, _>(); }
}

impl PairOpIndexConst {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }
}

impl PairNativeModuleCacheKeyConst {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.second.destroy();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn construct_with_u1(
        &self,
        __u1: Ptr<NativeModuleCacheKey>,
        __u2: Ptr<optional<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>>,
    ) {
        self.m().first = NativeModuleCacheKey::new_copy(__u1);
        self.second.construct_move(__u2);
    }
}

impl pair<Ptr<WasmCode>, UniqueArray<u8>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: Ptr<WasmCode>, __u2: Ptr<UniqueArray<u8>>) {
        self.m().first = __u1;
        self.second.construct(__u2);
    }
}

impl pair<String16, shared_ptr<V8DebuggerScript>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.second.destroy();
        self.first.destroy();
    }
}

impl pair<String16, UnorderedSetI32EqualTo> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.second.destroy();
        self.first.destroy();
    }
}

impl pair<String16, BreakpointInfo> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.second.destroy();
        self.first.destroy();
    }
}

impl pair<MeasureUnit, MeasureUnit> {
    #[inline]
    pub unsafe fn destroy(&self) {
        dispose_23(self.second.p().raw());
        dispose_23(self.first.p().raw());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        construct_copy_measure_unit(self.first.p().raw(), other.first.p().raw());
        construct_copy_measure_unit(self.second.p().raw(), other.second.p().raw());
    }

    #[inline]
    pub unsafe fn construct(&self) {
        construct_8(self.first.p().raw());
        construct_8(self.second.p().raw());
    }

    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: Ptr<MeasureUnit>, __u2: Ptr<MeasureUnit>) {
        construct_copy_measure_unit(self.first.p().raw(), __u1.raw());
        construct_copy_measure_unit(self.second.p().raw(), __u2.raw());
    }

    #[inline]
    pub unsafe fn assign_move_measure_unit(&self, __p: Ptr<Self>) -> Ptr<Self> {
        assign_move_measure_unit(self.first.p().raw(), __p.first.p().raw());
        assign_move_measure_unit(self.second.p().raw(), __p.second.p().raw());
        self.p()
    }
}

impl PairTaskRunner {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.second.destroy::<(), (), (), ()>();
        self.first.destroy();
    }
}

impl pair<shared_ptr<NativeModule>, bool> {
    #[inline]
    pub unsafe fn destroy(&self) { self.first.destroy(); }
}

impl pair<Global<Context>, Ptr<i8>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.first.destroy(); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.first.construct_move(other.first.p());
        self.m().second = other.second;
    }

    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: Ptr<Global<Context>>, __u2: Ptr<Ptr<i8>>) {
        self.first.construct_move(__u1);
        self.m().second = *__u2;
    }
}

impl pair<LocalVector<Module>, LocalVector<Message>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.second.destroy();
        self.first.destroy();
    }
}

impl pair<DirectHandleVector<SourceTextModule>, DirectHandleVector<JSMessageObject>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.second.destroy();
        self.first.destroy();
    }
}

impl pair<Ptr<Isolate>, PerIsolateDebugData> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }
}

impl pair<JitPageReference, JitPageReference> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.second.destroy();
        self.first.destroy();
    }
}

impl pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn construct_with_u1(
        &self,
        __u1: Ptr<FixedOpIndexSidetable<OperationStateLiveness>>,
        __u2: Ptr<SparseOpIndexSideTable<BlockIndex>>,
    ) {
        self.first.construct_move(__u1);
        self.m().second = SparseOpIndexSideTable::<BlockIndex>::new_move(__u2);
    }
}

impl PairPropertyKey {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn new_move_property_key(other: Ptr<Self>) -> Self {
        Self { first: other.first, second: KnaMap::<Ptr<ValueNode>, Ptr<ValueNode>, 8, 9>::new_move(other.second.p()) }
    }

    #[inline]
    pub unsafe fn assign_move_property_key(&self, __p: Ptr<Self>) -> Ptr<Self> {
        self.m().first = __p.first;
        self.second.assign_move(__p.second.p());
        self.p()
    }
}

impl pair<Ptr<NativeModule>, CodeToLogPerModule> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }
}

impl pair<WasmCompilationResult, WasmCodeKind> {
    #[inline]
    pub unsafe fn destroy(&self) { self.first.destroy(); }
}

impl pair<WasmModuleSignatureStorage, Ptr<FunctionSig>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.first.destroy(); }

    #[inline]
    pub unsafe fn new_wasm_module_signature_storage() -> Self {
        Self { first: WasmModuleSignatureStorage::new(), second: Ptr::null() }
    }
}

impl pair<PropertyAccessTarget, PropertyAccessInfo> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().first = other.first;
        self.second.construct_move(other.second.p());
    }

    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: Ptr<PropertyAccessTarget>, __u2: Ptr<PropertyAccessInfo>) {
        self.m().first = *__u1;
        self.second.construct_copy(__u2);
    }
}

impl pair<OpIndex, BaseData> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().first = other.first;
        self.second.construct_move(other.second.p());
    }

    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: OpIndex, __u2: Ptr<BaseData>) {
        self.m().first = __u1;
        self.second.construct_move(__u2);
    }
}

impl pair<i32, String16> {
    #[inline]
    pub unsafe fn new_move_i32(other: Ptr<Self>) -> Self {
        Self { first: other.first, second: String16::new_move(other.second.p()) }
    }

    #[inline]
    pub unsafe fn with_u1_i32(__u1: usize, __u2: Ptr<String16>) -> Self {
        Self { first: __u1 as i32, second: String16::new_copy(__u2) }
    }
}

impl PairString16 {
    #[inline]
    pub unsafe fn new_move_string16(other: Ptr<Self>) -> Self {
        Self { first: String16::new_move(other.first.p()), second: unique_ptr::new_move(other.second.p()) }
    }

    #[inline]
    pub unsafe fn construct_from_pair(&self, __p: Ptr<pair<Ptr<i8>, Ptr<rt::c_void>>>) {
        self.first.construct_from_str(__p.first);
        self.m().second = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::from_ptrrtcvoid(Ptr::null());
    }
}

impl pair<i32, i32> {
    #[inline]
    pub unsafe fn new_i32() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn with_u1_i32_const(__u1: u32, __u2: i32) -> Self { Self { first: __u1 as i32, second: __u2 } }

    #[inline]
    pub unsafe fn from_pair_usize(__p: pair<usize, usize>) -> Self {
        Self { first: __p.first as i32, second: __p.second as i32 }
    }
}

impl pair<i32, u32> {
    #[inline]
    pub unsafe fn new_i32() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn assign_move_(&self, __p: Ptr<pair<i32, i32>>) -> Ptr<Self> {
        self.m().first = __p.first;
        self.m().second = __p.second as u32;
        self.p()
    }
}

impl pair<isize, u32> {
    #[inline]
    pub unsafe fn new_isize() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn with_u1_isize(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as isize, second: __u2 as u32 } }
}

impl pair<u32, u32> {
    #[inline]
    pub unsafe fn new_u32() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn with_u1_u32(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as u32, second: __u2 as u32 } }
}

impl pair<usize, Ptr<i8>> {
    #[inline]
    pub unsafe fn new_usize() -> Self { Self { first: 0, second: Ptr::null() } }
}

impl pair<usize, u32> {
    #[inline]
    pub unsafe fn new_usize() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn with_u1_usize(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as usize, second: __u2 as u32 } }
}

impl PairFn_2 {
    #[inline]
    pub unsafe fn new_fn() -> Self { Self { first: None, second: Ptr::null() } }
}

impl pair<TimeDelta, usize> {
    #[inline]
    pub unsafe fn new_time_delta() -> Self { Self { first: TimeDelta::new(), second: 0 } }
}

impl pair<Ptr<VariableProxy>, i32> {
    #[inline]
    pub unsafe fn new_variable_proxy() -> Self { Self { first: Ptr::null(), second: 0 } }
}

#[cfg(not(feature = "libv8.so"))]
impl pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn new_fn_2() -> Self { Self { first: None, second: Ptr::null() } }
}

impl pair<string, string> {
    #[inline]
    pub unsafe fn with_t1_string_basic_string(__t1: Ptr<string>, __t2: Ptr<string>) -> Self {
        Self { first: string::new_copy(__t1), second: string::new_copy(__t2) }
    }

    #[inline]
    pub unsafe fn with_u1_string_const(__u1: Ptr<string>, __u2: Ptr<Ptr<i8>>) -> Self {
        Self { first: string::new_copy(__u1), second: string::with_value(*__u2, rt::zeroed!(allocator<i8>)) }
    }

    #[inline]
    pub unsafe fn with_u1_string_basic_string_str(__u1: Ptr<i8>, __u2: Ptr<Ptr<i8>>) -> Self {
        Self {
            first: string::with_value(__u1, rt::zeroed!(allocator<i8>)),
            second: string::with_value(*__u2, rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn from_pair(__p: Ptr<pair<Ptr<i8>, Ptr<i8>>>) -> Self {
        Self {
            first: string::with_value(__p.first, rt::zeroed!(allocator<i8>)),
            second: string::with_value(__p.second, rt::zeroed!(allocator<i8>)),
        }
    }
}

impl pair<Ptr<i8>, i32> {
    #[inline]
    pub unsafe fn with_u1_str_ptrrtcvoid(__u1: Ptr<Ptr<rt::c_void>>, __u2: i32) -> Self {
        Self { first: Ptr::null(), second: __u2 }
    }
}

impl pair<i32, SmallVector<i32, 32>> {
    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: i32, __u2: Ptr<SmallVector<i32, 32>>) {
        self.m().first = __u1;
        self.second.construct_move_small_vector_move::<{ INLINE_SIZE_32 }>(__u2);
    }
}

impl pair<u8, u8> {
    #[inline]
    pub unsafe fn with_u1_u8_const(__u1: u8, __u2: i32) -> Self { Self { first: __u1, second: __u2 as u8 } }

    #[inline]
    pub unsafe fn with_u1_u8(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as u8, second: __u2 as u8 } }
}

impl PairU32ConstU32 {
    #[inline]
    pub unsafe fn with_u1_u32_const(__u1: i32, __u2: Ptr<vector<u32, allocator<u32>>>) -> Self {
        Self { first: __u1 as u32, second: vector::new_move(__u2) }
    }
}

impl pair<Handle_2<module::Module>, Ptr<UnorderedStringSet>> {
    #[inline]
    pub unsafe fn with_u1_module(__u1: HandlePreLinkingSourceTextModule, __u2: Ptr<Ptr<rt::c_void>>) -> Self {
        Self { first: Handle_2::from_handle(__u1), second: Ptr::null() }
    }
}

impl pair<TaggedHeapObject, NativeContextTagInfo> {
    #[inline]
    pub unsafe fn with_u1_heap_object(__u1: TaggedUnion<JSPrototype>, __u2: NativeContextTagInfo) -> Self {
        Self { first: __u1.base, second: __u2 }
    }
}

impl pair<MapRef, ZoneVector<MapRef>> {
    #[inline]
    pub unsafe fn construct_with_u1_map_ref(&self, __u1: MapRef, __u2: Ptr<ZoneVector<MapRef>>) {
        self.m().first = __u1;
        self.second.construct_copy(__u2);
    }
}

impl pair<string, OrderedStats> {
    #[inline]
    pub unsafe fn with_u1_string_basic_string_ordered_stats(__u1: Ptr<string>, __u2: Ptr<OrderedStats>) -> Self {
        Self { first: string::new_copy(__u1), second: OrderedStats::new_copy(__u2) }
    }
}

impl pair<SandboxChars, u32> {
    #[inline]
    pub unsafe fn with_u1_sandbox_chars(__u1: Ptr<SandboxChars>, __u2: Ptr<i32>) -> Self {
        Self { first: SandboxChars::new_move(__u1), second: *__u2 as u32 }
    }
}

impl PairBackingStore {
    #[inline]
    pub unsafe fn with_u1_backing_store(__u1: Ptr<Ptr<rt::c_void>>, __u2: MessageTemplate) -> Self {
        Self { first: unique_ptr::from_ptrrtcvoid(Ptr::null()), second: optional_2::from_value_2(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_backing_store_move(__u1: Ptr<Ptr<rt::c_void>>, __u2: MessageTemplate) -> Self {
        Self { first: unique_ptr::from_ptrrtcvoid(Ptr::null()), second: optional_2::from_value(__u2) }
    }
}

impl pair<u32, CallTargetVector> {
    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: u32, __u2: Ptr<CallTargetVector>) {
        self.m().first = __u1;
        self.second.construct_copy::<{ INLINE_SIZE_4 }>(__u2);
    }
}

impl pair<u32, NameMap> {
    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: u32, __u2: Ptr<NameMap>) {
        self.m().first = __u1;
        self.second.construct_move(__u2);
    }

    #[inline]
    pub unsafe fn construct_from_pair(&self, __p: Ptr<pair<u32, NameMap>>) {
        self.m().first = __p.first;
        self.second.construct_move(__p.second.p());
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

impl pair<DirectHandle<String>, Ptr<f64>> {
    #[inline]
    pub unsafe fn with_u1_string_direct_handle(__u1: Handle_2<InternalizedString>, __u2: Ptr<f64>) -> Self {
        Self { first: DirectHandle::from_handle_internalized_string(__u1), second: __u2 }
    }
}

impl pair<MaybeDirectHandle<String>, bool> {
    #[inline]
    pub unsafe fn with_u1_string_maybe_direct_handle(__u1: Handle_2<String>, __u2: bool) -> Self {
        Self { first: MaybeDirectHandle::from_handle::<String, _>(__u1), second: __u2 }
    }
}

impl pair<Tagged<String>, i32> {
    #[inline]
    pub unsafe fn with_u1_string_tagged(__u1: Ptr<ConsString>, __u2: i32) -> Self {
        Self { first: Tagged::from_ptr(__u1.cast()), second: __u2 }
    }
}

impl pair<Ptr<ZoneObject>, Ptr<AstNodeSourceRanges>> {
    #[inline]
    pub unsafe fn with_u1_zone_object_block(__u1: Ptr<ast::Block>, __u2: Ptr<BlockSourceRanges>) -> Self {
        Self { first: __u1.cast(), second: __u2.base.base.p() }
    }

    #[inline]
    pub unsafe fn with_u1_zone_object_jump_statement(
        __u1: Ptr<JumpStatement>,
        __u2: Ptr<JumpStatementSourceRanges>,
    ) -> Self {
        Self { first: __u1.cast(), second: __u2.base.base.p() }
    }

    #[inline]
    pub unsafe fn with_u1_zone_object_suspend(__u1: Ptr<Suspend>, __u2: Ptr<SuspendSourceRanges>) -> Self {
        Self { first: __u1.cast(), second: __u2.base.base.p() }
    }

    #[inline]
    pub unsafe fn with_u1_zone_object_switch_statement(
        __u1: Ptr<SwitchStatement>,
        __u2: Ptr<SwitchStatementSourceRanges>,
    ) -> Self {
        Self { first: __u1.cast(), second: __u2.base.base.p() }
    }

    #[inline]
    pub unsafe fn with_u1_zone_object_throw(__u1: Ptr<Throw>, __u2: Ptr<ThrowSourceRanges>) -> Self {
        Self { first: __u1.cast(), second: __u2.base.base.p() }
    }
}

impl pair<ArchInstResource, i8> {
    #[inline]
    pub unsafe fn with_u1_arch_inst_resource(__u1: ArchInstResource, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 as i8 }
    }
}

impl pair<Ptr<Node>, Representation> {
    #[inline]
    pub unsafe fn with_u1_node(__u1: TNode<Undefined>, __u2: Representation) -> Self {
        Self { first: __u1.to_node_ptr(), second: __u2 }
    }
}

impl pair<Ptr<Node>, Ptr<Node>> {
    #[inline]
    pub unsafe fn with_u1_node(__u1: Effect, __u2: Control) -> Self {
        Self { first: __u1.to_node_ptr(), second: __u2.to_node_ptr() }
    }
}

impl pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote> {
    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: Ptr<TopLevelLiveRange>, __u2: i32) {
        self.m().first = __u1;
        self.second.construct(__u2);
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<Ptr<TopLevelLiveRange>>>>,
        __second_args: Ptr<tuple_1<Ptr<i32>>>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) {
        self.m().first = *get_mut_tuple_ref_2(__first_args);
        self.second.construct(*get_mut_tuple_ref_2(__second_args));
    }
}

impl pair<OpIndex, OpIndex> {
    #[inline]
    pub unsafe fn with_u1_op_index(__u1: V<Simd128>, __u2: V<Simd128>) -> Self {
        Self { first: __u1.base, second: __u2.base }
    }
}

impl pair<Type, Type> {
    #[inline]
    pub unsafe fn with_u1_type_float64_type(__u1: Ptr<Float64Type>, __u2: Ptr<Float64Type>) -> Self {
        Self { first: __u1.base, second: __u2.base }
    }

    #[inline]
    pub unsafe fn with_u1_type_word32_type(__u1: Ptr<Word32Type>, __u2: Ptr<Word32Type>) -> Self {
        Self { first: __u1.base, second: __u2.base }
    }
}

impl pair<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>> {
    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: Ptr<InlinedAllocation>, __u2: Ptr<Zone>) {
        self.m().first = __u1;
        self.second.construct::<{ INLINE_SIZE_2 }>(__u2);
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<Ptr<InlinedAllocation>>>>,
        __second_args: Ptr<tuple_1<Ptr<Ptr<Zone>>>>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) {
        self.m().first = *get_mut_tuple_ref_2(__first_args);
        self.second.construct::<{ INLINE_SIZE_2 }>(*get_mut_tuple_ref_2(__second_args));
    }
}

impl pair<HeapType, u32> {
    #[inline]
    pub unsafe fn with_u1_heap_type_i32(__u1: IndependentHeapType, __u2: i32) -> Self {
        Self { first: __u1.to_heap_type(), second: __u2 as u32 }
    }

    #[inline]
    pub unsafe fn with_u1_heap_type_u32(__u1: IndependentHeapType, __u2: u32) -> Self {
        Self { first: __u1.to_heap_type(), second: __u2 }
    }
}

impl pair<ValueType, u32> {
    #[inline]
    pub unsafe fn with_u1_value_type_independent_heap_type(__u1: IndependentHeapType, __u2: i32) -> Self {
        Self { first: __u1.to_value_type(), second: __u2 as u32 }
    }

    #[inline]
    pub unsafe fn with_u1_value_type_independent_value_type(__u1: IndependentValueType, __u2: i32) -> Self {
        Self { first: __u1.to_value_type(), second: __u2 as u32 }
    }
}

impl pair<btree_iterator, btree_iterator> {
    #[inline]
    pub unsafe fn from_pair(__p: Ptr<pair<btree_iterator, btree_iterator>>) -> Self {
        Self {
            first: btree_iterator::from_btree_iterator(__p.first),
            second: btree_iterator::from_btree_iterator(__p.second),
        }
    }
}

impl pair<string, PhaseStats> {
    #[inline]
    pub unsafe fn from_pair(__p: Ptr<pair<string, PhaseStats>>) -> Self {
        Self { first: string::new_move(__p.first.p()), second: PhaseStats::new_move(__p.second.p()) }
    }
}

impl pair<Handle_2<String>, Handle<Object>> {
    #[inline]
    pub unsafe fn from_pair(__p: pair<Handle_2<String>, Handle_2<Cell>>) -> Self {
        Self { first: __p.first, second: Handle::from_handle(__p.second) }
    }
}

impl pair<MaybeDirectHandle<JSFunction>, DirectHandle<String>> {
    #[inline]
    pub unsafe fn from_pair(__p: pair<Handle_2<JSFunction>, DirectHandle<String>>) -> Self {
        Self { first: MaybeDirectHandle::from_handle::<JSFunction, _>(__p.first), second: __p.second }
    }

    #[inline]
    pub unsafe fn from_pair_string(__p: pair<Handle_2<JSFunction>, Handle_2<String>>) -> Self {
        Self {
            first: MaybeDirectHandle::from_handle::<JSFunction, _>(__p.first),
            second: DirectHandle::from_handle(__p.second),
        }
    }
}

impl pair<string, InstanceType> {
    #[inline]
    pub unsafe fn with_pc_instance_type(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<Ptr<string>>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_instance_type(
            __pc,
            __first_args.p(),
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_instance_type(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<string>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: string::new_move(get_mut_tuple_ref_2(__first_args)), second: 0 }
    }
}

impl pair<String16, Ptr<PropertyPreview>> {
    #[inline]
    pub unsafe fn with_pc_property_preview(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<Ptr<String16>>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_property_preview(
            __pc,
            __first_args.p(),
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_property_preview(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<String16>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: String16::new_move(get_mut_tuple_ref_2(__first_args)), second: Ptr::null() }
    }
}

impl pair<Ptr<MutablePage>, isize> {
    #[inline]
    pub unsafe fn with_pc_isize(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<Ptr<Ptr<MutablePage>>>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_isize(
            __pc,
            __first_args.p(),
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_isize(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<Ptr<MutablePage>>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: 0 }
    }
}

impl pair<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn assign_move_value_node_pair(&self, __p: Ptr<Self>) -> Ptr<Self> {
        self.first.assign_move(__p.first.p());
        self.m().second = __p.second;
        self.p()
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_value_node(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<pair<Ptr<ValueNode>, Ptr<ValueNode>>>>>,
        __second_args: Ptr<tuple_1<Ptr<Ptr<LoadFixedArrayElement>>>>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        Self {
            first: *get_mut_tuple_ref_2(__first_args),
            second: (*get_mut_tuple_ref_2(__second_args)).base.base.base.base.p(),
        }
    }
}

impl pair<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn assign_move_value_node_tuple(&self, __p: Ptr<Self>) -> Ptr<Self> {
        self.first.assign_move(__p.first.p());
        self.m().second = __p.second;
        self.p()
    }
}

impl pair<usize, i32> {
    #[inline]
    pub unsafe fn assign_usize(&self, __p: Ptr<pair<usize, i32>>) -> Ptr<Self> {
        self.m().first = __p.first;
        self.m().second = __p.second;
        self.p()
    }
}

impl pair<DirectHandle<String>, DirectHandle<Map>> {
    #[inline]
    pub unsafe fn assign_move_(&self, __p: Ptr<pair<Handle_2<String>, Handle_2<Map>>>) -> Ptr<Self> {
        self.m().first = <DirectHandle<String>>::from_handle(__p.first);
        self.m().second = <DirectHandle<Map>>::from_handle(__p.second);
        self.p()
    }
}

impl PairU8SpanDomainDispatcher {
    #[inline]
    pub unsafe fn swap_u8(&self, __p: Ptr<Self>) {
        swap_mut(self.first.p(), __p.first.p());
        memory::swap(self.second.p(), __p.second.p());
    }
}

impl pair<pair<i32, String16>, f64> {
    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_i32(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<pair<i32, String16>>>>,
        __second_args: Ptr<tuple_1<Ptr<f64>>>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        Self {
            first: pair::<i32, String16>::new_move_i32(get_mut_tuple_ref_2(__first_args)),
            second: *get_mut_tuple_ref_2(__second_args),
        }
    }
}

impl pair<usize, Global<Context>> {
    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_usize(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<usize>>>,
        __second_args: Ptr<tuple_2<Ptr<Ptr<v8_isolate::Isolate>>, Ptr<Local<Context>>>>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_2,
    ) -> Self {
        Self {
            first: *get_mut_tuple_ref_2(__first_args),
            second: Global::with_isolate(*get_mut_0_2(__second_args), *get_mut_1_2(__second_args)),
        }
    }
}

impl rt::Destroy for pair<i32, weak_ptr<V8DebuggerBarrier>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<i32, weak_ptr<V8DebuggerBarrier>>) {
        pair::<i32, weak_ptr<V8DebuggerBarrier>>::destroy_2(&*this)
    }
}

impl rt::Destroy for pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>) {
        pair::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>::destroy(&*this)
    }
}

impl rt::Destroy for pair<Ptr<rt::c_void>, weak_ptr<BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Ptr<rt::c_void>, weak_ptr<BackingStore>>) {
        pair::<Ptr<rt::c_void>, weak_ptr<BackingStore>>::destroy_2(&*this)
    }
}

impl rt::Destroy for pair<MeasureUnit, MeasureUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<MeasureUnit, MeasureUnit>) { pair::<MeasureUnit, MeasureUnit>::destroy(&*this) }
}

impl rt::Destroy for PairI32ConstI32UnorderedMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairI32ConstI32UnorderedMap) { PairI32ConstI32UnorderedMap::destroy_2(&*this) }
}

impl rt::Destroy for PairI32ConstV8ConsoleMessageStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairI32ConstV8ConsoleMessageStorage) {
        PairI32ConstV8ConsoleMessageStorage::destroy_2(&*this)
    }
}

impl rt::Destroy for pair<i32, String16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<i32, String16>) { pair::<i32, String16>::destroy(&*this) }
}

impl rt::Destroy for PairU8SpanDomainDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairU8SpanDomainDispatcher) { PairU8SpanDomainDispatcher::destroy_2(&*this) }
}

impl rt::Destroy for pair<string, OrderedStats> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, OrderedStats>) { pair::<string, OrderedStats>::destroy_2(&*this) }
}

impl rt::Destroy for pair<string, PhaseStats> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, PhaseStats>) { pair::<string, PhaseStats>::destroy_2(&*this) }
}

impl rt::Destroy for pair<SandboxChars, u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SandboxChars, u32>) { pair::<SandboxChars, u32>::destroy(&*this) }
}

impl rt::Destroy for PairBackingStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairBackingStore) { PairBackingStore::destroy(&*this) }
}

impl rt::Destroy for PairWasmCodeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairWasmCodeVector) { PairWasmCodeVector::destroy(&*this) }
}

impl rt::Destroy for pair<u32, NameMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<u32, NameMap>) { pair::<u32, NameMap>::destroy(&*this) }
}

impl rt::Destroy for PairUsizeConstI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairUsizeConstI8) { PairUsizeConstI8::destroy(&*this) }
}

impl rt::Destroy for pair<Ptr<v8_isolate::Isolate>, shared_ptr<DefaultForegroundTaskRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Ptr<v8_isolate::Isolate>, shared_ptr<DefaultForegroundTaskRunner>>) {
        pair::<Ptr<v8_isolate::Isolate>, shared_ptr<DefaultForegroundTaskRunner>>::destroy_2(&*this)
    }
}

impl rt::Destroy for pair<LocalVector<Module>, LocalVector<Message>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<LocalVector<Module>, LocalVector<Message>>) {
        pair::<LocalVector<Module>, LocalVector<Message>>::destroy(&*this)
    }
}

impl rt::Destroy for pair<DirectHandleVector<SourceTextModule>, DirectHandleVector<JSMessageObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<DirectHandleVector<SourceTextModule>, DirectHandleVector<JSMessageObject>>) {
        pair::<DirectHandleVector<SourceTextModule>, DirectHandleVector<JSMessageObject>>::destroy(&*this)
    }
}

impl rt::Destroy for pair<JitPageReference, JitPageReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<JitPageReference, JitPageReference>) {
        pair::<JitPageReference, JitPageReference>::destroy(&*this)
    }
}

impl rt::Destroy for pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>,
    ) {
        pair::<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>::destroy(&*this)
    }
}

impl rt::Destroy for PairNativeModulePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairNativeModulePtr) { PairNativeModulePtr::destroy_2(&*this) }
}

impl rt::Destroy for PairWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairWasmCode) { PairWasmCode::destroy_2(&*this) }
}

impl rt::Destroy for pair<WasmCompilationResult, WasmCodeKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<WasmCompilationResult, WasmCodeKind>) {
        pair::<WasmCompilationResult, WasmCodeKind>::destroy(&*this)
    }
}

impl rt::Destroy for pair<WasmModuleSignatureStorage, Ptr<FunctionSig>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>) {
        pair::<WasmModuleSignatureStorage, Ptr<FunctionSig>>::destroy(&*this)
    }
}

impl rt::Destroy for PairDefaultForegroundTaskRunnerNestability {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairDefaultForegroundTaskRunnerNestability) {
        PairDefaultForegroundTaskRunnerNestability::destroy_2(&*this)
    }
}

impl rt::Destroy for PairString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairString16) { PairString16::destroy(&*this) }
}

impl rt::Destroy for pair<String16, Ptr<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<String16, Ptr<Value>>) { pair::<String16, Ptr<Value>>::destroy(&*this) }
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
    __x: pair<u32, Ptr<ZoneVector<MachineType>>>,
    __y: pair<u32, Ptr<ZoneVector<MachineType>>>,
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
pub unsafe fn eq_node(__x: pair<Ptr<Node>, usize>, __y: pair<Ptr<Node>, usize>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_node_const_map_ref(
    __x: pair<Ptr<Node>, ZoneCompactSet<MapRef>>,
    __y: pair<Ptr<Node>, ZoneCompactSet<MapRef>>,
) -> bool {
    __x.first == __y.first && zone_compact_set::eq(__x.second, __y.second)
}

#[inline]
pub unsafe fn eq_node_const_field_info(
    __x: Ptr<pair<Ptr<Node>, LoadEliminationFieldInfo>>,
    __y: Ptr<pair<Ptr<Node>, LoadEliminationFieldInfo>>,
) -> bool {
    __x.first == __y.first && __x.second.eq(__y.second.p())
}

#[inline]
pub unsafe fn eq_store_representation(
    __x: Ptr<pair<StoreRepresentation, StoreRepresentation>>,
    __y: Ptr<pair<StoreRepresentation, StoreRepresentation>>,
) -> bool {
    machine_operator::eq_store_representation(__x.first, __y.first)
        && machine_operator::eq_store_representation(__x.second, __y.second)
}

#[inline]
pub unsafe fn eq_op_index(__x: pair<OpIndex, i32>, __y: pair<OpIndex, i32>) -> bool {
    __x.first.eq(__y.first) && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_string16(__x: Ptr<PairString16>, __y: Ptr<PairString16>) -> bool {
    __x.first.eq(__y.first.p()) && crate::src::copies::lib::memory::eq(__x.second, __y.second)
}

#[inline]
pub unsafe fn cmp_f64(__x: pair<f64, u32>, __y: pair<f64, u32>) -> partial_ordering {
    let c = SYNTH_THREE_WAY_STATIC.p().call_f64(__x.first, __y.first);
    if !compare::eq(c, CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    SYNTH_THREE_WAY_STATIC.p().call_u32(__x.second, __y.second).to_partial_ordering()
}

#[inline]
pub unsafe fn cmp_i32(__x: Ptr<pair<i32, String16>>, __y: Ptr<pair<i32, String16>>) -> weak_ordering {
    let c = SYNTH_THREE_WAY_STATIC.p().call_i32(__x.first, __y.first);
    if !eq_strong_ordering_2(c, CmpUnspecifiedParam { _empty: 0 }) {
        return c.to_weak_ordering_2();
    }
    SYNTH_THREE_WAY_STATIC.p().call_string16(__x.second.p(), __y.second.p())
}

#[inline]
pub unsafe fn swap(__x: Ptr<PairU8SpanDomainDispatcher>, __y: Ptr<PairU8SpanDomainDispatcher>) { __x.swap_u8(__y); }

#[inline]
pub unsafe fn make_pair(__t1: usize, __t2: Ptr<NodeOrigin>) -> pair<usize, NodeOrigin> { pair::with_t1_2(__t1, __t2) }

#[inline]
pub unsafe fn swap_mut_heap_object_header(
    __x: Ptr<FlatHashSetHeapObjectHeader>,
    __y: Ptr<FlatHashSetHeapObjectHeader>,
) {
    rt::scoped!(
        FlatHashSetHeapObjectHeader,
        t = FlatHashSetHeapObjectHeader::new_move::<
            true,
            Ptr<HeapObjectHeader>,
            HashEqHash<Ptr<HeapObjectHeader>>,
            HashEqEq<Ptr<HeapObjectHeader>>,
            true,
        >(__x)
    );
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

#[inline]
pub unsafe fn swap_mut_native_module(__x: Ptr<HashPtr<Ptr<NativeModule>>>, __y: Ptr<HashPtr<Ptr<NativeModule>>>) {
    let t = *__x;
    __x.assign_move(*__y);
    __y.assign_move(t);
}

#[inline]
pub unsafe fn swap_mut_call_site_feedback(
    __x: Ptr<UniqueArray<CallSiteFeedback>>,
    __y: Ptr<UniqueArray<CallSiteFeedback>>,
) {
    rt::object!(t = UniqueArray::<CallSiteFeedback>::construct(__x));
    __x.assign(__y);
    __y.assign(t);
}

#[inline]
pub unsafe fn swap_mut_digits(__x: Ptr<Digits>, __y: Ptr<Digits>) {
    let mut t = *__x;
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

#[inline]
pub unsafe fn swap_mut_shared_function_info_and_count(
    __x: Ptr<SharedFunctionInfoAndCount>,
    __y: Ptr<SharedFunctionInfoAndCount>,
) {
    let mut t = *__x;
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

#[inline]
pub unsafe fn swap_mut_break_location(__x: Ptr<BreakLocation>, __y: Ptr<BreakLocation>) {
    let mut t = *__x;
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

#[inline]
pub unsafe fn swap_mut_accessor_pair(
    __x: Ptr<DirectHandleVector<AccessorPair>>,
    __y: Ptr<DirectHandleVector<AccessorPair>>,
) {
    rt::scoped!(DirectHandleVector<AccessorPair>, t = <DirectHandleVector<AccessorPair>>::new_move(__x));
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

#[inline]
pub unsafe fn swap_mut_frame_summary(__x: Ptr<FrameSummary>, __y: Ptr<FrameSummary>) {
    rt::scoped!(FrameSummary, t = *__x);
    *__x.m() = *__y;
    *__y.m() = t;
}

#[inline]
pub unsafe fn swap_mut_character_range(__x: Ptr<ZoneList<CharacterRange>>, __y: Ptr<ZoneList<CharacterRange>>) {
    rt::local!(t = ZoneList::<CharacterRange>::construct_move(__x));
    __x.assign_move(__y);
    __y.assign_move(t);
}

#[inline]
pub unsafe fn swap_mut_float64_matcher(__x: Ptr<Float64Matcher>, __y: Ptr<Float64Matcher>) {
    let mut t = *__x;
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

#[inline]
pub unsafe fn swap_mut_float32_matcher(__x: Ptr<Float32Matcher>, __y: Ptr<Float32Matcher>) {
    let mut t = *__x;
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

#[inline]
pub unsafe fn swap_mut_heap_object_matcher(__x: Ptr<HeapObjectMatcher>, __y: Ptr<HeapObjectMatcher>) {
    let mut t = *__x;
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

#[inline]
pub unsafe fn swap_mut_mutable_page(__x: Ptr<List<MutablePage>>, __y: Ptr<List<MutablePage>>) {
    let mut t = List::<MutablePage>::new_move(__x);
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

#[inline]
pub unsafe fn swap_mut_cached_debugging_code(__x: Ptr<CachedDebuggingCode>, __y: Ptr<CachedDebuggingCode>) {
    rt::object!(t = CachedDebuggingCode::construct_move(__x));
    __x.assign_move(__y);
    __y.assign_move(t);
}

pub unsafe fn __try_key_extraction_impl_string(
    p1: __priority_tag_0,
    p2: impl Fn(
        Ptr<string>,
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<string>>>,
        Ptr<tuple_0>,
    ) -> PairStringValueTypeMeasureUnit
    + Copy,
    __without_key: impl Fn(
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<string>>>,
        Ptr<tuple_0>,
    ) -> PairStringValueTypeMeasureUnit
    + Copy,
    __args: Ptr<piecewise_construct_t>,
    __args_2: Ptr<tuple_1<Ptr<string>>>,
    __args_3: Ptr<tuple_0>,
) -> PairStringValueTypeMeasureUnit {
    __without_key(__args, __args_2, __args_3)
}

pub unsafe fn __try_key_extraction_impl_shared_function_info(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureAbstractCode,
    __without_key: impl Fn(
        Tagged<SharedFunctionInfo>,
        Tagged<AbstractCode>,
    ) -> pair<__hash_iterator<Ptr<HashNodeAbstractCode>>, bool>
    + Copy,
    __args: Tagged<SharedFunctionInfo>,
    __args_2: Tagged<AbstractCode>,
) -> pair<__hash_iterator<Ptr<HashNodeAbstractCode>>, bool> {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_u32_hash_value_type(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureUsizePtr,
    __without_key: impl Fn(i32, Ptr<usize>) -> pair<__hash_iterator<Ptr<HashNodeUsizePtr>>, bool> + Copy,
    __args: i32,
    __args_2: Ptr<usize>,
) -> pair<__hash_iterator<Ptr<HashNodeUsizePtr>>, bool> {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_u32_hash_node(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureU32I32,
    __without_key: impl Fn(i32) -> PairU32HashNodeHashIterator + Copy,
    __args: i32,
) -> PairU32HashNodeHashIterator {
    __without_key(__args)
}

pub unsafe fn __try_key_extraction_impl_heap_object(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype,
    __without_key: impl Fn(
        TaggedUnion<JSPrototype>,
        NativeContextTagInfo,
    ) -> pair<__hash_iterator<Ptr<HashNodeNativeContextTagInfo>>, bool>
    + Copy,
    __args: TaggedUnion<JSPrototype>,
    __args_2: NativeContextTagInfo,
) -> pair<__hash_iterator<Ptr<HashNodeNativeContextTagInfo>>, bool> {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId,
    p3: impl Fn(Ptr<pair<i32, V8DebuggerId>>) -> pair<__hash_iterator<Ptr<HashNodeV8DebuggerId>>, bool> + Copy,
    __arg: Ptr<pair<i32, V8DebuggerId>>,
) -> pair<__hash_iterator<Ptr<HashNodeV8DebuggerId>>, bool> {
    __with_key.call_i32(__arg.first.p(), __arg)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_function_sig(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureModuleTypeIndex,
    p3: impl Fn(Ptr<FunctionSig>, Ptr<ModuleTypeIndex>) -> pair<__hash_iterator<Ptr<HashNodeModuleTypeIndex>>, bool> + Copy,
    __arg1: Ptr<FunctionSig>,
    __arg2: Ptr<ModuleTypeIndex>,
) -> pair<__hash_iterator<Ptr<HashNodeModuleTypeIndex>>, bool> {
    __with_key.call_function_sig(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_i32(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureI32PairTuple,
    p3: impl Fn(
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<pair<i32, i8>>>>,
        Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNodeI32Pair>>, bool>
    + Copy,
    __pc: Ptr<piecewise_construct_t>,
    __tuple1: Ptr<tuple_1<Ptr<pair<i32, i8>>>>,
    __tuple2: Ptr<tuple_0>,
) -> pair<__hash_iterator<Ptr<HashNodeNodeI32Pair>>, bool> {
    __with_key.call_i32(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_isize(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureIsizePair,
    p3: impl Fn(
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<pair<isize, i8>>>>,
        Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNodeIsizePair>>, bool>
    + Copy,
    __pc: Ptr<piecewise_construct_t>,
    __tuple1: Ptr<tuple_1<Ptr<pair<isize, i8>>>>,
    __tuple2: Ptr<tuple_0>,
) -> pair<__hash_iterator<Ptr<HashNodeNodeIsizePair>>, bool> {
    __with_key.call_isize(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_value_node(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureValueNode,
    p3: impl Fn(
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<tuple_3<Ptr<ValueNode>>>>>,
        Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNodeValueNode>>, bool>
    + Copy,
    __pc: Ptr<piecewise_construct_t>,
    __tuple1: Ptr<tuple_1<Ptr<tuple_3<Ptr<ValueNode>>>>>,
    __tuple2: Ptr<tuple_0>,
) -> pair<__hash_iterator<Ptr<HashNodeNodeValueNode>>, bool> {
    __with_key.call_value_node(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_stack_entry_wrapper_cache_key(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey,
    p3: impl Fn(
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<StackEntryWrapperCacheKey>>>,
        Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>, bool>
    + Copy,
    __pc: Ptr<piecewise_construct_t>,
    __tuple1: Ptr<tuple_1<Ptr<StackEntryWrapperCacheKey>>>,
    __tuple2: Ptr<tuple_0>,
) -> pair<__hash_iterator<Ptr<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>, bool> {
    __with_key.call_stack_entry_wrapper_cache_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_string16(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureString16Move,
    p3: impl Fn(
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<String16>>>,
        Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodePropertyPreview>>, bool>
    + Copy,
    __pc: Ptr<piecewise_construct_t>,
    __tuple1: Ptr<tuple_1<Ptr<String16>>>,
    __tuple2: Ptr<tuple_0>,
) -> pair<__hash_iterator<Ptr<HashNodePropertyPreview>>, bool> {
    __with_key.call_string16(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_string(
    __with_key: impl Fn(
        Ptr<string>,
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<string>>>,
        Ptr<tuple_0>,
    ) -> PairStringValueTypeMeasureUnit
    + Copy,
    __without_key: impl Fn(
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<string>>>,
        Ptr<tuple_0>,
    ) -> PairStringValueTypeMeasureUnit
    + Copy,
    __args: Ptr<piecewise_construct_t>,
    __args_2: Ptr<tuple_1<Ptr<string>>>,
    __args_3: Ptr<tuple_0>,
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

pub unsafe fn __try_key_extraction_i32(
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId,
    __without_key: impl Fn(Ptr<pair<i32, V8DebuggerId>>) -> pair<__hash_iterator<Ptr<HashNodeV8DebuggerId>>, bool> + Copy,
    __args: Ptr<pair<i32, V8DebuggerId>>,
) -> pair<__hash_iterator<Ptr<HashNodeV8DebuggerId>>, bool> {
    __try_key_extraction_impl_emplace_unique_closure(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_pair(
    __with_key: HashTableEmplaceUniqueClosureI32PairTuple,
    __without_key: impl Fn(
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<pair<i32, i8>>>>,
        Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNodeI32Pair>>, bool>
    + Copy,
    __args: Ptr<piecewise_construct_t>,
    __args_2: Ptr<tuple_1<Ptr<pair<i32, i8>>>>,
    __args_3: Ptr<tuple_0>,
) -> pair<__hash_iterator<Ptr<HashNodeNodeI32Pair>>, bool> {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_i32(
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
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<pair<isize, i8>>>>,
        Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNodeIsizePair>>, bool>
    + Copy,
    __args: Ptr<piecewise_construct_t>,
    __args_2: Ptr<tuple_1<Ptr<pair<isize, i8>>>>,
    __args_3: Ptr<tuple_0>,
) -> pair<__hash_iterator<Ptr<HashNodeNodeIsizePair>>, bool> {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_isize(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_value_node(
    __with_key: HashTableEmplaceUniqueClosureValueNode,
    __without_key: impl Fn(
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<tuple_3<Ptr<ValueNode>>>>>,
        Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNodeValueNode>>, bool>
    + Copy,
    __args: Ptr<piecewise_construct_t>,
    __args_2: Ptr<tuple_1<Ptr<tuple_3<Ptr<ValueNode>>>>>,
    __args_3: Ptr<tuple_0>,
) -> pair<__hash_iterator<Ptr<HashNodeNodeValueNode>>, bool> {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_value_node(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_function_sig(
    __with_key: HashTableEmplaceUniqueClosureModuleTypeIndex,
    __without_key: impl Fn(
        Ptr<FunctionSig>,
        Ptr<ModuleTypeIndex>,
    ) -> pair<__hash_iterator<Ptr<HashNodeModuleTypeIndex>>, bool>
    + Copy,
    __args: Ptr<FunctionSig>,
    __args_2: Ptr<ModuleTypeIndex>,
) -> pair<__hash_iterator<Ptr<HashNodeModuleTypeIndex>>, bool> {
    __try_key_extraction_impl_emplace_unique_closure_function_sig(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_stack_entry_wrapper_cache_key(
    __with_key: HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey,
    __without_key: impl Fn(
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<StackEntryWrapperCacheKey>>>,
        Ptr<tuple_0>,
    )
        -> pair<__hash_iterator<Ptr<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>, bool>
    + Copy,
    __args: Ptr<piecewise_construct_t>,
    __args_2: Ptr<tuple_1<Ptr<StackEntryWrapperCacheKey>>>,
    __args_3: Ptr<tuple_0>,
) -> pair<__hash_iterator<Ptr<HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>>, bool> {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_stack_entry_wrapper_cache_key(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string16(
    __with_key: HashTableEmplaceUniqueClosureString16Move,
    __without_key: impl Fn(
        Ptr<piecewise_construct_t>,
        Ptr<tuple_1<Ptr<String16>>>,
        Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodePropertyPreview>>, bool>
    + Copy,
    __args: Ptr<piecewise_construct_t>,
    __args_2: Ptr<tuple_1<Ptr<String16>>>,
    __args_3: Ptr<tuple_0>,
) -> pair<__hash_iterator<Ptr<HashNodePropertyPreview>>, bool> {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_string16(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/utility.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
