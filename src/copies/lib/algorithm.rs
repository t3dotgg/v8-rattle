// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/adjacent_find.h, third_party/libc++/src/include/__algorithm/all_of.h, third_party/libc++/src/include/__algorithm/any_of.h, third_party/libc++/src/include/__algorithm/binary_search.h, third_party/libc++/src/include/__algorithm/comp.h, third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/copy_backward.h, third_party/libc++/src/include/__algorithm/copy_if.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/count.h, third_party/libc++/src/include/__algorithm/equal.h, third_party/libc++/src/include/__algorithm/fill.h, third_party/libc++/src/include/__algorithm/fill_n.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/find_if.h, third_party/libc++/src/include/__algorithm/for_each.h, third_party/libc++/src/include/__algorithm/in_out_result.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/iter_swap.h, third_party/libc++/src/include/__algorithm/lexicographical_compare.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/make_heap.h, third_party/libc++/src/include/__algorithm/make_projected.h, third_party/libc++/src/include/__algorithm/merge.h, third_party/libc++/src/include/__algorithm/min_element.h, third_party/libc++/src/include/__algorithm/mismatch.h, third_party/libc++/src/include/__algorithm/move.h, third_party/libc++/src/include/__algorithm/move_backward.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/ranges_all_of.h, third_party/libc++/src/include/__algorithm/ranges_any_of.h, third_party/libc++/src/include/__algorithm/ranges_fill.h, third_party/libc++/src/include/__algorithm/ranges_lower_bound.h, third_party/libc++/src/include/__algorithm/ranges_max_element.h, third_party/libc++/src/include/__algorithm/ranges_min_element.h, third_party/libc++/src/include/__algorithm/ranges_sort.h, third_party/libc++/src/include/__algorithm/ranges_transform.h, third_party/libc++/src/include/__algorithm/ranges_upper_bound.h, third_party/libc++/src/include/__algorithm/remove.h, third_party/libc++/src/include/__algorithm/remove_if.h, third_party/libc++/src/include/__algorithm/replace.h, third_party/libc++/src/include/__algorithm/rotate.h, third_party/libc++/src/include/__algorithm/search.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/simd_utils.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/sort_heap.h, third_party/libc++/src/include/__algorithm/stable_sort.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/unique.h, third_party/libc++/src/include/__algorithm/upper_bound.h

use std::marker::PhantomData;
use crate::imports::{
    __libcpp_verbose_abort, __sort_f32, __sort_f64, __sort_i16, __sort_i32, __sort_i8_2, __sort_isize, __sort_u16,
    __sort_u32, __sort_u8, __sort_usize,
};
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_inspector::V8StackTraceId;
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::Task;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::{algorithm, functional, map, memory};
use crate::lib::algorithm::{
    BLOCK_SIZE, FindFirstSetClosure, FindGenericClosure, InOutResultHeapObjectHeader, InOutResultMicrotaskQueue,
    InOutResultPageIterator, InOutResultTaskWrapIter, InOutResultU8Vector, InvertDomainDispatcher,
    IterOpsClassicAlgPolicy, IterOpsRangeAlgPolicy, LessVoid, ProjectedPred, UnwrapIterImplFalse, __adjacent_find_ptr,
    __all_of, __all_of_2, __any_of, __any_of_const_iterator, __any_of_ptr_identity, __any_of_ptr_ptr,
    __any_of_ptr_wrap_iter_identity, __buffered_inplace_merge_ptr, __copy_impl, __copy_n_ptr, __count_bool,
    __equal_iter_impl_identity, __equal_to, __fill, __fill_n_ptr_isize, __find_generic_3, __find_identity_const,
    __find_if_deque_iterator, __find_if_wrap_iter, __find_map_ref, __half_inplace_merge_pair_ptr_reverse_iterator_pair,
    __half_inplace_merge_u8, __half_positive, __in_out_result, __invert, __less, __load_vector, __load_vector_usizex4,
    __lower_bound_i32, __make_heap, __make_heap_ptr, __make_heap_ptr_2, __make_heap_ref, __max_element, __min_element,
    __min_element_with_proj, __mismatch_last2, __mismatch_loop, __move_2, __move_backward, __move_backward_3,
    __move_backward_impl, __move_impl, __move_ptr, __partial_sort, __partial_sort_ptr,
    __partial_sort_ref_range_alg_policy, __pop_heap, __rewrap_iter, __rewrap_range, __rotate, __rotate_ptr, __sort,
    __sort3, __sort3_2, __sort3_fn_ptr, __sort3_projected_pred, __sort3_void_ptr, __sort4_fn_ptr,
    __sort4_projected_pred, __sort4_void_ptr, __sort5_fn_ptr, __sort5_projected_pred, __sort5_void_ptr, __sort_heap,
    __sort_heap_ptr, __transform, __unwrap_iter, __unwrap_iter_2, __unwrap_iter_impl, __unwrap_range_2,
    __upper_bound_ref_ptr, __upper_bound_wrap_iter, copy_2, find_if, find_if_2, find_if_3, find_if_ptr, find_if_ref,
    find_ptr_wrap_iter, lower_bound_with_comp, lower_bound_with_comp_ref, sort_with_comp_ptr,
};
use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::bit::{__countl_zero, __countr_zero, __countr_zero_u32, __libcpp_blsr};
use crate::lib::bit_reference::{__bit_iterator, sub};
use crate::lib::bitset::__bitset_1;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::deque::{__deque_iterator, __segmented_iterator_traits, eq};
use crate::lib::functional::{RangesLess, __bind_front_t, __identity, greater, identity, invoke, invoke_4, less};
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, ne_hash_const_iterator};
use crate::lib::iterator::{
    InsertIteratorHeapObjectHeader, MoveIteratorTask, NEXT, ReverseIteratorCpuProfile, __wrap_iter,
    back_insert_iterator, eq_ptr, eq_wrap_iter, move_iterator, ne, ne_ptr___wrap_iter, reverse_iterator, sub_wrap_iter,
};
use crate::lib::map::MapConstIteratorFieldInfo_2;
use crate::lib::memory::{
    UniquePtrPersistentNode, __assume_valid_range_ptr, __assume_valid_range_ptr_ref, __assume_valid_range_ref,
    __assume_valid_range_wrap_iter, __construct_at_with_arg, __construct_at_with_arg_2, __destruct_n, allocator,
    default_delete, eq_value, shared_ptr, unique_ptr, unique_ptr_2,
};
use crate::lib::ranges::{BEGIN, END, iota_view, iota_view_iterator};
use crate::lib::regex::csub_match;
use crate::lib::string::{cmp, string};
use crate::lib::tree::{TreeConstIteratorValueNode, __tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::tuple::tuple_3;
use crate::lib::type_traits::{
    __invoke, __invoke_closure_2, __invoke_equal_to, __invoke_find_generic_closure, __invoke_fn_ref_4,
    __invoke_identity, __invoke_less, __invoke_member_bind_front_t, __invoke_member_ref_member, __invoke_void,
    __to_unsigned_like_i32,
};
use crate::lib::utility::{
    PairDefaultForegroundTaskRunnerNestability, PairString16, PairU8SpanDomainDispatcher, PairWasmCodePtr, make_pair,
    pair,
};
use crate::lib::vector::vector;
use crate::src::api::api::FastIterateArrayEntry;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::handler_table::LookupReturnIterator;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::backend::instruction::{Instruction, InstructionOperand};
use crate::src::compiler::backend::instruction_scheduler::InstructionSchedulerScheduleClosure;
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, CasesSortedByValueClosure};
use crate::src::compiler::backend::register_allocator::{
    InactiveLiveRange, LifetimePosition, LiveRange, LiveRangeOrdering, SlotUseKind, TopLevelLiveRange, UseInterval,
};
use crate::src::compiler::backend::simd_shuffle::AllInRangeOrTopBitSetClosure;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::heap_refs::{MapRef, ObjectData};
use crate::src::compiler::js_heap_broker::RecentData;
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
use crate::src::compiler::map_inference::AnyOfInstanceTypesUnsafeClosure;
use crate::src::compiler::node::{Node, UsesConstIterator};
use crate::src::compiler::persistent_map::IterationOrder;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::ReduceInputGraphBranchClosure;
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::operations::SwitchOpCase;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreObservability;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecAnalyzerClosure;
use crate::src::copies::lib::type_traits;
use crate::src::copies::lib::bit::{__bit_log2_u32, __countr_zero_u16, __countr_zero_u8};
use crate::src::copies::lib::functional::{bit_or, logical_not};
use crate::src::copies::lib::memory::__assume_valid_range;
use crate::src::copies::lib::type_traits::{
    __invoke_all_in_range_or_top_bit_set_closure, __invoke_async_parent_for_closure,
    __invoke_build_collection_iterator_step_closure, __invoke_call_closure_i32, __invoke_context_worklist_pair,
    __invoke_i32, __invoke_is_empty_closure_free_list_entry, __invoke_iterate_closure, __invoke_member_used_node,
    __invoke_pre_finalizer, __invoke_schedule_closure_2, __invoke_switch_op_case_switch_op_case,
    __invoke_trigger_callbacks_closure, __invoke_usize, __invoke_value_node,
    __invoke_writes_context_slot_offset_closure,
};
use crate::src::copies::lib::utility::{
    eq_string16, swap, swap_mut_break_location, swap_mut_cached_debugging_code, swap_mut_frame_summary,
    swap_mut_shared_function_info_and_count,
};
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_coverage::SharedFunctionInfoAndCount;
use crate::src::execution::isolate;
use crate::src::execution::frames::FrameSummary;
use crate::src::execution::isolate::CompactMicrotaskQueuesClosure;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::FlagValue;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::traced_handles::GetNodeBoundsClosure;
use crate::src::heap::cppgc_internal::free_list::{FreeListEntry, FreeListIsEmptyClosure};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::persistent_node::IterateClosure;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollectorAllocationObserver;
use crate::src::heap::marking_worklist::{ContextWorklistPair, MarkingWorklistsIsEmptyClosure};
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory, ReleaseUpToClosure};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::spaces::ConstPageIterator;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger::AsyncParentForClosure;
use crate::src::inspector::v8_profiler_agent_impl::ProfileDescriptor;
use crate::src::inspector::v8_stack_trace_impl::StackFrame;
use crate::src::libplatform::default_foreground_task_runner::{DelayedEntry, DelayedEntryCompare};
use crate::src::maglev::maglev_ir;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
use crate::src::maglev::maglev_graph_builder::{BuildCollectionIteratorStepClosure, MaglevCallSiteInfo};
use crate::src::maglev::maglev_interpreter_frame_state::WritesContextSlotOffsetClosure;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_loop_peeler::{ExitEdge, RewireLoopConnectionsClosure};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::UsedNode;
use crate::src::objects::slots_atomic;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{SLOT_DATA_SIZE_U32, UnalignedSlotReference};
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::objects::string::String;
use crate::src::profiler::profile_generator::{CpuProfile, CpuProfileSampleInfo, SourcePositionTuple};
use crate::src::regexp::regexp::CaptureIndexLess;
use crate::src::regexp::regexp_ast::Capture;
use crate::src::snapshot::sort_builtins::BuiltinDensitySlot;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::wasm::canonical_types::{CanonicalEquality, CanonicalType};
use crate::src::wasm::compilation_environment::{CompilationEventCallback, ReleaseAfterFinalEvent};
use crate::src::wasm::inlining_tree::{InliningTree, TreeNodeOrdering};
use crate::src::wasm::module_compiler::TriggerCallbacksClosure;
use crate::src::wasm::module_decoder_impl::DecodeExportSectionClosure;
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::CachedDebuggingCode;
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_module::{WasmExport, WasmMemory};
use crate::src::wasm::wasm_module_builder::WasmModuleBuilderWasmDataSegment;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::zone::zone_compact_set::ZoneCompactSetConstIterator;
use crate::src::zone::zone_containers::{IntVector, ZoneVector};
use crate::third_party::inspector_protocol::crdtp::dispatch::{DomainDispatcher, FirstLessThan};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __adjacent_find(
    mut __first: Ptr<SwitchOpCase>,
    __last: Ptr<SwitchOpCase>,
    __pred: impl Fn(SwitchOpCase, SwitchOpCase) -> bool + Copy,
    __proj: __identity,
) -> Ptr<SwitchOpCase> {
    if __first == __last {
        return __first;
    }
    let mut i = __first;
    while {
        i = i.add(1);
        i
    } != __last
    {
        if __invoke_switch_op_case_switch_op_case(
            __pred,
            *__invoke_identity(__proj, __first),
            *__invoke_identity(__proj, i),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn adjacent_find(
    __first: Ptr<SwitchOpCase>,
    __last: Ptr<SwitchOpCase>,
    __pred: impl Fn(SwitchOpCase, SwitchOpCase) -> bool + Copy,
) -> Ptr<SwitchOpCase> {
    let proj = rt::room!(__identity);
    __adjacent_find(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn __all_of_with_last_free_list_entry(
    __first: __wrap_iter<Ptr<Ptr<FreeListEntry>>>,
    __last: __wrap_iter<Ptr<Ptr<FreeListEntry>>>,
    __pred: Ptr<FreeListIsEmptyClosure>,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: Ptr<FreeListEntry>| !__invoke_is_empty_closure_free_list_entry(__pred, __arg);
    !__any_of_with_last_free_list_entry(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_with_last_u8(
    __first: __wrap_iter<Ptr<u8>>,
    __last: __wrap_iter<Ptr<u8>>,
    __pred: Ptr<AllInRangeOrTopBitSetClosure>,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: u8| !__invoke_all_in_range_or_top_bit_set_closure(__pred, __arg);
    !__any_of_ptr_wrap_iter_identity(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_with_last_usize(
    __first: Ptr<usize>,
    __last: Ptr<usize>,
    __pred: Ptr<logical_not>,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: usize| !__invoke_usize(*__pred, __arg);
    !__any_of_ptr_identity(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn all_of_context_worklist_pair(
    __first: __wrap_iter<Ptr<ContextWorklistPair>>,
    __last: __wrap_iter<Ptr<ContextWorklistPair>>,
    mut __pred: MarkingWorklistsIsEmptyClosure,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_2(__first, __last, __pred.p(), proj.p())
}

#[inline]
pub unsafe fn all_of_free_list_entry(
    __first: __wrap_iter<Ptr<Ptr<FreeListEntry>>>,
    __last: __wrap_iter<Ptr<Ptr<FreeListEntry>>>,
    mut __pred: FreeListIsEmptyClosure,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_with_last_free_list_entry(__first, __last, __pred.p(), proj)
}

#[inline]
pub unsafe fn all_of_u8(
    __first: __wrap_iter<Ptr<u8>>,
    __last: __wrap_iter<Ptr<u8>>,
    mut __pred: AllInRangeOrTopBitSetClosure,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_with_last_u8(__first, __last, __pred.p(), proj)
}

#[inline]
pub unsafe fn all_of_usize(__first: Ptr<usize>, __last: Ptr<usize>, mut __pred: logical_not) -> bool {
    let proj = rt::room!(__identity);
    __all_of_with_last_usize(__first, __last, __pred.p(), proj)
}

#[inline]
pub unsafe fn __any_of_with_last_wasm_data_segment(
    __first: Ptr<WasmModuleBuilderWasmDataSegment>,
    __last: Ptr<WasmModuleBuilderWasmDataSegment>,
    __pred: impl Fn(Ptr<WasmModuleBuilderWasmDataSegment>) -> bool + Copy,
    __proj: __identity,
) -> bool {
    __find_if_wasm_data_segment(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_with_last_sample_info(
    __first: __deque_iterator<CpuProfileSampleInfo>,
    __last: __deque_iterator<CpuProfileSampleInfo>,
    __pred: impl Fn(Ptr<CpuProfileSampleInfo>) -> bool + Copy,
    __proj: __identity,
) -> bool {
    !eq(__find_if_deque_iterator::<_, 9>(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_with_last_value_node(
    __first: TreeConstIteratorValueNode,
    __last: TreeConstIteratorValueNode,
    __pred: Ptr<WritesContextSlotOffsetClosure>,
    __proj: __identity,
) -> bool {
    ne_tree_const_iterator(__find_if_value_node(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_with_last_context_worklist_pair(
    __first: __wrap_iter<Ptr<ContextWorklistPair>>,
    __last: __wrap_iter<Ptr<ContextWorklistPair>>,
    __pred: impl Fn(ContextWorklistPair) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> bool {
    !eq_wrap_iter(__find_if_context_worklist_pair(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_with_last_free_list_entry(
    __first: __wrap_iter<Ptr<Ptr<FreeListEntry>>>,
    __last: __wrap_iter<Ptr<Ptr<FreeListEntry>>>,
    __pred: impl Fn(Ptr<FreeListEntry>) -> bool + Copy,
    __proj: __identity,
) -> bool {
    !eq_wrap_iter(__find_if_free_list_entry(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_with_last_const_iterator(
    __first: UsesConstIterator,
    __last: UsesConstIterator,
    __pred: impl Fn(Ptr<Node>) -> bool + Copy,
    __proj: __identity,
) -> bool {
    __find_if_const_iterator(__first, __last, __pred, __proj).ne(__last)
}

#[inline]
pub unsafe fn any_of_const_iterator(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: Ptr<AnyOfInstanceTypesUnsafeClosure>,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_const_iterator(__first, __last, __pred, proj.p())
}

#[inline]
pub unsafe fn any_of_basic_block(
    __first: Ptr<Ptr<BasicBlock>>,
    __last: Ptr<Ptr<BasicBlock>>,
    __pred: impl Fn(Ptr<BasicBlock>) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_ptr_ptr(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn binary_search(
    mut __first: Ptr<TrappingInstructionData>,
    __last: Ptr<TrappingInstructionData>,
    __value: Ptr<TrappingInstructionData>,
    mut __comp: Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>,
) -> bool {
    __first = lower_bound_with_comp_ref(__first, __last, __value, __comp.p());
    __first != __last && !rt::known(__comp)(__value.raw(), __first.raw())
}

impl __equal_to {
    #[inline]
    pub unsafe fn call_i8_i8(self, __x: i8, __y: i8) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_i8_u8(self, __x: i8, __y: u8) -> bool { __x as i32 == __y as i32 }

    #[inline]
    pub unsafe fn call_f64(self, __x: f64, __y: f64) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_f32(self, __x: f32, __y: f32) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_i32(self, __x: i32, __y: i32) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_string(self, __x: Ptr<string>, __y: Ptr<string>) -> bool { crate::lib::string::eq(__x, __y) }

    #[inline]
    pub unsafe fn call_u8_i8(self, __x: u8, __y: i8) -> bool { __x as i32 == __y as i32 }

    #[inline]
    pub unsafe fn call_u32(self, __x: u32, __y: u32) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_usize(self, __x: usize, __y: usize) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_u16_i8(self, __x: u16, __y: i8) -> bool { __x as i32 == __y as i32 }

    #[inline]
    pub unsafe fn call_u16_u16(self, __x: u16, __y: u16) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_machine_type(self, __x: MachineType, __y: MachineType) -> bool { __x.eq(__y) }

    #[inline]
    pub unsafe fn call_variable(self, __x: Variable, __y: Variable) -> bool { __x.eq(__y) }

    #[inline]
    pub unsafe fn call_op_index(self, __x: OpIndex, __y: OpIndex) -> bool { __x.eq(__y) }

    #[inline]
    pub unsafe fn call_value_type(self, __x: ValueType, __y: ValueType) -> bool { __x.eq(__y) }
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_marking_type(self, __lhs: HeapMarkingType, __rhs: HeapMarkingType) -> bool {
        (__lhs as u8) < __rhs as u8
    }

    #[inline]
    pub unsafe fn call_sweeping_type(self, __lhs: HeapSweepingType, __rhs: HeapSweepingType) -> bool {
        (__lhs as u8) < __rhs as u8
    }

    #[inline]
    pub unsafe fn call_f64_f64(self, __lhs: f64, __rhs: f64) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_f64_unaligned_slot_reference(self, __lhs: f64, __rhs: UnalignedSlotReference<f64>) -> bool {
        __lhs < __rhs.to_value()
    }

    #[inline]
    pub unsafe fn call_f32(self, __lhs: f32, __rhs: UnalignedSlotReference<f32>) -> bool { __lhs < __rhs.to_value() }

    #[inline]
    pub unsafe fn call_i32_i32(self, __lhs: i32, __rhs: i32) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_i32_unaligned_slot_reference(self, __lhs: i32, __rhs: UnalignedSlotReference<i32>) -> bool {
        __lhs < __rhs.to_value()
    }

    #[inline]
    pub unsafe fn call_isize(self, __lhs: isize, __rhs: UnalignedSlotReference<isize>) -> bool {
        __lhs < __rhs.to_value()
    }

    #[inline]
    pub unsafe fn call_i16(self, __lhs: i16, __rhs: UnalignedSlotReference<i16>) -> bool { __lhs < __rhs.to_value() }

    #[inline]
    pub unsafe fn call_i8(self, __lhs: i8, __rhs: UnalignedSlotReference<i8>) -> bool { __lhs < __rhs.to_value() }

    #[inline]
    pub unsafe fn call_string_2(self, __lhs: Ptr<string>, __rhs: Ptr<string>) -> bool {
        lt_strong_ordering_2(cmp(__lhs, __rhs), CmpUnspecifiedParam { _empty: 0 })
    }

    #[inline]
    pub unsafe fn call_u8_u8(self, __lhs: u8, __rhs: u8) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_u8_unaligned_slot_reference(self, __lhs: u8, __rhs: UnalignedSlotReference<u8>) -> bool {
        __lhs < __rhs.to_value()
    }

    #[inline]
    pub unsafe fn call_u32_u32(self, __lhs: u32, __rhs: u32) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_u32_unaligned_slot_reference(self, __lhs: u32, __rhs: UnalignedSlotReference<u32>) -> bool {
        __lhs < __rhs.to_value()
    }

    #[inline]
    pub unsafe fn call_usize_usize(self, __lhs: usize, __rhs: usize) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_usize_unaligned_slot_reference(
        self,
        __lhs: usize,
        __rhs: UnalignedSlotReference<usize>,
    ) -> bool {
        __lhs < __rhs.to_value()
    }

    #[inline]
    pub unsafe fn call_u16(self, __lhs: u16, __rhs: UnalignedSlotReference<u16>) -> bool { __lhs < __rhs.to_value() }

    #[inline]
    pub unsafe fn call_time_delta(self, __lhs: TimeDelta, __rhs: TimeDelta) -> bool {
        lt_strong_ordering_2(__lhs.cmp(__rhs), CmpUnspecifiedParam { _empty: 0 })
    }

    #[inline]
    pub unsafe fn call_shared_function_info_and_count(
        self,
        __lhs: Ptr<SharedFunctionInfoAndCount>,
        __rhs: Ptr<SharedFunctionInfoAndCount>,
    ) -> bool {
        (*__lhs).lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_elements_kind(self, __lhs: ElementsKind, __rhs: ElementsKind) -> bool {
        (__lhs as i32) < __rhs as i32
    }

    #[inline]
    pub unsafe fn call_i32_flag_value(self, __lhs: FlagValue<i32>, __rhs: FlagValue<i32>) -> bool {
        __lhs.to_value() < __rhs.to_value()
    }

    #[inline]
    pub unsafe fn call_source_position_tuple(self, __lhs: SourcePositionTuple, __rhs: SourcePositionTuple) -> bool {
        __lhs.lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_unaligned_slot_reference_f64(self, __lhs: UnalignedSlotReference<f64>, __rhs: f64) -> bool {
        __lhs.to_value() < __rhs
    }

    #[inline]
    pub unsafe fn call_unaligned_slot_reference_f32(self, __lhs: UnalignedSlotReference<f32>, __rhs: f32) -> bool {
        __lhs.to_value() < __rhs
    }

    #[inline]
    pub unsafe fn call_unaligned_slot_reference_i32(self, __lhs: UnalignedSlotReference<i32>, __rhs: i32) -> bool {
        __lhs.to_value() < __rhs
    }

    #[inline]
    pub unsafe fn call_unaligned_slot_reference_isize(
        self,
        __lhs: UnalignedSlotReference<isize>,
        __rhs: isize,
    ) -> bool {
        __lhs.to_value() < __rhs
    }

    #[inline]
    pub unsafe fn call_unaligned_slot_reference_i16(self, __lhs: UnalignedSlotReference<i16>, __rhs: i16) -> bool {
        __lhs.to_value() < __rhs
    }

    #[inline]
    pub unsafe fn call_unaligned_slot_reference_i8(self, __lhs: UnalignedSlotReference<i8>, __rhs: i8) -> bool {
        __lhs.to_value() < __rhs
    }

    #[inline]
    pub unsafe fn call_unaligned_slot_reference_u8(self, __lhs: UnalignedSlotReference<u8>, __rhs: u8) -> bool {
        __lhs.to_value() < __rhs
    }

    #[inline]
    pub unsafe fn call_unaligned_slot_reference_u32(self, __lhs: UnalignedSlotReference<u32>, __rhs: u32) -> bool {
        __lhs.to_value() < __rhs
    }

    #[inline]
    pub unsafe fn call_unaligned_slot_reference_usize(
        self,
        __lhs: UnalignedSlotReference<usize>,
        __rhs: usize,
    ) -> bool {
        __lhs.to_value() < __rhs
    }

    #[inline]
    pub unsafe fn call_unaligned_slot_reference_u16(self, __lhs: UnalignedSlotReference<u16>, __rhs: u16) -> bool {
        __lhs.to_value() < __rhs
    }

    #[inline]
    pub unsafe fn call_lifetime_position(self, __lhs: LifetimePosition, __rhs: LifetimePosition) -> bool {
        __lhs.lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_slot_use_kind(self, __lhs: SlotUseKind, __rhs: SlotUseKind) -> bool {
        (__lhs as i32) < __rhs as i32
    }

    #[inline]
    pub unsafe fn call_use_interval(self, __lhs: UseInterval, __rhs: UseInterval) -> bool { __lhs.lt(__rhs) }

    #[inline]
    pub unsafe fn call_store_observability(self, __lhs: StoreObservability, __rhs: StoreObservability) -> bool {
        (__lhs as i32) < __rhs as i32
    }

    #[inline]
    pub unsafe fn call_canonical_type_index(self, __lhs: CanonicalTypeIndex, __rhs: CanonicalTypeIndex) -> bool {
        lt_strong_ordering_2(__lhs.cmp(__rhs), CmpUnspecifiedParam { _empty: 0 })
    }
}

impl __copy_impl {
    #[inline]
    pub unsafe fn call_str(
        self,
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        mut __result: Ptr<u16>,
    ) -> __in_out_result<Ptr<i8>, Ptr<u16>> {
        while __first != __last {
            *__result.m() = *__first as u16;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<i8>, Ptr<u16>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_csub_match(
        self,
        mut __first: Ptr<csub_match>,
        __last: Ptr<csub_match>,
        mut __result: Ptr<csub_match>,
    ) -> __in_out_result<Ptr<csub_match>, Ptr<csub_match>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<csub_match>, Ptr<csub_match>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_u8_ptr(
        self,
        mut __first: Ptr<vector<u8, allocator<u8>>>,
        __last: Ptr<vector<u8, allocator<u8>>>,
        mut __result: Ptr<vector<u8, allocator<u8>>>,
    ) -> InOutResultU8Vector {
        while __first != __last {
            __result.assign_value_vector_2(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        InOutResultU8Vector { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_str_2(
        self,
        mut __first: Ptr<u8>,
        __last: Ptr<u8>,
        mut __result: Ptr<u16>,
    ) -> __in_out_result<Ptr<u8>, Ptr<u16>> {
        while __first != __last {
            *__result.m() = *__first as u16;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<u8>, Ptr<u16>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_u16(
        self,
        mut __first: Ptr<u16>,
        __last: Ptr<u16>,
        mut __result: Ptr<u8>,
    ) -> __in_out_result<Ptr<u16>, Ptr<u8>> {
        while __first != __last {
            *__result.m() = *__first as u8;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<u16>, Ptr<u8>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_task(
        self,
        __first: MoveIteratorTask,
        __last: MoveIteratorTask,
        mut __result: Ptr<unique_ptr<Task, default_delete<Task>>>,
    ) -> InOutResultTaskWrapIter {
        while !eq_ptr(__first.p(), __last.p()) {
            __result.assign_move::<(), (), ()>(__first.deref::<unique_ptr<Task, default_delete<Task>>>());
            __first.inc();
            __result = __result.add(1);
        }
        InOutResultTaskWrapIter { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_pooled_virtual_memory(
        self,
        __first: move_iterator<__wrap_iter<Ptr<PooledVirtualMemory>>>,
        __last: move_iterator<__wrap_iter<Ptr<PooledVirtualMemory>>>,
        mut __result: Ptr<PooledVirtualMemory>,
    ) -> __in_out_result<move_iterator<__wrap_iter<Ptr<PooledVirtualMemory>>>, Ptr<PooledVirtualMemory>> {
        while !eq_ptr(__first.p(), __last.p()) {
            __result.assign_move(__first.deref::<PooledVirtualMemory>());
            __first.inc();
            __result = __result.add(1);
        }
        __in_out_result::<move_iterator<__wrap_iter<Ptr<PooledVirtualMemory>>>, Ptr<PooledVirtualMemory>> {
            __in: __first,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_pooled_page(
        self,
        __first: move_iterator<__wrap_iter<Ptr<PooledPage>>>,
        __last: move_iterator<__wrap_iter<Ptr<PooledPage>>>,
        mut __result: Ptr<PooledPage>,
    ) -> __in_out_result<move_iterator<__wrap_iter<Ptr<PooledPage>>>, Ptr<PooledPage>> {
        while !eq_ptr(__first.p(), __last.p()) {
            __result.assign_move(__first.deref::<PooledPage>());
            __first.inc();
            __result = __result.add(1);
        }
        __in_out_result::<move_iterator<__wrap_iter<Ptr<PooledPage>>>, Ptr<PooledPage>> {
            __in: __first,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_deserialization_unit(
        self,
        __first: move_iterator<__wrap_iter<Ptr<DeserializationUnit>>>,
        __last: move_iterator<__wrap_iter<Ptr<DeserializationUnit>>>,
        mut __result: Ptr<DeserializationUnit>,
    ) -> __in_out_result<move_iterator<__wrap_iter<Ptr<DeserializationUnit>>>, Ptr<DeserializationUnit>> {
        while !eq_ptr(__first.p(), __last.p()) {
            __result.assign_move(__first.deref::<DeserializationUnit>());
            __first.inc();
            __result = __result.add(1);
        }
        __in_out_result::<move_iterator<__wrap_iter<Ptr<DeserializationUnit>>>, Ptr<DeserializationUnit>> {
            __in: __first,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_unpublished_wasm_code(
        self,
        __first: move_iterator<__wrap_iter<Ptr<UnpublishedWasmCode>>>,
        __last: move_iterator<__wrap_iter<Ptr<UnpublishedWasmCode>>>,
        mut __result: Ptr<UnpublishedWasmCode>,
    ) -> __in_out_result<move_iterator<__wrap_iter<Ptr<UnpublishedWasmCode>>>, Ptr<UnpublishedWasmCode>> {
        while !eq_ptr(__first.p(), __last.p()) {
            __result.assign_move(__first.deref::<UnpublishedWasmCode>());
            __first.inc();
            __result = __result.add(1);
        }
        __in_out_result::<move_iterator<__wrap_iter<Ptr<UnpublishedWasmCode>>>, Ptr<UnpublishedWasmCode>> {
            __in: __first,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_object(
        self,
        mut __first: Ptr<V<Object>>,
        __last: Ptr<V<Object>>,
        mut __result: Ptr<OpIndex>,
    ) -> __in_out_result<Ptr<V<Object>>, Ptr<OpIndex>> {
        while __first != __last {
            *__result.m() = __first.base;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<V<Object>>, Ptr<OpIndex>> { __in: __first, __out: __result }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_backward_impl {
    pub _empty: u8,
}

#[inline]
pub unsafe fn __copy_if_heap_object_header(
    __first: __tree_const_iterator<
        Ptr<HeapObjectHeader>,
        Ptr<__tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>,
    >,
    __last: __tree_const_iterator<
        Ptr<HeapObjectHeader>,
        Ptr<__tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>,
    >,
    __result: InsertIteratorHeapObjectHeader,
    __pred: impl Fn(Ptr<HeapObjectHeader>) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> InOutResultHeapObjectHeader {
    while ne_tree_const_iterator(__first, __last) {
        if __invoke(__pred, *__invoke_identity(*__proj, __first.deref())) {
            __result.deref().assign(__first.deref());
        }
        __first.inc();
    }
    InOutResultHeapObjectHeader { __in: __first, __out: __result }
}

#[inline]
pub unsafe fn __copy_if_page_iterator(
    __first: ConstPageIterator,
    __last: ConstPageIterator,
    __result: back_insert_iterator<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>,
    __pred: impl Fn(Ptr<NormalPage>) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> InOutResultPageIterator {
    while __first.ne(__last) {
        if __invoke(__pred, *__invoke_identity(*__proj, Ptr::to(&mut __first.deref()))) {
            __result.deref().assign_normal_page(__first.deref());
        }
        __first.inc_normal_page();
    }
    InOutResultPageIterator { __in: __first, __out: __result }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters(
    __first: Ptr<UniquePtrPersistentNode>,
    __last: Ptr<UniquePtrPersistentNode>,
    __out_first: Ptr<UniquePtrPersistentNode>,
) -> __in_out_result<Ptr<UniquePtrPersistentNode>, Ptr<UniquePtrPersistentNode>> {
    let range = __unwrap_range_2(__first, __last);
    let result = rt::zeroed!(__move_impl).call_persistent_node(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<Ptr<UniquePtrPersistentNode>, Ptr<UniquePtrPersistentNode>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<UniquePtrPersistentNode>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<UniquePtrPersistentNode>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn copy_n_i32(__first: Ptr<i8>, __n: i32, __result: Ptr<u16>) -> Ptr<u16> {
    let converted = __n;
    __copy_n_ptr(__first, converted as isize, __result).__out
}

#[inline]
pub unsafe fn copy_n_usize(__first: Ptr<u8>, __n: usize, __result: Ptr<u16>) -> Ptr<u16> {
    let converted = __n;
    __copy_n_ptr(__first, converted as isize, __result).__out
}

/// generic implementation
#[inline]
pub unsafe fn __count_builtin(
    mut __first: Ptr<Builtin>,
    __last: Ptr<Builtin>,
    __value: Ptr<Builtin>,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while __first != __last {
        if *__invoke_identity(__proj, __first) == *__value {
            r = r.wrapping_add(1);
        }
        __first = __first.add(1);
    }
    r
}

#[inline]
pub unsafe fn __count_op_index(
    mut __first: Ptr<OpIndex>,
    __last: Ptr<OpIndex>,
    __value: Ptr<OpIndex>,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while __first != __last {
        if (*__invoke_identity(__proj, __first)).eq(*__value) {
            r = r.wrapping_add(1);
        }
        __first = __first.add(1);
    }
    r
}

#[inline]
pub unsafe fn __count_value_type(
    mut __first: Ptr<ValueType>,
    __last: Ptr<ValueType>,
    __value: Ptr<ValueType>,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while __first != __last {
        if (*__invoke_identity(__proj, __first)).eq(*__value) {
            r = r.wrapping_add(1);
        }
        __first = __first.add(1);
    }
    r
}

#[inline]
pub unsafe fn __count_u8(mut __first: Ptr<u8>, __last: Ptr<u8>, __value: Ptr<i32>, __proj: __identity) -> isize {
    let mut r: isize = 0;
    while __first != __last {
        if *__invoke_identity(__proj, __first) as i32 == *__value {
            r = r.wrapping_add(1);
        }
        __first = __first.add(1);
    }
    r
}

#[inline]
pub unsafe fn __count_bitset(
    __first: __bit_iterator<__bitset_1<8>, true>,
    __last: __bit_iterator<__bitset_1<8>, true>,
    __value: bool,
    p4: __identity,
) -> isize {
    if __value {
        return __count_bool::<false>(__first, sub(__last, __first) as usize);
    }
    __count_bool::<true>(__first, sub(__last, __first) as usize)
}

#[inline]
pub unsafe fn __equal_iter_impl_canonical_value_type(
    mut __first1: Ptr<CanonicalValueType>,
    __last1: Ptr<CanonicalValueType>,
    mut __first2: Ptr<CanonicalValueType>,
    __pred: Ptr<__bind_front_t<Ptr<CanonicalEquality>>>,
    __proj1: Ptr<__identity>,
    __proj2: Ptr<__identity>,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_member_bind_front_t(
            __pred,
            *__invoke_identity(*__proj1, __first1),
            *__invoke_identity(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_canonical_type(
    mut __first1: Ptr<CanonicalType>,
    __last1: Ptr<CanonicalType>,
    mut __first2: Ptr<CanonicalType>,
    __pred: Ptr<__bind_front_t<Ptr<CanonicalEquality>>>,
    __proj1: Ptr<__identity>,
    __proj2: Ptr<__identity>,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_member_bind_front_t(
            __pred,
            __invoke_identity(*__proj1, __first1),
            __invoke_identity(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_node(
    __first1: MapConstIteratorFieldInfo_2,
    __last1: MapConstIteratorFieldInfo_2,
    __first2: MapConstIteratorFieldInfo_2,
    __pred: Ptr<__equal_to>,
    __proj1: Ptr<__identity>,
    __proj2: Ptr<__identity>,
) -> bool {
    while map::ne_tree_const_iterator(__first1, __last1) {
        if !__invoke_equal_to::<_, _, pair<Ptr<Node>, LoadEliminationFieldInfo>, _>(
            *__pred,
            __invoke_identity(*__proj1, __first1.deref()),
            __invoke_identity(*__proj2, __first2.deref()),
        ) {
            return false;
        }
        __first1.inc();
        __first2.inc();
    }
    true
}

#[inline]
pub unsafe fn equal_with_pred_value_type(
    __first1: Ptr<ValueType>,
    __last1: Ptr<ValueType>,
    __first2: Ptr<ValueType>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_identity(
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_pred_str(
    __first1: __wrap_iter<Ptr<i8>>,
    __last1: __wrap_iter<Ptr<i8>>,
    __first2: Ptr<u8>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_identity::<i8, _>(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__first1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__last1),
        __unwrap_iter(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_value_type(__first1: Ptr<ValueType>, __last1: Ptr<ValueType>, __first2: Ptr<ValueType>) -> bool {
    equal_with_pred_value_type(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_str(__first1: __wrap_iter<Ptr<i8>>, __last1: __wrap_iter<Ptr<i8>>, __first2: Ptr<u8>) -> bool {
    equal_with_pred_str(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __fill_u8(__first: Ptr<u8>, __last: Ptr<u8>, __value: Ptr<i32>) -> Ptr<u8> {
    __fill_n_u8_isize(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_usize(__first: Ptr<usize>, __last: Ptr<usize>, __value: Ptr<i32>) -> Ptr<usize> {
    __fill_n_usize_isize(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn fill_u8(__first: Ptr<u8>, __last: Ptr<u8>, __value: Ptr<i32>) { __fill_u8(__first, __last, __value); }

#[inline]
pub unsafe fn fill_usize(__first: Ptr<usize>, __last: Ptr<usize>, __value: Ptr<i32>) {
    __fill_usize(__first, __last, __value);
}

// fill_n isn't specialized for std::memset, because the compiler already optimizes the loop to a call to std::memset.

#[inline]
pub unsafe fn __fill_n_free_list_entry(
    __first: __wrap_iter<Ptr<Ptr<FreeListEntry>>>,
    mut __n: isize,
    __value: Ptr<Ptr<rt::c_void>>,
) -> __wrap_iter<Ptr<Ptr<FreeListEntry>>> {
    while __n > 0 {
        *__first.deref().m() = Ptr::null();
        __first.inc();
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_wrap_iter(
    __first: __wrap_iter<Ptr<u8>>,
    mut __n: isize,
    __value: Ptr<i32>,
) -> __wrap_iter<Ptr<u8>> {
    while __n > 0 {
        *__first.deref().m() = *__value as u8;
        __first.inc();
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u32_atomic(
    mut __first: Ptr<atomic<u32, __atomic_base<u32>>>,
    mut __n: u32,
    __value: Ptr<FlagValue<i32>>,
) -> Ptr<atomic<u32, __atomic_base<u32>>> {
    while __n > 0 {
        __first.assign(__value.to_value() as u32);
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_csub_match(
    mut __first: Ptr<csub_match>,
    mut __n: usize,
    __value: Ptr<csub_match>,
) -> Ptr<csub_match> {
    while __n > 0 {
        __first.assign(__value);
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_i32(mut __first: Ptr<u8>, mut __n: i32, __value: Ptr<i32>) -> Ptr<u8> {
    while __n > 0 {
        *__first.m() = *__value as u8;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_isize(mut __first: Ptr<u8>, mut __n: isize, __value: Ptr<i32>) -> Ptr<u8> {
    while __n > 0 {
        *__first.m() = *__value as u8;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_u32(mut __first: Ptr<u8>, mut __n: u32, __value: Ptr<i32>) -> Ptr<u8> {
    while __n > 0 {
        *__first.m() = *__value as u8;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u32_ptr_i32(mut __first: Ptr<u32>, mut __n: i32, __value: Ptr<i32>) -> Ptr<u32> {
    while __n > 0 {
        *__first.m() = *__value as u32;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u32_ptr_u32(mut __first: Ptr<u32>, mut __n: u32, __value: Ptr<i32>) -> Ptr<u32> {
    while __n > 0 {
        *__first.m() = *__value as u32;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_usize_i32(mut __first: Ptr<usize>, mut __n: i32, __value: Ptr<i32>) -> Ptr<usize> {
    while __n > 0 {
        *__first.m() = *__value as usize;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_usize_isize(mut __first: Ptr<usize>, mut __n: isize, __value: Ptr<i32>) -> Ptr<usize> {
    while __n > 0 {
        *__first.m() = *__value as usize;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_value_type(
    mut __first: Ptr<ValueType>,
    mut __n: u32,
    __value: Ptr<ValueType>,
) -> Ptr<ValueType> {
    while __n > 0 {
        *__first.m() = *__value;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn fill_n_csub_match(__first: Ptr<csub_match>, __n: usize, __value: Ptr<csub_match>) -> Ptr<csub_match> {
    __fill_n_csub_match(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_u8(__first: Ptr<u8>, __n: i32, __value: Ptr<i32>) -> Ptr<u8> {
    __fill_n_u8_i32(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_u32(__first: Ptr<u32>, __n: i32, __value: Ptr<i32>) -> Ptr<u32> {
    __fill_n_u32_ptr_i32(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_usize(__first: Ptr<usize>, __n: i32, __value: Ptr<i32>) -> Ptr<usize> {
    __fill_n_usize_i32(__first, __n, __value)
}

/// generic implementation
#[inline]
pub unsafe fn __find_generic(
    __first: Ptr<Ptr<StatsCollectorAllocationObserver>>,
    __last: Ptr<Ptr<StatsCollectorAllocationObserver>>,
    __value: Ptr<Ptr<rt::c_void>>,
    __proj: __identity,
) -> Ptr<Ptr<StatsCollectorAllocationObserver>> {
    __find_if_allocation_observer(
        __first,
        __last,
        Ptr::to(&mut FindGenericClosure::<Ptr<Ptr<StatsCollectorAllocationObserver>>, Ptr<rt::c_void>> {
            __value,
            _of: PhantomData,
        }),
        __proj,
    )
}

impl FindGenericClosure<Ptr<u8>, i8> {
    #[inline]
    pub unsafe fn call(&self, __val: u8) -> bool { __val as i32 == *self.__value as i32 }
}

impl FindGenericClosure<Ptr<u16>, i8> {
    #[inline]
    pub unsafe fn call(&self, __val: u16) -> bool { __val as i32 == *self.__value as i32 }
}

impl FindGenericClosure<Ptr<OpIndex>, OpIndex> {
    #[inline]
    pub unsafe fn call(&self, __val: OpIndex) -> bool { __val.eq(*self.__value) }
}

impl FindGenericClosure<Ptr<Ptr<StatsCollectorAllocationObserver>>, Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn call_allocation_observer(&self, __val: Ptr<StatsCollectorAllocationObserver>) -> bool {
        __val.is_null()
    }
}

impl FindGenericClosure<Ptr<PairString16>, PairString16> {
    #[inline]
    pub unsafe fn call(&self, __val: Ptr<PairString16>) -> bool { eq_string16(__val, self.__value) }
}

impl FindGenericClosure<Ptr<shared_ptr<BackingStore>>, shared_ptr<BackingStore>> {
    #[inline]
    pub unsafe fn call(&self, __val: shared_ptr<BackingStore>) -> bool { eq_value(__val, *self.__value) }
}

impl FindGenericClosure<Ptr<InstructionOperand>, InstructionOperand> {
    #[inline]
    pub unsafe fn call(&self, __val: Ptr<InstructionOperand>) -> bool { (*__val).eq(self.__value) }
}

impl FindGenericClosure<Ptr<String16>, String16> {
    #[inline]
    pub unsafe fn call(&self, __val: Ptr<String16>) -> bool { (*__val).eq(self.__value) }
}

#[cfg(not(feature = "libv8.so"))]
impl FindGenericClosure<Ptr<Option<unsafe fn(*mut Isolate)>>, Option<unsafe fn(*mut Isolate)>> {
    #[inline]
    pub unsafe fn call(&self, __val: Option<unsafe fn(*mut Isolate)>) -> bool {
        rt::fn_address(__val) == rt::fn_address(*self.__value)
    }
}

#[inline]
pub unsafe fn __find(
    __first: Ptr<Ptr<StatsCollectorAllocationObserver>>,
    __last: Ptr<Ptr<StatsCollectorAllocationObserver>>,
    __value: Ptr<Ptr<rt::c_void>>,
    __proj: __identity,
) -> Ptr<Ptr<StatsCollectorAllocationObserver>> {
    __find_generic(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_vectorized_u16(mut __first: Ptr<u16>, __last: Ptr<u16>, __value: u16) -> Ptr<u16> {
    {
        let unroll_count: usize = 4;
        let vec_size: usize = 16;
        let orig_first = __first;
        let values: rt::Vector<u16, 16> = rt::vector::splat::<u16, 16>(__value); // broadcast the value
        while rt::ptr_diff(__last, __first) as usize >= 4 * 16 {
            let mut lhs = rt::room!([rt::Vector<u16, 16>; 4]);
            let mut i: usize = 0;
            while i != unroll_count {
                *lhs.p().cast::<rt::Vector<u16, 16>>().add(i).m() =
                    __load_vector(__first.add(i.wrapping_mul(vec_size)));
                i = i.wrapping_add(1);
            }
            let mut i_2: usize = 0;
            while i_2 != unroll_count {
                {
                    let cmp_res: rt::Vector<i16, 16> =
                        rt::vector::eq(*lhs.p().cast::<rt::Vector<u16, 16>>().add(i_2), values);
                    if __any_of_i16(cmp_res) {
                        let offset = i_2.wrapping_mul(vec_size).wrapping_add(__find_first_set_i16(cmp_res));
                        return __first.add(offset);
                    }
                }
                i_2 = i_2.wrapping_add(1);
            }
            __first = __first.add(4 * 16);
        }
        // check the remaining 0-3 vectors
        while rt::ptr_diff(__last, __first) as usize >= vec_size {
            {
                let cmp_res: rt::Vector<i16, 16> = rt::vector::eq(__load_vector(__first), values);
                if __any_of_i16(cmp_res) {
                    return __first.add(__find_first_set_i16(cmp_res));
                }
            }
            __first = __first.add(vec_size);
        }
        if rt::ptr_diff(__last, __first) == 0 {
            return __first;
        }
        // Check if we can load elements in front of the current pointer. If that's the case load a vector at
        // (last - vector_size) to check the remaining elements
        if rt::ptr_diff(__first, orig_first) as usize >= vec_size {
            __first = __last.offset((vec_size as isize).wrapping_neg());
            return __first.add(__find_first_set_i16(rt::vector::eq(__load_vector(__first), values)));
        }
    }
    let proj = rt::room!(__identity);
    algorithm::__find_generic(__first, __last, __value.p(), proj)
}

#[inline]
pub unsafe fn __find_vectorized_usize_const(mut __first: Ptr<usize>, __last: Ptr<usize>, __value: usize) -> Ptr<usize> {
    {
        let unroll_count: usize = 4;
        let vec_size: usize = 4;
        let orig_first = __first;
        let values: rt::Vector<u64, 4> = rt::vector::splat::<u64, 4>(__value as u64); // broadcast the value
        while rt::ptr_diff(__last, __first) as usize >= 4 * 4 {
            let mut lhs = rt::room!([rt::Vector<u64, 4>; 4]);
            let mut i: usize = 0;
            while i != unroll_count {
                *lhs.p().cast::<rt::Vector<u64, 4>>().add(i).m() =
                    __load_vector_usizex4(__first.add(i.wrapping_mul(vec_size)));
                i = i.wrapping_add(1);
            }
            let mut i_2: usize = 0;
            while i_2 != unroll_count {
                {
                    let cmp_res: rt::x86::__m256i =
                        rt::vector::eq(*lhs.p().cast::<rt::Vector<u64, 4>>().add(i_2), values);
                    if __any_of_isize(cmp_res) {
                        let offset = i_2.wrapping_mul(vec_size).wrapping_add(__find_first_set_isize(cmp_res));
                        return __first.add(offset);
                    }
                }
                i_2 = i_2.wrapping_add(1);
            }
            __first = __first.add(4 * 4);
        }
        // check the remaining 0-3 vectors
        while rt::ptr_diff(__last, __first) as usize >= vec_size {
            {
                let cmp_res: rt::x86::__m256i = rt::vector::eq(__load_vector_usizex4(__first), values);
                if __any_of_isize(cmp_res) {
                    return __first.add(__find_first_set_isize(cmp_res));
                }
            }
            __first = __first.add(vec_size);
        }
        if rt::ptr_diff(__last, __first) == 0 {
            return __first;
        }
        // Check if we can load elements in front of the current pointer. If that's the case load a vector at
        // (last - vector_size) to check the remaining elements
        if rt::ptr_diff(__first, orig_first) as usize >= vec_size {
            __first = __last.offset((vec_size as isize).wrapping_neg());
            return __first.add(__find_first_set_isize(rt::vector::eq(__load_vector_usizex4(__first), values)));
        }
    }
    let proj = rt::room!(__identity);
    algorithm::__find_generic(__first, __last, __value.p(), proj)
}

#[inline]
pub unsafe fn __find_vectorized_usize(mut __first: Ptr<usize>, __last: Ptr<usize>, __value: usize) -> Ptr<usize> {
    {
        let unroll_count: usize = 4;
        let vec_size: usize = 4;
        let orig_first = __first;
        let values: rt::Vector<u64, 4> = rt::vector::splat::<u64, 4>(__value as u64); // broadcast the value
        while rt::ptr_diff(__last, __first) as usize >= 4 * 4 {
            let mut lhs = rt::room!([rt::Vector<u64, 4>; 4]);
            let mut i: usize = 0;
            while i != unroll_count {
                *lhs.p().cast::<rt::Vector<u64, 4>>().add(i).m() =
                    __load_vector_usizex4(__first.add(i.wrapping_mul(vec_size)));
                i = i.wrapping_add(1);
            }
            let mut i_2: usize = 0;
            while i_2 != unroll_count {
                {
                    let cmp_res: rt::x86::__m256i =
                        rt::vector::eq(*lhs.p().cast::<rt::Vector<u64, 4>>().add(i_2), values);
                    if __any_of_isize(cmp_res) {
                        let offset = i_2.wrapping_mul(vec_size).wrapping_add(__find_first_set_isize(cmp_res));
                        return __first.add(offset);
                    }
                }
                i_2 = i_2.wrapping_add(1);
            }
            __first = __first.add(4 * 4);
        }
        // check the remaining 0-3 vectors
        while rt::ptr_diff(__last, __first) as usize >= vec_size {
            {
                let cmp_res: rt::x86::__m256i = rt::vector::eq(__load_vector_usizex4(__first), values);
                if __any_of_isize(cmp_res) {
                    return __first.add(__find_first_set_isize(cmp_res));
                }
            }
            __first = __first.add(vec_size);
        }
        if rt::ptr_diff(__last, __first) == 0 {
            return __first;
        }
        // Check if we can load elements in front of the current pointer. If that's the case load a vector at
        // (last - vector_size) to check the remaining elements
        if rt::ptr_diff(__first, orig_first) as usize >= vec_size {
            __first = __last.offset((vec_size as isize).wrapping_neg());
            return __first.add(__find_first_set_isize(rt::vector::eq(__load_vector_usizex4(__first), values)));
        }
    }
    let proj = rt::room!(__identity);
    __find_generic_3(__first, __last, __value.p(), proj)
}

/// trivially equality comparable implementations
#[inline]
pub unsafe fn __find_first_external_pointer_tag(
    __first: Ptr<ExternalPointerTag>,
    __last: Ptr<ExternalPointerTag>,
    __value: Ptr<ExternalPointerTag>,
    p4: __identity,
) -> Ptr<ExternalPointerTag> {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    algorithm::__find_generic(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn __find_first_usize(
    __first: Ptr<usize>,
    __last: Ptr<usize>,
    __value: usize,
    p4: __identity,
) -> Ptr<usize> {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    __find_vectorized_usize(__first, __last, __value)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __find_first_fn(
    __first: Ptr<Option<unsafe fn(*mut Isolate)>>,
    __last: Ptr<Option<unsafe fn(*mut Isolate)>>,
    __value: Ptr<Option<unsafe fn(*mut Isolate)>>,
    p4: __identity,
) -> Ptr<Option<unsafe fn(*mut Isolate)>> {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic_3(__first, __last, __value, proj)
}

/// public API
#[inline]
pub unsafe fn find_map_ref(__first: Ptr<MapRef>, __last: Ptr<MapRef>, __value: Ptr<MapRef>) -> Ptr<MapRef> {
    let mut proj = rt::room!(__identity);
    __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<MapRef>>>(
        __first,
        __find_map_ref(__unwrap_iter(__first), __unwrap_iter(__last), __value, proj.p()),
    )
}

#[inline]
pub unsafe fn find_usize(
    __first: __wrap_iter<Ptr<usize>>,
    __last: __wrap_iter<Ptr<usize>>,
    __value: usize,
) -> __wrap_iter<Ptr<usize>> {
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, Ptr<usize>, __unwrap_iter_impl<__wrap_iter<Ptr<usize>>>>(
        __first,
        __find_identity_const(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<usize>>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<usize>>>, _>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_const_iterator(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __value: Ptr<MapRef>,
) -> ZoneCompactSetConstIterator {
    let mut proj = rt::room!(__identity);
    __rewrap_iter::<_, ZoneCompactSetConstIterator, UnwrapIterImplFalse<ZoneCompactSetConstIterator>>(
        __first,
        __find_map_ref::<ZoneCompactSetConstIterator>(
            __unwrap_iter_2::<_, UnwrapIterImplFalse<ZoneCompactSetConstIterator>, _>(__first),
            __unwrap_iter_2::<_, UnwrapIterImplFalse<ZoneCompactSetConstIterator>, _>(__last),
            __value,
            proj.p(),
        ),
    )
}

#[inline]
pub unsafe fn __find_if_map_ref_find_generic_closure(
    mut __first: Ptr<MapRef>,
    mut __last: Ptr<MapRef>,
    __pred: Ptr<FindGenericClosure<Ptr<MapRef>, MapRef>>,
    __proj: Ptr<__identity>,
) -> Ptr<MapRef> {
    __assume_valid_range_ref(__first.p(), __last.p());
    while __first != __last {
        if __invoke_find_generic_closure::<Ptr<MapRef>, _, _, _>(__pred, *__invoke_identity(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wasm_data_segment(
    mut __first: Ptr<WasmModuleBuilderWasmDataSegment>,
    mut __last: Ptr<WasmModuleBuilderWasmDataSegment>,
    __pred: impl Fn(Ptr<WasmModuleBuilderWasmDataSegment>) -> bool + Copy,
    __proj: __identity,
) -> Ptr<WasmModuleBuilderWasmDataSegment> {
    __assume_valid_range_ref(__first.p(), __last.p());
    while __first != __last {
        if __invoke(__pred, __invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_allocation_observer(
    mut __first: Ptr<Ptr<StatsCollectorAllocationObserver>>,
    mut __last: Ptr<Ptr<StatsCollectorAllocationObserver>>,
    __pred: Ptr<FindGenericClosure<Ptr<Ptr<StatsCollectorAllocationObserver>>, Ptr<rt::c_void>>>,
    __proj: __identity,
) -> Ptr<Ptr<StatsCollectorAllocationObserver>> {
    __assume_valid_range_ptr_ref::<_, *mut StatsCollectorAllocationObserver>(__first.p(), __last.p());
    while __first != __last {
        if type_traits::__invoke_find_generic_closure(__pred, *__invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_i32(
    __first: __deque_iterator<pair<i32, V8StackTraceId>>,
    __last: __deque_iterator<pair<i32, V8StackTraceId>>,
    __pred: Ptr<AsyncParentForClosure>,
    __proj: __identity,
) -> __deque_iterator<pair<i32, V8StackTraceId>> {
    while !eq(__first, __last) {
        if __invoke_async_parent_for_closure(__pred, __invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc::<12>();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_turbofan_compilation_job(
    __first: __deque_iterator<Ptr<TurbofanCompilationJob>>,
    __last: __deque_iterator<Ptr<TurbofanCompilationJob>>,
    __pred: impl Fn(Ptr<TurbofanCompilationJob>) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> __deque_iterator<Ptr<TurbofanCompilationJob>> {
    while !eq(__first, __last) {
        if __invoke(__pred, *__invoke_identity(*__proj, __first.deref())) {
            break;
        }
        __first.inc::<64>();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_isolate(
    __first: __hash_const_iterator<Ptr<__hash_node<Ptr<isolate::Isolate>, Ptr<isolate::Isolate>>>>,
    __last: __hash_const_iterator<Ptr<__hash_node<Ptr<isolate::Isolate>, Ptr<isolate::Isolate>>>>,
    __pred: impl Fn(Ptr<isolate::Isolate>) -> bool + Copy,
    __proj: __identity,
) -> __hash_const_iterator<Ptr<__hash_node<Ptr<isolate::Isolate>, Ptr<isolate::Isolate>>>> {
    while ne_hash_const_iterator(__first, __last) {
        if __invoke(__pred, *__invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_value_node(
    __first: TreeConstIteratorValueNode,
    __last: TreeConstIteratorValueNode,
    __pred: Ptr<WritesContextSlotOffsetClosure>,
    __proj: __identity,
) -> TreeConstIteratorValueNode {
    while ne_tree_const_iterator(__first, __last) {
        if __invoke_writes_context_slot_offset_closure(__pred, __invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_context_worklist_pair(
    mut __first: __wrap_iter<Ptr<ContextWorklistPair>>,
    mut __last: __wrap_iter<Ptr<ContextWorklistPair>>,
    __pred: impl Fn(ContextWorklistPair) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<ContextWorklistPair>> {
    __assume_valid_range_wrap_iter(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if __invoke_context_worklist_pair(__pred, *__invoke_identity(*__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_free_list_entry(
    mut __first: __wrap_iter<Ptr<Ptr<FreeListEntry>>>,
    mut __last: __wrap_iter<Ptr<Ptr<FreeListEntry>>>,
    __pred: impl Fn(Ptr<FreeListEntry>) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<Ptr<Ptr<FreeListEntry>>> {
    __assume_valid_range(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if __invoke(__pred, *__invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_persistent_node(
    mut __first: __wrap_iter<Ptr<UniquePtrPersistentNode>>,
    mut __last: __wrap_iter<Ptr<UniquePtrPersistentNode>>,
    __pred: Ptr<IterateClosure>,
    __proj: __identity,
) -> __wrap_iter<Ptr<UniquePtrPersistentNode>> {
    memory::__assume_valid_range(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if __invoke_iterate_closure(__pred, *__invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_compilation_event_callback(
    mut __first: __wrap_iter<Ptr<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>>,
    mut __last: __wrap_iter<Ptr<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>>,
    __pred: Ptr<TriggerCallbacksClosure>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>> {
    memory::__assume_valid_range(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if !matches!(
            __invoke_trigger_callbacks_closure(__pred, *__invoke_identity(*__proj, __first.deref())),
            ReleaseAfterFinalEvent::KeepAfterFinalEvent
        ) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_instance_type(
    mut __first: Ptr<pair<InstanceType, MapRef>>,
    mut __last: Ptr<pair<InstanceType, MapRef>>,
    __pred: Ptr<BuildCollectionIteratorStepClosure>,
    __proj: Ptr<__identity>,
) -> Ptr<pair<InstanceType, MapRef>> {
    __assume_valid_range_ptr(__first.p(), __last.p());
    while __first != __last {
        if __invoke_build_collection_iterator_step_closure(__pred, *__invoke_identity(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_pre_finalizer(
    __first: reverse_iterator<__wrap_iter<Ptr<PreFinalizer>>>,
    __last: reverse_iterator<__wrap_iter<Ptr<PreFinalizer>>>,
    __pred: impl Fn(PreFinalizer) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> reverse_iterator<__wrap_iter<Ptr<PreFinalizer>>> {
    while ne_ptr___wrap_iter(__first, __last) {
        if __invoke_pre_finalizer(__pred, *__invoke_identity(*__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_cpu_profile(
    __first: ReverseIteratorCpuProfile,
    __last: ReverseIteratorCpuProfile,
    __pred: impl Fn(Ptr<unique_ptr<CpuProfile, default_delete<CpuProfile>>>) -> bool + Copy,
    __proj: __identity,
) -> ReverseIteratorCpuProfile {
    while ne_ptr___wrap_iter(__first, __last) {
        if __invoke(__pred, __invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_map_ref_identity(
    mut __first: Ptr<MapRef>,
    mut __last: Ptr<MapRef>,
    __pred: impl Fn(MapRef) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> Ptr<MapRef> {
    __assume_valid_range_ptr(__first.p(), __last.p());
    while __first != __last {
        if __invoke_closure_2(__pred, *__invoke_identity(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator(
    __first: UsesConstIterator,
    __last: UsesConstIterator,
    __pred: impl Fn(Ptr<Node>) -> bool + Copy,
    __proj: __identity,
) -> UsesConstIterator {
    while __first.ne(__last) {
        if __invoke(__pred, *__invoke_identity(__proj, Ptr::to(&mut __first.deref()))) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn find_if_i32(
    __first: __deque_iterator<pair<i32, V8StackTraceId>>,
    __last: __deque_iterator<pair<i32, V8StackTraceId>>,
    mut __pred: AsyncParentForClosure,
) -> __deque_iterator<pair<i32, V8StackTraceId>> {
    __find_if_i32(__first, __last, __pred.p(), rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_compilation_event_callback(
    __first: __wrap_iter<Ptr<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>>,
    __last: __wrap_iter<Ptr<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>>,
    __pred: Ptr<TriggerCallbacksClosure>,
) -> __wrap_iter<Ptr<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>> {
    __find_if_compilation_event_callback(__first, __last, __pred, Ptr::to(&mut rt::zeroed!(__identity)))
}

#[inline]
pub unsafe fn find_if_pooled_page(
    __first: __wrap_iter<Ptr<PooledPage>>,
    __last: __wrap_iter<Ptr<PooledPage>>,
    __pred: Ptr<ReleaseUpToClosure>,
) -> __wrap_iter<Ptr<PooledPage>> {
    __find_if_wrap_iter(__first, __last, __pred, Ptr::to(&mut rt::zeroed!(__identity)))
}

#[inline]
pub unsafe fn find_if_instance_type(
    __first: Ptr<pair<InstanceType, MapRef>>,
    __last: Ptr<pair<InstanceType, MapRef>>,
    mut __pred: BuildCollectionIteratorStepClosure,
) -> Ptr<pair<InstanceType, MapRef>> {
    __find_if_instance_type(__first, __last, __pred.p(), Ptr::to(&mut rt::zeroed!(__identity)))
}

#[inline]
pub unsafe fn find_if_cpu_profile(
    __first: ReverseIteratorCpuProfile,
    __last: ReverseIteratorCpuProfile,
    __pred: impl Fn(Ptr<unique_ptr<CpuProfile, default_delete<CpuProfile>>>) -> bool + Copy,
) -> ReverseIteratorCpuProfile {
    __find_if_cpu_profile(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_map_ref(
    __first: Ptr<MapRef>,
    __last: Ptr<MapRef>,
    __pred: impl Fn(MapRef) -> bool + Copy,
) -> Ptr<MapRef> {
    __find_if_map_ref_identity(__first, __last, __pred, Ptr::to(&mut rt::zeroed!(__identity)))
}

#[inline]
pub unsafe fn __for_each(
    __first: reverse_iterator<Ptr<Ptr<Instruction>>>,
    __last: reverse_iterator<Ptr<Ptr<Instruction>>>,
    __func: Ptr<InstructionSchedulerScheduleClosure>,
    __proj: Ptr<__identity>,
) -> reverse_iterator<Ptr<Ptr<Instruction>>> {
    while ne(__first, __last) {
        __invoke_schedule_closure_2(__func, *__invoke_identity(*__proj, __first.deref()));
        __first.inc();
    }
    __first
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_out_result {
    pub in_: Ptr<ExitEdge>,
    pub out: back_insert_iterator<IntVector>,
}

impl __invert<Ptr<CasesSortedByValueClosure>> {
    #[inline]
    pub unsafe fn call(&self, __x: CaseInfo, __y: CaseInfo) -> bool { self.__p.call(__y, __x) }
}

impl __invert<Ptr<ReduceInputGraphBranchClosure>> {
    #[inline]
    pub unsafe fn call(&self, __x: SwitchOpCase, __y: SwitchOpCase) -> bool { self.__p.call(__y, __x) }
}

impl __invert<Ptr<DecodeExportSectionClosure>> {
    #[inline]
    pub unsafe fn call(&self, __x: WasmExport, __y: WasmExport) -> bool { self.__p.call(__y, __x) }
}

pub unsafe fn __half_inplace_merge_cases_sorted_by_value_closure(
    mut __first1: Ptr<CaseInfo>,
    __last1: Ptr<CaseInfo>,
    __first2: __wrap_iter<Ptr<CaseInfo>>,
    __last2: __wrap_iter<Ptr<CaseInfo>>,
    __result: __wrap_iter<Ptr<CaseInfo>>,
    __comp: Ptr<CasesSortedByValueClosure>,
) {
    while __first1 != __last1 {
        if eq_wrap_iter(__first2, __last2) {
            __move_2::<
                _,
                _,
                _,
                _,
                _,
                _,
                __unwrap_iter_impl<__wrap_iter<Ptr<CaseInfo>>>,
                __unwrap_iter_impl<Ptr<CaseInfo>>,
                _,
            >(__first1, __last1, __result);
            return;
        }
        if __comp.call(*__first2.deref(), *__first1) {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(__first2);
            __first2.inc();
        } else {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_reduce_input_graph_branch_closure(
    mut __first1: Ptr<SwitchOpCase>,
    __last1: Ptr<SwitchOpCase>,
    mut __first2: Ptr<SwitchOpCase>,
    __last2: Ptr<SwitchOpCase>,
    mut __result: Ptr<SwitchOpCase>,
    __comp: Ptr<ReduceInputGraphBranchClosure>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            algorithm::__move(__first1, __last1, __result);
            return;
        }
        if __comp.call(*__first2, *__first1) {
            *__result.m() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_decode_export_section_closure(
    mut __first1: Ptr<WasmExport>,
    __last1: Ptr<WasmExport>,
    __first2: __wrap_iter<Ptr<WasmExport>>,
    __last2: __wrap_iter<Ptr<WasmExport>>,
    __result: __wrap_iter<Ptr<WasmExport>>,
    __comp: Ptr<DecodeExportSectionClosure>,
) {
    while __first1 != __last1 {
        if eq_wrap_iter(__first2, __last2) {
            __move_2::<
                _,
                _,
                _,
                _,
                _,
                _,
                __unwrap_iter_impl<__wrap_iter<Ptr<WasmExport>>>,
                __unwrap_iter_impl<Ptr<WasmExport>>,
                _,
            >(__first1, __last1, __result);
            return;
        }
        if __comp.call(*__first2.deref(), *__first1) {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(__first2);
            __first2.inc();
        } else {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __buffered_inplace_merge(
    __first: __wrap_iter<Ptr<PairU8SpanDomainDispatcher>>,
    __middle: __wrap_iter<Ptr<PairU8SpanDomainDispatcher>>,
    __last: __wrap_iter<Ptr<PairU8SpanDomainDispatcher>>,
    __comp: Ptr<FirstLessThan<unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>>,
    __len1: isize,
    __len2: isize,
    __buff: Ptr<PairU8SpanDomainDispatcher>,
) {
    let mut d = __destruct_n::new_2(0);
    let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
    if __len1 <= __len2 {
        let mut p = __buff;
        let i = __first;
        while !eq_wrap_iter(i, __middle) {
            __construct_at_with_arg_2(p, IterOpsClassicAlgPolicy::__iter_move_2(i));
            d.__incr();
            i.inc();
            p = p.add(1);
        }
        __half_inplace_merge_u8(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p = __buff;
        let i = __middle;
        while !eq_wrap_iter(i, __last) {
            __construct_at_with_arg_2(p, IterOpsClassicAlgPolicy::__iter_move_2(i));
            d.__incr();
            i.inc();
            p = p.add(1);
        }
        __half_inplace_merge_pair_ptr_reverse_iterator_pair(
            reverse_iterator::new(p),
            reverse_iterator::new(__buff),
            reverse_iterator::new(__middle),
            reverse_iterator::new(__first),
            reverse_iterator::new(__last),
            Ptr::to(&mut InvertDomainDispatcher::new(__comp)),
        );
    }
}

pub unsafe fn __inplace_merge_cases_sorted_by_value_closure(
    mut __first: __wrap_iter<Ptr<CaseInfo>>,
    mut __middle: __wrap_iter<Ptr<CaseInfo>>,
    mut __last: __wrap_iter<Ptr<CaseInfo>>,
    __comp: Ptr<CasesSortedByValueClosure>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: Ptr<CaseInfo>,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            algorithm::__buffered_inplace_merge(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if __comp.call(*__middle.deref(), *__first.deref()) {
                break;
            }
            __first.inc();
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        // binary search smaller range
        let mut m1: __wrap_iter<Ptr<CaseInfo>>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<Ptr<CaseInfo>>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance(m2.p(), len21);
            m1 = algorithm::__upper_bound(__first, __middle, m2.deref(), __comp, Ptr::to(&mut rt::zeroed!(__identity)));
            len11 = IterOpsClassicAlgPolicy::distance(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance(m1.p(), len11);
            m2 = lower_bound_with_comp(__middle, __last, m1.deref(), *__comp);
            len21 = IterOpsClassicAlgPolicy::distance(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_cases_sorted_by_value_closure(
                __first,
                m1,
                __middle,
                __comp,
                len11,
                len21,
                __buff,
                __buff_size,
            );
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_cases_sorted_by_value_closure(
                __middle,
                m2,
                __last,
                __comp,
                len12,
                len22,
                __buff,
                __buff_size,
            );
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_reduce_input_graph_branch_closure(
    mut __first: Ptr<SwitchOpCase>,
    mut __middle: Ptr<SwitchOpCase>,
    mut __last: Ptr<SwitchOpCase>,
    __comp: Ptr<ReduceInputGraphBranchClosure>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: Ptr<SwitchOpCase>,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_ptr(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if __comp.call(*__middle, *__first) {
                break;
            }
            __first = __first.add(1);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        // binary search smaller range
        let mut m1: Ptr<SwitchOpCase>; // "median" of [__first, __middle)
        let mut m2: Ptr<SwitchOpCase>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance(m2.p(), len21);
            m1 = __upper_bound_ref_ptr(__first, __middle, m2, __comp, Ptr::to(&mut rt::zeroed!(__identity)));
            len11 = IterOpsClassicAlgPolicy::distance(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance(m1.p(), len11);
            m2 = lower_bound_with_comp(__middle, __last, m1, *__comp);
            len21 = IterOpsClassicAlgPolicy::distance(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_ptr(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_reduce_input_graph_branch_closure(
                __first,
                m1,
                __middle,
                __comp,
                len11,
                len21,
                __buff,
                __buff_size,
            );
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_reduce_input_graph_branch_closure(
                __middle,
                m2,
                __last,
                __comp,
                len12,
                len22,
                __buff,
                __buff_size,
            );
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_decode_export_section_closure(
    mut __first: __wrap_iter<Ptr<WasmExport>>,
    mut __middle: __wrap_iter<Ptr<WasmExport>>,
    mut __last: __wrap_iter<Ptr<WasmExport>>,
    __comp: Ptr<DecodeExportSectionClosure>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: Ptr<WasmExport>,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            algorithm::__buffered_inplace_merge(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if __comp.call(*__middle.deref(), *__first.deref()) {
                break;
            }
            __first.inc();
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        // binary search smaller range
        let mut m1: __wrap_iter<Ptr<WasmExport>>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<Ptr<WasmExport>>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance(m2.p(), len21);
            m1 = algorithm::__upper_bound(__first, __middle, m2.deref(), __comp, Ptr::to(&mut rt::zeroed!(__identity)));
            len11 = IterOpsClassicAlgPolicy::distance(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance(m1.p(), len11);
            m2 = lower_bound_with_comp(__middle, __last, m1.deref(), *__comp);
            len21 = IterOpsClassicAlgPolicy::distance(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_decode_export_section_closure(
                __first,
                m1,
                __middle,
                __comp,
                len11,
                len21,
                __buff,
                __buff_size,
            );
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_decode_export_section_closure(
                __middle,
                m2,
                __last,
                __comp,
                len12,
                len22,
                __buff,
                __buff_size,
            );
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

#[inline]
pub unsafe fn iter_swap_u8(
    __a: __wrap_iter<Ptr<PairU8SpanDomainDispatcher>>,
    __b: __wrap_iter<Ptr<PairU8SpanDomainDispatcher>>,
) {
    swap(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_cached_debugging_code(
    __a: __wrap_iter<Ptr<CachedDebuggingCode>>,
    __b: __wrap_iter<Ptr<CachedDebuggingCode>>,
) {
    swap_mut_cached_debugging_code(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_shared_function_info_and_count(
    __a: Ptr<SharedFunctionInfoAndCount>,
    __b: Ptr<SharedFunctionInfoAndCount>,
) {
    swap_mut_shared_function_info_and_count(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_atomic_slot(__a: AtomicSlot, __b: AtomicSlot) { slots_atomic::swap(__a.deref(), __b.deref()); }

#[inline]
pub unsafe fn iter_swap_break_location(__a: Ptr<BreakLocation>, __b: Ptr<BreakLocation>) {
    swap_mut_break_location(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_frame_summary(__a: Ptr<FrameSummary>, __b: Ptr<FrameSummary>) {
    swap_mut_frame_summary(__a, __b);
}

/// If the comparison operation is equivalent to < and that is a total order, we know that we can use equality comparison
/// on that type instead to extract some information. Furthermore, if equality comparison on that type is trivial, the
/// user can't observe that we're calling it. So instead of using the user-provided total order, we use std::mismatch,
/// which uses equality comparison (and is vertorized). Additionally, if the type is trivially lexicographically
/// comparable, we can go one step further and use std::memcmp directly instead of calling std::mismatch.
#[inline]
pub unsafe fn __lexicographical_compare(
    __first1: Ptr<u16>,
    __last1: Ptr<u16>,
    __first2: Ptr<u16>,
    __last2: Ptr<u16>,
    p5: LessVoid,
    p6: __identity,
    p7: __identity,
) -> bool {
    // _LIBCPP_HAS_WIDE_CHARACTERS
    let res = algorithm::mismatch(__first1, __last1, __first2, __last2);
    if res.second == __last2 {
        return false;
    }
    if res.first == __last1 {
        return true;
    }
    *res.first < *res.second
}

#[inline]
pub unsafe fn lexicographical_compare(
    __first1: Ptr<u16>,
    __last1: Ptr<u16>,
    __first2: Ptr<u16>,
    __last2: Ptr<u16>,
    __comp: LessVoid,
) -> bool {
    let proj = rt::room!(__identity);
    __lexicographical_compare(
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter(__first2),
        __unwrap_iter(__last2),
        __comp,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __lower_bound_bisecting_void(
    mut __first: LookupReturnIterator,
    __value: Ptr<i32>,
    mut __len: isize,
    __comp: Ptr<LessVoid>,
    __proj: Ptr<__identity>,
) -> LookupReturnIterator {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        let mut t = m.deref();
        let p = __invoke_identity(*__proj, t.p());
        if __invoke_void(*__comp, *p, *__value) {
            __first = *m.inc();
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_fn(
    mut __first: Ptr<TrappingInstructionData>,
    __value: Ptr<TrappingInstructionData>,
    mut __len: isize,
    __comp: Ptr<Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>>,
    __proj: Ptr<__identity>,
) -> Ptr<TrappingInstructionData> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if __invoke_fn_ref_4(*__comp, __invoke_identity(*__proj, m), __value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_call_closure(
    mut __first: Ptr<LoopInfo>,
    __value: Ptr<i32>,
    mut __len: isize,
    __comp: Ptr<UpperBoundCallClosure>,
    __proj: Ptr<rt::MemberFn>,
) -> Ptr<LoopInfo> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsRangeAlgPolicy::ADVANCE.call_loop_info(m.p(), l2);
        if __invoke_call_closure_i32(__comp, __invoke_member_ref_member(__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_less(
    mut __first: Ptr<LoopInfo>,
    __value: Ptr<i32>,
    mut __len: isize,
    __comp: Ptr<RangesLess>,
    __proj: Ptr<rt::MemberFn>,
) -> Ptr<LoopInfo> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsRangeAlgPolicy::ADVANCE.call_loop_info(m.p(), l2);
        let a = __invoke_member_ref_member(__proj, m);
        if __invoke_less::<i32, Ptr<i32>, _>(*__comp, a, *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_iota_view___iterator(
    mut __first: iota_view_iterator,
    __value: Ptr<u32>,
    mut __len: isize,
    __comp: Ptr<functional::LessVoid>,
    __proj: impl Fn(i32) -> u32 + Copy,
) -> iota_view_iterator {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsRangeAlgPolicy::ADVANCE.call_iota_view___iterator(m.p(), l2);
        let a = __invoke_i32(__proj, m.deref());
        if type_traits::__invoke_void(*__comp, a, *__value) {
            __first = *m.inc();
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound(
    __first: iota_view_iterator,
    __last: iota_view_iterator,
    __value: Ptr<u32>,
    __comp: Ptr<functional::LessVoid>,
    __proj: impl Fn(i32) -> u32 + Copy,
) -> iota_view_iterator {
    let dist = IterOpsRangeAlgPolicy::DISTANCE.call_iota_view___iterator(__first, __last);
    __lower_bound_bisecting_iota_view___iterator(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __make_heap_atomic_slot(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let n = slots_atomic::sub(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_atomic_slot_assume_both_children(__first, __comp_ref, sift_down_n, start);
            start -= 1;
        }
        __sift_up_atomic_slot(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_u32(
    __first: __wrap_iter<Ptr<u32>>,
    __last: __wrap_iter<Ptr<u32>>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let n = sub_wrap_iter(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_u32_wrap_iter_assume_both_children(__first, __comp_ref, sift_down_n, start);
            start -= 1;
        }
        __sift_up_u32_wrap_iter(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_void(__first: Ptr<string>, __last: Ptr<string>, __comp: Ptr<LessVoid>) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_string_2(__first, comp_ref, sift_down_n, start);
            start -= 1;
        }
    }
}

#[inline]
pub unsafe fn make_heap(
    __first: Ptr<Ptr<MaglevCallSiteInfo>>,
    __last: Ptr<Ptr<MaglevCallSiteInfo>>,
    mut __comp: MaglevCallSiteInfoCompare,
) {
    __make_heap(__first, __last, __comp.p());
}

impl ProjectedPred<less<Ptr<ValueNode>>, isize> {
    #[inline]
    pub unsafe fn call(&self, __lhs: Ptr<UsedNode>, __rhs: Ptr<UsedNode>) -> bool {
        __invoke_value_node(
            *self.__pred,
            *__invoke_member_used_node(self.__proj, __lhs),
            *__invoke_member_used_node(self.__proj, __rhs),
        )
    }
}

impl ProjectedPred<RangesLess, rt::MemberFn> {
    #[inline]
    pub unsafe fn call(&self, __lhs: Ptr<LoopInfo>, __rhs: Ptr<LoopInfo>) -> bool {
        let p = self.__pred;
        let a = __invoke_member_ref_member(self.__proj, __lhs);
        let a_2 = __invoke_member_ref_member(self.__proj, __rhs);
        __invoke_less::<i32, i32, _>(*p, a, a_2)
    }
}

/// Avoid creating the functor and just use the pristine comparator -- for certain algorithms, this would enable
/// optimizations that rely on the type of the comparator. Additionally, this results in less layers of indirection in
/// the call stack when the comparator is invoked, even in an unoptimized build.
#[inline]
pub unsafe fn __make_projected(__pred: Ptr<greater<i32>>, p2: identity) -> Ptr<greater<i32>> { __pred }

#[inline]
pub unsafe fn __merge(
    __first1: __wrap_iter<Ptr<MemoryRange>>,
    __last1: __wrap_iter<Ptr<MemoryRange>>,
    mut __first2: Ptr<MemoryRange>,
    __last2: Ptr<MemoryRange>,
    __result: back_insert_iterator<vector<MemoryRange, allocator<MemoryRange>>>,
    __comp: impl Fn(MemoryRange, MemoryRange) -> bool + Copy,
) -> back_insert_iterator<vector<MemoryRange, allocator<MemoryRange>>> {
    while !eq_wrap_iter(__first1, __last1) {
        if __first2 == __last2 {
            return copy_2(__first1, __last1, __result);
        }
        if __comp(*__first2, *__first1.deref()) {
            __result.deref().assign_copy(*__first2);
            __first2 = __first2.add(1);
        } else {
            __result.deref().assign_copy(*__first1.deref());
            __first1.inc();
        }
    }
    copy_2(__first2, __last2, __result)
}

#[inline]
pub unsafe fn merge(
    __first1: __wrap_iter<Ptr<MemoryRange>>,
    __last1: __wrap_iter<Ptr<MemoryRange>>,
    __first2: Ptr<MemoryRange>,
    __last2: Ptr<MemoryRange>,
    __result: back_insert_iterator<vector<MemoryRange, allocator<MemoryRange>>>,
    __comp: impl Fn(MemoryRange, MemoryRange) -> bool + Copy,
) -> back_insert_iterator<vector<MemoryRange, allocator<MemoryRange>>> {
    __merge(__first1, __last1, __first2, __last2, __result, __comp)
}

#[inline]
pub unsafe fn min_element_with_comp(__first: Ptr<u8>, __last: Ptr<u8>, __comp: LessVoid) -> Ptr<u8> {
    __min_element::<_, LessVoid>(__first, __last, __comp)
}

#[inline]
pub unsafe fn min_element(__first: Ptr<u8>, __last: Ptr<u8>) -> Ptr<u8> {
    min_element_with_comp(__first, __last, rt::zeroed!(LessVoid))
}

#[inline]
pub unsafe fn __mismatch_vectorized(
    mut __first1: Ptr<u16>,
    __last1: Ptr<u16>,
    mut __first2: Ptr<u16>,
) -> pair<Ptr<u16>, Ptr<u16>> {
    let unroll_count: usize = 4;
    let vec_size: usize = 16;
    let orig_first1 = __first1;
    let last2 = __first2.offset(rt::ptr_diff(__last1, __first1));
    while rt::ptr_diff(__last1, __first1) as usize >= 4 * 16 {
        let mut lhs = rt::room!([rt::Vector<u16, 16>; 4]);
        let mut rhs = rt::room!([rt::Vector<u16, 16>; 4]);
        let mut i: usize = 0;
        while i != unroll_count {
            *lhs.p().cast::<rt::Vector<u16, 16>>().add(i).m() = __load_vector(__first1.add(i.wrapping_mul(vec_size)));
            *rhs.p().cast::<rt::Vector<u16, 16>>().add(i).m() = __load_vector(__first2.add(i.wrapping_mul(vec_size)));
            i = i.wrapping_add(1);
        }
        let mut i_2: usize = 0;
        while i_2 != unroll_count {
            {
                let cmp_res: rt::Vector<i16, 16> = rt::vector::eq(
                    *lhs.p().cast::<rt::Vector<u16, 16>>().add(i_2),
                    *rhs.p().cast::<rt::Vector<u16, 16>>().add(i_2),
                );
                if !__all_of_i16(cmp_res) {
                    let offset = i_2.wrapping_mul(vec_size).wrapping_add(__find_first_not_set_i16(cmp_res));
                    return pair::with_u1(__first1.add(offset), __first2.add(offset));
                }
            }
            i_2 = i_2.wrapping_add(1);
        }
        __first1 = __first1.add(4 * 16);
        __first2 = __first2.add(4 * 16);
    }
    // check the remaining 0-3 vectors
    while rt::ptr_diff(__last1, __first1) as usize >= vec_size {
        {
            let cmp_res: rt::Vector<i16, 16> = rt::vector::eq(__load_vector(__first1), __load_vector(__first2));
            if !__all_of_i16(cmp_res) {
                let offset = __find_first_not_set_i16(cmp_res);
                return pair::with_u1(__first1.add(offset), __first2.add(offset));
            }
        }
        __first1 = __first1.add(vec_size);
        __first2 = __first2.add(vec_size);
    }
    if rt::ptr_diff(__last1, __first1) == 0 {
        return pair::with_u1(__first1, __first2);
    }
    // Check if we can load elements in front of the current pointer. If that's the case load a vector at
    // (last - vector_size) to check the remaining elements
    if rt::ptr_diff(__first1, orig_first1) as usize >= vec_size {
        __first1 = __last1.offset((vec_size as isize).wrapping_neg());
        __first2 = last2.offset((vec_size as isize).wrapping_neg());
        let offset = __find_first_not_set_i16(rt::vector::eq(__load_vector(__first1), __load_vector(__first2)));
        return pair::with_u1(__first1.add(offset), __first2.add(offset));
    } // else loop over the elements individually
    let pred = rt::room!(__equal_to);
    let proj = rt::room!(__identity);
    __mismatch_loop(__first1, __last1, __first2, pred, proj, proj)
}

#[inline]
pub unsafe fn mismatch(
    __first1: __wrap_iter<Ptr<i8>>,
    __last1: __wrap_iter<Ptr<i8>>,
    __first2: __wrap_iter<Ptr<i8>>,
    __last2: __wrap_iter<Ptr<i8>>,
    __pred: __equal_to,
) -> pair<__wrap_iter<Ptr<i8>>, __wrap_iter<Ptr<i8>>> {
    let proj = rt::room!(__identity);
    let res = __mismatch_last2::<i8>(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__first1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__first2),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__last2),
        __pred,
        proj,
        proj,
    );
    pair::with_u1(
        __rewrap_iter::<_, _, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>>(__first1, res.first),
        __rewrap_iter::<_, _, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>>(__first2, res.second),
    )
}

impl __move_impl {
    #[inline]
    pub unsafe fn call_microtask_queue(
        self,
        mut __first: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>,
        __last: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>,
        mut __result: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>,
    ) -> InOutResultMicrotaskQueue {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        InOutResultMicrotaskQueue { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_stack_frame(
        self,
        mut __first: Ptr<shared_ptr<StackFrame>>,
        __last: Ptr<shared_ptr<StackFrame>>,
        mut __result: Ptr<shared_ptr<StackFrame>>,
    ) -> __in_out_result<Ptr<shared_ptr<StackFrame>>, Ptr<shared_ptr<StackFrame>>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<shared_ptr<StackFrame>>, Ptr<shared_ptr<StackFrame>>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_value_node(
        self,
        mut __first: Ptr<tuple_3<Ptr<ValueNode>>>,
        __last: Ptr<tuple_3<Ptr<ValueNode>>>,
        mut __result: Ptr<tuple_3<Ptr<ValueNode>>>,
    ) -> __in_out_result<Ptr<tuple_3<Ptr<ValueNode>>>, Ptr<tuple_3<Ptr<ValueNode>>>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<tuple_3<Ptr<ValueNode>>>, Ptr<tuple_3<Ptr<ValueNode>>>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_persistent_node(
        self,
        mut __first: Ptr<UniquePtrPersistentNode>,
        __last: Ptr<UniquePtrPersistentNode>,
        mut __result: Ptr<UniquePtrPersistentNode>,
    ) -> __in_out_result<Ptr<UniquePtrPersistentNode>, Ptr<UniquePtrPersistentNode>> {
        while __first != __last {
            __result.assign_move_unique_ptr_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<UniquePtrPersistentNode>, Ptr<UniquePtrPersistentNode>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_frame_summary(
        self,
        mut __first: Ptr<FrameSummary>,
        __last: Ptr<FrameSummary>,
        mut __result: Ptr<FrameSummary>,
    ) -> __in_out_result<Ptr<FrameSummary>, Ptr<FrameSummary>> {
        while __first != __last {
            *__result.m() = *IterOpsClassicAlgPolicy::__iter_move(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<FrameSummary>, Ptr<FrameSummary>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_pooled_virtual_memory(
        self,
        mut __first: Ptr<PooledVirtualMemory>,
        __last: Ptr<PooledVirtualMemory>,
        mut __result: Ptr<PooledVirtualMemory>,
    ) -> __in_out_result<Ptr<PooledVirtualMemory>, Ptr<PooledVirtualMemory>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<PooledVirtualMemory>, Ptr<PooledVirtualMemory>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_pooled_page(
        self,
        mut __first: Ptr<PooledPage>,
        __last: Ptr<PooledPage>,
        mut __result: Ptr<PooledPage>,
    ) -> __in_out_result<Ptr<PooledPage>, Ptr<PooledPage>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<PooledPage>, Ptr<PooledPage>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_weak_script_handle(
        self,
        mut __first: Ptr<WeakScriptHandle>,
        __last: Ptr<WeakScriptHandle>,
        mut __result: Ptr<WeakScriptHandle>,
    ) -> __in_out_result<Ptr<WeakScriptHandle>, Ptr<WeakScriptHandle>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<WeakScriptHandle>, Ptr<WeakScriptHandle>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_cached_debugging_code(
        self,
        mut __first: Ptr<CachedDebuggingCode>,
        __last: Ptr<CachedDebuggingCode>,
        mut __result: Ptr<CachedDebuggingCode>,
    ) -> __in_out_result<Ptr<CachedDebuggingCode>, Ptr<CachedDebuggingCode>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<CachedDebuggingCode>, Ptr<CachedDebuggingCode>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_string16(
        self,
        mut __first: Ptr<String16>,
        __last: Ptr<String16>,
        mut __result: Ptr<String16>,
    ) -> __in_out_result<Ptr<String16>, Ptr<String16>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<String16>, Ptr<String16>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_profile_descriptor(
        self,
        mut __first: Ptr<ProfileDescriptor>,
        __last: Ptr<ProfileDescriptor>,
        mut __result: Ptr<ProfileDescriptor>,
    ) -> __in_out_result<Ptr<ProfileDescriptor>, Ptr<ProfileDescriptor>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<ProfileDescriptor>, Ptr<ProfileDescriptor>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_ptr_default_foreground_task_runner_nestability(
        self,
        mut __first: Ptr<PairDefaultForegroundTaskRunnerNestability>,
        __last: Ptr<PairDefaultForegroundTaskRunnerNestability>,
        __result: __deque_iterator<PairDefaultForegroundTaskRunnerNestability>,
    ) -> __in_out_result<
        Ptr<PairDefaultForegroundTaskRunnerNestability>,
        __deque_iterator<PairDefaultForegroundTaskRunnerNestability>,
    > {
        if __first == __last {
            return __in_out_result::<
                Ptr<PairDefaultForegroundTaskRunnerNestability>,
                __deque_iterator<PairDefaultForegroundTaskRunnerNestability>,
            > {
                __in: __first,
                __out: __result,
            };
        }
        let mut local_first = __segmented_iterator_traits::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits::__segment(__result);
        loop {
            let local_last = __segmented_iterator_traits::__end::<32>(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iters =
                __move_ptr::<PairDefaultForegroundTaskRunnerNestability>(__first, __first.offset(size), local_first);
            __first = iters.__in;
            if __first == __last {
                return __in_out_result::<
                    Ptr<PairDefaultForegroundTaskRunnerNestability>,
                    __deque_iterator<PairDefaultForegroundTaskRunnerNestability>,
                > {
                    __in: __first,
                    __out: __segmented_iterator_traits::__compose::<32>(segment_iterator, iters.__out),
                };
            }
            segment_iterator = segment_iterator.add(1);
            local_first = __segmented_iterator_traits::__begin(segment_iterator);
        }
    }

    #[inline]
    pub unsafe fn call_ptr_turbofan_compilation_job(
        self,
        mut __first: Ptr<Ptr<TurbofanCompilationJob>>,
        __last: Ptr<Ptr<TurbofanCompilationJob>>,
        __result: __deque_iterator<Ptr<TurbofanCompilationJob>>,
    ) -> __in_out_result<Ptr<Ptr<TurbofanCompilationJob>>, __deque_iterator<Ptr<TurbofanCompilationJob>>> {
        if __first == __last {
            return __in_out_result::<Ptr<Ptr<TurbofanCompilationJob>>, __deque_iterator<Ptr<TurbofanCompilationJob>>> {
                __in: __first,
                __out: __result,
            };
        }
        let mut local_first = __segmented_iterator_traits::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits::__segment(__result);
        loop {
            let local_last = __segmented_iterator_traits::__end::<64>(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iters = algorithm::__move(__first, __first.offset(size), local_first);
            __first = iters.__in;
            if __first == __last {
                return __in_out_result::<
                    Ptr<Ptr<TurbofanCompilationJob>>,
                    __deque_iterator<Ptr<TurbofanCompilationJob>>,
                > {
                    __in: __first,
                    __out: __segmented_iterator_traits::__compose::<64>(segment_iterator, iters.__out),
                };
            }
            segment_iterator = segment_iterator.add(1);
            local_first = __segmented_iterator_traits::__begin(segment_iterator);
        }
    }
}

#[inline]
pub unsafe fn __move(
    __first: Ptr<UniquePtrPersistentNode>,
    __last: Ptr<UniquePtrPersistentNode>,
    __result: Ptr<UniquePtrPersistentNode>,
) -> __in_out_result<Ptr<UniquePtrPersistentNode>, Ptr<UniquePtrPersistentNode>> {
    __copy_move_unwrap_iters(__first, __last, __result)
}

#[inline]
pub unsafe fn move_(
    __first: Ptr<UniquePtrPersistentNode>,
    __last: Ptr<UniquePtrPersistentNode>,
    __result: Ptr<UniquePtrPersistentNode>,
) -> Ptr<UniquePtrPersistentNode> {
    __move(__first, __last, __result).__out
}

impl __move_backward_impl {
    #[inline]
    pub unsafe fn call_string_2(
        self,
        __first: Ptr<string>,
        __last: Ptr<string>,
        mut __result: Ptr<string>,
    ) -> __in_out_result<Ptr<string>, Ptr<string>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<string>, Ptr<string>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_pooled_virtual_memory(
        self,
        __first: Ptr<PooledVirtualMemory>,
        __last: Ptr<PooledVirtualMemory>,
        mut __result: Ptr<PooledVirtualMemory>,
    ) -> __in_out_result<Ptr<PooledVirtualMemory>, Ptr<PooledVirtualMemory>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<PooledVirtualMemory>, Ptr<PooledVirtualMemory>> {
            __in: original_last_iter,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_pooled_page(
        self,
        __first: Ptr<PooledPage>,
        __last: Ptr<PooledPage>,
        mut __result: Ptr<PooledPage>,
    ) -> __in_out_result<Ptr<PooledPage>, Ptr<PooledPage>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<PooledPage>, Ptr<PooledPage>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_cached_debugging_code(
        self,
        __first: Ptr<CachedDebuggingCode>,
        __last: Ptr<CachedDebuggingCode>,
        mut __result: Ptr<CachedDebuggingCode>,
    ) -> __in_out_result<Ptr<CachedDebuggingCode>, Ptr<CachedDebuggingCode>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<CachedDebuggingCode>, Ptr<CachedDebuggingCode>> {
            __in: original_last_iter,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_deserialization_unit(
        self,
        __first: Ptr<DeserializationUnit>,
        __last: Ptr<DeserializationUnit>,
        mut __result: Ptr<DeserializationUnit>,
    ) -> __in_out_result<Ptr<DeserializationUnit>, Ptr<DeserializationUnit>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<DeserializationUnit>, Ptr<DeserializationUnit>> {
            __in: original_last_iter,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_unpublished_wasm_code(
        self,
        __first: Ptr<UnpublishedWasmCode>,
        __last: Ptr<UnpublishedWasmCode>,
        mut __result: Ptr<UnpublishedWasmCode>,
    ) -> __in_out_result<Ptr<UnpublishedWasmCode>, Ptr<UnpublishedWasmCode>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<UnpublishedWasmCode>, Ptr<UnpublishedWasmCode>> {
            __in: original_last_iter,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_deque_iterator_ptr_default_foreground_task_runner_nestability(
        self,
        __first: Ptr<PairDefaultForegroundTaskRunnerNestability>,
        mut __last: Ptr<PairDefaultForegroundTaskRunnerNestability>,
        __result: __deque_iterator<PairDefaultForegroundTaskRunnerNestability>,
    ) -> __in_out_result<
        Ptr<PairDefaultForegroundTaskRunnerNestability>,
        __deque_iterator<PairDefaultForegroundTaskRunnerNestability>,
    > {
        // When the range contains no elements, __result might not be a valid iterator
        if __first == __last {
            return __in_out_result::<
                Ptr<PairDefaultForegroundTaskRunnerNestability>,
                __deque_iterator<PairDefaultForegroundTaskRunnerNestability>,
            > {
                __in: __first,
                __out: __result,
            };
        }
        let orig_last = __last;
        let mut local_last = __segmented_iterator_traits::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits::__segment(__result);
        loop {
            let local_first = __segmented_iterator_traits::__begin(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iter = __move_backward_3::<PairDefaultForegroundTaskRunnerNestability>(
                __last.offset(size.wrapping_neg()),
                __last,
                local_last,
            )
            .__out;
            __last = __last.offset(size.wrapping_neg());
            if __first == __last {
                return __in_out_result::<
                    Ptr<PairDefaultForegroundTaskRunnerNestability>,
                    __deque_iterator<PairDefaultForegroundTaskRunnerNestability>,
                > {
                    __in: orig_last,
                    __out: __segmented_iterator_traits::__compose::<32>(segment_iterator, iter),
                };
            }
            segment_iterator = segment_iterator.sub(1);
            local_last = __segmented_iterator_traits::__end::<32>(segment_iterator);
        }
    }

    #[inline]
    pub unsafe fn call_deque_iterator_ptr_turbofan_compilation_job(
        self,
        __first: Ptr<Ptr<TurbofanCompilationJob>>,
        mut __last: Ptr<Ptr<TurbofanCompilationJob>>,
        __result: __deque_iterator<Ptr<TurbofanCompilationJob>>,
    ) -> __in_out_result<Ptr<Ptr<TurbofanCompilationJob>>, __deque_iterator<Ptr<TurbofanCompilationJob>>> {
        // When the range contains no elements, __result might not be a valid iterator
        if __first == __last {
            return __in_out_result::<Ptr<Ptr<TurbofanCompilationJob>>, __deque_iterator<Ptr<TurbofanCompilationJob>>> {
                __in: __first,
                __out: __result,
            };
        }
        let orig_last = __last;
        let mut local_last = __segmented_iterator_traits::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits::__segment(__result);
        loop {
            let local_first = __segmented_iterator_traits::__begin(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iter = __move_backward(__last.offset(size.wrapping_neg()), __last, local_last).__out;
            __last = __last.offset(size.wrapping_neg());
            if __first == __last {
                return __in_out_result::<
                    Ptr<Ptr<TurbofanCompilationJob>>,
                    __deque_iterator<Ptr<TurbofanCompilationJob>>,
                > {
                    __in: orig_last,
                    __out: __segmented_iterator_traits::__compose::<64>(segment_iterator, iter),
                };
            }
            segment_iterator = segment_iterator.sub(1);
            local_last = __segmented_iterator_traits::__end::<64>(segment_iterator);
        }
    }
}

#[inline]
pub unsafe fn __partial_sort_impl_fast_iterate_array_entry(
    __first: Ptr<FastIterateArrayEntry>,
    __middle: Ptr<FastIterateArrayEntry>,
    __last: Ptr<FastIterateArrayEntry>,
    __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
) -> Ptr<FastIterateArrayEntry> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_fast_iterate_array_entry(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_i32_i32_ptr(
    __first: Ptr<i32>,
    __middle: Ptr<i32>,
    __last: Ptr<i32>,
    __comp: impl Fn(usize, usize) -> bool + Copy,
) -> Ptr<i32> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ptr_2(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(*i as usize, *__first as usize) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_i32_i32_ptr_no___assume_both_children(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_usize_pair(
    __first: Ptr<pair<usize, u32>>,
    __middle: Ptr<pair<usize, u32>>,
    __last: Ptr<pair<usize, u32>>,
    __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
) -> Ptr<pair<usize, u32>> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_usize_pair_usize(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_void(
    __first: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __middle: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __last: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __comp: Ptr<GetNodeBoundsClosure>,
) -> Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp.call(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_void(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_usize_pair_2(
    __first: Ptr<pair<usize, Ptr<NormalPage>>>,
    __middle: Ptr<pair<usize, Ptr<NormalPage>>>,
    __last: Ptr<pair<usize, Ptr<NormalPage>>>,
    __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
) -> Ptr<pair<usize, Ptr<NormalPage>>> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_usize_pair_usize_2(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_atomic_slot(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) -> AtomicSlot {
    if __first.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_atomic_slot(__first, __middle, __comp);
    let len = slots_atomic::sub(__middle, __first);
    let mut i = __middle;
    while i.ne(__last.base) {
        if __comp(i.deref().to_u32(), __first.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_atomic_slot_no_assume_both_children(__first, __comp, len, 0);
        }
        i.inc::<{ SLOT_DATA_SIZE_U32 }>();
    }
    __sort_heap_atomic_slot(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_string(
    __first: Ptr<Handle_2<String>>,
    __middle: Ptr<Handle_2<String>>,
    __last: Ptr<Handle_2<String>>,
    __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
) -> Ptr<Handle_2<String>> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_string(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_u32_wrap_iter(
    __first: __wrap_iter<Ptr<u32>>,
    __middle: __wrap_iter<Ptr<u32>>,
    __last: __wrap_iter<Ptr<u32>>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) -> __wrap_iter<Ptr<u32>> {
    if eq_wrap_iter(__first, __middle) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_u32(__first, __middle, __comp);
    let len = sub_wrap_iter(__middle, __first);
    let i = __middle;
    while !eq_wrap_iter(i, __last) {
        if __comp(*i.deref(), *__first.deref()) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_u32_wrap_iter_no___assume_both_children(__first, __comp, len, 0);
        }
        i.inc();
    }
    __sort_heap_u32(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_builtin_density_slot(
    __first: Ptr<BuiltinDensitySlot>,
    __middle: Ptr<BuiltinDensitySlot>,
    __last: Ptr<BuiltinDensitySlot>,
    __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
) -> Ptr<BuiltinDensitySlot> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_builtin_density_slot(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_wasm_code(
    __first: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __middle: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __last: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
) -> Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_wasm_code(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_u32_u32(
    __first: Ptr<u32>,
    __middle: Ptr<u32>,
    __last: Ptr<u32>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) -> Ptr<u32> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ptr_2(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_u32_no___assume_both_children_u32(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_f64(
    __first: Ptr<f64>,
    __middle: Ptr<f64>,
    __last: Ptr<f64>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<f64> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(rt::f64_to_u16(*i), rt::f64_to_u16(*__first)) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_f64_no___assume_both_children(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_f32(
    __first: Ptr<f32>,
    __middle: Ptr<f32>,
    __last: Ptr<f32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<f32> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(rt::f32_to_u16(*i), rt::f32_to_u16(*__first)) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_f32_no___assume_both_children(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_i32_fn(
    __first: Ptr<i32>,
    __middle: Ptr<i32>,
    __last: Ptr<i32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<i32> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_i32_fn_no___assume_both_children(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_isize(
    __first: Ptr<isize>,
    __middle: Ptr<isize>,
    __last: Ptr<isize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<isize> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_isize_no___assume_both_children(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_i16(
    __first: Ptr<i16>,
    __middle: Ptr<i16>,
    __last: Ptr<i16>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<i16> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_i16_no___assume_both_children(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_i8(
    __first: Ptr<i8>,
    __middle: Ptr<i8>,
    __last: Ptr<i8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<i8> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_i8_no___assume_both_children(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_u8(
    __first: Ptr<u8>,
    __middle: Ptr<u8>,
    __last: Ptr<u8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<u8> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_u8_no___assume_both_children(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_u32_fn(
    __first: Ptr<u32>,
    __middle: Ptr<u32>,
    __last: Ptr<u32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<u32> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_u32_no___assume_both_children_fn(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_usize_ptr(
    __first: Ptr<usize>,
    __middle: Ptr<usize>,
    __last: Ptr<usize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<usize> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_usize_ptr_no___assume_both_children(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_string_2(
    __first: Ptr<string>,
    __middle: Ptr<string>,
    __last: Ptr<string>,
    __comp: Ptr<LessVoid>,
) -> Ptr<string> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_void(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp.call_string_2(i, __first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_string_2(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_void(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_capture(
    __first: Ptr<Ptr<Capture>>,
    __middle: Ptr<Ptr<Capture>>,
    __last: Ptr<Ptr<Capture>>,
    __comp: Ptr<CaptureIndexLess>,
) -> Ptr<Ptr<Capture>> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp.call(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_capture(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_top_level_live_range(
    __first: Ptr<Ptr<TopLevelLiveRange>>,
    __middle: Ptr<Ptr<TopLevelLiveRange>>,
    __last: Ptr<Ptr<TopLevelLiveRange>>,
    __comp: Ptr<LiveRangeOrdering>,
) -> Ptr<Ptr<TopLevelLiveRange>> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp.call((*i).cast(), (*__first).cast()) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_top_level_live_range(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_variable(
    __first: Ptr<Variable>,
    __middle: Ptr<Variable>,
    __last: Ptr<Variable>,
    __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>,
) -> Ptr<Variable> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp.call(i, __first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_variable(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_i32_i32_greater(
    __first: Ptr<i32>,
    __middle: Ptr<i32>,
    __last: Ptr<i32>,
    __comp: Ptr<greater<i32>>,
) -> Ptr<i32> {
    if __first == __middle {
        return IterOpsRangeAlgPolicy::NEXT.call(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp.call(*i, *__first) {
            IterOpsRangeAlgPolicy::ITER_SWAP.call(i, __first);
            __sift_down_i32_i32_greater_no___assume_both_children(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_atomic_slot(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) -> AtomicSlot {
    if __first.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter = __partial_sort_impl_atomic_slot(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_u32(
    __first: __wrap_iter<Ptr<u32>>,
    __middle: __wrap_iter<Ptr<u32>>,
    __last: __wrap_iter<Ptr<u32>>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) -> __wrap_iter<Ptr<u32>> {
    if eq_wrap_iter(__first, __middle) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter = __partial_sort_impl_u32_wrap_iter(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_void(
    __first: Ptr<string>,
    __middle: Ptr<string>,
    __last: Ptr<string>,
    __comp: Ptr<LessVoid>,
) -> Ptr<string> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter = __partial_sort_impl_string_2(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn partial_sort(
    __first: __wrap_iter<Ptr<u32>>,
    __middle: __wrap_iter<Ptr<u32>>,
    __last: __wrap_iter<Ptr<u32>>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) {
    __partial_sort_u32(__first, __middle, __last, __comp);
}

#[inline]
pub unsafe fn __pop_heap_atomic_slot(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let __comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_4(__first).to_u32(); // create a hole at __first
        let mut hole = __floyd_sift_down_atomic_slot(__first, __comp_ref, __len);
        __last.dec::<{ SLOT_DATA_SIZE_U32 }>();
        if hole.eq(__last.base) {
            Ptr::to(&mut hole.deref()).assign_u32(top);
        } else {
            Ptr::to(&mut hole.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(__last));
            hole.inc::<{ SLOT_DATA_SIZE_U32 }>();
            Ptr::to(&mut __last.deref()).assign_u32(top);
            __sift_up_atomic_slot(__first, hole, __comp_ref, slots_atomic::sub(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_u32(
    __first: __wrap_iter<Ptr<u32>>,
    __last: __wrap_iter<Ptr<u32>>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let __comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move_2(__first); // create a hole at __first
        let hole = __floyd_sift_down_u32_wrap_iter(__first, __comp_ref, __len);
        __last.dec();
        if eq_wrap_iter(hole, __last) {
            *hole.deref().m() = top;
        } else {
            *hole.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(__last);
            hole.inc();
            *__last.deref().m() = top;
            __sift_up_u32_wrap_iter(__first, hole, __comp_ref, sub_wrap_iter(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_wasm_code(
    __first: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    mut __last: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let __comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(unique_ptr<WasmCode, default_delete<WasmCode>>, top = unique_ptr::new_move(IterOpsClassicAlgPolicy::__iter_move(__first))); // create a hole at __first
        let mut hole = __floyd_sift_down_wasm_code(__first, __comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            hole.assign_move::<(), (), ()>(top.p());
        } else {
            hole.assign_move::<(), (), ()>(IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            __last.assign_move::<(), (), ()>(top.p());
            __sift_up_wasm_code(__first, hole, __comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_break_location(
    __first: Ptr<BreakLocation>,
    mut __last: Ptr<BreakLocation>,
    __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = *IterOpsClassicAlgPolicy::__iter_move(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_break_location(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            hole.assign_move(top.p());
        } else {
            hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            __last.assign_move(top.p());
            __sift_up_break_location(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_string(__first: Ptr<string>, mut __last: Ptr<string>, __comp: Ptr<LessVoid>, __len: isize) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(string, top = string::new_move(IterOpsClassicAlgPolicy::__iter_move(__first))); // create a hole at __first
        let mut hole = __floyd_sift_down_string_2(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            hole.assign_move(top.p());
        } else {
            hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            __last.assign_move(top.p());
            __sift_up_string_2(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_shared_function_info_and_count(
    __first: Ptr<SharedFunctionInfoAndCount>,
    mut __last: Ptr<SharedFunctionInfoAndCount>,
    __comp: Ptr<LessVoid>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = *IterOpsClassicAlgPolicy::__iter_move(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_shared_function_info_and_count(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            hole.assign_move(top.p());
        } else {
            hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            __last.assign_move(top.p());
            __sift_up_shared_function_info_and_count(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_delayed_entry(
    __first: __wrap_iter<Ptr<DelayedEntry>>,
    __last: __wrap_iter<Ptr<DelayedEntry>>,
    __comp: Ptr<DelayedEntryCompare>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(DelayedEntry, top = DelayedEntry::new_move(IterOpsClassicAlgPolicy::__iter_move_2(__first))); // create a hole at __first
        let hole = __floyd_sift_down_delayed_entry(__first, comp_ref, __len);
        __last.dec();
        if eq_wrap_iter(hole, __last) {
            hole.deref().assign_move(top.p());
        } else {
            hole.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move_2(__last));
            hole.inc();
            __last.deref().assign_move(top.p());
            __sift_up_delayed_entry(__first, hole, comp_ref, sub_wrap_iter(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_loop_info(
    __first: Ptr<LoopInfo>,
    mut __last: Ptr<LoopInfo>,
    __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        rt::local!(top = LoopInfo::construct_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(__first))); // create a hole at __first
        let mut hole = __floyd_sift_down_loop_info(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            hole.assign_move(top);
        } else {
            hole.assign_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(__last));
            hole = hole.add(1);
            __last.assign_move(top);
            __sift_up_loop_info(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn pop_heap(
    __first: Ptr<Ptr<MaglevCallSiteInfo>>,
    __last: Ptr<Ptr<MaglevCallSiteInfo>>,
    mut __comp: MaglevCallSiteInfoCompare,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    __pop_heap(__first, __last, __comp.p(), len);
}

#[inline]
pub unsafe fn __sift_up_fast_iterate_array_entry(
    __first: Ptr<FastIterateArrayEntry>,
    mut __last: Ptr<FastIterateArrayEntry>,
    __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr;
        __last = __last.sub(1);
        let p_2 = __last;
        if __comp(*p, *p_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(*ptr, t) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_i32_i32_ptr(
    __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: impl Fn(usize, usize) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp(*ptr as usize, *{
            __last = __last.sub(1);
            __last
        } as usize)
        {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(*ptr as usize, t as usize) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_usize_pair_usize(
    __first: Ptr<pair<usize, u32>>,
    mut __last: Ptr<pair<usize, u32>>,
    __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                __last.assign_move(IterOpsClassicAlgPolicy::__iter_move(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(*ptr, t) {
                    break;
                }
            }
            __last.assign_move(t.p());
        }
    }
}

#[inline]
pub unsafe fn __sift_up_void(
    __first: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    mut __last: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __comp: Ptr<GetNodeBoundsClosure>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr;
        __last = __last.sub(1);
        let p_2 = __last;
        if __comp.call(*p, *p_2) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                __last.assign_move(IterOpsClassicAlgPolicy::__iter_move(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call(*ptr, t) {
                    break;
                }
            }
            __last.assign_move(t.p());
        }
    }
}

#[inline]
pub unsafe fn __sift_up_usize_pair_usize_2(
    __first: Ptr<pair<usize, Ptr<NormalPage>>>,
    mut __last: Ptr<pair<usize, Ptr<NormalPage>>>,
    __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr;
        __last = __last.sub(1);
        let p_2 = __last;
        if __comp(*p, *p_2) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                __last.assign_move(IterOpsClassicAlgPolicy::__iter_move(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(*ptr, t) {
                    break;
                }
            }
            __last.assign_move(t.p());
        }
    }
}

#[inline]
pub unsafe fn __sift_up_atomic_slot(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.add(__len as u32);
        if __comp(ptr.deref().to_u32(), (*__last.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_4(__last).to_u32();
            loop {
                Ptr::to(&mut __last.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.add(__len as u32);
                if !__comp(ptr.deref().to_u32(), t) {
                    break;
                }
            }
            Ptr::to(&mut __last.deref()).assign_u32(t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_string(
    __first: Ptr<Handle_2<String>>,
    mut __last: Ptr<Handle_2<String>>,
    __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(*ptr, t) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_u32_wrap_iter(
    __first: __wrap_iter<Ptr<u32>>,
    mut __last: __wrap_iter<Ptr<u32>>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.add(__len);
        if __comp(*ptr.deref(), *(*__last.dec()).deref()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_2(__last);
            loop {
                *__last.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.add(__len);
                if !__comp(*ptr.deref(), t) {
                    break;
                }
            }
            *__last.deref().m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_builtin_density_slot(
    __first: Ptr<BuiltinDensitySlot>,
    mut __last: Ptr<BuiltinDensitySlot>,
    __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr;
        __last = __last.sub(1);
        let p_2 = __last;
        if __comp(*p, *p_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(*ptr, t) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_wasm_code(
    __first: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    mut __last: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr;
        __last = __last.sub(1);
        let p_2 = __last;
        if __comp(*p, *p_2) {
            rt::scoped!(unique_ptr<WasmCode, default_delete<WasmCode>>, t = unique_ptr::new_move(IterOpsClassicAlgPolicy::__iter_move(__last)));
            loop {
                __last.assign_move::<(), (), ()>(IterOpsClassicAlgPolicy::__iter_move(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(*ptr, t) {
                    break;
                }
            }
            __last.assign_move::<(), (), ()>(t.p());
        }
    }
}

#[inline]
pub unsafe fn __sift_up_u32_u32(
    __first: Ptr<u32>,
    mut __last: Ptr<u32>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(*ptr, t) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_break_location(
    __first: Ptr<BreakLocation>,
    mut __last: Ptr<BreakLocation>,
    __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(
            ptr.raw(),
            ({
                __last = __last.sub(1);
                __last
            })
            .raw(),
        ) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                __last.assign_move(IterOpsClassicAlgPolicy::__iter_move(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(ptr.raw(), t.p().raw()) {
                    break;
                }
            }
            __last.assign_move(t.p());
        }
    }
}

#[inline]
pub unsafe fn __sift_up_f64(
    __first: Ptr<f64>,
    mut __last: Ptr<f64>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(
            rt::f64_to_u16(*ptr),
            rt::f64_to_u16(*{
                __last = __last.sub(1);
                __last
            }),
        ) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(rt::f64_to_u16(*ptr), rt::f64_to_u16(t)) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_f32(
    __first: Ptr<f32>,
    mut __last: Ptr<f32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(
            rt::f32_to_u16(*ptr),
            rt::f32_to_u16(*{
                __last = __last.sub(1);
                __last
            }),
        ) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(rt::f32_to_u16(*ptr), rt::f32_to_u16(t)) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_i32_fn(
    __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_isize(
    __first: Ptr<isize>,
    mut __last: Ptr<isize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_i16(
    __first: Ptr<i16>,
    mut __last: Ptr<i16>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_i8(
    __first: Ptr<i8>,
    mut __last: Ptr<i8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_u8(
    __first: Ptr<u8>,
    mut __last: Ptr<u8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_u32_fn(
    __first: Ptr<u32>,
    mut __last: Ptr<u32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_usize_ptr(
    __first: Ptr<usize>,
    mut __last: Ptr<usize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_usize_pair_void(
    __first: Ptr<pair<usize, usize>>,
    mut __last: Ptr<pair<usize, usize>>,
    __comp: Ptr<LessVoid>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr;
        __last = __last.sub(1);
        let p_2 = __last;
        if __comp.call(*p, *p_2) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                __last.assign_move(IterOpsClassicAlgPolicy::__iter_move(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call(*ptr, t) {
                    break;
                }
            }
            __last.assign_move(t.p());
        }
    }
}

#[inline]
pub unsafe fn __sift_up_string_2(
    __first: Ptr<string>,
    mut __last: Ptr<string>,
    __comp: Ptr<LessVoid>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let ptr_2 = ptr;
        __last = __last.sub(1);
        let a = __last;
        if __comp.call_string_2(ptr_2, a) {
            rt::scoped!(string, t = string::new_move(IterOpsClassicAlgPolicy::__iter_move(__last)));
            loop {
                __last.assign_move(IterOpsClassicAlgPolicy::__iter_move(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call_string_2(ptr, t.p()) {
                    break;
                }
            }
            __last.assign_move(t.p());
        }
    }
}

#[inline]
pub unsafe fn __sift_up_shared_function_info_and_count(
    __first: Ptr<SharedFunctionInfoAndCount>,
    mut __last: Ptr<SharedFunctionInfoAndCount>,
    __comp: Ptr<LessVoid>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let ptr_2 = ptr;
        __last = __last.sub(1);
        let a = __last;
        if __comp.call_shared_function_info_and_count(ptr_2, a) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                __last.assign_move(IterOpsClassicAlgPolicy::__iter_move(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call_shared_function_info_and_count(ptr, t.p()) {
                    break;
                }
            }
            __last.assign_move(t.p());
        }
    }
}

#[inline]
pub unsafe fn __sift_up_capture(
    __first: Ptr<Ptr<Capture>>,
    mut __last: Ptr<Ptr<Capture>>,
    __comp: Ptr<CaptureIndexLess>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let a = *ptr;
        __last = __last.sub(1);
        let a_2 = *__last;
        if __comp.call(a, a_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call(*ptr, t) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_top_level_live_range(
    __first: Ptr<Ptr<TopLevelLiveRange>>,
    mut __last: Ptr<Ptr<TopLevelLiveRange>>,
    __comp: Ptr<LiveRangeOrdering>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let a = (*ptr).cast::<LiveRange>();
        __last = __last.sub(1);
        let a_2 = (*__last).cast::<LiveRange>();
        if __comp.call(a, a_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call((*ptr).cast(), t.cast()) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_variable(
    __first: Ptr<Variable>,
    mut __last: Ptr<Variable>,
    __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let ptr_2 = ptr;
        __last = __last.sub(1);
        let a = __last;
        if __comp.call(ptr_2, a) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call(ptr, t.p()) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_maglev_call_site_info(
    __first: Ptr<Ptr<MaglevCallSiteInfo>>,
    mut __last: Ptr<Ptr<MaglevCallSiteInfo>>,
    __comp: Ptr<MaglevCallSiteInfoCompare>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp.call(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call(*ptr, t) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_inlining_tree(
    __first: __wrap_iter<Ptr<Ptr<InliningTree>>>,
    mut __last: __wrap_iter<Ptr<Ptr<InliningTree>>>,
    __comp: Ptr<TreeNodeOrdering>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.add(__len);
        if __comp.call(*ptr.deref(), *(*__last.dec()).deref()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_2(__last);
            loop {
                *__last.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.add(__len);
                if !__comp.call(*ptr.deref(), t) {
                    break;
                }
            }
            *__last.deref().m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_delayed_entry(
    __first: __wrap_iter<Ptr<DelayedEntry>>,
    mut __last: __wrap_iter<Ptr<DelayedEntry>>,
    __comp: Ptr<DelayedEntryCompare>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.add(__len);
        let a = ptr.deref();
        let a_2 = (*__last.dec()).deref();
        if __comp.call(a, a_2) {
            rt::scoped!(DelayedEntry, t = DelayedEntry::new_move(IterOpsClassicAlgPolicy::__iter_move_2(__last)));
            loop {
                __last.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move_2(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.add(__len);
                if !__comp.call(ptr.deref(), t.p()) {
                    break;
                }
            }
            __last.deref().assign_move(t.p());
        }
    }
}

#[inline]
pub unsafe fn __sift_up_used_node(
    __first: Ptr<UsedNode>,
    mut __last: Ptr<UsedNode>,
    __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp.call(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let mut t = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__last);
            loop {
                *__last.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call(ptr, t.p()) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_loop_info(
    __first: Ptr<LoopInfo>,
    mut __last: Ptr<LoopInfo>,
    __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp.call(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            rt::local!(t = LoopInfo::construct_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(__last)));
            loop {
                __last.assign_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call(ptr, t) {
                    break;
                }
            }
            __last.assign_move(t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_i32_i32_greater(
    __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: Ptr<greater<i32>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr;
        __last = __last.sub(1);
        let p_2 = __last;
        if __comp.call(*p, *p_2) {
            let t = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__last);
            loop {
                *__last.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call(*ptr, t) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __push_heap(
    __first: Ptr<Ptr<MaglevCallSiteInfo>>,
    __last: Ptr<Ptr<MaglevCallSiteInfo>>,
    __comp: Ptr<MaglevCallSiteInfoCompare>,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    __sift_up_maglev_call_site_info(__first, __last, __comp, len);
}

impl __all_of {
    #[inline]
    pub unsafe fn call_wasm_memory(
        self,
        __range: Ptr<vector<WasmMemory, allocator<WasmMemory>>>,
        mut __pred: WasmRevecAnalyzerClosure,
        __proj: identity,
    ) -> bool {
        __all_of_2(BEGIN.call_wasm_memory(__range), END.call_wasm_memory(__range), __pred.p(), __proj)
    }

    #[inline]
    pub unsafe fn call_op_index(
        self,
        __range: Vector<OpIndex>,
        __pred: impl Fn(OpIndex) -> bool + Copy,
        __proj: identity,
    ) -> bool {
        __all_of(BEGIN.call_2(__range), END.call_2(__range), __pred, __proj)
    }

    #[inline]
    pub unsafe fn call_op_index_2(
        self,
        __range: Vector<OpIndex>,
        __pred: impl Fn(OpIndex) -> bool + Copy,
        mut __proj: identity,
    ) -> bool {
        __all_of(BEGIN.call_2(__range), END.call_2(__range), __pred, __proj.p())
    }
}

impl __any_of {
    #[inline]
    pub unsafe fn call(
        self,
        __range: Vector<Ptr<ValueNode>>,
        __pred: impl Fn(Ptr<ValueNode>) -> bool + Copy,
        __proj: identity,
    ) -> bool {
        __any_of_ptr_ptr(BEGIN.call_2(__range), END.call_2(__range), __pred, __proj)
    }
}

impl __fill {
    #[inline]
    pub unsafe fn call_ptr(
        self,
        __first: Ptr<RecentData>,
        __last: Ptr<RecentData>,
        __value: Ptr<RecentData>,
    ) -> Ptr<RecentData> {
        let n: isize = rt::ptr_diff(__last, __first);
        __fill_n_ptr_isize(__first, n, __value)
    }

    #[inline]
    pub unsafe fn call(self, __range: Ptr<[RecentData; 64]>, __value: Ptr<RecentData>) -> Ptr<RecentData> {
        self.call_ptr(BEGIN.call(__range), END.call(__range), __value)
    }
}

impl algorithm::__lower_bound {
    #[inline]
    pub unsafe fn call_loop_info(
        self,
        __r: Vector<LoopInfo>,
        __value: Ptr<i32>,
        mut __comp: RangesLess,
        mut __proj: rt::MemberFn,
    ) -> Ptr<LoopInfo> {
        __lower_bound_i32(BEGIN.call_2(__r), END.call_2(__r), __value, __comp.p(), __proj.p())
    }

    #[inline]
    pub unsafe fn call_i32(
        self,
        __r: iota_view,
        __value: Ptr<u32>,
        mut __comp: functional::LessVoid,
        __proj: impl Fn(i32) -> u32 + Copy,
    ) -> iota_view_iterator {
        __lower_bound(BEGIN.call_i32(__r), END.call_i32(__r), __value, __comp.p(), __proj)
    }
}

impl __max_element {
    #[inline]
    pub unsafe fn call(self, __r: Ptr<[isize; 4]>, mut __comp: RangesLess, __proj: identity) -> Ptr<isize> {
        let mut comp_lhs_rhs_swapped = MaxElementCallClosure { __comp: __comp.p() };
        __min_element_with_proj(BEGIN.call(__r), END.call(__r), comp_lhs_rhs_swapped.p(), __proj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaxElementCallClosure {
    pub __comp: Ptr<RangesLess>,
}

impl MaxElementCallClosure {
    #[inline]
    pub unsafe fn call(&self, __lhs: isize, __rhs: isize) -> bool {
        invoke_4::<Ptr<isize>, _, _, _, _>(*self.__comp, __rhs, __lhs)
    }
}

impl __min_element {
    #[inline]
    pub unsafe fn call(self, __r: Ptr<[isize; 4]>, __comp: RangesLess, __proj: identity) -> Ptr<isize> {
        __min_element_with_proj(BEGIN.call(__r), END.call(__r), __comp, __proj)
    }
}

impl __sort {
    #[inline]
    pub unsafe fn __sort_fn_impl_i32(
        __first: Ptr<i32>,
        __last: Ptr<i32>,
        __comp: Ptr<greater<i32>>,
        __proj: Ptr<identity>,
    ) -> Ptr<i32> {
        let last_iter = NEXT.call(__first, __last);
        let projected_comp = __make_projected(__comp, *__proj);
        algorithm::__sort_impl(__first, last_iter, projected_comp);
        last_iter
    }

    #[inline]
    pub unsafe fn call_int_vector(
        self,
        __r: Ptr<IntVector>,
        mut __comp: greater<i32>,
        mut __proj: identity,
    ) -> Ptr<i32> {
        Self::__sort_fn_impl_i32(BEGIN.call_ref(__r), END.call_ref(__r), __comp.p(), __proj.p())
    }
}

impl __transform {
    #[inline]
    pub unsafe fn __unary(
        mut __first: Ptr<ExitEdge>,
        __last: Ptr<ExitEdge>,
        __result: back_insert_iterator<IntVector>,
        __operation: Ptr<RewireLoopConnectionsClosure>,
        __projection: Ptr<identity>,
    ) -> in_out_result {
        while __first != __last {
            __result.deref().assign(Ptr::to(&mut invoke::<
                _,
                _,
                _,
                Ptr<ExitEdge>,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
            >(__operation, invoke(*__projection, __first))));
            __first = __first.add(1);
        }
        in_out_result { in_: __first, out: __result }
    }

    #[inline]
    pub unsafe fn call(
        self,
        __range: Ptr<ZoneVector<ExitEdge>>,
        __result: back_insert_iterator<IntVector>,
        mut __operation: RewireLoopConnectionsClosure,
        mut __projection: identity,
    ) -> in_out_result {
        Self::__unary(
            BEGIN.call_exit_edge(__range),
            END.call_exit_edge(__range),
            __result,
            __operation.p(),
            __projection.p(),
        )
    }
}

impl algorithm::__upper_bound {
    #[inline]
    pub unsafe fn call(
        self,
        __r: Vector<LoopInfo>,
        __value: Ptr<i32>,
        mut __comp: RangesLess,
        mut __proj: rt::MemberFn,
    ) -> Ptr<LoopInfo> {
        let mut comp_lhs_rhs_swapped = UpperBoundCallClosure { __comp: __comp.p() };
        __lower_bound_i32(BEGIN.call_2(__r), END.call_2(__r), __value, comp_lhs_rhs_swapped.p(), __proj.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpperBoundCallClosure {
    pub __comp: Ptr<RangesLess>,
}

impl UpperBoundCallClosure {
    #[inline]
    pub unsafe fn call(&self, __lhs: i32, __rhs: i32) -> bool {
        !invoke_4::<Ptr<i32>, _, _, _, _>(*self.__comp, __rhs, __lhs)
    }
}

#[inline]
pub unsafe fn remove_allocation_observer(
    mut __first: __wrap_iter<Ptr<Ptr<StatsCollectorAllocationObserver>>>,
    __last: __wrap_iter<Ptr<Ptr<StatsCollectorAllocationObserver>>>,
    __value: Ptr<Ptr<rt::c_void>>,
) -> __wrap_iter<Ptr<Ptr<StatsCollectorAllocationObserver>>> {
    __first = find_ptr_wrap_iter(__first, __last, __value);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !(*i.deref()).is_null() {
                *__first.deref().m() = *i.deref();
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_string16(
    mut __first: __wrap_iter<Ptr<String16>>,
    __last: __wrap_iter<Ptr<String16>>,
    __value: Ptr<String16>,
) -> __wrap_iter<Ptr<String16>> {
    __first = find_ptr_wrap_iter(__first, __last, __value);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !(*i.deref()).eq(__value) {
                __first.deref().assign_move(i.deref());
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_turbofan_compilation_job(
    mut __first: __deque_iterator<Ptr<TurbofanCompilationJob>>,
    __last: __deque_iterator<Ptr<TurbofanCompilationJob>>,
    __pred: impl Fn(Ptr<TurbofanCompilationJob>) -> bool + Copy,
) -> __deque_iterator<Ptr<TurbofanCompilationJob>> {
    __first = find_if_3(__first, __last, __pred);
    if !eq(__first, __last) {
        let i = __first;
        while !eq(*i.inc::<64>(), __last) {
            if !__pred(*i.deref()) {
                *__first.deref().m() = *i.deref();
                __first.inc::<64>();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_i8(
    mut __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __pred: impl Fn(i8) -> bool + Copy,
) -> __wrap_iter<Ptr<i8>> {
    __first = find_if(__first, __last, __pred);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred(*i.deref()) {
                *__first.deref().m() = *i.deref();
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_compact_microtask_queues_closure(
    mut __first: __wrap_iter<Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>>,
    __last: __wrap_iter<Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>>,
    mut __pred: CompactMicrotaskQueuesClosure,
) -> __wrap_iter<Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>> {
    __first = find_if_2(__first, __last, __pred.p());
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred.call(i.deref()) {
                __first.deref().assign_move(i.deref());
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_iterate_closure(
    mut __first: __wrap_iter<Ptr<UniquePtrPersistentNode>>,
    __last: __wrap_iter<Ptr<UniquePtrPersistentNode>>,
    mut __pred: IterateClosure,
) -> __wrap_iter<Ptr<UniquePtrPersistentNode>> {
    __first = find_if_ref(__first, __last, __pred.p());
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred.call(*i.deref()) {
                __first.deref().assign_move_unique_ptr_move(i.deref());
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_trigger_callbacks_closure(
    mut __first: __wrap_iter<Ptr<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>>,
    __last: __wrap_iter<Ptr<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>>,
    mut __pred: TriggerCallbacksClosure,
) -> __wrap_iter<Ptr<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>> {
    __first = find_if_compilation_event_callback(__first, __last, __pred.p());
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if matches!(__pred.call(*i.deref()), ReleaseAfterFinalEvent::KeepAfterFinalEvent) {
                __first.deref().assign_move::<(), (), ()>(i.deref());
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_pooled_virtual_memory(
    mut __first: __wrap_iter<Ptr<PooledVirtualMemory>>,
    __last: __wrap_iter<Ptr<PooledVirtualMemory>>,
    __pred: impl Fn(Ptr<PooledVirtualMemory>) -> bool + Copy,
) -> __wrap_iter<Ptr<PooledVirtualMemory>> {
    __first = find_if_3(__first, __last, __pred);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred(i.deref()) {
                __first.deref().assign_move(i.deref());
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_pooled_page(
    mut __first: __wrap_iter<Ptr<PooledPage>>,
    __last: __wrap_iter<Ptr<PooledPage>>,
    __pred: impl Fn(Ptr<PooledPage>) -> bool + Copy,
) -> __wrap_iter<Ptr<PooledPage>> {
    __first = find_if_3(__first, __last, __pred);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred(i.deref()) {
                __first.deref().assign_move(i.deref());
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_release_up_to_closure(
    mut __first: __wrap_iter<Ptr<PooledPage>>,
    __last: __wrap_iter<Ptr<PooledPage>>,
    mut __pred: ReleaseUpToClosure,
) -> __wrap_iter<Ptr<PooledPage>> {
    __first = find_if_pooled_page(__first, __last, __pred.p());
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred.call(i.deref()) {
                __first.deref().assign_move(i.deref());
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_weak_script_handle(
    mut __first: __wrap_iter<Ptr<WeakScriptHandle>>,
    __last: __wrap_iter<Ptr<WeakScriptHandle>>,
    __pred: impl Fn(Ptr<WeakScriptHandle>) -> bool + Copy,
) -> __wrap_iter<Ptr<WeakScriptHandle>> {
    __first = find_if_3(__first, __last, __pred);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred(i.deref()) {
                __first.deref().assign_move(i.deref());
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_pre_finalizer(
    mut __first: reverse_iterator<__wrap_iter<Ptr<PreFinalizer>>>,
    __last: reverse_iterator<__wrap_iter<Ptr<PreFinalizer>>>,
    __pred: impl Fn(PreFinalizer) -> bool + Copy,
) -> reverse_iterator<__wrap_iter<Ptr<PreFinalizer>>> {
    __first = find_if_3(__first, __last, __pred);
    if ne_ptr___wrap_iter(__first, __last) {
        let i = __first;
        while ne_ptr___wrap_iter(*i.inc(), __last) {
            if !__pred(*i.deref()) {
                *__first.deref().m() = *i.deref();
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_inactive_live_range(
    mut __first: Ptr<InactiveLiveRange>,
    __last: Ptr<InactiveLiveRange>,
    __pred: impl Fn(InactiveLiveRange) -> bool + Copy,
) -> Ptr<InactiveLiveRange> {
    __first = find_if_ptr(__first, __last, __pred);
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if !__pred(*i) {
                __first.assign_move(i);
                __first = __first.add(1);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_map_ref(
    mut __first: Ptr<MapRef>,
    __last: Ptr<MapRef>,
    __pred: impl Fn(MapRef) -> bool + Copy,
) -> Ptr<MapRef> {
    __first = find_if_map_ref(__first, __last, __pred);
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if !__pred(*i) {
                *__first.m() = *i;
                __first = __first.add(1);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn replace(
    __first: __wrap_iter<Ptr<Ptr<BasicBlock>>>,
    __last: __wrap_iter<Ptr<Ptr<BasicBlock>>>,
    __old_value: Ptr<Ptr<BasicBlock>>,
    __new_value: Ptr<Ptr<BasicBlock>>,
) {
    while !eq_wrap_iter(__first, __last) {
        if *__first.deref() == *__old_value {
            *__first.deref().m() = *__new_value;
        }
        __first.inc();
    }
}

#[inline]
pub unsafe fn __rotate_forward(
    mut __first: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    mut __middle: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __last: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
) -> Ptr<pair<i32, Ptr<maglev_ir::Node>>> {
    let mut i = __middle;
    loop {
        IterOpsClassicAlgPolicy::iter_swap(__first, i);
        __first = __first.add(1);
        i = i.add(1);
        if i == __last {
            break;
        }
        if __first == __middle {
            __middle = i;
        }
    }
    let r = __first;
    if __first != __middle {
        i = __middle;
        loop {
            IterOpsClassicAlgPolicy::iter_swap(__first, i);
            __first = __first.add(1);
            i = i.add(1);
            if i == __last {
                if __first == __middle {
                    break;
                }
                i = __middle;
            } else if __first == __middle {
                __middle = i;
            }
        }
    }
    r
}

#[inline]
pub unsafe fn __search_random_access_impl(
    mut __first1: Ptr<i8>,
    __last1: Ptr<i8>,
    __first2: Ptr<i8>,
    __last2: Ptr<i8>,
    __pred: Ptr<__equal_to>,
    __proj1: Ptr<__identity>,
    __proj2: Ptr<__identity>,
    __size1: isize,
    __size2: isize,
) -> pair<Ptr<i8>, Ptr<i8>> {
    let s = __first1.offset(__size1).offset(__size2.wrapping_sub(1).wrapping_neg()); // Start of pattern match can't go beyond here
    loop {
        loop {
            if __first1 == s {
                IterOpsClassicAlgPolicy::__advance_to(__first1.p(), __last1);
                return make_pair::<Ptr<Ptr<i8>>, Ptr<Ptr<i8>>, _, _, _, _>(__first1, __first1);
            }
            if __invoke_equal_to::<_, _, i8, _>(
                *__pred,
                *__invoke_identity(*__proj1, __first1),
                *__invoke_identity(*__proj2, __first2),
            ) {
                break;
            }
            __first1 = __first1.add(1);
        }
        let mut m1 = __first1;
        let mut m2 = __first2;
        loop {
            m2 = m2.add(1);
            if m2 == __last2 {
                return make_pair::<Ptr<Ptr<i8>>, Ptr<i8>, _, _, _, _>(__first1, __first1.offset(__size2));
            }
            m1 = m1.add(1); // no need to check range on __m1 because __s guarantees we have enough source
            if !__invoke_equal_to::<_, _, i8, _>(
                *__pred,
                *__invoke_identity(*__proj1, m1),
                *__invoke_identity(*__proj2, m2),
            ) {
                __first1 = __first1.add(1);
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_impl(
    __first1: Ptr<i8>,
    __last1: Ptr<i8>,
    __first2: Ptr<i8>,
    __last2: Ptr<i8>,
    __pred: Ptr<__equal_to>,
    __proj1: Ptr<__identity>,
    __proj2: Ptr<__identity>,
) -> pair<Ptr<i8>, Ptr<i8>> {
    let size2: isize = rt::ptr_diff(__last2, __first2);
    if size2 == 0 {
        return make_pair::<Ptr<Ptr<i8>>, Ptr<Ptr<i8>>, _, _, _, _>(__first1, __first1);
    }
    let size1: isize = rt::ptr_diff(__last1, __first1);
    if size1 < size2 {
        return make_pair::<Ptr<Ptr<i8>>, Ptr<Ptr<i8>>, _, _, _, _>(__last1, __last1);
    }
    __search_random_access_impl(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[inline]
pub unsafe fn __sift_down_fast_iterate_array_entry(
    __first: Ptr<FastIterateArrayEntry>,
    __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_i32_i32_ptr_no___assume_both_children(
    __first: Ptr<i32>,
    __comp: impl Fn(usize, usize) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && __comp(*__first.offset(child) as usize, *__first.offset(child.wrapping_add(1)) as usize)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(*__first.offset(child) as usize, *__first.offset(__start) as usize) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && __comp(*__first.offset(child) as usize, *__first.offset(child.wrapping_add(1)) as usize)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(*__first.offset(child) as usize, top as usize) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_usize_pair_usize(
    __first: Ptr<pair<usize, u32>>,
    __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(child)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(*__first.offset(child), top) {
            break;
        }
    }
    __first.offset(__start).assign_move(top.p());
}

#[inline]
pub unsafe fn __sift_down_void(
    __first: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __comp: Ptr<GetNodeBoundsClosure>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp.call(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(child)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call(*__first.offset(child), top) {
            break;
        }
    }
    __first.offset(__start).assign_move(top.p());
}

#[inline]
pub unsafe fn __sift_down_usize_pair_usize_2(
    __first: Ptr<pair<usize, Ptr<NormalPage>>>,
    __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(child)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(*__first.offset(child), top) {
            break;
        }
    }
    __first.offset(__start).assign_move(top.p());
}

#[inline]
pub unsafe fn __sift_down_atomic_slot_no_assume_both_children(
    __first: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && __comp(__first.index(child).to_u32(), __first.index(child.wrapping_add(1)).to_u32())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(__first.index(child).to_u32(), __first.index(__start).to_u32()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = IterOpsClassicAlgPolicy::__iter_move_4(__first.add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        Ptr::to(&mut __first.index(__start)).assign(IterOpsClassicAlgPolicy::__iter_move_4(__first.add(child as u32)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && __comp(__first.index(child).to_u32(), __first.index(child.wrapping_add(1)).to_u32())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(__first.index(child).to_u32(), top) {
            break;
        }
    }
    Ptr::to(&mut __first.index(__start)).assign_u32(top);
}

#[inline]
pub unsafe fn __sift_down_string(
    __first: Ptr<Handle_2<String>>,
    __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_u32_wrap_iter_no___assume_both_children(
    __first: __wrap_iter<Ptr<u32>>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp(*__first.index(child), *__first.index(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(*__first.index(child), *__first.index(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move_2(__first.add(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.index(__start).m() = *IterOpsClassicAlgPolicy::__iter_move_2(__first.add(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*__first.index(child), *__first.index(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(*__first.index(child), top) {
            break;
        }
    }
    *__first.index(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_builtin_density_slot(
    __first: Ptr<BuiltinDensitySlot>,
    __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_wasm_code(
    __first: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    rt::scoped!(unique_ptr<WasmCode, default_delete<WasmCode>>, top = unique_ptr::new_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start))));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move::<(), (), ()>(IterOpsClassicAlgPolicy::__iter_move(__first.offset(child)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(*__first.offset(child), top) {
            break;
        }
    }
    __first.offset(__start).assign_move::<(), (), ()>(top.p());
}

#[inline]
pub unsafe fn __sift_down_u32_no___assume_both_children_u32(
    __first: Ptr<u32>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_break_location(
    __first: Ptr<BreakLocation>,
    __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(__first.offset(child).raw(), __first.offset(child.wrapping_add(1)).raw())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.offset(child).raw(), __first.offset(__start).raw()) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(child)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.offset(child).raw(), __first.offset(child.wrapping_add(1)).raw())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.offset(child).raw(), top.p().raw()) {
            break;
        }
    }
    __first.offset(__start).assign_move(top.p());
}

#[inline]
pub unsafe fn __sift_down_f64_no___assume_both_children(
    __first: Ptr<f64>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            rt::f64_to_u16(*__first.offset(child)),
            rt::f64_to_u16(*__first.offset(child.wrapping_add(1))),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(rt::f64_to_u16(*__first.offset(child)), rt::f64_to_u16(*__first.offset(__start))) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                rt::f64_to_u16(*__first.offset(child)),
                rt::f64_to_u16(*__first.offset(child.wrapping_add(1))),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(rt::f64_to_u16(*__first.offset(child)), rt::f64_to_u16(top)) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_f32_no___assume_both_children(
    __first: Ptr<f32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            rt::f32_to_u16(*__first.offset(child)),
            rt::f32_to_u16(*__first.offset(child.wrapping_add(1))),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(rt::f32_to_u16(*__first.offset(child)), rt::f32_to_u16(*__first.offset(__start))) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                rt::f32_to_u16(*__first.offset(child)),
                rt::f32_to_u16(*__first.offset(child.wrapping_add(1))),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(rt::f32_to_u16(*__first.offset(child)), rt::f32_to_u16(top)) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_i32_fn_no___assume_both_children(
    __first: Ptr<i32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_isize_no___assume_both_children(
    __first: Ptr<isize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_i16_no___assume_both_children(
    __first: Ptr<i16>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_i8_no___assume_both_children(
    __first: Ptr<i8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_u8_no___assume_both_children(
    __first: Ptr<u8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_u32_no___assume_both_children_fn(
    __first: Ptr<u32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_usize_ptr_no___assume_both_children(
    __first: Ptr<usize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_usize_pair_void(
    __first: Ptr<pair<usize, usize>>,
    __comp: Ptr<LessVoid>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp.call(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(child)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call(*__first.offset(child), top) {
            break;
        }
    }
    __first.offset(__start).assign_move(top.p());
}

#[inline]
pub unsafe fn __sift_down_string_2(__first: Ptr<string>, __comp: Ptr<LessVoid>, __len: isize, mut __start: isize) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && __comp.call_string_2(__first.offset(child), __first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call_string_2(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    rt::scoped!(string, top = string::new_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start))));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(child)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && __comp.call_string_2(__first.offset(child), __first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call_string_2(__first.offset(child), top.p()) {
            break;
        }
    }
    __first.offset(__start).assign_move(top.p());
}

#[inline]
pub unsafe fn __sift_down_shared_function_info_and_count(
    __first: Ptr<SharedFunctionInfoAndCount>,
    __comp: Ptr<LessVoid>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && __comp.call_shared_function_info_and_count(__first.offset(child), __first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call_shared_function_info_and_count(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(child)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && __comp.call_shared_function_info_and_count(__first.offset(child), __first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call_shared_function_info_and_count(__first.offset(child), top.p()) {
            break;
        }
    }
    __first.offset(__start).assign_move(top.p());
}

#[inline]
pub unsafe fn __sift_down_capture(
    __first: Ptr<Ptr<Capture>>,
    __comp: Ptr<CaptureIndexLess>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp.call(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_top_level_live_range(
    __first: Ptr<Ptr<TopLevelLiveRange>>,
    __comp: Ptr<LiveRangeOrdering>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && __comp.call((*__first.offset(child)).cast(), (*__first.offset(child.wrapping_add(1))).cast())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call((*__first.offset(child)).cast(), (*__first.offset(__start)).cast()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && __comp.call((*__first.offset(child)).cast(), (*__first.offset(child.wrapping_add(1))).cast())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call((*__first.offset(child)).cast(), top.cast()) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_variable(
    __first: Ptr<Variable>,
    __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp.call(__first.offset(child), __first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(__first.offset(child), __first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call(__first.offset(child), top.p()) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_maglev_call_site_info(
    __first: Ptr<Ptr<MaglevCallSiteInfo>>,
    __comp: Ptr<MaglevCallSiteInfoCompare>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp.call(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_i32_i32_ptr_assume_both_children(
    __first: Ptr<i32>,
    __comp: impl Fn(usize, usize) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child =
        child.wrapping_add(
            __comp(*__first.offset(child) as usize, *__first.offset(child.wrapping_add(1)) as usize) as isize
        );
    // check if we are in heap-order
    if __comp(*__first.offset(child) as usize, *__first.offset(__start) as usize) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(
                __comp(*__first.offset(child) as usize, *__first.offset(child.wrapping_add(1)) as usize) as isize
            );
        // check if we are in heap-order
        if __comp(*__first.offset(child) as usize, top as usize) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_atomic_slot_assume_both_children(
    __first: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child =
        child.wrapping_add(__comp(__first.index(child).to_u32(), __first.index(child.wrapping_add(1)).to_u32()) as i32);
    // check if we are in heap-order
    if __comp(__first.index(child).to_u32(), __first.index(__start).to_u32()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = IterOpsClassicAlgPolicy::__iter_move_4(__first.add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        Ptr::to(&mut __first.index(__start)).assign(IterOpsClassicAlgPolicy::__iter_move_4(__first.add(child as u32)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(__comp(__first.index(child).to_u32(), __first.index(child.wrapping_add(1)).to_u32()) as i32);
        // check if we are in heap-order
        if __comp(__first.index(child).to_u32(), top) {
            break;
        }
    }
    Ptr::to(&mut __first.index(__start)).assign_u32(top);
}

#[inline]
pub unsafe fn __sift_down_u32_wrap_iter_assume_both_children(
    __first: __wrap_iter<Ptr<u32>>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(__comp(*__first.index(child), *__first.index(child.wrapping_add(1))) as isize);
    // check if we are in heap-order
    if __comp(*__first.index(child), *__first.index(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move_2(__first.add(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.index(__start).m() = *IterOpsClassicAlgPolicy::__iter_move_2(__first.add(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(__comp(*__first.index(child), *__first.index(child.wrapping_add(1))) as isize);
        // check if we are in heap-order
        if __comp(*__first.index(child), top) {
            break;
        }
    }
    *__first.index(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_u32_assume_both_children_u32(
    __first: Ptr<u32>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(__comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
    // check if we are in heap-order
    if __comp(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(__comp(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        // check if we are in heap-order
        if __comp(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_f64_assume_both_children(
    __first: Ptr<f64>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        rt::f64_to_u16(*__first.offset(child)),
        rt::f64_to_u16(*__first.offset(child.wrapping_add(1))),
    ) as isize);
    // check if we are in heap-order
    if rt::known(*__comp)(rt::f64_to_u16(*__first.offset(child)), rt::f64_to_u16(*__first.offset(__start))) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            rt::f64_to_u16(*__first.offset(child)),
            rt::f64_to_u16(*__first.offset(child.wrapping_add(1))),
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(rt::f64_to_u16(*__first.offset(child)), rt::f64_to_u16(top)) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_f32_assume_both_children(
    __first: Ptr<f32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        rt::f32_to_u16(*__first.offset(child)),
        rt::f32_to_u16(*__first.offset(child.wrapping_add(1))),
    ) as isize);
    // check if we are in heap-order
    if rt::known(*__comp)(rt::f32_to_u16(*__first.offset(child)), rt::f32_to_u16(*__first.offset(__start))) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            rt::f32_to_u16(*__first.offset(child)),
            rt::f32_to_u16(*__first.offset(child.wrapping_add(1))),
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(rt::f32_to_u16(*__first.offset(child)), rt::f32_to_u16(top)) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_i32_fn_assume_both_children(
    __first: Ptr<i32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_isize_assume_both_children(
    __first: Ptr<isize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_i16_assume_both_children(
    __first: Ptr<i16>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_i8_assume_both_children(
    __first: Ptr<i8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_u8_assume_both_children(
    __first: Ptr<u8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_u32_assume_both_children_fn(
    __first: Ptr<u32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_usize_ptr_assume_both_children(
    __first: Ptr<usize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_used_node(
    __first: Ptr<UsedNode>,
    __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp.call(__first.offset(child), __first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(__first.offset(child), __first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call(__first.offset(child), top.p()) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_loop_info(
    __first: Ptr<LoopInfo>,
    __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp.call(__first.offset(child), __first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    rt::local!(top = LoopInfo::construct_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(__first.offset(__start))));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(__first.offset(child)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(__first.offset(child), __first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call(__first.offset(child), top) {
            break;
        }
    }
    __first.offset(__start).assign_move(top);
}

#[inline]
pub unsafe fn __sift_down_i32_i32_greater_no___assume_both_children(
    __first: Ptr<i32>,
    __comp: Ptr<greater<i32>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp.call(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_i32_i32_greater_assume_both_children(
    __first: Ptr<i32>,
    __comp: Ptr<greater<i32>>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(__comp.call(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
    // check if we are in heap-order
    if __comp.call(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start).m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child =
            child.wrapping_add(__comp.call(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        // check if we are in heap-order
        if __comp.call(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __floyd_sift_down_fast_iterate_array_entry(
    __first: Ptr<FastIterateArrayEntry>,
    __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
    __len: isize,
) -> Ptr<FastIterateArrayEntry> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_i32_i32_ptr(
    __first: Ptr<i32>,
    __comp: impl Fn(usize, usize) -> bool + Copy,
    __len: isize,
) -> Ptr<i32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*child_i as usize, *child_i.add(1) as usize) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_usize_pair_usize(
    __first: Ptr<pair<usize, u32>>,
    __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
    __len: isize,
) -> Ptr<pair<usize, u32>> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_void(
    __first: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __comp: Ptr<GetNodeBoundsClosure>,
    __len: isize,
) -> Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_usize_pair_usize_2(
    __first: Ptr<pair<usize, Ptr<NormalPage>>>,
    __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
    __len: isize,
) -> Ptr<pair<usize, Ptr<NormalPage>>> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_atomic_slot(
    __first: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    __len: i32,
) -> AtomicSlot {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        child_i.add_assign::<{ SLOT_DATA_SIZE_U32 }>(child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(child_i.deref().to_u32(), child_i.add(1).deref().to_u32()) {
            // right-child exists and is greater than left-child
            child_i.inc::<{ SLOT_DATA_SIZE_U32 }>();
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        Ptr::to(&mut hole.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_string(
    __first: Ptr<Handle_2<String>>,
    __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
    __len: isize,
) -> Ptr<Handle_2<String>> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_u32_wrap_iter(
    __first: __wrap_iter<Ptr<u32>>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    __len: isize,
) -> __wrap_iter<Ptr<u32>> {
    let mut hole = __first;
    let child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i.add_assign(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*child_i.deref(), *child_i.add(1).deref()) {
            // right-child exists and is greater than left-child
            child_i.inc();
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_builtin_density_slot(
    __first: Ptr<BuiltinDensitySlot>,
    __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
    __len: isize,
) -> Ptr<BuiltinDensitySlot> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_wasm_code(
    __first: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
    __len: isize,
) -> Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        hole.assign_move::<(), (), ()>(IterOpsClassicAlgPolicy::__iter_move(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_u32_u32(
    __first: Ptr<u32>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    __len: isize,
) -> Ptr<u32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_break_location(
    __first: Ptr<BreakLocation>,
    __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>,
    __len: isize,
) -> Ptr<BreakLocation> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i.raw(), child_i.add(1).raw()) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_f64(
    __first: Ptr<f64>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
) -> Ptr<f64> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(rt::f64_to_u16(*child_i), rt::f64_to_u16(*child_i.add(1)))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_f32(
    __first: Ptr<f32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
) -> Ptr<f32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(rt::f32_to_u16(*child_i), rt::f32_to_u16(*child_i.add(1)))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_i32_fn(
    __first: Ptr<i32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
) -> Ptr<i32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_isize(
    __first: Ptr<isize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
) -> Ptr<isize> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_i16(
    __first: Ptr<i16>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
) -> Ptr<i16> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_i8(
    __first: Ptr<i8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
) -> Ptr<i8> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_u8(
    __first: Ptr<u8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
) -> Ptr<u8> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_u32_fn(
    __first: Ptr<u32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
) -> Ptr<u32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_usize_ptr(
    __first: Ptr<usize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    __len: isize,
) -> Ptr<usize> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_usize_pair_void(
    __first: Ptr<pair<usize, usize>>,
    __comp: Ptr<LessVoid>,
    __len: isize,
) -> Ptr<pair<usize, usize>> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_string_2(__first: Ptr<string>, __comp: Ptr<LessVoid>, __len: isize) -> Ptr<string> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call_string_2(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_shared_function_info_and_count(
    __first: Ptr<SharedFunctionInfoAndCount>,
    __comp: Ptr<LessVoid>,
    __len: isize,
) -> Ptr<SharedFunctionInfoAndCount> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call_shared_function_info_and_count(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_capture(
    __first: Ptr<Ptr<Capture>>,
    __comp: Ptr<CaptureIndexLess>,
    __len: isize,
) -> Ptr<Ptr<Capture>> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_top_level_live_range(
    __first: Ptr<Ptr<TopLevelLiveRange>>,
    __comp: Ptr<LiveRangeOrdering>,
    __len: isize,
) -> Ptr<Ptr<TopLevelLiveRange>> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call((*child_i).cast(), (*child_i.add(1)).cast()) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_variable(
    __first: Ptr<Variable>,
    __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>,
    __len: isize,
) -> Ptr<Variable> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_maglev_call_site_info(
    __first: Ptr<Ptr<MaglevCallSiteInfo>>,
    __comp: Ptr<MaglevCallSiteInfoCompare>,
    __len: isize,
) -> Ptr<Ptr<MaglevCallSiteInfo>> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_inlining_tree(
    __first: __wrap_iter<Ptr<Ptr<InliningTree>>>,
    __comp: Ptr<TreeNodeOrdering>,
    __len: isize,
) -> __wrap_iter<Ptr<Ptr<InliningTree>>> {
    let mut hole = __first;
    let child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i.add_assign(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(*child_i.deref(), *child_i.add(1).deref()) {
            // right-child exists and is greater than left-child
            child_i.inc();
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_delayed_entry(
    __first: __wrap_iter<Ptr<DelayedEntry>>,
    __comp: Ptr<DelayedEntryCompare>,
    __len: isize,
) -> __wrap_iter<Ptr<DelayedEntry>> {
    let mut hole = __first;
    let child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i.add_assign(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(child_i.deref(), child_i.add(1).deref()) {
            // right-child exists and is greater than left-child
            child_i.inc();
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        hole.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move_2(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_used_node(
    __first: Ptr<UsedNode>,
    __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>,
    __len: isize,
) -> Ptr<UsedNode> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_loop_info(
    __first: Ptr<LoopInfo>,
    __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>,
    __len: isize,
) -> Ptr<LoopInfo> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        hole.assign_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_i32_i32_greater(
    __first: Ptr<i32>,
    __comp: Ptr<greater<i32>>,
    __len: isize,
) -> Ptr<i32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

pub unsafe fn __any_of_isize(__vec: rt::x86::__m256i) -> bool { rt::vector::bits(__vec) as u8 != 0 }

pub unsafe fn __any_of_i16(__vec: rt::Vector<i16, 16>) -> bool { rt::vector::bits(__vec) as u16 != 0 }

pub unsafe fn __all_of_i8(__vec: rt::Vector<i8, 32>) -> bool { rt::vector::bits(__vec) as u32 == u32::MAX }

pub unsafe fn __all_of_i16(__vec: rt::Vector<i16, 16>) -> bool { rt::vector::bits(__vec) as u16 == 65535 }

pub unsafe fn __find_first_set_i8(mut __vec: rt::Vector<i8, 32>) -> usize {
    // This has MSan disabled du to https://llvm.org/PR85876
    let impl_ = FindFirstSetClosure::<i8, 32, rt::Vector<i8, 32>> { __vec: __vec.p(), _of: PhantomData };
    impl_.call(0)
}

pub unsafe fn __find_first_set_isize(mut __vec: rt::x86::__m256i) -> usize {
    // This has MSan disabled du to https://llvm.org/PR85876
    let impl_ = FindFirstSetClosure::<isize, 4, rt::x86::__m256i> { __vec: __vec.p(), _of: PhantomData };
    impl_.call(0)
}

pub unsafe fn __find_first_set_i16(mut __vec: rt::Vector<i16, 16>) -> usize {
    // This has MSan disabled du to https://llvm.org/PR85876
    let impl_ = FindFirstSetClosure::<i16, 16, rt::Vector<i16, 16>> { __vec: __vec.p(), _of: PhantomData };
    impl_.call(0)
}

impl FindFirstSetClosure<i8, 32, rt::Vector<i8, 32>> {
    #[inline]
    #[cfg_attr(sanitizer, sanitize(memory = "off"))]
    pub unsafe fn call(&self, p1: u32) -> usize {
        (__countr_zero_u32(rt::vector::bits(*self.__vec) as u32) as usize).min(32)
    }
}

impl FindFirstSetClosure<isize, 4, rt::x86::__m256i> {
    #[inline]
    #[cfg_attr(sanitizer, sanitize(memory = "off"))]
    pub unsafe fn call(&self, p1: u8) -> usize {
        (__countr_zero_u8(rt::vector::bits(*self.__vec) as u8) as usize).min(4)
    }
}

impl FindFirstSetClosure<i16, 16> {
    #[inline]
    #[cfg_attr(sanitizer, sanitize(memory = "off"))]
    pub unsafe fn call(&self, p1: u16) -> usize {
        (__countr_zero_u16(rt::vector::bits(*self.__vec) as u16) as usize).min(16)
    }
}

pub unsafe fn __find_first_not_set_i8(__vec: rt::Vector<i8, 32>) -> usize { __find_first_set_i8(!__vec) }

pub unsafe fn __find_first_not_set_i16(__vec: rt::Vector<i16, 16>) -> usize { __find_first_set_i16(!__vec) }

/// Ensures that __c(*__x, *__y) is true by swapping *__x and *__y if necessary.
#[inline]
pub unsafe fn __cond_swap(__x: Ptr<i32>, __y: Ptr<i32>, __c: greater<i32>) -> bool {
    // Note: this function behaves correctly even with proxy iterators (because it relies on `value_type`).
    let r = __c.call(*__x, *__y);
    let tmp: i32 = if r { *__x } else { *__y };
    *__y.m() = if r { *__y } else { *__x };
    *__x.m() = tmp;
    !r
}

/// Ensures that *__x, *__y and *__z are ordered according to the comparator __c,
/// under the assumption that *__y and *__z are already ordered.
#[inline]
pub unsafe fn __partially_sorted_swap(__x: Ptr<i32>, __y: Ptr<i32>, __z: Ptr<i32>, __c: Ptr<greater<i32>>) -> bool {
    // Note: this function behaves correctly even with proxy iterators (because it relies on `value_type`).
    let r1 = __c.call(*__z, *__x);
    let tmp: i32 = if r1 { *__z } else { *__x };
    *__z.m() = if r1 { *__x } else { *__z };
    let r2 = __c.call(tmp, *__y);
    *__x.m() = if r2 { *__x } else { *__y };
    *__y.m() = if r2 { *__y } else { tmp };
    !r1 || !r2
}

/// x <= y && y <= z
#[inline]
pub unsafe fn __sort3_fast_iterate_array_entry(
    __x: Ptr<FastIterateArrayEntry>,
    __y: Ptr<FastIterateArrayEntry>,
    __z: Ptr<FastIterateArrayEntry>,
    __c: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(*__y, *__x) {
        // if y <= z
        if !__c(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_i32_i32(
    __x: Ptr<i32>,
    __y: Ptr<i32>,
    __z: Ptr<i32>,
    __c: impl Fn(usize, usize) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(*__y as usize, *__x as usize) {
        // if y <= z
        if !__c(*__z as usize, *__y as usize) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c(*__y as usize, *__x as usize) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(*__z as usize, *__y as usize) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(*__z as usize, *__y as usize) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_usize_pair(
    __x: Ptr<pair<usize, u32>>,
    __y: Ptr<pair<usize, u32>>,
    __z: Ptr<pair<usize, u32>>,
    __c: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(*__y, *__x) {
        // if y <= z
        if !__c(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_void(
    __x: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __y: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __z: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __c: Ptr<GetNodeBoundsClosure>,
) -> bool {
    // if x <= y
    if !__c.call(*__y, *__x) {
        // if y <= z
        if !__c.call(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c.call(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c.call(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c.call(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_usize_pair_2(
    __x: Ptr<pair<usize, Ptr<NormalPage>>>,
    __y: Ptr<pair<usize, Ptr<NormalPage>>>,
    __z: Ptr<pair<usize, Ptr<NormalPage>>>,
    __c: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(*__y, *__x) {
        // if y <= z
        if !__c(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_atomic_slot(
    __x: AtomicSlot,
    __y: AtomicSlot,
    __z: AtomicSlot,
    __c: impl Fn(u32, u32) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(__y.deref().to_u32(), __x.deref().to_u32()) {
        // if y <= z
        if !__c(__z.deref().to_u32(), __y.deref().to_u32()) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c(__y.deref().to_u32(), __x.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(__z.deref().to_u32(), __y.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(__z.deref().to_u32(), __y.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_string(
    __x: Ptr<Handle_2<String>>,
    __y: Ptr<Handle_2<String>>,
    __z: Ptr<Handle_2<String>>,
    __c: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(*__y, *__x) {
        // if y <= z
        if !__c(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_builtin_density_slot(
    __x: Ptr<BuiltinDensitySlot>,
    __y: Ptr<BuiltinDensitySlot>,
    __z: Ptr<BuiltinDensitySlot>,
    __c: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(*__y, *__x) {
        // if y <= z
        if !__c(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_wasm_code(
    __x: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __y: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __z: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __c: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
) -> bool {
    // if x <= y
    if !__c(*__y, *__x) {
        // if y <= z
        if !__c(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_u32_u32(
    __x: Ptr<u32>,
    __y: Ptr<u32>,
    __z: Ptr<u32>,
    __c: impl Fn(u32, u32) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(*__y, *__x) {
        // if y <= z
        if !__c(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_f64(
    __x: Ptr<f64>,
    __y: Ptr<f64>,
    __z: Ptr<f64>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(rt::f64_to_u16(*__y), rt::f64_to_u16(*__x)) {
        // if y <= z
        if !rt::known(*__c)(rt::f64_to_u16(*__z), rt::f64_to_u16(*__y)) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(rt::f64_to_u16(*__y), rt::f64_to_u16(*__x)) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(rt::f64_to_u16(*__z), rt::f64_to_u16(*__y)) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(rt::f64_to_u16(*__z), rt::f64_to_u16(*__y)) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_f32(
    __x: Ptr<f32>,
    __y: Ptr<f32>,
    __z: Ptr<f32>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(rt::f32_to_u16(*__y), rt::f32_to_u16(*__x)) {
        // if y <= z
        if !rt::known(*__c)(rt::f32_to_u16(*__z), rt::f32_to_u16(*__y)) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(rt::f32_to_u16(*__y), rt::f32_to_u16(*__x)) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(rt::f32_to_u16(*__z), rt::f32_to_u16(*__y)) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(rt::f32_to_u16(*__z), rt::f32_to_u16(*__y)) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_i32_fn(
    __x: Ptr<i32>,
    __y: Ptr<i32>,
    __z: Ptr<i32>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(*__y as u16, *__x as u16) {
        // if y <= z
        if !rt::known(*__c)(*__z as u16, *__y as u16) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(*__y as u16, *__x as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_isize(
    __x: Ptr<isize>,
    __y: Ptr<isize>,
    __z: Ptr<isize>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(*__y as u16, *__x as u16) {
        // if y <= z
        if !rt::known(*__c)(*__z as u16, *__y as u16) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(*__y as u16, *__x as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_i16(
    __x: Ptr<i16>,
    __y: Ptr<i16>,
    __z: Ptr<i16>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(*__y as u16, *__x as u16) {
        // if y <= z
        if !rt::known(*__c)(*__z as u16, *__y as u16) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(*__y as u16, *__x as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_i8(
    __x: Ptr<i8>,
    __y: Ptr<i8>,
    __z: Ptr<i8>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(*__y as u16, *__x as u16) {
        // if y <= z
        if !rt::known(*__c)(*__z as u16, *__y as u16) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(*__y as u16, *__x as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_u8(
    __x: Ptr<u8>,
    __y: Ptr<u8>,
    __z: Ptr<u8>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(*__y as u16, *__x as u16) {
        // if y <= z
        if !rt::known(*__c)(*__z as u16, *__y as u16) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(*__y as u16, *__x as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_u32_fn(
    __x: Ptr<u32>,
    __y: Ptr<u32>,
    __z: Ptr<u32>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(*__y as u16, *__x as u16) {
        // if y <= z
        if !rt::known(*__c)(*__z as u16, *__y as u16) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(*__y as u16, *__x as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_usize_ptr(
    __x: Ptr<usize>,
    __y: Ptr<usize>,
    __z: Ptr<usize>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(*__y as u16, *__x as u16) {
        // if y <= z
        if !rt::known(*__c)(*__z as u16, *__y as u16) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(*__y as u16, *__x as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(*__z as u16, *__y as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_capture(
    __x: Ptr<Ptr<Capture>>,
    __y: Ptr<Ptr<Capture>>,
    __z: Ptr<Ptr<Capture>>,
    __c: Ptr<CaptureIndexLess>,
) -> bool {
    // if x <= y
    if !__c.call(*__y, *__x) {
        // if y <= z
        if !__c.call(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c.call(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c.call(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c.call(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_top_level_live_range(
    __x: Ptr<Ptr<TopLevelLiveRange>>,
    __y: Ptr<Ptr<TopLevelLiveRange>>,
    __z: Ptr<Ptr<TopLevelLiveRange>>,
    __c: Ptr<LiveRangeOrdering>,
) -> bool {
    // if x <= y
    if !__c.call((*__y).cast(), (*__x).cast()) {
        // if y <= z
        if !__c.call((*__z).cast(), (*__y).cast()) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c.call((*__y).cast(), (*__x).cast()) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c.call((*__z).cast(), (*__y).cast()) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c.call((*__z).cast(), (*__y).cast()) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_variable(
    __x: Ptr<Variable>,
    __y: Ptr<Variable>,
    __z: Ptr<Variable>,
    __c: Ptr<IterationOrder<Variable, Ptr<Node>>>,
) -> bool {
    // if x <= y
    if !__c.call(__y, __x) {
        // if y <= z
        if !__c.call(__z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c.call(__y, __x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c.call(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c.call(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

// stable, 3-6 compares, 0-5 swaps

#[inline]
pub unsafe fn __sort4(__x1: Ptr<i32>, __x2: Ptr<i32>, __x3: Ptr<i32>, __x4: Ptr<i32>, __c: Ptr<greater<i32>>) {
    __cond_swap(__x1, __x3, *__c);
    __cond_swap(__x2, __x4, *__c);
    __cond_swap(__x1, __x2, *__c);
    __cond_swap(__x3, __x4, *__c);
    __cond_swap(__x2, __x3, *__c);
}

#[inline]
pub unsafe fn __sort4_x1_fast_iterate_array_entry(
    __x1: Ptr<FastIterateArrayEntry>,
    __x2: Ptr<FastIterateArrayEntry>,
    __x3: Ptr<FastIterateArrayEntry>,
    __x4: Ptr<FastIterateArrayEntry>,
    __c: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
) {
    __sort3_fast_iterate_array_entry(__x1, __x2, __x3, __c);
    if __c(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_i32_i32(
    __x1: Ptr<i32>,
    __x2: Ptr<i32>,
    __x3: Ptr<i32>,
    __x4: Ptr<i32>,
    __c: impl Fn(usize, usize) -> bool + Copy,
) {
    __sort3_i32_i32(__x1, __x2, __x3, __c);
    if __c(*__x4 as usize, *__x3 as usize) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c(*__x3 as usize, *__x2 as usize) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c(*__x2 as usize, *__x1 as usize) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_usize_pair(
    __x1: Ptr<pair<usize, u32>>,
    __x2: Ptr<pair<usize, u32>>,
    __x3: Ptr<pair<usize, u32>>,
    __x4: Ptr<pair<usize, u32>>,
    __c: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
) {
    __sort3_usize_pair(__x1, __x2, __x3, __c);
    if __c(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_void(
    __x1: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __x2: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __x3: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __x4: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __c: Ptr<GetNodeBoundsClosure>,
) {
    __sort3_void(__x1, __x2, __x3, __c);
    if __c.call(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c.call(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c.call(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_usize_pair_2(
    __x1: Ptr<pair<usize, Ptr<NormalPage>>>,
    __x2: Ptr<pair<usize, Ptr<NormalPage>>>,
    __x3: Ptr<pair<usize, Ptr<NormalPage>>>,
    __x4: Ptr<pair<usize, Ptr<NormalPage>>>,
    __c: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
) {
    __sort3_usize_pair_2(__x1, __x2, __x3, __c);
    if __c(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_atomic_slot(
    __x1: AtomicSlot,
    __x2: AtomicSlot,
    __x3: AtomicSlot,
    __x4: AtomicSlot,
    __c: impl Fn(u32, u32) -> bool + Copy,
) {
    __sort3_atomic_slot(__x1, __x2, __x3, __c);
    if __c(__x4.deref().to_u32(), __x3.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c(__x3.deref().to_u32(), __x2.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c(__x2.deref().to_u32(), __x1.deref().to_u32()) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_string(
    __x1: Ptr<Handle_2<String>>,
    __x2: Ptr<Handle_2<String>>,
    __x3: Ptr<Handle_2<String>>,
    __x4: Ptr<Handle_2<String>>,
    __c: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
) {
    __sort3_string(__x1, __x2, __x3, __c);
    if __c(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_builtin_density_slot(
    __x1: Ptr<BuiltinDensitySlot>,
    __x2: Ptr<BuiltinDensitySlot>,
    __x3: Ptr<BuiltinDensitySlot>,
    __x4: Ptr<BuiltinDensitySlot>,
    __c: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
) {
    __sort3_builtin_density_slot(__x1, __x2, __x3, __c);
    if __c(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_wasm_code(
    __x1: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __x2: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __x3: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __x4: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __c: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
) {
    __sort3_wasm_code(__x1, __x2, __x3, __c);
    if __c(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_u32_u32(
    __x1: Ptr<u32>,
    __x2: Ptr<u32>,
    __x3: Ptr<u32>,
    __x4: Ptr<u32>,
    __c: impl Fn(u32, u32) -> bool + Copy,
) {
    __sort3_u32_u32(__x1, __x2, __x3, __c);
    if __c(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_f64(
    __x1: Ptr<f64>,
    __x2: Ptr<f64>,
    __x3: Ptr<f64>,
    __x4: Ptr<f64>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort3_f64(__x1, __x2, __x3, __c);
    if rt::known(*__c)(rt::f64_to_u16(*__x4), rt::f64_to_u16(*__x3)) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(rt::f64_to_u16(*__x3), rt::f64_to_u16(*__x2)) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(rt::f64_to_u16(*__x2), rt::f64_to_u16(*__x1)) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_f32(
    __x1: Ptr<f32>,
    __x2: Ptr<f32>,
    __x3: Ptr<f32>,
    __x4: Ptr<f32>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort3_f32(__x1, __x2, __x3, __c);
    if rt::known(*__c)(rt::f32_to_u16(*__x4), rt::f32_to_u16(*__x3)) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(rt::f32_to_u16(*__x3), rt::f32_to_u16(*__x2)) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(rt::f32_to_u16(*__x2), rt::f32_to_u16(*__x1)) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_i32_fn(
    __x1: Ptr<i32>,
    __x2: Ptr<i32>,
    __x3: Ptr<i32>,
    __x4: Ptr<i32>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort3_i32_fn(__x1, __x2, __x3, __c);
    if rt::known(*__c)(*__x4 as u16, *__x3 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(*__x3 as u16, *__x2 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(*__x2 as u16, *__x1 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_isize(
    __x1: Ptr<isize>,
    __x2: Ptr<isize>,
    __x3: Ptr<isize>,
    __x4: Ptr<isize>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort3_isize(__x1, __x2, __x3, __c);
    if rt::known(*__c)(*__x4 as u16, *__x3 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(*__x3 as u16, *__x2 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(*__x2 as u16, *__x1 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_i16(
    __x1: Ptr<i16>,
    __x2: Ptr<i16>,
    __x3: Ptr<i16>,
    __x4: Ptr<i16>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort3_i16(__x1, __x2, __x3, __c);
    if rt::known(*__c)(*__x4 as u16, *__x3 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(*__x3 as u16, *__x2 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(*__x2 as u16, *__x1 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_i8(
    __x1: Ptr<i8>,
    __x2: Ptr<i8>,
    __x3: Ptr<i8>,
    __x4: Ptr<i8>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort3_i8(__x1, __x2, __x3, __c);
    if rt::known(*__c)(*__x4 as u16, *__x3 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(*__x3 as u16, *__x2 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(*__x2 as u16, *__x1 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_u8(
    __x1: Ptr<u8>,
    __x2: Ptr<u8>,
    __x3: Ptr<u8>,
    __x4: Ptr<u8>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort3_u8(__x1, __x2, __x3, __c);
    if rt::known(*__c)(*__x4 as u16, *__x3 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(*__x3 as u16, *__x2 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(*__x2 as u16, *__x1 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_u32_fn(
    __x1: Ptr<u32>,
    __x2: Ptr<u32>,
    __x3: Ptr<u32>,
    __x4: Ptr<u32>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort3_u32_fn(__x1, __x2, __x3, __c);
    if rt::known(*__c)(*__x4 as u16, *__x3 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(*__x3 as u16, *__x2 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(*__x2 as u16, *__x1 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_usize_ptr(
    __x1: Ptr<usize>,
    __x2: Ptr<usize>,
    __x3: Ptr<usize>,
    __x4: Ptr<usize>,
    __c: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort3_usize_ptr(__x1, __x2, __x3, __c);
    if rt::known(*__c)(*__x4 as u16, *__x3 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(*__x3 as u16, *__x2 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(*__x2 as u16, *__x1 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_capture(
    __x1: Ptr<Ptr<Capture>>,
    __x2: Ptr<Ptr<Capture>>,
    __x3: Ptr<Ptr<Capture>>,
    __x4: Ptr<Ptr<Capture>>,
    __c: Ptr<CaptureIndexLess>,
) {
    __sort3_capture(__x1, __x2, __x3, __c);
    if __c.call(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c.call(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c.call(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_top_level_live_range(
    __x1: Ptr<Ptr<TopLevelLiveRange>>,
    __x2: Ptr<Ptr<TopLevelLiveRange>>,
    __x3: Ptr<Ptr<TopLevelLiveRange>>,
    __x4: Ptr<Ptr<TopLevelLiveRange>>,
    __c: Ptr<LiveRangeOrdering>,
) {
    __sort3_top_level_live_range(__x1, __x2, __x3, __c);
    if __c.call((*__x4).cast(), (*__x3).cast()) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c.call((*__x3).cast(), (*__x2).cast()) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c.call((*__x2).cast(), (*__x1).cast()) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_x1_variable(
    __x1: Ptr<Variable>,
    __x2: Ptr<Variable>,
    __x3: Ptr<Variable>,
    __x4: Ptr<Variable>,
    __c: Ptr<IterationOrder<Variable, Ptr<Node>>>,
) {
    __sort3_variable(__x1, __x2, __x3, __c);
    if __c.call(__x4, __x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c.call(__x3, __x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c.call(__x2, __x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

// stable, 4-10 compares, 0-9 swaps

#[inline]
pub unsafe fn __sort5(
    __x1: Ptr<i32>,
    __x2: Ptr<i32>,
    __x3: Ptr<i32>,
    __x4: Ptr<i32>,
    __x5: Ptr<i32>,
    __c: Ptr<greater<i32>>,
) {
    __cond_swap(__x1, __x2, *__c);
    __cond_swap(__x4, __x5, *__c);
    __partially_sorted_swap(__x3, __x4, __x5, __c);
    __cond_swap(__x2, __x5, *__c);
    __partially_sorted_swap(__x1, __x3, __x4, __c);
    __partially_sorted_swap(__x2, __x3, __x4, __c);
}

#[inline]
pub unsafe fn __sort5_x1_fast_iterate_array_entry(
    __x1: Ptr<FastIterateArrayEntry>,
    __x2: Ptr<FastIterateArrayEntry>,
    __x3: Ptr<FastIterateArrayEntry>,
    __x4: Ptr<FastIterateArrayEntry>,
    __x5: Ptr<FastIterateArrayEntry>,
    __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
) {
    __sort4_x1_fast_iterate_array_entry(__x1, __x2, __x3, __x4, __comp);
    if __comp(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_i32_i32(
    __x1: Ptr<i32>,
    __x2: Ptr<i32>,
    __x3: Ptr<i32>,
    __x4: Ptr<i32>,
    __x5: Ptr<i32>,
    __comp: impl Fn(usize, usize) -> bool + Copy,
) {
    __sort4_x1_i32_i32(__x1, __x2, __x3, __x4, __comp);
    if __comp(*__x5 as usize, *__x4 as usize) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp(*__x4 as usize, *__x3 as usize) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp(*__x3 as usize, *__x2 as usize) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp(*__x2 as usize, *__x1 as usize) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_usize_pair(
    __x1: Ptr<pair<usize, u32>>,
    __x2: Ptr<pair<usize, u32>>,
    __x3: Ptr<pair<usize, u32>>,
    __x4: Ptr<pair<usize, u32>>,
    __x5: Ptr<pair<usize, u32>>,
    __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
) {
    __sort4_x1_usize_pair(__x1, __x2, __x3, __x4, __comp);
    if __comp(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_void(
    __x1: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __x2: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __x3: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __x4: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __x5: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __comp: Ptr<GetNodeBoundsClosure>,
) {
    __sort4_x1_void(__x1, __x2, __x3, __x4, __comp);
    if __comp.call(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp.call(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp.call(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp.call(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_usize_pair_2(
    __x1: Ptr<pair<usize, Ptr<NormalPage>>>,
    __x2: Ptr<pair<usize, Ptr<NormalPage>>>,
    __x3: Ptr<pair<usize, Ptr<NormalPage>>>,
    __x4: Ptr<pair<usize, Ptr<NormalPage>>>,
    __x5: Ptr<pair<usize, Ptr<NormalPage>>>,
    __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
) {
    __sort4_x1_usize_pair_2(__x1, __x2, __x3, __x4, __comp);
    if __comp(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_atomic_slot(
    __x1: AtomicSlot,
    __x2: AtomicSlot,
    __x3: AtomicSlot,
    __x4: AtomicSlot,
    __x5: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) {
    __sort4_x1_atomic_slot(__x1, __x2, __x3, __x4, __comp);
    if __comp(__x5.deref().to_u32(), __x4.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp(__x4.deref().to_u32(), __x3.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp(__x3.deref().to_u32(), __x2.deref().to_u32()) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp(__x2.deref().to_u32(), __x1.deref().to_u32()) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_string(
    __x1: Ptr<Handle_2<String>>,
    __x2: Ptr<Handle_2<String>>,
    __x3: Ptr<Handle_2<String>>,
    __x4: Ptr<Handle_2<String>>,
    __x5: Ptr<Handle_2<String>>,
    __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
) {
    __sort4_x1_string(__x1, __x2, __x3, __x4, __comp);
    if __comp(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_builtin_density_slot(
    __x1: Ptr<BuiltinDensitySlot>,
    __x2: Ptr<BuiltinDensitySlot>,
    __x3: Ptr<BuiltinDensitySlot>,
    __x4: Ptr<BuiltinDensitySlot>,
    __x5: Ptr<BuiltinDensitySlot>,
    __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
) {
    __sort4_x1_builtin_density_slot(__x1, __x2, __x3, __x4, __comp);
    if __comp(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_wasm_code(
    __x1: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __x2: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __x3: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __x4: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __x5: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
) {
    __sort4_x1_wasm_code(__x1, __x2, __x3, __x4, __comp);
    if __comp(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_u32_u32(
    __x1: Ptr<u32>,
    __x2: Ptr<u32>,
    __x3: Ptr<u32>,
    __x4: Ptr<u32>,
    __x5: Ptr<u32>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) {
    __sort4_x1_u32_u32(__x1, __x2, __x3, __x4, __comp);
    if __comp(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_f64(
    __x1: Ptr<f64>,
    __x2: Ptr<f64>,
    __x3: Ptr<f64>,
    __x4: Ptr<f64>,
    __x5: Ptr<f64>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort4_x1_f64(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(rt::f64_to_u16(*__x5), rt::f64_to_u16(*__x4)) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(rt::f64_to_u16(*__x4), rt::f64_to_u16(*__x3)) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(rt::f64_to_u16(*__x3), rt::f64_to_u16(*__x2)) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(rt::f64_to_u16(*__x2), rt::f64_to_u16(*__x1)) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_f32(
    __x1: Ptr<f32>,
    __x2: Ptr<f32>,
    __x3: Ptr<f32>,
    __x4: Ptr<f32>,
    __x5: Ptr<f32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort4_x1_f32(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(rt::f32_to_u16(*__x5), rt::f32_to_u16(*__x4)) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(rt::f32_to_u16(*__x4), rt::f32_to_u16(*__x3)) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(rt::f32_to_u16(*__x3), rt::f32_to_u16(*__x2)) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(rt::f32_to_u16(*__x2), rt::f32_to_u16(*__x1)) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_i32_fn(
    __x1: Ptr<i32>,
    __x2: Ptr<i32>,
    __x3: Ptr<i32>,
    __x4: Ptr<i32>,
    __x5: Ptr<i32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort4_x1_i32_fn(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(*__x5 as u16, *__x4 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(*__x4 as u16, *__x3 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(*__x3 as u16, *__x2 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(*__x2 as u16, *__x1 as u16) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_isize(
    __x1: Ptr<isize>,
    __x2: Ptr<isize>,
    __x3: Ptr<isize>,
    __x4: Ptr<isize>,
    __x5: Ptr<isize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort4_x1_isize(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(*__x5 as u16, *__x4 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(*__x4 as u16, *__x3 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(*__x3 as u16, *__x2 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(*__x2 as u16, *__x1 as u16) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_i16(
    __x1: Ptr<i16>,
    __x2: Ptr<i16>,
    __x3: Ptr<i16>,
    __x4: Ptr<i16>,
    __x5: Ptr<i16>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort4_x1_i16(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(*__x5 as u16, *__x4 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(*__x4 as u16, *__x3 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(*__x3 as u16, *__x2 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(*__x2 as u16, *__x1 as u16) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_i8(
    __x1: Ptr<i8>,
    __x2: Ptr<i8>,
    __x3: Ptr<i8>,
    __x4: Ptr<i8>,
    __x5: Ptr<i8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort4_x1_i8(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(*__x5 as u16, *__x4 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(*__x4 as u16, *__x3 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(*__x3 as u16, *__x2 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(*__x2 as u16, *__x1 as u16) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_u8(
    __x1: Ptr<u8>,
    __x2: Ptr<u8>,
    __x3: Ptr<u8>,
    __x4: Ptr<u8>,
    __x5: Ptr<u8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort4_x1_u8(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(*__x5 as u16, *__x4 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(*__x4 as u16, *__x3 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(*__x3 as u16, *__x2 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(*__x2 as u16, *__x1 as u16) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_u32_fn(
    __x1: Ptr<u32>,
    __x2: Ptr<u32>,
    __x3: Ptr<u32>,
    __x4: Ptr<u32>,
    __x5: Ptr<u32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort4_x1_u32_fn(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(*__x5 as u16, *__x4 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(*__x4 as u16, *__x3 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(*__x3 as u16, *__x2 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(*__x2 as u16, *__x1 as u16) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_usize_ptr(
    __x1: Ptr<usize>,
    __x2: Ptr<usize>,
    __x3: Ptr<usize>,
    __x4: Ptr<usize>,
    __x5: Ptr<usize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    __sort4_x1_usize_ptr(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(*__x5 as u16, *__x4 as u16) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(*__x4 as u16, *__x3 as u16) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(*__x3 as u16, *__x2 as u16) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(*__x2 as u16, *__x1 as u16) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_capture(
    __x1: Ptr<Ptr<Capture>>,
    __x2: Ptr<Ptr<Capture>>,
    __x3: Ptr<Ptr<Capture>>,
    __x4: Ptr<Ptr<Capture>>,
    __x5: Ptr<Ptr<Capture>>,
    __comp: Ptr<CaptureIndexLess>,
) {
    __sort4_x1_capture(__x1, __x2, __x3, __x4, __comp);
    if __comp.call(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp.call(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp.call(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp.call(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_top_level_live_range(
    __x1: Ptr<Ptr<TopLevelLiveRange>>,
    __x2: Ptr<Ptr<TopLevelLiveRange>>,
    __x3: Ptr<Ptr<TopLevelLiveRange>>,
    __x4: Ptr<Ptr<TopLevelLiveRange>>,
    __x5: Ptr<Ptr<TopLevelLiveRange>>,
    __comp: Ptr<LiveRangeOrdering>,
) {
    __sort4_x1_top_level_live_range(__x1, __x2, __x3, __x4, __comp);
    if __comp.call((*__x5).cast(), (*__x4).cast()) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp.call((*__x4).cast(), (*__x3).cast()) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp.call((*__x3).cast(), (*__x2).cast()) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp.call((*__x2).cast(), (*__x1).cast()) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_x1_variable(
    __x1: Ptr<Variable>,
    __x2: Ptr<Variable>,
    __x3: Ptr<Variable>,
    __x4: Ptr<Variable>,
    __x5: Ptr<Variable>,
    __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>,
) {
    __sort4_x1_variable(__x1, __x2, __x3, __x4, __comp);
    if __comp.call(__x5, __x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp.call(__x4, __x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp.call(__x3, __x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp.call(__x2, __x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_fast_iterate_array_entry(
    __first: Ptr<FastIterateArrayEntry>,
    __last: Ptr<FastIterateArrayEntry>,
    __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp(t, *p)
                }) {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_case_info(
    __first: __wrap_iter<Ptr<CaseInfo>>,
    __last: __wrap_iter<Ptr<CaseInfo>>,
    __comp: Ptr<CasesSortedByValueClosure>,
) {
    if eq_wrap_iter(__first, __last) {
        return;
    }
    let i = __first;
    i.inc();
    while !eq_wrap_iter(i, __last) {
        let mut j = i;
        j.dec();
        if __comp.call(*i.deref(), *j.deref()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_2(i);
            let k = j;
            j = i;
            loop {
                *j.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(k);
                j = k;
                if !(!eq_wrap_iter(j, __first) && __comp.call(t, *(*k.dec()).deref())) {
                    break;
                }
            }
            *j.deref().m() = t;
        }
        i.inc();
    }
}

pub unsafe fn __insertion_sort_i32_i32_ptr(
    __first: Ptr<i32>,
    __last: Ptr<i32>,
    __comp: impl Fn(usize, usize) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(*i as usize, *j as usize) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && __comp(t as usize, *{
                        k = k.sub(1);
                        k
                    } as usize))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_switch_op_case(
    __first: Ptr<SwitchOpCase>,
    __last: Ptr<SwitchOpCase>,
    __comp: Ptr<ReduceInputGraphBranchClosure>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && __comp.call(t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_usize_pair_usize(
    __first: Ptr<pair<usize, u32>>,
    __last: Ptr<pair<usize, u32>>,
    __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(*i, *j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first
                    && __comp(t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_void(
    __first: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __last: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __comp: Ptr<GetNodeBoundsClosure>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call(*i, *j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp.call(t, *p)
                }) {
                    break;
                }
            }
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_usize_pair_usize_2(
    __first: Ptr<pair<usize, Ptr<NormalPage>>>,
    __last: Ptr<pair<usize, Ptr<NormalPage>>>,
    __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(*i, *j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp(t, *p)
                }) {
                    break;
                }
            }
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_atomic_slot(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) {
    if __first.eq(__last.base) {
        return;
    }
    let mut i = __first;
    i.inc::<{ SLOT_DATA_SIZE_U32 }>();
    while i.ne(__last.base) {
        let mut j = i;
        j.dec::<{ SLOT_DATA_SIZE_U32 }>();
        if __comp(i.deref().to_u32(), j.deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_4(i).to_u32();
            let mut k = j;
            j = i;
            loop {
                Ptr::to(&mut j.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(k));
                j = k;
                if !(j.ne(__first.base) && __comp(t, (*k.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32())) {
                    break;
                }
            }
            Ptr::to(&mut j.deref()).assign_u32(t);
        }
        i.inc::<{ SLOT_DATA_SIZE_U32 }>();
    }
}

pub unsafe fn __insertion_sort_string(
    __first: Ptr<Handle_2<String>>,
    __last: Ptr<Handle_2<String>>,
    __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && __comp(t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_builtin_density_slot(
    __first: Ptr<BuiltinDensitySlot>,
    __last: Ptr<BuiltinDensitySlot>,
    __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp(t, *p)
                }) {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_wasm_export(
    __first: __wrap_iter<Ptr<WasmExport>>,
    __last: __wrap_iter<Ptr<WasmExport>>,
    __comp: Ptr<DecodeExportSectionClosure>,
) {
    if eq_wrap_iter(__first, __last) {
        return;
    }
    let i = __first;
    i.inc();
    while !eq_wrap_iter(i, __last) {
        let mut j = i;
        j.dec();
        if __comp.call(*i.deref(), *j.deref()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_2(i);
            let k = j;
            j = i;
            loop {
                *j.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(k);
                j = k;
                if !(!eq_wrap_iter(j, __first) && {
                    let p = (*k.dec()).deref();
                    __comp.call(t, *p)
                }) {
                    break;
                }
            }
            *j.deref().m() = t;
        }
        i.inc();
    }
}

pub unsafe fn __insertion_sort_wasm_code(
    __first: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __last: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(*i, *j) {
            rt::scoped!(unique_ptr<WasmCode, default_delete<WasmCode>>, t = unique_ptr::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move::<(), (), ()>(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp(t, *p)
                }) {
                    break;
                }
            }
            j.assign_move::<(), (), ()>(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_u32_u32(__first: Ptr<u32>, __last: Ptr<u32>, __comp: impl Fn(u32, u32) -> bool + Copy) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && __comp(t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_break_location(
    __first: Ptr<BreakLocation>,
    __last: Ptr<BreakLocation>,
    __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(i.raw(), j.raw()) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(
                        t.p().raw(),
                        ({
                            k = k.sub(1);
                            k
                        })
                        .raw(),
                    ))
                {
                    break;
                }
            }
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_f64(
    __first: Ptr<f64>,
    __last: Ptr<f64>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(rt::f64_to_u16(*i), rt::f64_to_u16(*j)) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(
                        rt::f64_to_u16(t),
                        rt::f64_to_u16(*{
                            k = k.sub(1);
                            k
                        }),
                    ))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_f32(
    __first: Ptr<f32>,
    __last: Ptr<f32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(rt::f32_to_u16(*i), rt::f32_to_u16(*j)) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(
                        rt::f32_to_u16(t),
                        rt::f32_to_u16(*{
                            k = k.sub(1);
                            k
                        }),
                    ))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_i32_fn(
    __first: Ptr<i32>,
    __last: Ptr<i32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_isize(
    __first: Ptr<isize>,
    __last: Ptr<isize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_i16(
    __first: Ptr<i16>,
    __last: Ptr<i16>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_i8(__first: Ptr<i8>, __last: Ptr<i8>, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_u8(__first: Ptr<u8>, __last: Ptr<u8>, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_u32_fn(
    __first: Ptr<u32>,
    __last: Ptr<u32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_usize_ptr(
    __first: Ptr<usize>,
    __last: Ptr<usize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_usize_pair_void(
    __first: Ptr<pair<usize, usize>>,
    __last: Ptr<pair<usize, usize>>,
    __comp: Ptr<LessVoid>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call(*i, *j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp.call(t, *p)
                }) {
                    break;
                }
            }
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_string_2(__first: Ptr<string>, __last: Ptr<string>, __comp: Ptr<LessVoid>) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call_string_2(i, j) {
            rt::scoped!(string, t = string::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a = k;
                    __comp.call_string_2(t.p(), a)
                }) {
                    break;
                }
            }
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_shared_function_info_and_count(
    __first: Ptr<SharedFunctionInfoAndCount>,
    __last: Ptr<SharedFunctionInfoAndCount>,
    __comp: Ptr<LessVoid>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call_shared_function_info_and_count(i, j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a = k;
                    __comp.call_shared_function_info_and_count(t.p(), a)
                }) {
                    break;
                }
            }
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_capture(
    __first: Ptr<Ptr<Capture>>,
    __last: Ptr<Ptr<Capture>>,
    __comp: Ptr<CaptureIndexLess>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    let t_2 = t;
                    k = k.sub(1);
                    let a = *k;
                    __comp.call(t_2, a)
                }) {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_top_level_live_range(
    __first: Ptr<Ptr<TopLevelLiveRange>>,
    __last: Ptr<Ptr<TopLevelLiveRange>>,
    __comp: Ptr<LiveRangeOrdering>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call((*i).cast(), (*j).cast()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    let t_2 = t.cast::<LiveRange>();
                    k = k.sub(1);
                    let a = (*k).cast::<LiveRange>();
                    __comp.call(t_2, a)
                }) {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_variable(
    __first: Ptr<Variable>,
    __last: Ptr<Variable>,
    __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call(i, j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a = k;
                    __comp.call(t.p(), a)
                }) {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_used_node(
    __first: Ptr<UsedNode>,
    __last: Ptr<UsedNode>,
    __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call(i, j) {
            let mut t = *IterOpsRangeAlgPolicy::ITER_MOVE.call(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(k);
                j = k;
                if !(j != __first
                    && __comp.call(t.p(), {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_loop_info(
    __first: Ptr<LoopInfo>,
    __last: Ptr<LoopInfo>,
    __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call(i, j) {
            rt::local!(t = LoopInfo::construct_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(k));
                j = k;
                if !(j != __first
                    && __comp.call(t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            j.assign_move(t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_i32_i32_greater(__first: Ptr<i32>, __last: Ptr<i32>, __comp: Ptr<greater<i32>>) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call(*i, *j) {
            let t = *IterOpsRangeAlgPolicy::ITER_MOVE.call(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp.call(t, *p)
                }) {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded_fast_iterate_array_entry(
    __first: Ptr<FastIterateArrayEntry>,
    __last: Ptr<FastIterateArrayEntry>,
    __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                let p = k;
                if !__comp(t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_i32_i32_ptr(
    __first: Ptr<i32>,
    __last: Ptr<i32>,
    __comp: impl Fn(usize, usize) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(*i as usize, *j as usize) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !__comp(t as usize, *{
                    k = k.sub(1);
                    k
                } as usize)
                {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_usize_pair_usize(
    __first: Ptr<pair<usize, u32>>,
    __last: Ptr<pair<usize, u32>>,
    __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(*i, *j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !__comp(t, *{
                    k = k.sub(1);
                    k
                }) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_void(
    __first: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __last: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __comp: Ptr<GetNodeBoundsClosure>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp.call(*i, *j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                let p = k;
                if !__comp.call(t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_usize_pair_usize_2(
    __first: Ptr<pair<usize, Ptr<NormalPage>>>,
    __last: Ptr<pair<usize, Ptr<NormalPage>>>,
    __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(*i, *j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                let p = k;
                if !__comp(t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_atomic_slot(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) {
    if __first.eq(__last.base) {
        return;
    }
    let leftmost = __first.sub_u32::<{ SLOT_DATA_SIZE_U32 }>(1);
    let mut i = __first.add(1);
    while i.ne(__last.base) {
        let mut j = i.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1);
        if __comp(i.deref().to_u32(), j.deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_4(i).to_u32();
            let mut k = j;
            j = i;
            loop {
                Ptr::to(&mut j.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(k));
                j = k;
                rt::check!(k.ne(leftmost.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !__comp(t, (*k.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32()) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            Ptr::to(&mut j.deref()).assign_u32(t);
        }
        i.inc::<{ SLOT_DATA_SIZE_U32 }>();
    }
}

pub unsafe fn __insertion_sort_unguarded_string(
    __first: Ptr<Handle_2<String>>,
    __last: Ptr<Handle_2<String>>,
    __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !__comp(t, *{
                    k = k.sub(1);
                    k
                }) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_builtin_density_slot(
    __first: Ptr<BuiltinDensitySlot>,
    __last: Ptr<BuiltinDensitySlot>,
    __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                let p = k;
                if !__comp(t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_wasm_code(
    __first: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __last: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(*i, *j) {
            rt::scoped!(unique_ptr<WasmCode, default_delete<WasmCode>>, t = unique_ptr::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move::<(), (), ()>(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                let p = k;
                if !__comp(t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move::<(), (), ()>(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_u32_u32(
    __first: Ptr<u32>,
    __last: Ptr<u32>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !__comp(t, *{
                    k = k.sub(1);
                    k
                }) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_break_location(
    __first: Ptr<BreakLocation>,
    __last: Ptr<BreakLocation>,
    __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(i.raw(), j.raw()) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(
                    t.p().raw(),
                    ({
                        k = k.sub(1);
                        k
                    })
                    .raw(),
                ) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_f64(
    __first: Ptr<f64>,
    __last: Ptr<f64>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(rt::f64_to_u16(*i), rt::f64_to_u16(*j)) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(
                    rt::f64_to_u16(t),
                    rt::f64_to_u16(*{
                        k = k.sub(1);
                        k
                    }),
                ) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_f32(
    __first: Ptr<f32>,
    __last: Ptr<f32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(rt::f32_to_u16(*i), rt::f32_to_u16(*j)) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(
                    rt::f32_to_u16(t),
                    rt::f32_to_u16(*{
                        k = k.sub(1);
                        k
                    }),
                ) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_i32_fn(
    __first: Ptr<i32>,
    __last: Ptr<i32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(t as u16, *{
                    k = k.sub(1);
                    k
                } as u16)
                {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_isize(
    __first: Ptr<isize>,
    __last: Ptr<isize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(t as u16, *{
                    k = k.sub(1);
                    k
                } as u16)
                {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_i16(
    __first: Ptr<i16>,
    __last: Ptr<i16>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(t as u16, *{
                    k = k.sub(1);
                    k
                } as u16)
                {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_i8(
    __first: Ptr<i8>,
    __last: Ptr<i8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(t as u16, *{
                    k = k.sub(1);
                    k
                } as u16)
                {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_u8(
    __first: Ptr<u8>,
    __last: Ptr<u8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(t as u16, *{
                    k = k.sub(1);
                    k
                } as u16)
                {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_u32_fn(
    __first: Ptr<u32>,
    __last: Ptr<u32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(t as u16, *{
                    k = k.sub(1);
                    k
                } as u16)
                {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_usize_ptr(
    __first: Ptr<usize>,
    __last: Ptr<usize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(t as u16, *{
                    k = k.sub(1);
                    k
                } as u16)
                {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_usize_pair_void(
    __first: Ptr<pair<usize, usize>>,
    __last: Ptr<pair<usize, usize>>,
    __comp: Ptr<LessVoid>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp.call(*i, *j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                let p = k;
                if !__comp.call(t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_string_2(__first: Ptr<string>, __last: Ptr<string>, __comp: Ptr<LessVoid>) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp.call_string_2(i, j) {
            rt::scoped!(string, t = string::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                let a = k;
                if !__comp.call_string_2(t.p(), a) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_shared_function_info_and_count(
    __first: Ptr<SharedFunctionInfoAndCount>,
    __last: Ptr<SharedFunctionInfoAndCount>,
    __comp: Ptr<LessVoid>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp.call_shared_function_info_and_count(i, j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                let a = k;
                if !__comp.call_shared_function_info_and_count(t.p(), a) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_capture(
    __first: Ptr<Ptr<Capture>>,
    __last: Ptr<Ptr<Capture>>,
    __comp: Ptr<CaptureIndexLess>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp.call(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                let t_2 = t;
                k = k.sub(1);
                let a = *k;
                if !__comp.call(t_2, a) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_top_level_live_range(
    __first: Ptr<Ptr<TopLevelLiveRange>>,
    __last: Ptr<Ptr<TopLevelLiveRange>>,
    __comp: Ptr<LiveRangeOrdering>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp.call((*i).cast(), (*j).cast()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                let t_2 = t.cast::<LiveRange>();
                k = k.sub(1);
                let a = (*k).cast::<LiveRange>();
                if !__comp.call(t_2, a) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_variable(
    __first: Ptr<Variable>,
    __last: Ptr<Variable>,
    __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp.call(i, j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                let a = k;
                if !__comp.call(t.p(), a) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_used_node(
    __first: Ptr<UsedNode>,
    __last: Ptr<UsedNode>,
    __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp.call(i, j) {
            let mut t = *IterOpsRangeAlgPolicy::ITER_MOVE.call(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !__comp.call(t.p(), {
                    k = k.sub(1);
                    k
                }) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_loop_info(
    __first: Ptr<LoopInfo>,
    __last: Ptr<LoopInfo>,
    __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp.call(i, j) {
            rt::local!(t = LoopInfo::construct_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !__comp.call(t, {
                    k = k.sub(1);
                    k
                }) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move(t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_i32_i32_greater(
    __first: Ptr<i32>,
    __last: Ptr<i32>,
    __comp: Ptr<greater<i32>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp.call(*i, *j) {
            let t = *IterOpsRangeAlgPolicy::ITER_MOVE.call(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                let p = k;
                if !__comp.call(t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete_fast_iterate_array_entry(
    __first: Ptr<FastIterateArrayEntry>,
    mut __last: Ptr<FastIterateArrayEntry>,
    __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(*__last, *__first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_fast_iterate_array_entry(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_fast_iterate_array_entry(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_fast_iterate_array_entry(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_fast_iterate_array_entry(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp(t, *p)
                }) {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_i32_i32_ptr(
    __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: impl Fn(usize, usize) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(*__last as usize, *__first as usize) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_i32_i32(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_i32_i32(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_i32_i32(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_i32_i32(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(*i as usize, *j as usize) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && __comp(t as usize, *{
                        k = k.sub(1);
                        k
                    } as usize))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_usize_pair_usize(
    __first: Ptr<pair<usize, u32>>,
    mut __last: Ptr<pair<usize, u32>>,
    __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(*__last, *__first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_usize_pair(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_usize_pair(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_usize_pair(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_usize_pair(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(*i, *j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first
                    && __comp(t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            j.assign_move(t.p());
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_void(
    __first: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    mut __last: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __comp: Ptr<GetNodeBoundsClosure>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p = __last;
            if __comp.call(*p, *__first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_void(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_void(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_void(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_void(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp.call(*i, *j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp.call(t, *p)
                }) {
                    break;
                }
            }
            j.assign_move(t.p());
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_usize_pair_usize_2(
    __first: Ptr<pair<usize, Ptr<NormalPage>>>,
    mut __last: Ptr<pair<usize, Ptr<NormalPage>>>,
    __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(*__last, *__first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_usize_pair_2(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_usize_pair_2(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_usize_pair_2(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_usize_pair_2(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(*i, *j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp(t, *p)
                }) {
                    break;
                }
            }
            j.assign_move(t.p());
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_atomic_slot(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) -> bool {
    match slots_atomic::sub(__last, __first) {
        0 | 1 => return true,
        2 => {
            if __comp((*__last.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32(), __first.deref().to_u32()) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_atomic_slot(__first, __first.add(1), *__last.dec::<{ SLOT_DATA_SIZE_U32 }>(), __comp);
            return true;
        }
        4 => {
            __sort4_x1_atomic_slot(
                __first,
                __first.add(1),
                __first.add(2),
                *__last.dec::<{ SLOT_DATA_SIZE_U32 }>(),
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_atomic_slot(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                *__last.dec::<{ SLOT_DATA_SIZE_U32 }>(),
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_atomic_slot(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i.ne(__last.base) {
        if __comp(i.deref().to_u32(), j.deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_4(i).to_u32();
            let mut k = j;
            j = i;
            loop {
                Ptr::to(&mut j.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(k));
                j = k;
                if !(j.ne(__first.base) && __comp(t, (*k.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32())) {
                    break;
                }
            }
            Ptr::to(&mut j.deref()).assign_u32(t);
            count = count.wrapping_add(1);
            if count == limit {
                return (*i.inc::<{ SLOT_DATA_SIZE_U32 }>()).eq(__last.base);
            }
        }
        j = i;
        i.inc::<{ SLOT_DATA_SIZE_U32 }>();
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_string(
    __first: Ptr<Handle_2<String>>,
    mut __last: Ptr<Handle_2<String>>,
    __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(*__last, *__first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_string(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_string(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_string(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_string(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && __comp(t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_builtin_density_slot(
    __first: Ptr<BuiltinDensitySlot>,
    mut __last: Ptr<BuiltinDensitySlot>,
    __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(*__last, *__first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_builtin_density_slot(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_builtin_density_slot(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_builtin_density_slot(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_builtin_density_slot(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp(t, *p)
                }) {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_wasm_code(
    __first: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    mut __last: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(*__last, *__first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_wasm_code(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_wasm_code(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_wasm_code(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_wasm_code(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(*i, *j) {
            rt::scoped!(unique_ptr<WasmCode, default_delete<WasmCode>>, t = unique_ptr::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move::<(), (), ()>(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp(t, *p)
                }) {
                    break;
                }
            }
            j.assign_move::<(), (), ()>(t.p());
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_u32_u32(
    __first: Ptr<u32>,
    mut __last: Ptr<u32>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(*__last, *__first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_u32_u32(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_u32_u32(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_u32_u32(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_u32_u32(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && __comp(t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_break_location(
    __first: Ptr<BreakLocation>,
    mut __last: Ptr<BreakLocation>,
    __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                ({
                    __last = __last.sub(1);
                    __last
                })
                .raw(),
                __first.raw(),
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_fn_ptr(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_fn_ptr(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_fn_ptr(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_fn_ptr(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(i.raw(), j.raw()) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(
                        t.p().raw(),
                        ({
                            k = k.sub(1);
                            k
                        })
                        .raw(),
                    ))
                {
                    break;
                }
            }
            j.assign_move(t.p());
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_f64(
    __first: Ptr<f64>,
    mut __last: Ptr<f64>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                rt::f64_to_u16(*{
                    __last = __last.sub(1);
                    __last
                }),
                rt::f64_to_u16(*__first),
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_f64(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_f64(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_f64(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_f64(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(rt::f64_to_u16(*i), rt::f64_to_u16(*j)) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(
                        rt::f64_to_u16(t),
                        rt::f64_to_u16(*{
                            k = k.sub(1);
                            k
                        }),
                    ))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_f32(
    __first: Ptr<f32>,
    mut __last: Ptr<f32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                rt::f32_to_u16(*{
                    __last = __last.sub(1);
                    __last
                }),
                rt::f32_to_u16(*__first),
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_f32(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_f32(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_f32(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_f32(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(rt::f32_to_u16(*i), rt::f32_to_u16(*j)) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(
                        rt::f32_to_u16(t),
                        rt::f32_to_u16(*{
                            k = k.sub(1);
                            k
                        }),
                    ))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_i32_fn(
    __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                *__first as u16,
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_i32_fn(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_i32_fn(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_i32_fn(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_i32_fn(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_isize(
    __first: Ptr<isize>,
    mut __last: Ptr<isize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                *__first as u16,
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_isize(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_isize(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_isize(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_isize(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_i16(
    __first: Ptr<i16>,
    mut __last: Ptr<i16>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                *__first as u16,
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_i16(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_i16(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_i16(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_i16(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_i8(
    __first: Ptr<i8>,
    mut __last: Ptr<i8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                *__first as u16,
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_i8(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_i8(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_i8(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_i8(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_u8(
    __first: Ptr<u8>,
    mut __last: Ptr<u8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                *__first as u16,
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_u8(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_u8(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_u8(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_u8(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_u32_fn(
    __first: Ptr<u32>,
    mut __last: Ptr<u32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                *__first as u16,
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_u32_fn(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_u32_fn(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_u32_fn(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_u32_fn(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_usize_ptr(
    __first: Ptr<usize>,
    mut __last: Ptr<usize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                *__first as u16,
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_usize_ptr(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_usize_ptr(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_usize_ptr(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_usize_ptr(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(*i as u16, *j as u16) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t as u16, *{
                        k = k.sub(1);
                        k
                    } as u16))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_usize_pair_void(
    __first: Ptr<pair<usize, usize>>,
    mut __last: Ptr<pair<usize, usize>>,
    __comp: Ptr<LessVoid>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p = __last;
            if __comp.call(*p, *__first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_2(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            algorithm::__sort4(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            algorithm::__sort5(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_2(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp.call(*i, *j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp.call(t, *p)
                }) {
                    break;
                }
            }
            j.assign_move(t.p());
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_string_2(
    __first: Ptr<string>,
    mut __last: Ptr<string>,
    __comp: Ptr<LessVoid>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let a = __last;
            if __comp.call_string_2(a, __first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_void_ptr(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_void_ptr(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_void_ptr(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_void_ptr(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp.call_string_2(i, j) {
            rt::scoped!(string, t = string::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a = k;
                    __comp.call_string_2(t.p(), a)
                }) {
                    break;
                }
            }
            j.assign_move(t.p());
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_shared_function_info_and_count(
    __first: Ptr<SharedFunctionInfoAndCount>,
    mut __last: Ptr<SharedFunctionInfoAndCount>,
    __comp: Ptr<LessVoid>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let a = __last;
            if __comp.call_shared_function_info_and_count(a, __first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_void_ptr(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_void_ptr(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_void_ptr(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_void_ptr(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp.call_shared_function_info_and_count(i, j) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a = k;
                    __comp.call_shared_function_info_and_count(t.p(), a)
                }) {
                    break;
                }
            }
            j.assign_move(t.p());
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_capture(
    __first: Ptr<Ptr<Capture>>,
    mut __last: Ptr<Ptr<Capture>>,
    __comp: Ptr<CaptureIndexLess>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let a = *__last;
            if __comp.call(a, *__first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_capture(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_capture(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_capture(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_capture(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp.call(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    let t_2 = t;
                    k = k.sub(1);
                    let a = *k;
                    __comp.call(t_2, a)
                }) {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_top_level_live_range(
    __first: Ptr<Ptr<TopLevelLiveRange>>,
    mut __last: Ptr<Ptr<TopLevelLiveRange>>,
    __comp: Ptr<LiveRangeOrdering>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let a = (*__last).cast::<LiveRange>();
            if __comp.call(a, (*__first).cast()) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_top_level_live_range(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_top_level_live_range(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_top_level_live_range(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_top_level_live_range(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp.call((*i).cast(), (*j).cast()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    let t_2 = t.cast::<LiveRange>();
                    k = k.sub(1);
                    let a = (*k).cast::<LiveRange>();
                    __comp.call(t_2, a)
                }) {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_variable(
    __first: Ptr<Variable>,
    mut __last: Ptr<Variable>,
    __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let a = __last;
            if __comp.call(a, __first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_variable(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_x1_variable(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_x1_variable(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_variable(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp.call(i, j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a = k;
                    __comp.call(t.p(), a)
                }) {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_used_node(
    __first: Ptr<UsedNode>,
    mut __last: Ptr<UsedNode>,
    __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if __comp.call(
                {
                    __last = __last.sub(1);
                    __last
                },
                __first,
            ) {
                IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_projected_pred(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_projected_pred(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_projected_pred(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_projected_pred(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp.call(i, j) {
            let mut t = *IterOpsRangeAlgPolicy::ITER_MOVE.call(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(k);
                j = k;
                if !(j != __first
                    && __comp.call(t.p(), {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_loop_info(
    __first: Ptr<LoopInfo>,
    mut __last: Ptr<LoopInfo>,
    __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if __comp.call(
                {
                    __last = __last.sub(1);
                    __last
                },
                __first,
            ) {
                IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_projected_pred(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_projected_pred(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_projected_pred(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_projected_pred(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp.call(i, j) {
            rt::local!(t = LoopInfo::construct_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(k));
                j = k;
                if !(j != __first
                    && __comp.call(t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            j.assign_move(t);
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_i32_i32_greater(
    __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: Ptr<greater<i32>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p = __last;
            if __comp.call(*p, *__first) {
                IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3::<Ptr<i32>, _>(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp.call(*i, *j) {
            let t = *IterOpsRangeAlgPolicy::ITER_MOVE.call(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    __comp.call(t, *p)
                }) {
                    break;
                }
            }
            *j.m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

#[inline]
pub unsafe fn __swap_bitmap_pos(
    __first: Ptr<i32>,
    __last: Ptr<i32>,
    __left_bitset: Ptr<usize>,
    __right_bitset: Ptr<usize>,
) {
    // Swap one pair on each iteration as long as both bitsets have at least one
    // element for swapping.
    while *__left_bitset != 0 && *__right_bitset != 0 {
        let tz_left = __countr_zero(*__left_bitset) as isize;
        *__left_bitset.m() = __libcpp_blsr(*__left_bitset);
        let tz_right = __countr_zero(*__right_bitset) as isize;
        *__right_bitset.m() = __libcpp_blsr(*__right_bitset);
        IterOpsRangeAlgPolicy::ITER_SWAP.call(__first.offset(tz_left), __last.offset(tz_right.wrapping_neg()));
    }
}

#[inline]
pub unsafe fn __populate_left_bitset(
    __first: Ptr<i32>,
    __comp: Ptr<greater<i32>>,
    __pivot: Ptr<i32>,
    __left_bitset: Ptr<usize>,
) {
    // Possible vectorization. With a proper "-march" flag, the following loop
    // will be compiled into a set of SIMD instructions.
    let mut iter = __first;
    let mut j: i32 = 0;
    while j < BLOCK_SIZE as i32 {
        let comp_result = !__comp.call(*iter, *__pivot);
        *__left_bitset.m() |= (comp_result as usize).wrapping_shl(j as u32);
        j += 1;
        iter = iter.add(1);
    }
}

#[inline]
pub unsafe fn __populate_right_bitset(
    __lm1: Ptr<i32>,
    __comp: Ptr<greater<i32>>,
    __pivot: Ptr<i32>,
    __right_bitset: Ptr<usize>,
) {
    // Possible vectorization. With a proper "-march" flag, the following loop
    // will be compiled into a set of SIMD instructions.
    let mut iter = __lm1;
    let mut j: i32 = 0;
    while j < BLOCK_SIZE as i32 {
        let comp_result = __comp.call(*iter, *__pivot);
        *__right_bitset.m() |= (comp_result as usize).wrapping_shl(j as u32);
        j += 1;
        iter = iter.sub(1);
    }
}

#[inline]
pub unsafe fn __bitset_partition_partial_blocks(
    __first: Ptr<Ptr<i32>>,
    __lm1: Ptr<Ptr<i32>>,
    __comp: Ptr<greater<i32>>,
    __pivot: Ptr<i32>,
    __left_bitset: Ptr<usize>,
    __right_bitset: Ptr<usize>,
) {
    let remaining_len: isize = rt::ptr_diff(*__lm1, *__first).wrapping_add(1);
    let l_size: isize;
    let r_size: isize;
    if *__left_bitset == 0 && *__right_bitset == 0 {
        l_size = remaining_len / 2;
        r_size = remaining_len.wrapping_sub(l_size);
    } else if *__left_bitset == 0 {
        // We know at least one side is a full block.
        l_size = remaining_len.wrapping_sub(BLOCK_SIZE as isize);
        r_size = BLOCK_SIZE as isize;
    } else {
        // if (__right_bitset == 0)
        l_size = BLOCK_SIZE as isize;
        r_size = remaining_len.wrapping_sub(BLOCK_SIZE as isize);
    }
    // Record the comparison outcomes for the elements currently on the left side.
    if *__left_bitset == 0 {
        let mut iter = *__first;
        let mut j: i32 = 0;
        while (j as isize) < l_size {
            let comp_result = !__comp.call(*iter, *__pivot);
            *__left_bitset.m() |= (comp_result as usize).wrapping_shl(j as u32);
            iter = iter.add(1);
            j = j.wrapping_add(1);
        }
    }
    // Record the comparison outcomes for the elements currently on the right
    // side.
    if *__right_bitset == 0 {
        let mut iter = *__lm1;
        let mut j: i32 = 0;
        while (j as isize) < r_size {
            let comp_result = __comp.call(*iter, *__pivot);
            *__right_bitset.m() |= (comp_result as usize).wrapping_shl(j as u32);
            iter = iter.sub(1);
            j = j.wrapping_add(1);
        }
    }
    __swap_bitmap_pos(*__first, *__lm1, __left_bitset, __right_bitset);
    *__first.m() = (*__first).offset(if *__left_bitset == 0 { l_size } else { 0 });
    *__lm1.m() = (*__lm1).offset((if *__right_bitset == 0 { r_size } else { 0isize }).wrapping_neg());
}

#[inline]
pub unsafe fn __swap_bitmap_pos_within(
    __first: Ptr<Ptr<i32>>,
    __lm1: Ptr<Ptr<i32>>,
    __left_bitset: Ptr<usize>,
    __right_bitset: Ptr<usize>,
) {
    if *__left_bitset != 0 {
        // Swap within the left side.  Need to find set positions in the reverse
        // order.
        while *__left_bitset != 0 {
            let tz_left = (BLOCK_SIZE as i32 - 1).wrapping_sub(__countl_zero(*__left_bitset)) as isize;
            *__left_bitset.m() &= 1usize.wrapping_shl(tz_left as u32).wrapping_sub(1);
            let it = (*__first).offset(tz_left);
            if it != *__lm1 {
                IterOpsRangeAlgPolicy::ITER_SWAP.call(it, *__lm1);
            }
            *__lm1.m() = (*__lm1).sub(1);
        }
        *__first.m() = (*__lm1).add(1);
    } else if *__right_bitset != 0 {
        // Swap within the right side.  Need to find set positions in the reverse
        // order.
        while *__right_bitset != 0 {
            let tz_right = (BLOCK_SIZE as i32 - 1).wrapping_sub(__countl_zero(*__right_bitset)) as isize;
            *__right_bitset.m() &= 1usize.wrapping_shl(tz_right as u32).wrapping_sub(1);
            let it = (*__lm1).offset(tz_right.wrapping_neg());
            if it != *__first {
                IterOpsRangeAlgPolicy::ITER_SWAP.call(it, *__first);
            }
            *__first.m() = (*__first).add(1);
        }
    }
}

/// Partition [__first, __last) using the comparator __comp.  *__first has the
/// chosen pivot.  Elements that are equivalent are kept to the left of the
/// pivot.  Returns the iterator for the pivot and a bool value which is true if
/// the provided range is already sorted, false otherwise.  We assume that the
/// length of the range is at least three elements.
///
/// __bitset_partition uses bitsets for storing outcomes of the comparisons
/// between the pivot and other elements.
pub unsafe fn __bitset_partition(
    mut __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: Ptr<greater<i32>>,
) -> pair<Ptr<i32>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__first);
    // Find the first element greater than the pivot.
    if __comp.call(pivot, *__last.sub(1)) {
        // Not guarded since we know the last element is greater than the pivot.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:512: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call(pivot, *__first)
        {}
    }
    // Find the last element less than or equal to the pivot.
    if __first < __last {
        // It will be always guarded because __introsort will do the median-of-three
        // before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:525: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot, *__last) {
                break;
            }
        }
    }
    // If the first element greater than the pivot is at or after the
    // last element less than or equal to the pivot, then we have covered the
    // entire range without swapping elements.  This implies the range is already
    // partitioned.
    let already_partitioned = __first >= __last;
    if !already_partitioned {
        IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __last);
        __first = __first.add(1);
    }
    // In [__first, __last) __last is not inclusive. From now on, it uses last
    // minus one to be inclusive on both sides.
    let mut lm1 = __last.sub(1);
    let mut left_bitset: usize = 0;
    let mut right_bitset: usize = 0;
    // Reminder: length = __lm1 - __first + 1.
    while rt::ptr_diff(lm1, __first) >= (2 * BLOCK_SIZE as i32 - 1) as isize {
        // Record the comparison outcomes for the elements currently on the left
        // side.
        if left_bitset == 0 {
            __populate_left_bitset(__first, __comp, pivot.p(), left_bitset.p());
        }
        // Record the comparison outcomes for the elements currently on the right
        // side.
        if right_bitset == 0 {
            __populate_right_bitset(lm1, __comp, pivot.p(), right_bitset.p());
        }
        // Swap the elements recorded to be the candidates for swapping in the
        // bitsets.
        __swap_bitmap_pos(__first, lm1, left_bitset.p(), right_bitset.p());
        // Only advance the iterator if all the elements that need to be moved to
        // other side were moved.
        __first = __first.offset(if left_bitset == 0 { BLOCK_SIZE as isize } else { 0 });
        lm1 = lm1.offset((if right_bitset == 0 { BLOCK_SIZE as isize } else { 0isize }).wrapping_neg());
    }
    // Now, we have a less-than a block worth of elements on at least one of the
    // sides.
    __bitset_partition_partial_blocks(__first.p(), lm1.p(), __comp, pivot.p(), left_bitset.p(), right_bitset.p());
    // At least one the bitsets would be empty.  For the non-empty one, we need to
    // properly partition the elements that appear within that bitset.
    __swap_bitmap_pos_within(__first.p(), lm1.p(), left_bitset.p(), right_bitset.p());
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<i32>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

/// Partition [__first, __last) using the comparator __comp.  *__first has the
/// chosen pivot.  Elements that are equivalent are kept to the right of the
/// pivot.  Returns the iterator for the pivot and a bool value which is true if
/// the provided range is already sorted, false otherwise.  We assume that the
/// length of the range is at least three elements.
pub unsafe fn __partition_with_equals_on_right_fast_iterate_array_entry(
    mut __first: Ptr<FastIterateArrayEntry>,
    mut __last: Ptr<FastIterateArrayEntry>,
    __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
) -> pair<Ptr<FastIterateArrayEntry>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                __comp(*__last, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<FastIterateArrayEntry>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_f64(
    mut __first: Ptr<f64>,
    mut __last: Ptr<f64>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> pair<Ptr<f64>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !rt::known(*__comp)(rt::f64_to_u16(*__first), rt::f64_to_u16(pivot)) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                rt::f64_to_u16(*{
                    __last = __last.sub(1);
                    __last
                }),
                rt::f64_to_u16(pivot),
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(rt::f64_to_u16(*__last), rt::f64_to_u16(pivot)) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !rt::known(*__comp)(rt::f64_to_u16(*__first), rt::f64_to_u16(pivot)) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(rt::f64_to_u16(*__last), rt::f64_to_u16(pivot)) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<f64>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_f32(
    mut __first: Ptr<f32>,
    mut __last: Ptr<f32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> pair<Ptr<f32>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !rt::known(*__comp)(rt::f32_to_u16(*__first), rt::f32_to_u16(pivot)) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                rt::f32_to_u16(*{
                    __last = __last.sub(1);
                    __last
                }),
                rt::f32_to_u16(pivot),
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(rt::f32_to_u16(*__last), rt::f32_to_u16(pivot)) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !rt::known(*__comp)(rt::f32_to_u16(*__first), rt::f32_to_u16(pivot)) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(rt::f32_to_u16(*__last), rt::f32_to_u16(pivot)) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<f32>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_i32_i32(
    mut __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: impl Fn(usize, usize) -> bool + Copy,
) -> pair<Ptr<i32>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(*__first as usize, pivot as usize) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !__comp(
                *{
                    __last = __last.sub(1);
                    __last
                } as usize,
                pivot as usize,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last as usize, pivot as usize) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp(*__first as usize, pivot as usize) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last as usize, pivot as usize) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<i32>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_i32_fn(
    mut __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> pair<Ptr<i32>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !rt::known(*__comp)(*__first as u16, pivot as u16) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                pivot as u16,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !rt::known(*__comp)(*__first as u16, pivot as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<i32>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_isize(
    mut __first: Ptr<isize>,
    mut __last: Ptr<isize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> pair<Ptr<isize>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !rt::known(*__comp)(*__first as u16, pivot as u16) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                pivot as u16,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !rt::known(*__comp)(*__first as u16, pivot as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<isize>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_i16(
    mut __first: Ptr<i16>,
    mut __last: Ptr<i16>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> pair<Ptr<i16>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !rt::known(*__comp)(*__first as u16, pivot as u16) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                pivot as u16,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !rt::known(*__comp)(*__first as u16, pivot as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<i16>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_i8(
    mut __first: Ptr<i8>,
    mut __last: Ptr<i8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> pair<Ptr<i8>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !rt::known(*__comp)(*__first as u16, pivot as u16) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                pivot as u16,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !rt::known(*__comp)(*__first as u16, pivot as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<i8>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_void(
    mut __first: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    mut __last: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __comp: Ptr<GetNodeBoundsClosure>,
) -> pair<Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp.call(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let p = __last;
                __comp.call(*p, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp.call(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    make_pair::<Ptr<Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_usize_pair_usize(
    mut __first: Ptr<pair<usize, u32>>,
    mut __last: Ptr<pair<usize, u32>>,
    __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
) -> pair<Ptr<pair<usize, u32>>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !__comp(
                *{
                    __last = __last.sub(1);
                    __last
                },
                pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    make_pair::<Ptr<Ptr<pair<usize, u32>>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_usize_pair_void(
    mut __first: Ptr<pair<usize, usize>>,
    mut __last: Ptr<pair<usize, usize>>,
    __comp: Ptr<LessVoid>,
) -> pair<Ptr<pair<usize, usize>>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp.call(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let p = __last;
                __comp.call(*p, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp.call(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    make_pair::<Ptr<Ptr<pair<usize, usize>>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_usize_pair_usize_2(
    mut __first: Ptr<pair<usize, Ptr<NormalPage>>>,
    mut __last: Ptr<pair<usize, Ptr<NormalPage>>>,
    __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
) -> pair<Ptr<pair<usize, Ptr<NormalPage>>>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                __comp(*__last, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    make_pair::<Ptr<Ptr<pair<usize, Ptr<NormalPage>>>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_string_2(
    mut __first: Ptr<string>,
    mut __last: Ptr<string>,
    __comp: Ptr<LessVoid>,
) -> pair<Ptr<string>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(string, pivot = string::new_move(IterOpsClassicAlgPolicy::__iter_move(__first)));
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp.call_string_2(__first, pivot.p()) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let a = __last;
                __comp.call_string_2(a, pivot.p())
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call_string_2(__last, pivot.p()) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp.call_string_2(__first, pivot.p()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call_string_2(__last, pivot.p()) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    make_pair::<Ptr<Ptr<string>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_wasm_code(
    mut __first: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    mut __last: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
) -> PairWasmCodePtr {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(unique_ptr<WasmCode, default_delete<WasmCode>>, pivot = unique_ptr::new_move(IterOpsClassicAlgPolicy::__iter_move(__first)));
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                __comp(*__last, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move::<(), (), ()>(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move::<(), (), ()>(pivot.p());
    make_pair::<Ptr<Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>>, Ptr<bool>, _, _, _, _>(
        pivot_pos,
        already_partitioned,
    )
}

pub unsafe fn __partition_with_equals_on_right_u8(
    mut __first: Ptr<u8>,
    mut __last: Ptr<u8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> pair<Ptr<u8>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !rt::known(*__comp)(*__first as u16, pivot as u16) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                pivot as u16,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !rt::known(*__comp)(*__first as u16, pivot as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<u8>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_u32_u32(
    mut __first: Ptr<u32>,
    mut __last: Ptr<u32>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) -> pair<Ptr<u32>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !__comp(
                *{
                    __last = __last.sub(1);
                    __last
                },
                pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<u32>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_u32_fn(
    mut __first: Ptr<u32>,
    mut __last: Ptr<u32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> pair<Ptr<u32>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !rt::known(*__comp)(*__first as u16, pivot as u16) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                pivot as u16,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !rt::known(*__comp)(*__first as u16, pivot as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<u32>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_usize_ptr(
    mut __first: Ptr<usize>,
    mut __last: Ptr<usize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> pair<Ptr<usize>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !rt::known(*__comp)(*__first as u16, pivot as u16) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                } as u16,
                pivot as u16,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !rt::known(*__comp)(*__first as u16, pivot as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last as u16, pivot as u16) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<usize>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_shared_function_info_and_count(
    mut __first: Ptr<SharedFunctionInfoAndCount>,
    mut __last: Ptr<SharedFunctionInfoAndCount>,
    __comp: Ptr<LessVoid>,
) -> pair<Ptr<SharedFunctionInfoAndCount>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp.call_shared_function_info_and_count(__first, pivot.p()) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let a = __last;
                __comp.call_shared_function_info_and_count(a, pivot.p())
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call_shared_function_info_and_count(__last, pivot.p()) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp.call_shared_function_info_and_count(__first, pivot.p()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call_shared_function_info_and_count(__last, pivot.p()) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    make_pair::<Ptr<Ptr<SharedFunctionInfoAndCount>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_atomic_slot(
    mut __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) -> pair<AtomicSlot, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_4(__first).to_u32();
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first.inc::<{ SLOT_DATA_SIZE_U32 }>();
        rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(__first.deref().to_u32(), pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin.eq(__first.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1).base) {
        while __first.lt(__last.base) && !__comp((*__last.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32(), pivot) {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<{ SLOT_DATA_SIZE_U32 }>();
            if __comp(__last.deref().to_u32(), pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first.ge(__last.base);
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first.lt(__last.base) {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first.inc::<{ SLOT_DATA_SIZE_U32 }>();
            rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp(__first.deref().to_u32(), pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<{ SLOT_DATA_SIZE_U32 }>();
            if __comp(__last.deref().to_u32(), pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1);
    if begin.ne(pivot_pos.base) {
        Ptr::to(&mut begin.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(pivot_pos));
    }
    Ptr::to(&mut pivot_pos.deref()).assign_u32(pivot);
    make_pair::<Ptr<AtomicSlot>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_break_location(
    mut __first: Ptr<BreakLocation>,
    mut __last: Ptr<BreakLocation>,
    __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>,
) -> pair<Ptr<BreakLocation>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !rt::known(*__comp)(__first.raw(), pivot.p().raw()) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                ({
                    __last = __last.sub(1);
                    __last
                })
                .raw(),
                pivot.p().raw(),
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(__last.raw(), pivot.p().raw()) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !rt::known(*__comp)(__first.raw(), pivot.p().raw()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(__last.raw(), pivot.p().raw()) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    make_pair::<Ptr<Ptr<BreakLocation>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_builtin_density_slot(
    mut __first: Ptr<BuiltinDensitySlot>,
    mut __last: Ptr<BuiltinDensitySlot>,
    __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
) -> pair<Ptr<BuiltinDensitySlot>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                __comp(*__last, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<BuiltinDensitySlot>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_string(
    mut __first: Ptr<Handle_2<String>>,
    mut __last: Ptr<Handle_2<String>>,
    __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
) -> pair<Ptr<Handle_2<String>>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !__comp(
                *{
                    __last = __last.sub(1);
                    __last
                },
                pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<Handle_2<String>>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_top_level_live_range(
    mut __first: Ptr<Ptr<TopLevelLiveRange>>,
    mut __last: Ptr<Ptr<TopLevelLiveRange>>,
    __comp: Ptr<LiveRangeOrdering>,
) -> pair<Ptr<Ptr<TopLevelLiveRange>>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp.call((*__first).cast(), pivot.cast()) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let a = (*__last).cast::<LiveRange>();
                __comp.call(a, pivot.cast())
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call((*__last).cast(), pivot.cast()) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp.call((*__first).cast(), pivot.cast()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call((*__last).cast(), pivot.cast()) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<Ptr<TopLevelLiveRange>>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_variable(
    mut __first: Ptr<Variable>,
    mut __last: Ptr<Variable>,
    __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>,
) -> pair<Ptr<Variable>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp.call(__first, pivot.p()) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let a = __last;
                __comp.call(a, pivot.p())
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(__last, pivot.p()) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp.call(__first, pivot.p()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(__last, pivot.p()) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<Variable>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_capture(
    mut __first: Ptr<Ptr<Capture>>,
    mut __last: Ptr<Ptr<Capture>>,
    __comp: Ptr<CaptureIndexLess>,
) -> pair<Ptr<Ptr<Capture>>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp.call(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let a = *__last;
                __comp.call(a, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp.call(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<Ptr<Capture>>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_loop_info(
    mut __first: Ptr<LoopInfo>,
    mut __last: Ptr<LoopInfo>,
    __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>,
) -> pair<Ptr<LoopInfo>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::local!(pivot = LoopInfo::construct_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(__first)));
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp.call(__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !__comp.call(
                {
                    __last = __last.sub(1);
                    __last
                },
                pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp.call(__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(pivot_pos));
    }
    pivot_pos.assign_move(pivot);
    make_pair::<Ptr<Ptr<LoopInfo>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_used_node(
    mut __first: Ptr<UsedNode>,
    mut __last: Ptr<UsedNode>,
    __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>,
) -> pair<Ptr<UsedNode>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp.call(__first, pivot.p()) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !__comp.call(
                {
                    __last = __last.sub(1);
                    __last
                },
                pivot.p(),
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(__last, pivot.p()) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp.call(__first, pivot.p()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call(__last, pivot.p()) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<UsedNode>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left_fast_iterate_array_entry(
    mut __first: Ptr<FastIterateArrayEntry>,
    mut __last: Ptr<FastIterateArrayEntry>,
    __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
) -> Ptr<FastIterateArrayEntry> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_f64(
    mut __first: Ptr<f64>,
    mut __last: Ptr<f64>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<f64> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if rt::known(*__comp)(rt::f64_to_u16(pivot), rt::f64_to_u16(*__last.sub(1))) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(rt::f64_to_u16(pivot), rt::f64_to_u16(*__first)) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(rt::f64_to_u16(pivot), rt::f64_to_u16(*__first))
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(rt::f64_to_u16(pivot), rt::f64_to_u16(*__last)) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(rt::f64_to_u16(pivot), rt::f64_to_u16(*__first)) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(rt::f64_to_u16(pivot), rt::f64_to_u16(*__last)) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_f32(
    mut __first: Ptr<f32>,
    mut __last: Ptr<f32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<f32> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if rt::known(*__comp)(rt::f32_to_u16(pivot), rt::f32_to_u16(*__last.sub(1))) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(rt::f32_to_u16(pivot), rt::f32_to_u16(*__first)) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(rt::f32_to_u16(pivot), rt::f32_to_u16(*__first))
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(rt::f32_to_u16(pivot), rt::f32_to_u16(*__last)) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(rt::f32_to_u16(pivot), rt::f32_to_u16(*__first)) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(rt::f32_to_u16(pivot), rt::f32_to_u16(*__last)) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_i32_i32_ptr(
    mut __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: impl Fn(usize, usize) -> bool + Copy,
) -> Ptr<i32> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp(pivot as usize, *__last.sub(1) as usize) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot as usize, *__first as usize) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pivot as usize, *__first as usize)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot as usize, *__last as usize) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot as usize, *__first as usize) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot as usize, *__last as usize) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_i32_fn(
    mut __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<i32> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if rt::known(*__comp)(pivot as u16, *__last.sub(1) as u16) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(pivot as u16, *__first as u16)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_isize(
    mut __first: Ptr<isize>,
    mut __last: Ptr<isize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<isize> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if rt::known(*__comp)(pivot as u16, *__last.sub(1) as u16) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(pivot as u16, *__first as u16)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_i16(
    mut __first: Ptr<i16>,
    mut __last: Ptr<i16>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<i16> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if rt::known(*__comp)(pivot as u16, *__last.sub(1) as u16) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(pivot as u16, *__first as u16)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_i8(
    mut __first: Ptr<i8>,
    mut __last: Ptr<i8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<i8> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if rt::known(*__comp)(pivot as u16, *__last.sub(1) as u16) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(pivot as u16, *__first as u16)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_void(
    mut __first: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    mut __last: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __comp: Ptr<GetNodeBoundsClosure>,
) -> Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp.call(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    __first
}

pub unsafe fn __partition_with_equals_on_left_usize_pair_usize(
    mut __first: Ptr<pair<usize, u32>>,
    mut __last: Ptr<pair<usize, u32>>,
    __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
) -> Ptr<pair<usize, u32>> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    __first
}

pub unsafe fn __partition_with_equals_on_left_usize_pair_void(
    mut __first: Ptr<pair<usize, usize>>,
    mut __last: Ptr<pair<usize, usize>>,
    __comp: Ptr<LessVoid>,
) -> Ptr<pair<usize, usize>> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp.call(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    __first
}

pub unsafe fn __partition_with_equals_on_left_usize_pair_usize_2(
    mut __first: Ptr<pair<usize, Ptr<NormalPage>>>,
    mut __last: Ptr<pair<usize, Ptr<NormalPage>>>,
    __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
) -> Ptr<pair<usize, Ptr<NormalPage>>> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    __first
}

pub unsafe fn __partition_with_equals_on_left_string_2(
    mut __first: Ptr<string>,
    mut __last: Ptr<string>,
    __comp: Ptr<LessVoid>,
) -> Ptr<string> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(string, pivot = string::new_move(IterOpsClassicAlgPolicy::__iter_move(__first)));
    if __comp.call_string_2(pivot.p(), __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call_string_2(pivot.p(), __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call_string_2(pivot.p(), __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call_string_2(pivot.p(), __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call_string_2(pivot.p(), __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call_string_2(pivot.p(), __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    __first
}

pub unsafe fn __partition_with_equals_on_left_wasm_code(
    mut __first: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    mut __last: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
) -> Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(unique_ptr<WasmCode, default_delete<WasmCode>>, pivot = unique_ptr::new_move(IterOpsClassicAlgPolicy::__iter_move(__first)));
    if __comp(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move::<(), (), ()>(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move::<(), (), ()>(pivot.p());
    __first
}

pub unsafe fn __partition_with_equals_on_left_u8(
    mut __first: Ptr<u8>,
    mut __last: Ptr<u8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<u8> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if rt::known(*__comp)(pivot as u16, *__last.sub(1) as u16) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(pivot as u16, *__first as u16)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_u32_u32(
    mut __first: Ptr<u32>,
    mut __last: Ptr<u32>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) -> Ptr<u32> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_u32_fn(
    mut __first: Ptr<u32>,
    mut __last: Ptr<u32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<u32> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if rt::known(*__comp)(pivot as u16, *__last.sub(1) as u16) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(pivot as u16, *__first as u16)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_usize_ptr(
    mut __first: Ptr<usize>,
    mut __last: Ptr<usize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
) -> Ptr<usize> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if rt::known(*__comp)(pivot as u16, *__last.sub(1) as u16) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(pivot as u16, *__first as u16)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot as u16, *__first as u16) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot as u16, *__last as u16) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_shared_function_info_and_count(
    mut __first: Ptr<SharedFunctionInfoAndCount>,
    mut __last: Ptr<SharedFunctionInfoAndCount>,
    __comp: Ptr<LessVoid>,
) -> Ptr<SharedFunctionInfoAndCount> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp.call_shared_function_info_and_count(pivot.p(), __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call_shared_function_info_and_count(pivot.p(), __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call_shared_function_info_and_count(pivot.p(), __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call_shared_function_info_and_count(pivot.p(), __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call_shared_function_info_and_count(pivot.p(), __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call_shared_function_info_and_count(pivot.p(), __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    __first
}

pub unsafe fn __partition_with_equals_on_left_atomic_slot(
    mut __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) -> AtomicSlot {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_4(__first).to_u32();
    if __comp(pivot, __last.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1).deref().to_u32()) {
        // Guarded.
        loop {
            __first.inc::<{ SLOT_DATA_SIZE_U32 }>();
            rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, __first.deref().to_u32()) {
                break;
            }
        }
    } else {
        while (*__first.inc::<{ SLOT_DATA_SIZE_U32 }>()).lt(__last.base) && !__comp(pivot, __first.deref().to_u32()) {}
    }
    if __first.lt(__last.base) {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<{ SLOT_DATA_SIZE_U32 }>();
            if !__comp(pivot, __last.deref().to_u32()) {
                break;
            }
        }
    }
    while __first.lt(__last.base) {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first.inc::<{ SLOT_DATA_SIZE_U32 }>();
            rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, __first.deref().to_u32()) {
                break;
            }
        }
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<{ SLOT_DATA_SIZE_U32 }>();
            if !__comp(pivot, __last.deref().to_u32()) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1);
    if begin.ne(pivot_pos.base) {
        Ptr::to(&mut begin.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(pivot_pos));
    }
    Ptr::to(&mut pivot_pos.deref()).assign_u32(pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_break_location(
    mut __first: Ptr<BreakLocation>,
    mut __last: Ptr<BreakLocation>,
    __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>,
) -> Ptr<BreakLocation> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if rt::known(*__comp)(pivot.p().raw(), __last.sub(1).raw()) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot.p().raw(), __first.raw()) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(pivot.p().raw(), __first.raw())
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot.p().raw(), __last.raw()) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot.p().raw(), __first.raw()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot.p().raw(), __last.raw()) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    __first
}

pub unsafe fn __partition_with_equals_on_left_builtin_density_slot(
    mut __first: Ptr<BuiltinDensitySlot>,
    mut __last: Ptr<BuiltinDensitySlot>,
    __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
) -> Ptr<BuiltinDensitySlot> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_string(
    mut __first: Ptr<Handle_2<String>>,
    mut __last: Ptr<Handle_2<String>>,
    __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
) -> Ptr<Handle_2<String>> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_top_level_live_range(
    mut __first: Ptr<Ptr<TopLevelLiveRange>>,
    mut __last: Ptr<Ptr<TopLevelLiveRange>>,
    __comp: Ptr<LiveRangeOrdering>,
) -> Ptr<Ptr<TopLevelLiveRange>> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp.call(pivot.cast(), (*__last.sub(1)).cast()) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot.cast(), (*__first).cast()) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call(pivot.cast(), (*__first).cast())
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot.cast(), (*__last).cast()) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot.cast(), (*__first).cast()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot.cast(), (*__last).cast()) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_variable(
    mut __first: Ptr<Variable>,
    mut __last: Ptr<Variable>,
    __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>,
) -> Ptr<Variable> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp.call(pivot.p(), __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot.p(), __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call(pivot.p(), __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot.p(), __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot.p(), __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot.p(), __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_capture(
    mut __first: Ptr<Ptr<Capture>>,
    mut __last: Ptr<Ptr<Capture>>,
    __comp: Ptr<CaptureIndexLess>,
) -> Ptr<Ptr<Capture>> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp.call(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_i32_i32_greater(
    mut __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: Ptr<greater<i32>>,
) -> Ptr<i32> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__first);
    if __comp.call(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_loop_info(
    mut __first: Ptr<LoopInfo>,
    mut __last: Ptr<LoopInfo>,
    __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>,
) -> Ptr<LoopInfo> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::local!(pivot = LoopInfo::construct_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(__first)));
    if __comp.call(pivot, __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot, __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call(pivot, __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot, __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot, __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot, __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsRangeAlgPolicy::ITER_MOVE.call(pivot_pos));
    }
    pivot_pos.assign_move(pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_used_node(
    mut __first: Ptr<UsedNode>,
    mut __last: Ptr<UsedNode>,
    __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>,
) -> Ptr<UsedNode> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__first);
    if __comp.call(pivot.p(), __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot.p(), __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call(pivot.p(), __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot.p(), __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call(pivot.p(), __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call(pivot.p(), __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

/// The main sorting function.  Implements introsort combined with other ideas:
///  - option of using block quick sort for partitioning,
///  - guarded and unguarded insertion sort for small lengths,
///  - Tuckey's ninther technique for computing the pivot,
///  - check on whether partition was not required.
/// The implementation is partly based on Orson Peters' pattern-defeating
/// quicksort, published at: <https://github.com/orlp/pdqsort>.
pub unsafe fn __introsort_fast_iterate_array_entry(
    mut __first: Ptr<FastIterateArrayEntry>,
    mut __last: Ptr<FastIterateArrayEntry>,
    __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let p = __last;
                let p_2 = __first;
                if __comp(*p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_fast_iterate_array_entry(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_fast_iterate_array_entry(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_fast_iterate_array_entry(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_fast_iterate_array_entry(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_fast_iterate_array_entry(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_fast_iterate_array_entry(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_fast_iterate_array_entry(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_fast_iterate_array_entry(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_fast_iterate_array_entry(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_fast_iterate_array_entry(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_fast_iterate_array_entry(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_fast_iterate_array_entry(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_fast_iterate_array_entry(__first, i, __comp);
            if __insertion_sort_incomplete_fast_iterate_array_entry(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_fast_iterate_array_entry(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_i32_i32_ptr(
    mut __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: impl Fn(usize, usize) -> bool + Copy,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                if __comp(*__last as usize, *__first as usize) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_i32_i32(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_i32_i32(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_i32_i32(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_i32_i32_ptr(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_i32_i32_ptr(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_i32_i32(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_i32_i32(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_i32_i32(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_i32_i32(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_i32_i32(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(*__first.sub(1) as usize, *__first as usize) {
            __first = __partition_with_equals_on_left_i32_i32_ptr(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_i32_i32(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_i32_i32_ptr(__first, i, __comp);
            if __insertion_sort_incomplete_i32_i32_ptr(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_i32_i32_ptr(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_usize_pair(
    mut __first: Ptr<pair<usize, u32>>,
    mut __last: Ptr<pair<usize, u32>>,
    __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                if __comp(*__last, *__first) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_usize_pair(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_usize_pair(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_usize_pair(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_usize_pair_usize(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_usize_pair_usize(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_usize_pair(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_usize_pair(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_usize_pair(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_usize_pair(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_usize_pair(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_usize_pair_usize(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_usize_pair_usize(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_usize_pair_usize(__first, i, __comp);
            if __insertion_sort_incomplete_usize_pair_usize(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_usize_pair(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_void(
    mut __first: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    mut __last: Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    __comp: Ptr<GetNodeBoundsClosure>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let p = __last;
                let p_2 = __first;
                if __comp.call(*p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_void(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_void(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_void(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_void(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_void(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_void(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_void(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_void(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_void(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_void(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp.call(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_void(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_void(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_void(__first, i, __comp);
            if __insertion_sort_incomplete_void(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_void(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_usize_pair_2(
    mut __first: Ptr<pair<usize, Ptr<NormalPage>>>,
    mut __last: Ptr<pair<usize, Ptr<NormalPage>>>,
    __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let p = __last;
                let p_2 = __first;
                if __comp(*p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_usize_pair_2(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_usize_pair_2(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_usize_pair_2(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_usize_pair_usize_2(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_usize_pair_usize_2(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_usize_pair_2(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_usize_pair_2(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_usize_pair_2(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_usize_pair_2(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_usize_pair_2(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_usize_pair_usize_2(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_usize_pair_usize_2(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_usize_pair_usize_2(__first, i, __comp);
            if __insertion_sort_incomplete_usize_pair_usize_2(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_usize_pair_2(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_atomic_slot(
    mut __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    mut __depth: i32,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: i32 = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: i32 = 128;
    loop {
        let len = slots_atomic::sub(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if __comp((*__last.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32(), __first.deref().to_u32()) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_atomic_slot(__first, __first.add(1), *__last.dec::<{ SLOT_DATA_SIZE_U32 }>(), __comp);
                return;
            }
            4 => {
                __sort4_x1_atomic_slot(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    *__last.dec::<{ SLOT_DATA_SIZE_U32 }>(),
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_atomic_slot(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    *__last.dec::<{ SLOT_DATA_SIZE_U32 }>(),
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_atomic_slot(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_atomic_slot(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_atomic_slot(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_atomic_slot(
                __first,
                __first.add(half_len as u32),
                __last.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1),
                __comp,
            );
            __sort3_atomic_slot(
                __first.add(1),
                __first.add((half_len - 1) as u32),
                __last.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(2),
                __comp,
            );
            __sort3_atomic_slot(
                __first.add(2),
                __first.add((half_len + 1) as u32),
                __last.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(3),
                __comp,
            );
            __sort3_atomic_slot(
                __first.add((half_len - 1) as u32),
                __first.add(half_len as u32),
                __first.add((half_len + 1) as u32),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.add(half_len as u32));
        } else {
            __sort3_atomic_slot(
                __first.add(half_len as u32),
                __first,
                __last.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1),
                __comp,
            );
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost
            && !__comp(__first.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1).deref().to_u32(), __first.deref().to_u32())
        {
            __first = __partition_with_equals_on_left_atomic_slot(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_atomic_slot(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_atomic_slot(__first, i, __comp);
            if __insertion_sort_incomplete_atomic_slot(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                __first = *i.inc::<{ SLOT_DATA_SIZE_U32 }>();
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_atomic_slot(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        __first = *i.inc::<{ SLOT_DATA_SIZE_U32 }>();
    }
}

pub unsafe fn __introsort_string(
    mut __first: Ptr<Handle_2<String>>,
    mut __last: Ptr<Handle_2<String>>,
    __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                if __comp(*__last, *__first) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_string(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_string(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_string(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_string(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_string(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_string(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_string(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_string(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_string(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_string(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_string(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_string(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_string(__first, i, __comp);
            if __insertion_sort_incomplete_string(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_string(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_builtin_density_slot(
    mut __first: Ptr<BuiltinDensitySlot>,
    mut __last: Ptr<BuiltinDensitySlot>,
    __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let p = __last;
                let p_2 = __first;
                if __comp(*p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_builtin_density_slot(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_builtin_density_slot(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_builtin_density_slot(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_builtin_density_slot(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_builtin_density_slot(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_builtin_density_slot(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_builtin_density_slot(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_builtin_density_slot(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_builtin_density_slot(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_builtin_density_slot(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_builtin_density_slot(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_builtin_density_slot(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_builtin_density_slot(__first, i, __comp);
            if __insertion_sort_incomplete_builtin_density_slot(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_builtin_density_slot(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_wasm_code(
    mut __first: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    mut __last: Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool
    + Copy,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let p = __last;
                let p_2 = __first;
                if __comp(*p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_wasm_code(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_wasm_code(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_wasm_code(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_wasm_code(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_wasm_code(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_wasm_code(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_wasm_code(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_wasm_code(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_wasm_code(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_wasm_code(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_wasm_code(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_wasm_code(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_wasm_code(__first, i, __comp);
            if __insertion_sort_incomplete_wasm_code(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_wasm_code(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_u32_u32(
    mut __first: Ptr<u32>,
    mut __last: Ptr<u32>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                if __comp(*__last, *__first) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_u32_u32(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_u32_u32(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_u32_u32(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_u32_u32(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_u32_u32(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_u32_u32(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_u32_u32(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_u32_u32(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_u32_u32(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_u32_u32(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_u32_u32(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_u32_u32(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_u32_u32(__first, i, __comp);
            if __insertion_sort_incomplete_u32_u32(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_u32_u32(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_f64(
    mut __first: Ptr<f64>,
    mut __last: Ptr<f64>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if rt::known(*__comp)(
                    rt::f64_to_u16(*{
                        __last = __last.sub(1);
                        __last
                    }),
                    rt::f64_to_u16(*__first),
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_f64(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_f64(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_f64(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_f64(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_f64(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_f64(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_f64(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_f64(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_f64(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_f64(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(rt::f64_to_u16(*__first.sub(1)), rt::f64_to_u16(*__first)) {
            __first = __partition_with_equals_on_left_f64(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_f64(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_f64(__first, i, __comp);
            if __insertion_sort_incomplete_f64(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_f64(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_f32(
    mut __first: Ptr<f32>,
    mut __last: Ptr<f32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if rt::known(*__comp)(
                    rt::f32_to_u16(*{
                        __last = __last.sub(1);
                        __last
                    }),
                    rt::f32_to_u16(*__first),
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_f32(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_f32(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_f32(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_f32(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_f32(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_f32(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_f32(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_f32(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_f32(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_f32(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(rt::f32_to_u16(*__first.sub(1)), rt::f32_to_u16(*__first)) {
            __first = __partition_with_equals_on_left_f32(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_f32(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_f32(__first, i, __comp);
            if __insertion_sort_incomplete_f32(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_f32(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_i32_fn(
    mut __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if rt::known(*__comp)(
                    *{
                        __last = __last.sub(1);
                        __last
                    } as u16,
                    *__first as u16,
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_i32_fn(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_i32_fn(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_i32_fn(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_i32_fn(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_i32_fn(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_i32_fn(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_i32_fn(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_i32_fn(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_i32_fn(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_i32_fn(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(*__first.sub(1) as u16, *__first as u16) {
            __first = __partition_with_equals_on_left_i32_fn(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_i32_fn(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_i32_fn(__first, i, __comp);
            if __insertion_sort_incomplete_i32_fn(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_i32_fn(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_isize(
    mut __first: Ptr<isize>,
    mut __last: Ptr<isize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if rt::known(*__comp)(
                    *{
                        __last = __last.sub(1);
                        __last
                    } as u16,
                    *__first as u16,
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_isize(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_isize(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_isize(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_isize(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_isize(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_isize(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_isize(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_isize(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_isize(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_isize(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(*__first.sub(1) as u16, *__first as u16) {
            __first = __partition_with_equals_on_left_isize(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_isize(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_isize(__first, i, __comp);
            if __insertion_sort_incomplete_isize(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_isize(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_i16(
    mut __first: Ptr<i16>,
    mut __last: Ptr<i16>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if rt::known(*__comp)(
                    *{
                        __last = __last.sub(1);
                        __last
                    } as u16,
                    *__first as u16,
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_i16(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_i16(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_i16(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_i16(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_i16(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_i16(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_i16(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_i16(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_i16(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_i16(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(*__first.sub(1) as u16, *__first as u16) {
            __first = __partition_with_equals_on_left_i16(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_i16(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_i16(__first, i, __comp);
            if __insertion_sort_incomplete_i16(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_i16(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_i8(
    mut __first: Ptr<i8>,
    mut __last: Ptr<i8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if rt::known(*__comp)(
                    *{
                        __last = __last.sub(1);
                        __last
                    } as u16,
                    *__first as u16,
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_i8(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_i8(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_i8(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_i8(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_i8(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_i8(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_i8(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_i8(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_i8(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_i8(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(*__first.sub(1) as u16, *__first as u16) {
            __first = __partition_with_equals_on_left_i8(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_i8(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_i8(__first, i, __comp);
            if __insertion_sort_incomplete_i8(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_i8(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_u8(
    mut __first: Ptr<u8>,
    mut __last: Ptr<u8>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if rt::known(*__comp)(
                    *{
                        __last = __last.sub(1);
                        __last
                    } as u16,
                    *__first as u16,
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_u8(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_u8(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_u8(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_u8(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_u8(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_u8(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_u8(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_u8(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_u8(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_u8(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(*__first.sub(1) as u16, *__first as u16) {
            __first = __partition_with_equals_on_left_u8(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_u8(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_u8(__first, i, __comp);
            if __insertion_sort_incomplete_u8(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_u8(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_u32_fn(
    mut __first: Ptr<u32>,
    mut __last: Ptr<u32>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if rt::known(*__comp)(
                    *{
                        __last = __last.sub(1);
                        __last
                    } as u16,
                    *__first as u16,
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_u32_fn(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_u32_fn(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_u32_fn(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_u32_fn(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_u32_fn(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_u32_fn(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_u32_fn(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_u32_fn(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_u32_fn(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_u32_fn(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(*__first.sub(1) as u16, *__first as u16) {
            __first = __partition_with_equals_on_left_u32_fn(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_u32_fn(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_u32_fn(__first, i, __comp);
            if __insertion_sort_incomplete_u32_fn(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_u32_fn(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_usize_ptr(
    mut __first: Ptr<usize>,
    mut __last: Ptr<usize>,
    __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if rt::known(*__comp)(
                    *{
                        __last = __last.sub(1);
                        __last
                    } as u16,
                    *__first as u16,
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_usize_ptr(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_usize_ptr(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_usize_ptr(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_usize_ptr(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_usize_ptr(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_usize_ptr(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_usize_ptr(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_usize_ptr(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_usize_ptr(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_usize_ptr(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(*__first.sub(1) as u16, *__first as u16) {
            __first = __partition_with_equals_on_left_usize_ptr(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_usize_ptr(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_usize_ptr(__first, i, __comp);
            if __insertion_sort_incomplete_usize_ptr(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_usize_ptr(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_capture(
    mut __first: Ptr<Ptr<Capture>>,
    mut __last: Ptr<Ptr<Capture>>,
    __comp: Ptr<CaptureIndexLess>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let a = *__last;
                if __comp.call(a, *__first) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_capture(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_capture(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_capture(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_capture(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_capture(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_capture(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_capture(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_capture(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_capture(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_capture(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp.call(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_capture(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_capture(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_capture(__first, i, __comp);
            if __insertion_sort_incomplete_capture(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_capture(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_top_level_live_range(
    mut __first: Ptr<Ptr<TopLevelLiveRange>>,
    mut __last: Ptr<Ptr<TopLevelLiveRange>>,
    __comp: Ptr<LiveRangeOrdering>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let a = (*__last).cast::<LiveRange>();
                if __comp.call(a, (*__first).cast()) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_top_level_live_range(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_top_level_live_range(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_top_level_live_range(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_top_level_live_range(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_top_level_live_range(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_top_level_live_range(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_top_level_live_range(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_top_level_live_range(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_top_level_live_range(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_top_level_live_range(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp.call((*__first.sub(1)).cast(), (*__first).cast()) {
            __first = __partition_with_equals_on_left_top_level_live_range(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_top_level_live_range(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_top_level_live_range(__first, i, __comp);
            if __insertion_sort_incomplete_top_level_live_range(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_top_level_live_range(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_variable(
    mut __first: Ptr<Variable>,
    mut __last: Ptr<Variable>,
    __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let a = __last;
                if __comp.call(a, __first) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_variable(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_x1_variable(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_x1_variable(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_variable(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_variable(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_variable(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_variable(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_variable(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_variable(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_variable(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp.call(__first.sub(1), __first) {
            __first = __partition_with_equals_on_left_variable(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_variable(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_variable(__first, i, __comp);
            if __insertion_sort_incomplete_variable(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_variable(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_i32_i32_greater(
    mut __first: Ptr<i32>,
    mut __last: Ptr<i32>,
    __comp: Ptr<greater<i32>>,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let p = __last;
                let p_2 = __first;
                if __comp.call(*p, *p_2) {
                    IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __last);
                }
                return;
            }
            3 => {
                __sort3::<Ptr<i32>, _>(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_i32_i32_greater(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_i32_i32_greater(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ref_range_alg_policy(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __first.offset(half_len));
        } else {
            __sort3(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp.call(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_i32_i32_greater(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __bitset_partition(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_i32_i32_greater(__first, i, __comp);
            if __insertion_sort_incomplete_i32_i32_greater(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_i32_i32_greater(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[inline]
pub unsafe fn __sort_dispatch(__first: AtomicSlot, __last: AtomicSlot, __comp: impl Fn(u32, u32) -> bool + Copy) {
    // log(0) is undefined, so don't try computing the depth
    if __first.eq(__last.base) {
        return;
    }
    let depth_limit =
        2u32.wrapping_mul(__bit_log2_u32(__to_unsigned_like_i32(slots_atomic::sub(__last, __first)))) as i32;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_atomic_slot(__first, __last, __comp, depth_limit, true);
}

pub unsafe fn __sort_dispatch_ptr_f64(__first: Ptr<f64>, __last: Ptr<f64>, p3: LessVoid) {
    let mut comp = rt::room!(__less<f64>);
    __sort_f64(__first.raw(), __last.raw(), comp.p().raw());
}

pub unsafe fn __sort_dispatch_ptr_f32(__first: Ptr<f32>, __last: Ptr<f32>, p3: LessVoid) {
    let mut comp = rt::room!(__less<f32>);
    __sort_f32(__first.raw(), __last.raw(), comp.p().raw());
}

pub unsafe fn __sort_dispatch_ptr_i32(__first: Ptr<i32>, __last: Ptr<i32>, p3: LessVoid) {
    let mut comp = rt::room!(__less<i32>);
    __sort_i32(__first.raw(), __last.raw(), comp.p().raw());
}

pub unsafe fn __sort_dispatch_ptr_isize(__first: Ptr<isize>, __last: Ptr<isize>, p3: LessVoid) {
    let mut comp = rt::room!(__less<isize>);
    __sort_isize(__first.raw(), __last.raw(), comp.p().raw());
}

pub unsafe fn __sort_dispatch_ptr_i16(__first: Ptr<i16>, __last: Ptr<i16>, p3: LessVoid) {
    let mut comp = rt::room!(__less<i16>);
    __sort_i16(__first.raw(), __last.raw(), comp.p().raw());
}

pub unsafe fn __sort_dispatch_ptr_i8(__first: Ptr<i8>, __last: Ptr<i8>, p3: LessVoid) {
    let mut comp = rt::room!(__less<i8>);
    __sort_i8_2(__first.raw(), __last.raw(), comp.p().raw());
}

pub unsafe fn __sort_dispatch_ptr_u8(__first: Ptr<u8>, __last: Ptr<u8>, p3: LessVoid) {
    let mut comp = rt::room!(__less<u8>);
    __sort_u8(__first.raw(), __last.raw(), comp.p().raw());
}

pub unsafe fn __sort_dispatch_ptr_u32(__first: Ptr<u32>, __last: Ptr<u32>, p3: LessVoid) {
    let mut comp = rt::room!(__less<u32>);
    __sort_u32(__first.raw(), __last.raw(), comp.p().raw());
}

pub unsafe fn __sort_dispatch_ptr_usize(__first: Ptr<usize>, __last: Ptr<usize>, p3: LessVoid) {
    let mut comp = rt::room!(__less<usize>);
    __sort_usize(__first.raw(), __last.raw(), comp.p().raw());
}

pub unsafe fn __sort_dispatch_ptr_u16(__first: Ptr<u16>, __last: Ptr<u16>, p3: LessVoid) {
    let mut comp = rt::room!(__less<u16>);
    __sort_u16(__first.raw(), __last.raw(), comp.p().raw());
}

#[inline]
pub unsafe fn __sort_impl(__first: Ptr<i8>, __last: Ptr<i8>, __comp: Ptr<LessVoid>) {
    __sort_dispatch_ptr_i8(__unwrap_iter(__first), __unwrap_iter(__last), *__comp);
}

#[inline]
pub unsafe fn sort_i8_2(__first: Ptr<i8>, __last: Ptr<i8>, mut __comp: LessVoid) {
    __sort_impl(__first, __last, __comp.p());
}

#[inline]
pub unsafe fn sort_i8(__first: Ptr<i8>, __last: Ptr<i8>) { sort_i8_2(__first, __last, rt::zeroed!(LessVoid)); }

#[inline]
pub unsafe fn sort_object_data(__first: Ptr<Ptr<ObjectData>>, __last: Ptr<Ptr<ObjectData>>) {
    sort_with_comp_ptr::<LessVoid, _>(__first, __last, rt::zeroed!(LessVoid));
}

#[inline]
pub unsafe fn __sort_heap_atomic_slot(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let mut n = slots_atomic::sub(__last, __first);
    while n > 1 {
        __pop_heap_atomic_slot(__first, __last, __comp_ref, n);
        __last.dec::<{ SLOT_DATA_SIZE_U32 }>();
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap_u32(
    __first: __wrap_iter<Ptr<u32>>,
    __last: __wrap_iter<Ptr<u32>>,
    __comp: impl Fn(u32, u32) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let mut n = sub_wrap_iter(__last, __first);
    while n > 1 {
        __pop_heap_u32(__first, __last, __comp_ref, n);
        __last.dec();
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap_void(__first: Ptr<string>, mut __last: Ptr<string>, __comp: Ptr<LessVoid>) {
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_string(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

pub unsafe fn __insertion_sort_move_cases_sorted_by_value_closure(
    __first1: __wrap_iter<Ptr<CaseInfo>>,
    __last1: __wrap_iter<Ptr<CaseInfo>>,
    __first2: Ptr<CaseInfo>,
    __comp: Ptr<CasesSortedByValueClosure>,
) {
    if !eq_wrap_iter(__first1, __last1) {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(unique_ptr_2<CaseInfo, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__first2, d.p()));
        let mut last2 = __first2;
        __construct_at_with_arg(last2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
        last2 = last2.add(1);
        while !eq_wrap_iter(*__first1.inc(), __last1) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if __comp.call(*__first1.deref(), *i2) {
                __construct_at_with_arg(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && __comp.call(*__first1.deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2.m() = *i2;
                    j2 = j2.sub(1);
                }
                *j2.m() = *IterOpsClassicAlgPolicy::__iter_move_2(__first1);
            } else {
                __construct_at_with_arg(j2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            }
            last2 = last2.add(1);
        }
        h.release();
    }
}

pub unsafe fn __insertion_sort_move_reduce_input_graph_branch_closure(
    mut __first1: Ptr<SwitchOpCase>,
    __last1: Ptr<SwitchOpCase>,
    __first2: Ptr<SwitchOpCase>,
    __comp: Ptr<ReduceInputGraphBranchClosure>,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(unique_ptr_2<SwitchOpCase, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__first2, d.p()));
        let mut last2 = __first2;
        __construct_at_with_arg(last2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
        last2 = last2.add(1);
        while {
            __first1 = __first1.add(1);
            __first1
        } != __last1
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if __comp.call(*__first1, *i2) {
                __construct_at_with_arg(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && __comp.call(*__first1, *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2.m() = *i2;
                    j2 = j2.sub(1);
                }
                *j2.m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            } else {
                __construct_at_with_arg(j2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
            }
            last2 = last2.add(1);
        }
        h.release();
    }
}

pub unsafe fn __insertion_sort_move_decode_export_section_closure(
    __first1: __wrap_iter<Ptr<WasmExport>>,
    __last1: __wrap_iter<Ptr<WasmExport>>,
    __first2: Ptr<WasmExport>,
    __comp: Ptr<DecodeExportSectionClosure>,
) {
    if !eq_wrap_iter(__first1, __last1) {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(unique_ptr_2<WasmExport, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__first2, d.p()));
        let mut last2 = __first2;
        __construct_at_with_arg(last2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
        last2 = last2.add(1);
        while !eq_wrap_iter(*__first1.inc(), __last1) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if __comp.call(*__first1.deref(), *i2) {
                __construct_at_with_arg(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && __comp.call(*__first1.deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2.m() = *i2;
                    j2 = j2.sub(1);
                }
                *j2.m() = *IterOpsClassicAlgPolicy::__iter_move_2(__first1);
            } else {
                __construct_at_with_arg(j2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            }
            last2 = last2.add(1);
        }
        h.release();
    }
}

pub unsafe fn __merge_move_construct_cases_sorted_by_value_closure(
    __first1: __wrap_iter<Ptr<CaseInfo>>,
    __last1: __wrap_iter<Ptr<CaseInfo>>,
    __first2: __wrap_iter<Ptr<CaseInfo>>,
    __last2: __wrap_iter<Ptr<CaseInfo>>,
    mut __result: Ptr<CaseInfo>,
    __comp: Ptr<CasesSortedByValueClosure>,
) {
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(unique_ptr_2<CaseInfo, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__result, d.p()));
    loop {
        if eq_wrap_iter(__first1, __last1) {
            while !eq_wrap_iter(__first2, __last2) {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first2));
                __first2.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if eq_wrap_iter(__first2, __last2) {
            while !eq_wrap_iter(__first1, __last1) {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first1.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if __comp.call(*__first2.deref(), *__first1.deref()) {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first2));
            __first2.inc();
        } else {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            __first1.inc();
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_reduce_input_graph_branch_closure(
    mut __first1: Ptr<SwitchOpCase>,
    __last1: Ptr<SwitchOpCase>,
    mut __first2: Ptr<SwitchOpCase>,
    __last2: Ptr<SwitchOpCase>,
    mut __result: Ptr<SwitchOpCase>,
    __comp: Ptr<ReduceInputGraphBranchClosure>,
) {
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(unique_ptr_2<SwitchOpCase, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__result, d.p()));
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move(__first2));
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move(__first1));
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if __comp.call(*__first2, *__first1) {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move(__first2));
            __first2 = __first2.add(1);
        } else {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move(__first1));
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_decode_export_section_closure(
    __first1: __wrap_iter<Ptr<WasmExport>>,
    __last1: __wrap_iter<Ptr<WasmExport>>,
    __first2: __wrap_iter<Ptr<WasmExport>>,
    __last2: __wrap_iter<Ptr<WasmExport>>,
    mut __result: Ptr<WasmExport>,
    __comp: Ptr<DecodeExportSectionClosure>,
) {
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(unique_ptr_2<WasmExport, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__result, d.p()));
    loop {
        if eq_wrap_iter(__first1, __last1) {
            while !eq_wrap_iter(__first2, __last2) {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first2));
                __first2.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if eq_wrap_iter(__first2, __last2) {
            while !eq_wrap_iter(__first1, __last1) {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first1.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if __comp.call(*__first2.deref(), *__first1.deref()) {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first2));
            __first2.inc();
        } else {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            __first1.inc();
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_cases_sorted_by_value_closure(
    mut __first1: Ptr<CaseInfo>,
    __last1: Ptr<CaseInfo>,
    mut __first2: Ptr<CaseInfo>,
    __last2: Ptr<CaseInfo>,
    __result: __wrap_iter<Ptr<CaseInfo>>,
    __comp: Ptr<CasesSortedByValueClosure>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
                __first1 = __first1.add(1);
                __result.inc();
            }
            return;
        }
        if __comp.call(*__first2, *__first1) {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    while __first2 != __last2 {
        *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
        __first2 = __first2.add(1);
        __result.inc();
    }
}

pub unsafe fn __merge_move_assign_reduce_input_graph_branch_closure(
    mut __first1: Ptr<SwitchOpCase>,
    __last1: Ptr<SwitchOpCase>,
    mut __first2: Ptr<SwitchOpCase>,
    __last2: Ptr<SwitchOpCase>,
    mut __result: Ptr<SwitchOpCase>,
    __comp: Ptr<ReduceInputGraphBranchClosure>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if __comp.call(*__first2, *__first1) {
            *__result.m() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        *__result.m() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_decode_export_section_closure(
    mut __first1: Ptr<WasmExport>,
    __last1: Ptr<WasmExport>,
    mut __first2: Ptr<WasmExport>,
    __last2: Ptr<WasmExport>,
    __result: __wrap_iter<Ptr<WasmExport>>,
    __comp: Ptr<DecodeExportSectionClosure>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
                __first1 = __first1.add(1);
                __result.inc();
            }
            return;
        }
        if __comp.call(*__first2, *__first1) {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    while __first2 != __last2 {
        *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
        __first2 = __first2.add(1);
        __result.inc();
    }
}

pub unsafe fn __stable_sort_move_cases_sorted_by_value_closure(
    __first1: __wrap_iter<Ptr<CaseInfo>>,
    __last1: __wrap_iter<Ptr<CaseInfo>>,
    __comp: Ptr<CasesSortedByValueClosure>,
    __len: isize,
    mut __first2: Ptr<CaseInfo>,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(unique_ptr_2<CaseInfo, Ptr<__destruct_n>>, h2 = unique_ptr_2::with_ptr(__first2, d.p()));
            if __comp.call(*(*__last1.dec()).deref(), *__first1.deref()) {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__last1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            } else {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__last1));
            }
            h2.release();
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_cases_sorted_by_value_closure(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.add(l2);
    __stable_sort_cases_sorted_by_value_closure(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_cases_sorted_by_value_closure(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct_cases_sorted_by_value_closure(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_reduce_input_graph_branch_closure(
    __first1: Ptr<SwitchOpCase>,
    mut __last1: Ptr<SwitchOpCase>,
    __comp: Ptr<ReduceInputGraphBranchClosure>,
    __len: isize,
    mut __first2: Ptr<SwitchOpCase>,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(unique_ptr_2<SwitchOpCase, Ptr<__destruct_n>>, h2 = unique_ptr_2::with_ptr(__first2, d.p()));
            if __comp.call(
                *{
                    __last1 = __last1.sub(1);
                    __last1
                },
                *__first1,
            ) {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__last1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
            } else {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__last1));
            }
            h2.release();
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_reduce_input_graph_branch_closure(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.offset(l2);
    __stable_sort_reduce_input_graph_branch_closure(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_reduce_input_graph_branch_closure(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct_reduce_input_graph_branch_closure(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_decode_export_section_closure(
    __first1: __wrap_iter<Ptr<WasmExport>>,
    __last1: __wrap_iter<Ptr<WasmExport>>,
    __comp: Ptr<DecodeExportSectionClosure>,
    __len: isize,
    mut __first2: Ptr<WasmExport>,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(unique_ptr_2<WasmExport, Ptr<__destruct_n>>, h2 = unique_ptr_2::with_ptr(__first2, d.p()));
            let p = (*__last1.dec()).deref();
            let p_2 = __first1.deref();
            if __comp.call(*p, *p_2) {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__last1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            } else {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__last1));
            }
            h2.release();
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_decode_export_section_closure(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.add(l2);
    __stable_sort_decode_export_section_closure(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_decode_export_section_closure(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct_decode_export_section_closure(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_cases_sorted_by_value_closure(
    __first: __wrap_iter<Ptr<CaseInfo>>,
    __last: __wrap_iter<Ptr<CaseInfo>>,
    __comp: Ptr<CasesSortedByValueClosure>,
    __len: isize,
    __buff: Ptr<CaseInfo>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if __comp.call(*(*__last.dec()).deref(), *__first.deref()) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_case_info(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
        __stable_sort_move_cases_sorted_by_value_closure(__first, m, __comp, l2, __buff);
        __stable_sort_move_cases_sorted_by_value_closure(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign_cases_sorted_by_value_closure(
            __buff,
            __buff.offset(l2),
            __buff.offset(l2),
            __buff.offset(__len),
            __first,
            __comp,
        );
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_cases_sorted_by_value_closure(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_cases_sorted_by_value_closure(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_cases_sorted_by_value_closure(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
}

pub unsafe fn __stable_sort_reduce_input_graph_branch_closure(
    __first: Ptr<SwitchOpCase>,
    mut __last: Ptr<SwitchOpCase>,
    __comp: Ptr<ReduceInputGraphBranchClosure>,
    __len: isize,
    __buff: Ptr<SwitchOpCase>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if __comp.call(
                *{
                    __last = __last.sub(1);
                    __last
                },
                *__first,
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_switch_op_case(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
        __stable_sort_move_reduce_input_graph_branch_closure(__first, m, __comp, l2, __buff);
        __stable_sort_move_reduce_input_graph_branch_closure(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign_reduce_input_graph_branch_closure(
            __buff,
            __buff.offset(l2),
            __buff.offset(l2),
            __buff.offset(__len),
            __first,
            __comp,
        );
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_reduce_input_graph_branch_closure(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_reduce_input_graph_branch_closure(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_reduce_input_graph_branch_closure(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
}

pub unsafe fn __stable_sort_decode_export_section_closure(
    __first: __wrap_iter<Ptr<WasmExport>>,
    __last: __wrap_iter<Ptr<WasmExport>>,
    __comp: Ptr<DecodeExportSectionClosure>,
    __len: isize,
    __buff: Ptr<WasmExport>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            let p = (*__last.dec()).deref();
            let p_2 = __first.deref();
            if __comp.call(*p, *p_2) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_wasm_export(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
        __stable_sort_move_decode_export_section_closure(__first, m, __comp, l2, __buff);
        __stable_sort_move_decode_export_section_closure(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign_decode_export_section_closure(
            __buff,
            __buff.offset(l2),
            __buff.offset(l2),
            __buff.offset(__len),
            __first,
            __comp,
        );
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_decode_export_section_closure(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_decode_export_section_closure(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_decode_export_section_closure(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
}

#[inline]
pub unsafe fn transform_node(
    mut __first: Ptr<pair<MachineType, Ptr<Node>>>,
    __last: Ptr<pair<MachineType, Ptr<Node>>>,
    mut __result: Ptr<Ptr<Node>>,
    __op: impl Fn(pair<MachineType, Ptr<Node>>) -> Ptr<Node> + Copy,
) -> Ptr<Ptr<Node>> {
    while __first != __last {
        *__result.m() = __op(*__first);
        __first = __first.add(1);
        __result = __result.add(1);
    }
    __result
}

#[inline]
pub unsafe fn transform_u8(
    mut __first: Ptr<u8>,
    __last: Ptr<u8>,
    __result: __wrap_iter<Ptr<u8>>,
    __op: impl Fn(u8) -> i32 + Copy,
) -> __wrap_iter<Ptr<u8>> {
    while __first != __last {
        *__result.deref().m() = __op(*__first) as u8;
        __first = __first.add(1);
        __result.inc();
    }
    __result
}

#[inline]
pub unsafe fn transform_u16(
    mut __first: Ptr<u8>,
    __last: Ptr<u8>,
    mut __result: Ptr<u16>,
    __op: impl Fn(u8) -> u16 + Copy,
) -> Ptr<u16> {
    while __first != __last {
        *__result.m() = __op(*__first);
        __first = __first.add(1);
        __result = __result.add(1);
    }
    __result
}

#[inline]
pub unsafe fn transform_value_kind(
    mut __first: Ptr<ValueType>,
    __last: Ptr<ValueType>,
    mut __result: Ptr<ValueKind>,
    __op: impl Fn(ValueType) -> ValueKind + Copy,
) -> Ptr<ValueKind> {
    while __first != __last {
        *__result.m() = __op(*__first);
        __first = __first.add(1);
        __result = __result.add(1);
    }
    __result
}

#[inline]
pub unsafe fn transform_i8(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __result: __wrap_iter<Ptr<i8>>,
    __op: Option<unsafe fn(i8) -> i8>,
) -> __wrap_iter<Ptr<i8>> {
    while !eq_wrap_iter(__first, __last) {
        *__result.deref().m() = rt::known(__op)(*__first.deref());
        __first.inc();
        __result.inc();
    }
    __result
}

#[inline]
pub unsafe fn transform_i8_2(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __result: __wrap_iter<Ptr<i8>>,
    __op: Option<unsafe fn(u32) -> u32>,
) -> __wrap_iter<Ptr<i8>> {
    while !eq_wrap_iter(__first, __last) {
        *__result.deref().m() = rt::known(__op)(*__first.deref() as u32) as i8;
        __first.inc();
        __result.inc();
    }
    __result
}

#[inline]
pub unsafe fn transform_usize(
    mut __first1: Ptr<usize>,
    __last1: Ptr<usize>,
    mut __first2: Ptr<usize>,
    mut __result: Ptr<usize>,
    __binary_op: bit_or,
) -> Ptr<usize> {
    while __first1 != __last1 {
        *__result.m() = __binary_op.call(*__first1, *__first2);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
    __result
}

// unique

#[inline]
pub unsafe fn __unique(
    mut __first: Ptr<Variable>,
    __last: Ptr<Variable>,
    __pred: Ptr<__equal_to>,
) -> pair<Ptr<Variable>, Ptr<Variable>> {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_ptr(__first, __last, *__pred, proj);
    if __first != __last {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        i = i.add(1);
        while {
            i = i.add(1);
            i
        } != __last
        {
            if !__pred.call_variable(*__first, *i) {
                let from = IterOpsClassicAlgPolicy::__iter_move(i);
                __first = __first.add(1);
                let to = __first;
                *to.m() = *from;
            }
        }
        __first = __first.add(1);
        return pair::with_u1(__first, i);
    }
    pair::with_u1(__first, __first)
}

#[inline]
pub unsafe fn unique_with_pred(__first: Ptr<Variable>, __last: Ptr<Variable>, mut __pred: __equal_to) -> Ptr<Variable> {
    __unique(__first, __last, __pred.p()).first
}

#[inline]
pub unsafe fn unique(__first: Ptr<Variable>, __last: Ptr<Variable>) -> Ptr<Variable> {
    unique_with_pred(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __upper_bound(
    mut __first: __wrap_iter<Ptr<pair<i32, i32>>>,
    __last: __wrap_iter<Ptr<pair<i32, i32>>>,
    __value: Ptr<pair<i32, i32>>,
    __comp: Ptr<Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<pair<i32, i32>>> {
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if __invoke_fn_ref_4(*__comp, __value, __invoke_identity(*__proj, mid.deref())) {
            len = half_len;
        } else {
            __first = *mid.inc();
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn upper_bound_first_i32(
    __first: __wrap_iter<Ptr<pair<i32, i32>>>,
    __last: __wrap_iter<Ptr<pair<i32, i32>>>,
    __value: Ptr<pair<i32, i32>>,
    mut __comp: Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>,
) -> __wrap_iter<Ptr<pair<i32, i32>>> {
    __upper_bound(__first, __last, __value, __comp.p(), Ptr::to(&mut rt::zeroed!(__identity)))
}

#[inline]
pub unsafe fn upper_bound_first_usize(
    __first: __wrap_iter<Ptr<usize>>,
    __last: __wrap_iter<Ptr<usize>>,
    __value: Ptr<usize>,
    mut __comp: LessVoid,
) -> __wrap_iter<Ptr<usize>> {
    __upper_bound_wrap_iter(__first, __last, __value, __comp.p(), Ptr::to(&mut rt::zeroed!(__identity)))
}

#[inline]
pub unsafe fn upper_bound(
    __first: __wrap_iter<Ptr<usize>>,
    __last: __wrap_iter<Ptr<usize>>,
    __value: Ptr<usize>,
) -> __wrap_iter<Ptr<usize>> {
    upper_bound_first_usize(__first, __last, __value, rt::zeroed!(LessVoid))
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/algorithm.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
