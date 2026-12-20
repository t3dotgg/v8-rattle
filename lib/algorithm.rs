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
// From third_party/libc++/src/include/__algorithm/adjacent_find.h, third_party/libc++/src/include/__algorithm/all_of.h, third_party/libc++/src/include/__algorithm/any_of.h, third_party/libc++/src/include/__algorithm/binary_search.h, third_party/libc++/src/include/__algorithm/clamp.h, third_party/libc++/src/include/__algorithm/comp.h, third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/copy_backward.h, third_party/libc++/src/include/__algorithm/copy_if.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/count.h, third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/equal.h, third_party/libc++/src/include/__algorithm/fill.h, third_party/libc++/src/include/__algorithm/fill_n.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/find_end.h, third_party/libc++/src/include/__algorithm/find_first_of.h, third_party/libc++/src/include/__algorithm/find_if.h, third_party/libc++/src/include/__algorithm/for_each.h, third_party/libc++/src/include/__algorithm/generate.h, third_party/libc++/src/include/__algorithm/half_positive.h, third_party/libc++/src/include/__algorithm/in_out_result.h, third_party/libc++/src/include/__algorithm/includes.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/iter_swap.h, third_party/libc++/src/include/__algorithm/iterator_operations.h, third_party/libc++/src/include/__algorithm/lexicographical_compare.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/make_heap.h, third_party/libc++/src/include/__algorithm/max.h, third_party/libc++/src/include/__algorithm/max_element.h, third_party/libc++/src/include/__algorithm/min.h, third_party/libc++/src/include/__algorithm/min_element.h, third_party/libc++/src/include/__algorithm/mismatch.h, third_party/libc++/src/include/__algorithm/move.h, third_party/libc++/src/include/__algorithm/move_backward.h, third_party/libc++/src/include/__algorithm/none_of.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/partition.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/ranges_any_of.h, third_party/libc++/src/include/__algorithm/ranges_equal.h, third_party/libc++/src/include/__algorithm/ranges_fill.h, third_party/libc++/src/include/__algorithm/ranges_lower_bound.h, third_party/libc++/src/include/__algorithm/ranges_max_element.h, third_party/libc++/src/include/__algorithm/ranges_min_element.h, third_party/libc++/src/include/__algorithm/ranges_sort.h, third_party/libc++/src/include/__algorithm/ranges_transform.h, third_party/libc++/src/include/__algorithm/ranges_upper_bound.h, third_party/libc++/src/include/__algorithm/remove.h, third_party/libc++/src/include/__algorithm/remove_if.h, third_party/libc++/src/include/__algorithm/replace.h, third_party/libc++/src/include/__algorithm/reverse.h, third_party/libc++/src/include/__algorithm/rotate.h, third_party/libc++/src/include/__algorithm/search.h, third_party/libc++/src/include/__algorithm/set_intersection.h, third_party/libc++/src/include/__algorithm/shuffle.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/simd_utils.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/sort_heap.h, third_party/libc++/src/include/__algorithm/stable_sort.h, third_party/libc++/src/include/__algorithm/swap_ranges.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/unique.h, third_party/libc++/src/include/__algorithm/unique_copy.h, third_party/libc++/src/include/__algorithm/unwrap_iter.h, third_party/libc++/src/include/__algorithm/unwrap_range.h, third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
use crate::include::v8_platform::{IdleTask, Task};
use crate::lib::{deque, map, queue};
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseTrue, atomic};
use crate::lib::bit::{__bit_log2, __countr_zero};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering, lt_strong_ordering_2, strong_ordering};
use crate::lib::deque::__deque_iterator;
use crate::lib::functional::{RangesLess, __identity, greater, identity, less};
use crate::lib::hash_table::{HashNodeU32Usize, __hash_const_iterator, __hash_node, __hash_node_base};
use crate::lib::iterator::{
    ADVANCE, AddAssign, DISTANCE, ITER_MOVE, ITER_SWAP, IterSwapFn, MoveIteratorTask, NEXT, SpecializedAlgorithmStr,
    __advance, __distance, __fn, __next, __wrap_iter, back_insert_iterator, bidirectional_iterator_tag, cmp_ptr,
    eq_ptr, eq_reverse_iterator, eq_reverse_iterator_ptr, eq_wrap_iter, eq_wrap_iter_wrap_iter, forward_iterator_tag,
    insert_iterator, move_iterator, ne, next, ostreambuf_iterator, prev_with_n, random_access_iterator_tag,
    reverse_iterator, sub_wrap_iter, sub_wrap_iter_ptr_ptr,
};
use crate::lib::list::list;
use crate::lib::map::{MapIteratorU32U32, __map_const_iterator};
use crate::lib::memory::{
    __allocate_unique_temporary_buffer, __assume_valid_range, __assume_valid_range_ref, __construct_at,
    __construct_at_ptr_2, __destruct_n, __temporary_buffer_deleter, __to_address, allocator, default_delete,
    shared_ptr, unique_ptr, unique_ptr_2,
};
use crate::lib::span::span;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::{
    __constexpr_memchr_const, __constexpr_memcmp_equal, __constexpr_memcmp_equal_2, __constexpr_memmove,
    __constexpr_memmove_2, __constexpr_memmove_3, __constexpr_memmove_const, __constexpr_memmove_const_ptr,
    __constexpr_memmove_const_ptr_2, eq_str, string,
};
use crate::lib::string_view::{eq, string_view};
use crate::lib::tree::{
    GetValue, __tree_const_iterator, __tree_node, __tree_node_2, eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::tuple::{TupleListList, tuple_4};
use crate::lib::type_traits::{
    CallWithA, CallWithAlt, CallWithArgs, CallWithArgsAndArgs, CallWithPrefix, CallWithSeed, __invoke, __invoke_13,
    __invoke_14, __invoke_17, __invoke_18, __invoke_closure_2, __invoke_closure_3, __invoke_closure_5,
    __invoke_closure_u32, __invoke_f32, __invoke_f64, __invoke_find_generic_closure_ptr,
    __invoke_find_generic_closure_ref, __invoke_fn_ref, __invoke_identity, __invoke_identity_2, __invoke_pair,
    __invoke_ref_4, __invoke_ref_7, __invoke_ref_ref_ref, __invoke_string_2, __invoke_string_ref, __invoke_u16,
    __invoke_usize_ref, __to_unsigned_like, __to_unsigned_like_i32,
};
use crate::lib::unordered_map::{__hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::utility::{
    PairI32TreeConstIteratorI32, PairU8SpanU8, __element_count, eq_fn, integer_sequence_4, make_pair, pair, swap,
    swap_mut, swap_mut_3, swap_string,
};
use crate::lib::vector::vector;
use crate::opaque::{__single_iterator, __value_type};
use crate::src::base::logging::EqString;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::{Distance, SmallVector};
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_kna_map::{LeafNode, LeafNode_2, TreeNodeBase};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_iterator;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::copies::lib::algorithm::{__cond_swap, __partially_sorted_swap};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::mutate_command::PrintAuditClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::algorithm::{
    __count_str, __count_string, __floyd_sift_down_rarity_state_entry, __floyd_sift_down_reduce_closure,
    __introsort_reduce_closure, __partial_sort_impl_reduce_closure, __sift_down_reduce_closure,
    __sift_up_rarity_state_entry, __sift_up_reduce_closure, iter_swap_usize,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{BuilderSlot, PrivateName, Variable};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::ArgSpec;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::{OnAddedClosure, RarityStateEntry};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::members::ClassMemberPlanMember;
#[cfg(feature = "redline")]
use crate::experimental::redline::minimizer::minimizer::DataflowReducerReduceClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::ExploreMutatorMutateClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::ProbingMutatorMutateClosure_2;
#[cfg(feature = "redline")]
use crate::lib::type_traits::{__invoke_class_member_plan_member, __invoke_private_name, __invoke_private_name_ref};
#[cfg(feature = "shell")]
use crate::lib::hash_table::HashNodeCounter;
#[cfg(feature = "shell")]
use crate::lib::utility::PairStringHashValueTypeHashMapIteratorString;
#[cfg(feature = "shell")]
use crate::src::d8::copies::lib::iterator::ostream_iterator;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{Counter, SerializationData};
#[cfg(feature = "testing")]
use crate::lib::variant::UnionWasmValuePrintSymbol;
#[cfg(feature = "testing")]
use crate::test_::common::copies::lib::algorithm::{
    __floyd_sift_down_fn, __introsort_fn, __partial_sort_impl_fn, __sift_down_fn, __sift_up_fn,
};
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::PrintSymbol;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::TestSuiteRunClosure;
#[cfg(feature = "testing")]
use crate::tools::wasm::module_inspector::InstructionStatisticsEntry;
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::ClassFieldExpression;
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::algorithm::{
    __copy_move_unwrap_iters_extern_macro_reverse_iterator, __count_if, __find_if_contains_upper_case_closure,
    __find_if_expression_key_closure, __find_if_report_all_unused_macros_closure, __introsort_object_slot_kind,
    __introsort_string, __partial_sort_impl_object_slot_kind, __partial_sort_impl_string, __sift_down_object_slot_kind,
    __sift_down_string,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{ExternMacro, Method};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::ReportAllUnusedMacrosClosure;
#[cfg(feature = "torque_base")]
use crate::src::torque::layout_loader::ExpressionKeyClosure;
#[cfg(feature = "torque_base")]
use crate::src::torque::rust_generator::{NameOverloadsClosure, NameOverloadsClosure_2};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{ObjectSlotKind, Type};
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::ContainsUpperCaseClosure;
#[cfg(feature = "unittests")]
use crate::lib::iterator::{WrapIterI32, WrapIterU16, WrapIterU8Vector};
#[cfg(feature = "unittests")]
use crate::lib::type_traits::__invoke_memory_range;
#[cfg(feature = "unittests")]
use crate::lib::variant::VariantVariant;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::algorithm::{
    GenerateClosure, __all_of_regexp, __copy_move_unwrap_iters_bool, __count_i32_deque_iterator, __count_i32_ptr,
    __count_i8, __count_instruction_operand, __count_void, __floyd_sift_down_object,
    __floyd_sift_down_snapshot_scope_id, __half_inplace_merge_invert, __introsort_object,
    __introsort_snapshot_scope_id, __mismatch_vectorized, __partial_sort_impl_object,
    __partial_sort_impl_snapshot_scope_id, __sift_down_object, __sift_down_snapshot_scope_id, __sift_up_object,
    __sift_up_snapshot_scope_id, __sort_dispatch_i8, __unique_i8, __unique_string, equal_ptr_i32,
    iter_swap_state_transition,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant, TupleStringBasicStringCopyableAny,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{MockAvailableExpression, MockNodeInfo};
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    NextStateClosure, RegexpDFAEdge, StateTransition,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImplInput;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::sparse_array::IndexValue;
#[cfg(feature = "v8")]
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::{V8InspectorSessionInspectable, V8StackTraceId};
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, MaybeLocal};
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::{Global, PersistentBase};
#[cfg(feature = "v8")]
use crate::include::v8_profiler::EmbedderGraph;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::lib::random;
#[cfg(feature = "v8")]
use crate::lib::bit_reference::{
    SpecializedAlgorithmBitIteratorSingleIterator, __bit_iterator, __middle_mask, __trailing_mask, sub,
};
#[cfg(feature = "v8")]
use crate::lib::bitset::{__bitset, __bitset_1};
#[cfg(feature = "v8")]
use crate::lib::iterator::InsertIteratorHeapObjectHeader;
#[cfg(feature = "v8")]
use crate::lib::map::MapConstIteratorFieldInfo_2;
#[cfg(feature = "v8")]
use crate::lib::random::{
    Construct, __independent_bits_engine, uniform_int_distribution, uniform_int_distribution_param_type,
};
#[cfg(feature = "v8")]
use crate::lib::ranges::{BEGIN, END};
#[cfg(feature = "v8")]
use crate::lib::type_traits::{
    __invoke_allocation_observer_counter, __invoke_cached_script, __invoke_catch_case, __invoke_closure_4,
    __invoke_closure_8, __invoke_closure_op_index, __invoke_closure_use_position, __invoke_effect_handler,
    __invoke_elements_kind, __invoke_op_index, __invoke_op_index_2, __invoke_tree, __invoke_tree_ref,
    __invoke_turbofan_compilation_job, __invoke_use_interval, __invoke_value_type,
};
#[cfg(feature = "v8")]
use crate::lib::utility::{PairDefaultForegroundTaskRunnerNestability, PairString16, PairU8SpanDomainDispatcher};
#[cfg(feature = "v8")]
use crate::src::api::api::FastIterateArrayEntry;
#[cfg(feature = "v8")]
use crate::src::base::container_utils::{AllEqualClosureNodeUses, AllEqualClosureOpIndex, AllOfClosure, Sort};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::TurbofanCompilationJob;
#[cfg(feature = "v8")]
use crate::src::codegen::handler_table::LookupReturnIterator;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{Instruction, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionSchedulerScheduleClosure, InstructionSchedulerSchedulingQueuePopBestCandidateClosure,
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2, ScheduleGraphNode,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, CasesSortedByValueClosure};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    InactiveLiveRangeOrdering, LifetimePosition, LiveRange, LiveRangeOrdering, SlotUseKind, TopLevelLiveRange,
    UseInterval, UsePosition,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::simd_shuffle::AllInRangeOrTopBitSetClosure;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::LoopInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependency;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{MapRef, ObjectData, eq_object_ref};
#[cfg(feature = "v8")]
use crate::src::compiler::node::UsesConstIterator;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataInstr;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::ReduceInputGraphBranchClosure;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::KeyData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{EffectHandler, PhiOp, SwitchOpCase, VariableData};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableSnapshot, SnapshotTableSnapshotData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::copies::lib::algorithm;
#[cfg(feature = "v8")]
use crate::src::copies::lib::algorithm::{
    MaxElementCallClosure, ProjectedPred, UpperBoundCallClosure, __all_of_with_last_bool,
    __all_of_with_last_const_iterator, __all_of_with_last_context_worklist_pair, __all_of_with_last_free_list_entry,
    __all_of_with_last_op_index, __all_of_with_last_u8, __all_of_with_last_usize_empty_closure,
    __all_of_with_last_usize_usize, __any_of_with_last_value_node_tuple, __copy_backward_impl,
    __copy_move_unwrap_iters_default_foreground_task_runner_nestability_deque_iterator_move_backward_impl,
    __copy_move_unwrap_iters_default_foreground_task_runner_nestability_deque_iterator_move_impl,
    __copy_move_unwrap_iters_default_foreground_task_runner_nestability_ptr_move_backward_impl,
    __copy_move_unwrap_iters_default_foreground_task_runner_nestability_ptr_move_impl,
    __copy_move_unwrap_iters_turbofan_compilation_job_deque_iterator_move_backward_impl,
    __copy_move_unwrap_iters_turbofan_compilation_job_deque_iterator_move_impl,
    __copy_move_unwrap_iters_turbofan_compilation_job_ptr_move_backward_impl,
    __copy_move_unwrap_iters_turbofan_compilation_job_ptr_move_impl, __count_bitset, __count_builtin, __count_op_index,
    __count_u8, __count_value_type, __equal_iter_impl_machine_type, __equal_iter_impl_node, __fill_n_u32_atomic,
    __fill_n_u32_ptr_u32, __fill_n_u8_u32, __fill_n_value_type, __find_if_const_iterator_find_generic_closure,
    __find_if_map_ref_find_generic_closure, __find_vectorized_u16, __find_vectorized_usize,
    __find_vectorized_usize_const, __floyd_sift_down_big_unit, __floyd_sift_down_break_location,
    __floyd_sift_down_capture, __floyd_sift_down_compilation_dependency, __floyd_sift_down_f32_ptr,
    __floyd_sift_down_f32_unaligned_slot_fn, __floyd_sift_down_f32_unaligned_slot_void, __floyd_sift_down_f64_ptr,
    __floyd_sift_down_f64_unaligned_slot_fn, __floyd_sift_down_f64_unaligned_slot_void, __floyd_sift_down_i16_ptr,
    __floyd_sift_down_i16_unaligned_slot_fn, __floyd_sift_down_i16_unaligned_slot_void, __floyd_sift_down_i32_ptr_fn,
    __floyd_sift_down_i32_unaligned_slot_fn, __floyd_sift_down_i32_unaligned_slot_void, __floyd_sift_down_i8_ptr,
    __floyd_sift_down_i8_unaligned_slot_fn, __floyd_sift_down_i8_unaligned_slot_void, __floyd_sift_down_inlining_tree,
    __floyd_sift_down_isize_ptr, __floyd_sift_down_isize_unaligned_slot_fn,
    __floyd_sift_down_isize_unaligned_slot_void, __floyd_sift_down_live_range, __floyd_sift_down_maglev_call_site_info,
    __floyd_sift_down_nonblocking_priority_unit, __floyd_sift_down_object_data_ptr,
    __floyd_sift_down_shared_function_info_and_count, __floyd_sift_down_string_2,
    __floyd_sift_down_top_level_live_range, __floyd_sift_down_u16_fn, __floyd_sift_down_u16_void,
    __floyd_sift_down_u32_ptr_fn, __floyd_sift_down_u32_unaligned_slot_fn, __floyd_sift_down_u32_unaligned_slot_void,
    __floyd_sift_down_u8_ptr, __floyd_sift_down_u8_unaligned_slot_fn, __floyd_sift_down_u8_unaligned_slot_void,
    __floyd_sift_down_usize_pair_void, __floyd_sift_down_usize_ptr, __floyd_sift_down_usize_unaligned_slot_fn,
    __floyd_sift_down_usize_unaligned_slot_void, __floyd_sift_down_void,
    __half_inplace_merge_reduce_input_graph_branch_closure,
    __half_inplace_merge_reduce_input_graph_branch_closure_invert, __half_inplace_merge_u8,
    __insertion_sort_break_location, __insertion_sort_incomplete_break_location,
    __insertion_sort_unguarded_break_location, __introsort_capture, __introsort_compilation_dependency,
    __introsort_f32_ptr, __introsort_f32_unaligned_slot_fn, __introsort_f32_unaligned_slot_void, __introsort_f64_ptr,
    __introsort_f64_unaligned_slot_fn, __introsort_f64_unaligned_slot_void, __introsort_i16_ptr,
    __introsort_i16_unaligned_slot_fn, __introsort_i16_unaligned_slot_void, __introsort_i32_ptr_fn,
    __introsort_i32_ptr_i32_greater, __introsort_i32_unaligned_slot_fn, __introsort_i32_unaligned_slot_void,
    __introsort_i8_ptr, __introsort_i8_unaligned_slot_fn, __introsort_i8_unaligned_slot_void, __introsort_isize_ptr,
    __introsort_isize_unaligned_slot_fn, __introsort_isize_unaligned_slot_void, __introsort_live_range,
    __introsort_loop_info, __introsort_object_data_ptr, __introsort_shared_function_info_and_count,
    __introsort_top_level_live_range, __introsort_u16_fn, __introsort_u16_void, __introsort_u32_ptr_fn,
    __introsort_u32_unaligned_slot_fn, __introsort_u32_unaligned_slot_void, __introsort_u8_ptr,
    __introsort_u8_unaligned_slot_fn, __introsort_u8_unaligned_slot_void, __introsort_usize_pair_void,
    __introsort_usize_ptr, __introsort_usize_unaligned_slot_fn, __introsort_usize_unaligned_slot_void,
    __introsort_void, __lower_bound_bisecting_lookup_return_iterator, __lower_bound_bisecting_loop_info_call_closure,
    __lower_bound_bisecting_loop_info_less, __lower_bound_bisecting_trapping_instruction_data,
    __lower_bound_switch_op_case, __max_element_canonical_type_index, __max_element_store_observability,
    __max_element_str, __mismatch_vectorized_str, __mismatch_vectorized_u16, __move_i32,
    __partial_sort_impl_break_location, __partial_sort_impl_capture, __partial_sort_impl_compilation_dependency,
    __partial_sort_impl_f32_ptr, __partial_sort_impl_f32_unaligned_slot_fn,
    __partial_sort_impl_f32_unaligned_slot_void, __partial_sort_impl_f64_ptr,
    __partial_sort_impl_f64_unaligned_slot_fn, __partial_sort_impl_f64_unaligned_slot_void,
    __partial_sort_impl_i16_ptr, __partial_sort_impl_i16_unaligned_slot_fn,
    __partial_sort_impl_i16_unaligned_slot_void, __partial_sort_impl_i32_ptr_fn,
    __partial_sort_impl_i32_ptr_i32_greater, __partial_sort_impl_i32_unaligned_slot_fn,
    __partial_sort_impl_i32_unaligned_slot_void, __partial_sort_impl_i8_ptr, __partial_sort_impl_i8_unaligned_slot_fn,
    __partial_sort_impl_i8_unaligned_slot_void, __partial_sort_impl_isize_ptr,
    __partial_sort_impl_isize_unaligned_slot_fn, __partial_sort_impl_isize_unaligned_slot_void,
    __partial_sort_impl_live_range, __partial_sort_impl_loop_info, __partial_sort_impl_object_data_ptr,
    __partial_sort_impl_shared_function_info_and_count, __partial_sort_impl_string_2,
    __partial_sort_impl_top_level_live_range, __partial_sort_impl_u16_fn, __partial_sort_impl_u16_void,
    __partial_sort_impl_u32_ptr_fn, __partial_sort_impl_u32_unaligned_slot_fn,
    __partial_sort_impl_u32_unaligned_slot_void, __partial_sort_impl_u8_ptr, __partial_sort_impl_u8_unaligned_slot_fn,
    __partial_sort_impl_u8_unaligned_slot_void, __partial_sort_impl_usize_pair_void, __partial_sort_impl_usize_ptr,
    __partial_sort_impl_usize_unaligned_slot_fn, __partial_sort_impl_usize_unaligned_slot_void,
    __partial_sort_impl_void, __partition_with_equals_on_left_break_location,
    __partition_with_equals_on_right_break_location, __pop_heap_delayed_entry_compare, __sift_down_break_location,
    __sift_down_capture, __sift_down_compilation_dependency, __sift_down_f32_ptr_assume_both_children,
    __sift_down_f32_unaligned_slot_assume_both_children_fn, __sift_down_f32_unaligned_slot_assume_both_children_void,
    __sift_down_f64_ptr_assume_both_children, __sift_down_f64_unaligned_slot_assume_both_children_fn,
    __sift_down_f64_unaligned_slot_assume_both_children_void, __sift_down_i16_ptr_assume_both_children,
    __sift_down_i16_unaligned_slot_assume_both_children_fn, __sift_down_i16_unaligned_slot_assume_both_children_void,
    __sift_down_i32_ptr_fn_assume_both_children, __sift_down_i32_ptr_i32_greater_assume_both_children,
    __sift_down_i32_unaligned_slot_assume_both_children_fn, __sift_down_i32_unaligned_slot_assume_both_children_void,
    __sift_down_i8_ptr_assume_both_children, __sift_down_i8_unaligned_slot_assume_both_children_fn,
    __sift_down_i8_unaligned_slot_assume_both_children_void, __sift_down_isize_ptr_assume_both_children,
    __sift_down_isize_unaligned_slot_assume_both_children_fn,
    __sift_down_isize_unaligned_slot_assume_both_children_void, __sift_down_live_range, __sift_down_loop_info,
    __sift_down_maglev_call_site_info, __sift_down_object_data_ptr, __sift_down_shared_function_info_and_count,
    __sift_down_top_level_live_range, __sift_down_u16_assume_both_children_fn,
    __sift_down_u16_assume_both_children_void, __sift_down_u32_ptr_assume_both_children_fn,
    __sift_down_u32_unaligned_slot_assume_both_children_fn, __sift_down_u32_unaligned_slot_assume_both_children_void,
    __sift_down_u8_ptr_assume_both_children, __sift_down_u8_unaligned_slot_assume_both_children_fn,
    __sift_down_u8_unaligned_slot_assume_both_children_void, __sift_down_usize_pair_void,
    __sift_down_usize_ptr_assume_both_children, __sift_down_usize_unaligned_slot_assume_both_children_fn,
    __sift_down_usize_unaligned_slot_assume_both_children_void, __sift_down_void, __sift_up_big_unit,
    __sift_up_break_location, __sift_up_capture, __sift_up_compilation_dependency, __sift_up_delayed_entry,
    __sift_up_f32_ptr, __sift_up_f32_unaligned_slot_fn, __sift_up_f32_unaligned_slot_void, __sift_up_f64_ptr,
    __sift_up_f64_unaligned_slot_fn, __sift_up_f64_unaligned_slot_void, __sift_up_i16_ptr,
    __sift_up_i16_unaligned_slot_fn, __sift_up_i16_unaligned_slot_void, __sift_up_i32_ptr_fn,
    __sift_up_i32_ptr_i32_greater, __sift_up_i32_unaligned_slot_fn, __sift_up_i32_unaligned_slot_void,
    __sift_up_i8_ptr, __sift_up_i8_unaligned_slot_fn, __sift_up_i8_unaligned_slot_void, __sift_up_inlining_tree,
    __sift_up_isize_ptr, __sift_up_isize_unaligned_slot_fn, __sift_up_isize_unaligned_slot_void, __sift_up_live_range,
    __sift_up_maglev_call_site_info, __sift_up_nonblocking_priority_unit, __sift_up_object_data_ptr,
    __sift_up_shared_function_info_and_count, __sift_up_string_2, __sift_up_top_level_live_range, __sift_up_u16_fn,
    __sift_up_u16_void, __sift_up_u32_ptr_fn, __sift_up_u32_unaligned_slot_fn, __sift_up_u32_unaligned_slot_void,
    __sift_up_u8_ptr, __sift_up_u8_unaligned_slot_fn, __sift_up_u8_unaligned_slot_void, __sift_up_usize_pair_void,
    __sift_up_usize_ptr, __sift_up_usize_unaligned_slot_fn, __sift_up_usize_unaligned_slot_void, __sift_up_void,
    __sort_dispatch_ptr_f32, __sort_dispatch_ptr_f64, __sort_dispatch_ptr_i16, __sort_dispatch_ptr_i32,
    __sort_dispatch_ptr_isize, __sort_dispatch_ptr_u16, __sort_dispatch_ptr_u32, __sort_dispatch_ptr_u8,
    __sort_dispatch_ptr_usize, __stable_sort_decode_export_section_closure,
    __stable_sort_reduce_input_graph_branch_closure, __unique_f32, __unique_f32_wrap_iter, __unique_f64,
    __unique_f64_wrap_iter, __unique_i32, __unique_u32, __unique_u32_wrap_iter, __unique_usize,
    __unique_usize_wrap_iter, __upper_bound_fn, __upper_bound_try_find_node_closure, __upper_bound_void,
    binary_search_i32, binary_search_i32_wrap_iter, binary_search_i32_wrap_iter_2, clamp_f64, clamp_u32, clamp_usize,
    iter_swap_atomic_slot, max_elements_kind, max_f64, max_i32, max_i32_flag_value, max_lifetime_position,
    max_slot_use_kind, max_time_delta, max_usize, min_f64, min_i32, min_lifetime_position, min_marking_type,
    min_sweeping_type, min_usize,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::bit::{__bit_log2_u32, __popcount_usize};
#[cfg(feature = "v8")]
use crate::src::copies::lib::functional::logical_not;
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::TupleValueNode;
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::{integer_sequence_16, integer_sequence_32};
#[cfg(feature = "v8")]
use crate::src::debug::debug::BreakLocation;
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::{CoverageBlock, SharedFunctionInfoAndCount};
#[cfg(feature = "v8")]
use crate::src::execution::frames::FrameSummary;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::flags::flags::FlagValue;
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::{GetNodeBoundsClosure, TryFindNodeClosure};
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserverCounter;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::free_list::{FreeListEntry, FreeListIsEmptyClosure};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::{ContextWorklistPair, MarkingWorklistsIsEmptyClosure};
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::ObjectStatsObjectData;
#[cfg(feature = "v8")]
use crate::src::heap::spaces::PageIterator;
#[cfg(feature = "v8")]
use crate::src::ic::stub_cache::StubCacheEntry;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::V8ConsoleMessage;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::CachedScript;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::{DelayedEntry, DelayedEntryCompare};
#[cfg(feature = "v8")]
use crate::src::logging::metrics::DelayedEventBase;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevCallSiteInfo, MaglevGraphBuilder, MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_interpreter_frame_state::WritesContextSlotOffsetClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{Field, Node, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{AvailableExpression, NodeInfo};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{FlushNodesToBlockClosure, SubgraphBaseVariable};
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::{slots, slots_atomic};
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStore;
#[cfg(feature = "v8")]
use crate::src::objects::dictionary::{DetailsAt, Dictionary, EnumIndexComparator};
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::NumberFormatSpan;
#[cfg(feature = "v8")]
use crate::src::objects::module::{InState2, ModuleStatus};
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Undefined;
#[cfg(feature = "v8")]
use crate::src::objects::slots::{
    SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE, SlotBase, UnalignedSlot, UnalignedSlotReference, sub_2,
};
#[cfg(feature = "v8")]
use crate::src::objects::slots_atomic::{AtomicSlot, AtomicSlotReference};
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::Tagged;
#[cfg(feature = "v8")]
use crate::src::objects::templates::NewInstanceClosure;
#[cfg(feature = "v8")]
use crate::src::objects::union::{Union, Union3};
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CpuProfile, SourcePositionTuple};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp::CaptureIndexLess;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, Tree};
#[cfg(feature = "v8")]
use crate::src::snapshot::sort_builtins::BuiltinDensitySlot;
#[cfg(feature = "v8")]
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
#[cfg(feature = "v8")]
use crate::src::utils::sparse_bit_vector::EmptyClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlotsSlot;
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEventCallback;
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::CatchCase;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::{InliningTree, TreeNodeOrdering};
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{BigUnit, NonblockingPriorityUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder_impl::DecodeExportSectionClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::WasmCode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::{DebugSideTableEntry, EntryPositionLess};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::WasmExport;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSetConstIterator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::StableSortClosure;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::{DomainDispatcher, FirstLessThan};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::time::time::Time;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::hash_table::__hash_iterator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::MapConstIteratorUsizeString;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::TupleList;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_map::__hash_map_iterator;
#[cfg(not(feature = "libv8.so"))]
use crate::opaque::UntracedMemberTag;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Environment;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::NoWriteBarrierPolicy;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::member::BasicMember;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, __traits_2, variant_2,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::TaggedObject;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_flags::Flag;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::sparse_bit_vector::SparseBitVectorIterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

#[inline]
pub unsafe fn __adjacent_find_ptr<T: Copy>(
    mut __first: *mut T,
    __last: *mut T,
    __pred: __equal_to,
    __proj: __identity,
) -> *mut T
where
    __equal_to: Invoke<T, *mut T, *mut T>,
{
    if __first == __last {
        return __first;
    }
    let mut i = __first;
    while {
        i = i.add(1);
        i
    } != __last
    {
        if <__equal_to as Invoke<T, *mut T, *mut T>>::__invoke(
            __pred,
            *__invoke_identity::<*mut T>(__proj, __first),
            *__invoke_identity::<*mut T>(__proj, i),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find<T: Copy>(
    mut __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter<*mut T>
where
    __equal_to: Invoke<T, *mut T, *mut T>,
{
    if eq_wrap_iter::<T>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !eq_wrap_iter::<T>(*__wrap_iter::<*mut T>::inc(&raw mut i), __last) {
        if <__equal_to as Invoke<T, *mut T, *mut T>>::__invoke(
            __pred,
            *__invoke_identity::<*mut T>(__proj, __first.deref()),
            *__invoke_identity::<*mut T>(__proj, i.deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

pub trait Invoke<T, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: __equal_to, __args_2: T, __args_3: T) -> bool;
}

#[inline]
pub unsafe fn __all_of_str(
    __first: *const u8,
    __last: *const u8,
    __pred: impl Fn(u8) -> bool + Copy,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: u8| !__invoke_closure_2(__pred, __arg);
    !__any_of_str(__first, __last, __negated_pred, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __all_of(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: impl Fn(V<Any>) -> bool + Copy,
    __proj: *mut __identity,
) -> bool {
    let __negated_pred = move |__arg: OpIndex| !__invoke_op_index_2(__pred, __arg);
    !__any_of_op_index(__first, __last, __negated_pred, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __all_of_value_type(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: impl Fn(ValueType) -> bool + Copy,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: ValueType| !__invoke_value_type(__pred, __arg);
    !__any_of_value_type(__first, __last, __negated_pred, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __all_of_2<_Pred: Copy>(
    __first: __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>,
    __last: __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>,
    __pred: *mut _Pred,
    __proj: __identity,
) -> bool
where
    _Pred: CallWithArgsAndArgs<ElementsKind, bool, ElementsKind, (), 0, 0, 0>,
{
    let __negated_pred =
        move |__arg: ElementsKind| !__invoke_17::<_Pred, ElementsKind, bool, ElementsKind, (), 0, 0, 0>(__pred, __arg);
    !__any_of_elements_kind(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_str_wrap_iter_2(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __pred: impl Fn(i8) -> bool + Copy,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: i8| !__invoke_closure_5(__pred, __arg);
    !__any_of_str_wrap_iter_2(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_str_wrap_iter(
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    __pred: impl Fn(u8) -> bool + Copy,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: u8| !__invoke_closure_2(__pred, __arg);
    !__any_of_str_wrap_iter(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_u32(
    __first: *mut u32,
    __last: *mut u32,
    __pred: impl Fn(u32) -> bool + Copy,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: u32| !__invoke_closure_3(__pred, __arg);
    !__any_of_u32(__first, __last, __negated_pred, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __all_of_const_iterator(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: impl Fn(MapRef) -> bool + Copy,
    __proj: *mut __identity,
) -> bool {
    let __negated_pred = move |__arg: MapRef| !__invoke_closure_4(__pred, __arg);
    !__any_of(__first, __last, __negated_pred, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __all_of_all_of_instance_types_unsafe_closure<_Pred: Copy>(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: *mut _Pred,
    __proj: *mut __identity,
) -> bool
where
    _Pred: CallWithSeed<MapRef, bool, 0, 0>,
{
    let __negated_pred = move |__arg: MapRef| !__invoke_ref_7::<_Pred, MapRef, bool, 0, 0>(__pred, __arg);
    !__any_of(__first, __last, __negated_pred, __proj)
}

#[cfg(feature = "v8")]
rt::forward!(*const bool as AllOf<AllOfClosure>: __all_of(__first: Self, __last: Self, __pred: *mut AllOfClosure, __proj: __identity) -> bool = __all_of_with_last_bool);
#[cfg(feature = "v8")]
rt::forward!(*const usize as AllOf<EmptyClosure>: __all_of(__first: Self, __last: Self, __pred: *mut EmptyClosure, __proj: __identity) -> bool = __all_of_with_last_usize_empty_closure);
#[cfg(feature = "v8")]
rt::forward!(*const OpIndex as AllOf<AllEqualClosureOpIndex>: __all_of(__first: Self, __last: Self, __pred: *mut AllEqualClosureOpIndex, __proj: __identity) -> bool = __all_of_with_last_op_index);
#[cfg(feature = "unittests")]
rt::forward!(*mut *mut Regexp as AllOfRegexp<Option<unsafe fn(*mut Regexp) -> bool>>: __all_of(__first: Self, __last: Self, __pred: *mut Option<unsafe fn(*mut Regexp) -> bool>, __proj: *mut __identity) -> bool = __all_of_regexp);

#[cfg(feature = "v8")]
impl<_Pred: Copy> AllOf<_Pred> for __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>
where
    _Pred: CallWithArgsAndArgs<ElementsKind, bool, ElementsKind, (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn __all_of(__first: Self, __last: Self, __pred: *mut _Pred, __proj: __identity) -> bool {
        __all_of_2::<_Pred>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const ContextWorklistPair> as AllOfRegexp<MarkingWorklistsIsEmptyClosure>: __all_of(__first: Self, __last: Self, __pred: *mut MarkingWorklistsIsEmptyClosure, __proj: *mut __identity) -> bool = __all_of_with_last_context_worklist_pair);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const *mut FreeListEntry> as AllOf<FreeListIsEmptyClosure>: __all_of(__first: Self, __last: Self, __pred: *mut FreeListIsEmptyClosure, __proj: __identity) -> bool = __all_of_with_last_free_list_entry);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut u8> as AllOf<AllInRangeOrTopBitSetClosure>: __all_of(__first: Self, __last: Self, __pred: *mut AllInRangeOrTopBitSetClosure, __proj: __identity) -> bool = __all_of_with_last_u8);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as AllOf<logical_not>: __all_of(__first: Self, __last: Self, __pred: *mut logical_not, __proj: __identity) -> bool = __all_of_with_last_usize_usize);
#[cfg(feature = "v8")]
rt::forward!(UsesConstIterator as AllOf<AllEqualClosureNodeUses>: __all_of(__first: Self, __last: Self, __pred: *mut AllEqualClosureNodeUses, __proj: __identity) -> bool = __all_of_with_last_const_iterator);

pub trait AllOf<_Pred>: Sized {
    unsafe fn __all_of(__first: Self, __last: Self, __pred: *mut _Pred, __proj: __identity) -> bool;
}

pub trait AllOfRegexp<_Pred>: Sized {
    unsafe fn __all_of(__first: Self, __last: Self, __pred: *mut _Pred, __proj: *mut __identity) -> bool;
}

#[inline]
pub unsafe fn all_of<_InputIterator: Copy, _Predicate: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    mut __pred: _Predicate,
) -> bool
where
    _InputIterator: AllOf<_Predicate>,
{
    let proj = rt::room!(__identity);
    <_InputIterator as AllOf<_Predicate>>::__all_of(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_str(__first: *const u8, __last: *const u8, __pred: impl Fn(u8) -> bool + Copy) -> bool {
    let proj = rt::room!(__identity);
    __all_of_str(__first, __last, __pred, proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn all_of_op_index(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: impl Fn(V<Any>) -> bool + Copy,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of(__first, __last, __pred, &raw mut proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn all_of_value_type(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: impl Fn(ValueType) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_value_type(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn all_of_2<_InputIterator: Copy, _Predicate: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    mut __pred: _Predicate,
) -> bool
where
    _InputIterator: AllOfRegexp<_Predicate>,
{
    let mut proj = rt::room!(__identity);
    <_InputIterator as AllOfRegexp<_Predicate>>::__all_of(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of_str_wrap_iter_2(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __pred: impl Fn(i8) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_str_wrap_iter_2(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn all_of_str_wrap_iter(
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    __pred: impl Fn(u8) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_str_wrap_iter(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn all_of_u32(__first: *mut u32, __last: *mut u32, __pred: impl Fn(u32) -> bool + Copy) -> bool {
    let proj = rt::room!(__identity);
    __all_of_u32(__first, __last, __pred, proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn all_of_const_iterator(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: impl Fn(MapRef) -> bool + Copy,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator(__first, __last, __pred, &raw mut proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn all_of_all_of_instance_types_unsafe_closure<_Predicate: Copy>(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: *mut _Predicate,
) -> bool
where
    _Predicate: CallWithSeed<MapRef, bool, 0, 0>,
{
    let mut proj = rt::room!(__identity);
    __all_of_all_of_instance_types_unsafe_closure::<_Predicate>(__first, __last, __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __any_of_str(
    __first: *const u8,
    __last: *const u8,
    __pred: impl Fn(u8) -> bool + Copy,
    __proj: __identity,
) -> bool {
    __find_if_str_ref(__first, __last, __pred, __proj) != __last
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __any_of_op_index(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: impl Fn(OpIndex) -> bool + Copy,
    __proj: *mut __identity,
) -> bool {
    __find_if_op_index(__first, __last, __pred, __proj) != __last
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __any_of_value_type(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: impl Fn(ValueType) -> bool + Copy,
    __proj: __identity,
) -> bool {
    __find_if_value_type(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_2<_Iter: Copy, _Pred: Copy, T: Copy, U: Copy>(
    __first: _Iter,
    __last: _Iter,
    __pred: *mut _Pred,
    __proj: T,
) -> bool
where
    _Iter: EqString<U> + FindIfUsize<_Pred, T, *mut _Pred, *mut __identity>,
{
    !<_Iter as EqString<U>>::eq(
        <_Iter as FindIfUsize<_Pred, T, *mut _Pred, *mut __identity>>::__find_if(__first, __last, __pred, __proj),
        __last,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __any_of_elements_kind(
    __first: __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>,
    __last: __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>,
    __pred: impl Fn(ElementsKind) -> bool + Copy,
    __proj: __identity,
) -> bool {
    ne_tree_const_iterator::<ElementsKind, __tree_node_2<ElementsKind>>(
        __find_if_elements_kind(__first, __last, __pred, __proj),
        __last,
    )
}

#[inline]
pub unsafe fn __any_of_str_wrap_iter_2(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __pred: impl Fn(i8) -> bool + Copy,
    __proj: __identity,
) -> bool {
    !eq_wrap_iter_wrap_iter::<i8>(__find_if_str_wrap_iter_2(__first, __last, __pred, __proj), __last)
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __any_of_class_member_plan_member(
    __first: __wrap_iter<*const ClassMemberPlanMember>,
    __last: __wrap_iter<*const ClassMemberPlanMember>,
    __pred: impl Fn(*const ClassMemberPlanMember) -> bool + Copy,
    __proj: __identity,
) -> bool {
    !eq_wrap_iter_wrap_iter::<ClassMemberPlanMember>(
        __find_if_class_member_plan_member(__first, __last, __pred, __proj),
        __last,
    )
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __any_of_private_name(
    __first: __wrap_iter<*const PrivateName>,
    __last: __wrap_iter<*const PrivateName>,
    __pred: impl Fn(*const PrivateName) -> bool + Copy,
    __proj: __identity,
) -> bool {
    !eq_wrap_iter_wrap_iter::<PrivateName>(__find_if_private_name_identity(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_string(
    __first: __wrap_iter<*const string>,
    __last: __wrap_iter<*const string>,
    __pred: impl Fn(*const string) -> bool + Copy,
    __proj: __identity,
) -> bool {
    !eq_wrap_iter_wrap_iter::<string>(__find_if_string_wrap_iter(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_str_wrap_iter(
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    __pred: impl Fn(u8) -> bool + Copy,
    __proj: __identity,
) -> bool {
    !eq_wrap_iter_wrap_iter::<u8>(__find_if_str_wrap_iter(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_u32(
    __first: *mut u32,
    __last: *mut u32,
    __pred: impl Fn(u32) -> bool + Copy,
    __proj: __identity,
) -> bool {
    __find_if_u32(__first, __last, __pred, __proj) != __last
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __any_of(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: impl Fn(MapRef) -> bool + Copy,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_identity(__first, __last, __pred, __proj).ne(__last)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __any_of_const_iterator<_Pred: Copy>(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: *mut _Pred,
    __proj: *mut __identity,
) -> bool
where
    _Pred: CallWithSeed<MapRef, bool, 0, 0>,
{
    __find_if_const_iterator_ref::<_Pred>(__first, __last, __pred, __proj).ne(__last)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __any_of_catch_case(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    __pred: impl Fn(*const CatchCase) -> bool + Copy,
    __proj: __identity,
) -> bool {
    __find_if_catch_case(__first, __last, __pred, __proj) != __last
}

pub trait FindIfUsize<T, U, _Pred, _Proj>: Sized {
    unsafe fn __find_if(__first: Self, __last: Self, __pred: _Pred, __proj: U) -> Self;
}

impl<T: Copy> AnyOf<T, *mut __identity> for __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeU32Usize>>
where
    T: CallWithArgsAndArgs<pair<usize, u32>, bool, pair<usize, u32>, (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: *mut T, __proj: *mut __identity) -> bool {
        __any_of_2::<
            __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeU32Usize>>,
            T,
            *mut __identity,
            __hash_const_iterator<*mut HashNodeU32Usize>,
        >(__first, __last, __pred, __proj)
    }
}

impl<T: Copy, U: Copy, V: Copy> AnyOf<T, U> for __wrap_iter<V>
where
    Self: EqString<V> + FindIfUsize<T, U, *mut T, *mut __identity>,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: *mut T, __proj: U) -> bool {
        __any_of_2::<__wrap_iter<V>, T, U, V>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__tree_const_iterator<TupleValueNode, *mut __tree_node<TupleValueNode, TupleValueNode>> as AnyOf<WritesContextSlotOffsetClosure, __identity>: __any_of(__first: Self, __last: Self, __pred: *mut WritesContextSlotOffsetClosure, __proj: __identity) -> bool = __any_of_with_last_value_node_tuple);

#[cfg(feature = "v8")]
impl<_Pred: Copy> AnyOf<_Pred, *mut __identity> for ZoneCompactSetConstIterator
where
    _Pred: CallWithSeed<MapRef, bool, 0, 0>,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: *mut _Pred, __proj: *mut __identity) -> bool {
        __any_of_const_iterator::<_Pred>(__first, __last, __pred, __proj)
    }
}

pub trait AnyOf<_Pred, T>: Sized {
    unsafe fn __any_of(__first: Self, __last: Self, __pred: *mut _Pred, __proj: T) -> bool;
}

#[inline]
pub unsafe fn any_of<_InputIterator: Copy, _Predicate: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    mut __pred: _Predicate,
) -> bool
where
    _InputIterator: AnyOf<_Predicate, *mut __identity>,
{
    let mut proj = rt::room!(__identity);
    <_InputIterator as AnyOf<_Predicate, *mut __identity>>::__any_of(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_2<_InputIterator: Copy, _Predicate: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    mut __pred: _Predicate,
) -> bool
where
    _InputIterator: AnyOf<_Predicate, __identity>,
{
    let proj = rt::room!(__identity);
    <_InputIterator as AnyOf<_Predicate, __identity>>::__any_of(__first, __last, &raw mut __pred, proj)
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn any_of_class_member_plan_member(
    __first: __wrap_iter<*const ClassMemberPlanMember>,
    __last: __wrap_iter<*const ClassMemberPlanMember>,
    __pred: impl Fn(*const ClassMemberPlanMember) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_class_member_plan_member(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn any_of_string(
    __first: __wrap_iter<*const string>,
    __last: __wrap_iter<*const string>,
    __pred: impl Fn(*const string) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_string(__first, __last, __pred, proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn any_of_const_iterator(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: impl Fn(MapRef) -> bool + Copy,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of(__first, __last, __pred, &raw mut proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn any_of_catch_case(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    __pred: impl Fn(*const CatchCase) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_catch_case(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn binary_search_ptr<T: Copy>(
    mut __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *mut T,
    mut __comp: LessVoid,
) -> bool {
    __first = lower_bound_with_comp_ref::<*mut *mut T, *mut T, LessVoid>(__first, __last, __value, &raw mut __comp);
    __first != __last && !__comp.call_ptr::<T>(*__value, *__first)
}

#[cfg(feature = "v8")]
rt::forward!(*const i32 as BinarySearch<i32>: binary_search(__first: Self, __last: Self, __value: Self, __comp: LessVoid) -> bool = binary_search_i32);

impl<T: Copy> BinarySearch<*mut T> for *mut *mut T {
    #[inline(always)]
    unsafe fn binary_search(__first: Self, __last: Self, __value: *const *mut T, __comp: LessVoid) -> bool {
        binary_search_ptr::<T>(__first, __last, __value, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const i32> as BinarySearch<i32>: binary_search(__first: Self, __last: Self, __value: *const i32, __comp: LessVoid) -> bool = binary_search_i32_wrap_iter);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut i32> as BinarySearch<i32>: binary_search(__first: Self, __last: Self, __value: *const i32, __comp: LessVoid) -> bool = binary_search_i32_wrap_iter_2);

pub trait BinarySearch<_Tp>: Sized {
    unsafe fn binary_search(__first: Self, __last: Self, __value: *const _Tp, __comp: LessVoid) -> bool;
}

#[inline]
pub unsafe fn binary_search<_ForwardIterator: Copy, _Tp: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: *const _Tp,
) -> bool
where
    _ForwardIterator: BinarySearch<_Tp>,
{
    <_ForwardIterator as BinarySearch<_Tp>>::binary_search(__first, __last, __value, rt::zeroed!(LessVoid))
}

#[cfg(feature = "v8")]
rt::forward!(*const f64 as Clamp: clamp(__v: Self, __lo: Self, __hi: Self, __comp: LessVoid) -> Self = clamp_f64);
#[cfg(feature = "v8")]
rt::forward!(*const u32 as Clamp: clamp(__v: Self, __lo: Self, __hi: Self, __comp: LessVoid) -> Self = clamp_u32);
#[cfg(feature = "v8")]
rt::forward!(*const usize as Clamp: clamp(__v: Self, __lo: Self, __hi: Self, __comp: LessVoid) -> Self = clamp_usize);

pub trait Clamp: Sized {
    unsafe fn clamp(__v: Self, __lo: Self, __hi: Self, __comp: LessVoid) -> Self;
}

#[inline]
pub unsafe fn clamp<_Tp: Copy>(__v: *const _Tp, __lo: *const _Tp, __hi: *const _Tp) -> *const _Tp
where
    *const _Tp: Clamp,
{
    <*const _Tp as Clamp>::clamp(__v, __lo, __hi, rt::zeroed!(LessVoid))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __equal_to {
    pub _empty: u8,
}

impl __equal_to {
    #[inline]
    pub unsafe fn call_pair<T: Copy, U: Copy, V: Copy>(self, __x: T, __y: T) -> bool
    where
        T: EqWithX<U, V>,
    {
        <T as EqWithX<U, V>>::eq(__x, __y)
    }

    #[inline]
    pub unsafe fn call_ptr<T: Copy>(self, __x: *mut T, __y: *mut T) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call<_T1: Copy>(self, __x: *const _T1, __y: *const _T1) -> bool
    where
        _T1: EqDebugSideTableEntry,
    {
        <_T1 as EqDebugSideTableEntry>::eq(__x, __y)
    }
}

pub trait EqDebugSideTableEntry: Sized {
    unsafe fn eq(this: *const Self, other: *const Self) -> bool;
}

pub trait EqWithX<_T1, _T2>: Sized {
    unsafe fn eq(__x: Self, __y: Self) -> bool;
}

/// The definition is required because __less is part of the ABI, but it's empty
/// because all comparisons should be transparent.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less<_T1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_T1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessVoid {
    pub _empty: u8,
}

impl LessVoid {
    #[inline]
    pub unsafe fn call<T: Copy>(self, __lhs: *const T, __rhs: *const T) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_ptr_2<T: Copy>(self, __lhs: *mut T, __rhs: *const T) -> bool { (__lhs as *const T) < __rhs }

    #[inline]
    pub unsafe fn call_ptr<T: Copy>(self, __lhs: *mut T, __rhs: *mut T) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_pair<T: Copy, U: Copy, V: Copy>(self, __lhs: T, __rhs: T) -> bool
    where
        T: Cmp<strong_ordering, U, V>,
    {
        lt_strong_ordering_2(<T as Cmp<strong_ordering, U, V>>::cmp(__lhs, __rhs), CmpUnspecifiedParam { _empty: 0 })
    }
}

pub trait Cmp<T, _T1, _T2>: Sized {
    unsafe fn cmp(__x: Self, __y: Self) -> T;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_impl {
    pub _empty: u8,
}

impl __copy_impl {
    #[inline]
    pub unsafe fn call_ptr<T: Copy>(
        self,
        mut __first: *mut T,
        __last: *mut T,
        mut __result: *mut T,
    ) -> __in_out_result<*mut T, *mut T>
    where
        T: AssignMove<*const T, (), (), ()>,
    {
        while __first != __last {
            <T as AssignMove<*const T, (), (), ()>>::assign_move(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut T, *mut T> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call<T: Copy>(
        self,
        mut __first: *const T,
        __last: *const T,
        mut __result: *mut T,
    ) -> __in_out_result<*const T, *mut T>
    where
        T: AssignMove<*const T, (), (), ()>,
    {
        while __first != __last {
            <T as AssignMove<*const T, (), (), ()>>::assign_move(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const T, *mut T> { __in: __first, __out: __result }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_vector<T: Copy>(
        self,
        mut __first: *const T,
        __last: *const T,
        mut __result: back_insert_iterator<vector<T, allocator<T>>>,
    ) -> __in_out_result<*const T, back_insert_iterator<vector<T, allocator<T>>>>
    where
        __split_buffer<T>: rt::Destroy,
    {
        while __first != __last {
            back_insert_iterator::<vector<T, allocator<T>>>::assign_copy_2(
                back_insert_iterator::<vector<T, allocator<T>>>::deref(&raw mut __result),
                *__first,
            );
            __first = __first.add(1);
        }
        __in_out_result::<*const T, back_insert_iterator<vector<T, allocator<T>>>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_string_pair<T: Copy>(
        self,
        mut __first: *const pair<string, T>,
        __last: *const pair<string, T>,
        mut __result: *mut pair<string, T>,
    ) -> __in_out_result<*const pair<string, T>, *mut pair<string, T>>
    where
        T: AssignMove<*const T, (), (), ()>,
    {
        while __first != __last {
            pair::<string, T>::assign_string(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const pair<string, T>, *mut pair<string, T>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_ptr_wrap_iter<T: Copy>(
        self,
        mut __first: move_iterator<__wrap_iter<*mut T>>,
        __last: move_iterator<__wrap_iter<*mut T>>,
        mut __result: *mut T,
    ) -> __in_out_result<move_iterator<__wrap_iter<*mut T>>, *mut T>
    where
        T: AssignMove<*mut T, (), (), ()>,
    {
        while !eq_ptr::<T>(&raw const __first, &raw const __last) {
            <T as AssignMove<*mut T, (), (), ()>>::assign_move(
                __result,
                move_iterator::<__wrap_iter<*mut T>>::deref(&raw const __first),
            );
            move_iterator::<__wrap_iter<*mut T>>::inc(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result::<move_iterator<__wrap_iter<*mut T>>, *mut T> { __in: __first, __out: __result }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_vector_2<T: Copy>(
        self,
        mut __first: *mut T,
        __last: *mut T,
        mut __result: back_insert_iterator<vector<T, allocator<T>>>,
    ) -> __in_out_result<*mut T, back_insert_iterator<vector<T, allocator<T>>>>
    where
        __split_buffer<T>: rt::Destroy,
    {
        while __first != __last {
            back_insert_iterator::<vector<T, allocator<T>>>::assign_copy_2(
                back_insert_iterator::<vector<T, allocator<T>>>::deref(&raw mut __result),
                *__first,
            );
            __first = __first.add(1);
        }
        __in_out_result::<*mut T, back_insert_iterator<vector<T, allocator<T>>>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_mut<_InIter: Copy, _OutIter: Copy, T: Copy>(
        __first: _InIter,
        __last: _InIter,
        __result: _OutIter,
    ) -> __in_out_result<_InIter, _OutIter>
    where
        T: CallWithFirst<_InIter, _OutIter>,
    {
        <T as CallWithFirst<_InIter, _OutIter>>::call(__first, __last, __result)
    }

    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_ptr_3<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_trivial_impl_3::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ptr_2<T: Copy, _In: Copy>(
        self,
        __first: T,
        __last: T,
        __result: *mut _In,
    ) -> __in_out_result<T, *mut _In>
    where
        T: CopyTrivialImpl<_In>,
    {
        <T as CopyTrivialImpl<_In>>::__copy_trivial_impl(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ptr_const<_In: Copy>(
        self,
        __first: *const _In,
        __last: *const _In,
        __result: *mut _In,
    ) -> __in_out_result<*const _In, *mut _In> {
        __copy_trivial_impl_const::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ptr_const_ptr<_In: Copy, const N: usize>(
        self,
        __first: *const _In,
        __last: *const _In,
        __result: *mut _In,
    ) -> __in_out_result<*const _In, *mut _In> {
        __copy_trivial_impl_const_ptr_2::<_In, N>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ptr_4<_In: Copy, const N: usize>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_trivial_impl_2::<_In, N>(__first, __last, __result)
    }
}

pub trait CallWithFirst<T, U>: Sized {
    unsafe fn call(__first: T, __last: T, __result: U) -> __in_out_result<T, U>;
}

pub trait CopyTrivialImpl<_In>: Sized {
    unsafe fn __copy_trivial_impl(__first: Self, __last: Self, __result: *mut _In) -> __in_out_result<Self, *mut _In>;
}

#[inline]
pub unsafe fn __copy_7<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*mut T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut T>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_5::<_InIter, T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy<_InIter: Copy, _OutIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: CopyMoveUnwrapIters<_OutIter, T>,
{
    <_InIter as CopyMoveUnwrapIters<_OutIter, T>>::__copy_move_unwrap_iters(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*const T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *const T>,
{
    __copy_move_unwrap_iters_ptr_copy_impl::<_InIter, T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_2<_InIter: Copy, _OutIter: Copy, T: Copy, U: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<_InIter>,
    T: CallWithFirst<_InIter, _OutIter>,
    U: Rewrap<_InIter, _InIter>,
{
    __copy_move_unwrap_iters_2::<_InIter, _OutIter, T, U>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_3<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*const T>,
    T: AssignMove<*const T, (), (), ()>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *const T>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_2::<_InIter, T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6<_InIter: Copy, T: Copy, const N: usize>(
    __first: _InIter,
    __last: _InIter,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*const T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *const T>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_4::<_InIter, T, N>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_5<_InIter: Copy, T: Copy, U: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<U>,
    U: CopyTrivialImpl<T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, U>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_3::<_InIter, T, U>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_string<T: Copy>(
    __first: *const pair<string, T>,
    __last: *const pair<string, T>,
    __result: *mut pair<string, T>,
) -> __in_out_result<*const pair<string, T>, *mut pair<string, T>>
where
    T: AssignMove<*const T, (), (), ()>,
{
    __copy_move_unwrap_iters_string_pair::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_8<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*const T>,
    T: AssignMove<*const T, (), (), ()>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *const T>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_6::<_InIter, T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_10<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*mut T>,
    T: AssignMove<*const T, (), (), ()>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut T>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_7::<_InIter, T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_wrap_iter<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __result: __wrap_iter<*mut T>,
) -> __in_out_result<__wrap_iter<*const T>, __wrap_iter<*mut T>> {
    __copy_move_unwrap_iters_ptr_wrap_iter_copy_impl_ptr___wrap_iter::<T>(__first, __last, __result)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __copy_back_insert_iterator<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: back_insert_iterator<vector<T, allocator<T>>>,
) -> __in_out_result<_InIter, back_insert_iterator<vector<T, allocator<T>>>>
where
    __split_buffer<T>: rt::Destroy,
    _InIter: UnwrapRange<*mut T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut T>,
{
    __copy_move_unwrap_iters_vector::<_InIter, T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_11<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __result: *mut T,
) -> __in_out_result<__wrap_iter<*mut T>, *mut T>
where
    T: AssignMove<*const T, (), (), ()>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_9::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9<_InIter: Copy, T: Copy, const N: usize>(
    __first: _InIter,
    __last: _InIter,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*mut T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut T>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_8::<_InIter, T, N>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_move_iterator<T: Copy>(
    __first: move_iterator<__wrap_iter<*mut T>>,
    __last: move_iterator<__wrap_iter<*mut T>>,
    __result: *mut T,
) -> __in_out_result<move_iterator<__wrap_iter<*mut T>>, *mut T>
where
    T: AssignMove<*mut T, (), (), ()>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_move_iterator::<T>(__first, __last, __result)
}

pub trait CopyMoveUnwrapIters<_OutIter, T>: Sized {
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: _OutIter,
    ) -> __in_out_result<Self, _OutIter>;
}

#[inline]
pub unsafe fn copy<_InputIterator: Copy, _OutputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: _OutputIterator,
) -> _OutputIterator
where
    _InputIterator: CopyMoveUnwrapIters<_OutputIterator, T>,
{
    __copy::<_InputIterator, _OutputIterator, T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_3<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: *mut T,
) -> *mut T
where
    _InputIterator: UnwrapRange<*const T>,
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, *const T>,
{
    __copy_4::<_InputIterator, T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_2<_InputIterator: Copy, _OutputIterator: Copy, T: Copy, U: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: _OutputIterator,
) -> _OutputIterator
where
    _InputIterator: UnwrapRange<_InputIterator>,
    T: CallWithFirst<_InputIterator, _OutputIterator>,
    U: Rewrap<_InputIterator, _InputIterator>,
{
    __copy_2::<_InputIterator, _OutputIterator, T, U>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_ptr_3<T: Copy, const N: usize>(__first: *const T, __last: *const T, __result: *mut T) -> *mut T {
    __copy_6::<*const T, T, N>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_ptr_2<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: *mut T,
) -> *mut T
where
    _InputIterator: UnwrapRange<_InputIterator> + CopyTrivialImpl<T>,
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, _InputIterator>,
{
    __copy_5::<_InputIterator, T, _InputIterator>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_4<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: *mut T,
) -> *mut T
where
    _InputIterator: UnwrapRange<*mut T>,
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, *mut T>,
{
    __copy_7::<_InputIterator, T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_wrap_iter<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __result: __wrap_iter<*mut T>,
) -> __wrap_iter<*mut T> {
    __copy_wrap_iter::<T>(__first, __last, __result).__out
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn copy_memory_range<_InputIterator: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: back_insert_iterator<vector<MemoryRange, allocator<MemoryRange>>>,
) -> back_insert_iterator<vector<MemoryRange, allocator<MemoryRange>>>
where
    _InputIterator: UnwrapRange<*mut MemoryRange>,
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, *mut MemoryRange>,
{
    __copy_back_insert_iterator::<_InputIterator, MemoryRange>(__first, __last, __result).__out
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn copy_i32<_InputIterator: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: *mut NonTrivial,
) -> *mut NonTrivial
where
    _InputIterator: UnwrapRange<*mut NonTrivial>,
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, *mut NonTrivial>,
{
    __copy_10::<_InputIterator, NonTrivial>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_ptr<T: Copy, const N: usize>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __copy_9::<*mut T, T, N>(__first, __last, __result).__out
}

#[cfg(feature = "v8")]
impl __copy_backward_impl {
    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call<T: Copy, _In: Copy>(
        self,
        __first: T,
        __last: T,
        __result: *mut _In,
    ) -> __in_out_result<T, *mut _In>
    where
        T: CopyBackwardTrivialImpl<_In>,
    {
        <T as CopyBackwardTrivialImpl<_In>>::__copy_backward_trivial_impl(__first, __last, __result)
    }
}

pub trait CopyBackwardTrivialImpl<_In>: Sized {
    unsafe fn __copy_backward_trivial_impl(
        __first: Self,
        __last: Self,
        __result: *mut _In,
    ) -> __in_out_result<Self, *mut _In>;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __copy_backward<_BidirectionalIterator1: Copy, T: Copy>(
    __first: _BidirectionalIterator1,
    __last: _BidirectionalIterator1,
    __result: *mut T,
) -> __in_out_result<_BidirectionalIterator1, *mut T>
where
    _BidirectionalIterator1: CopyBackwardTrivialImpl<T>,
    __unwrap_iter_impl<_BidirectionalIterator1>: Rewrap<_BidirectionalIterator1, _BidirectionalIterator1>,
{
    __copy_move_unwrap_iters_ptr_classic_alg_policy_copy_backward_impl::<_BidirectionalIterator1, T>(
        __first, __last, __result,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn copy_backward<_BidirectionalIterator1: Copy, T: Copy>(
    __first: _BidirectionalIterator1,
    __last: _BidirectionalIterator1,
    __result: *mut T,
) -> *mut T
where
    _BidirectionalIterator1: CopyBackwardTrivialImpl<T>,
    __unwrap_iter_impl<_BidirectionalIterator1>: Rewrap<_BidirectionalIterator1, _BidirectionalIterator1>,
{
    __copy_backward::<_BidirectionalIterator1, T>(__first, __last, __result).__out
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __copy_if<const N: u8, const M: u8>(
    mut __first: *mut *mut ScheduleGraphNode,
    __last: *mut *mut ScheduleGraphNode,
    mut __result: back_insert_iterator<SmallVector<*mut ScheduleGraphNode, 8>>,
    __pred: *mut InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<N, M>,
    __proj: *mut __identity,
) -> InOutResultScheduleGraphNode {
    while __first != __last {
        if __invoke_17::<
            InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<N, M>,
            *mut ScheduleGraphNode,
            bool,
            *mut ScheduleGraphNode,
            (),
            0,
            0,
            0,
        >(__pred, *__invoke_identity::<*mut *mut ScheduleGraphNode>(*__proj, __first))
        {
            back_insert_iterator::<SmallVector<*mut ScheduleGraphNode, 8>>::assign_copy::<*mut ScheduleGraphNode>(
                back_insert_iterator::<SmallVector<*mut ScheduleGraphNode, 8>>::deref(&raw mut __result),
                *__first,
            );
        }
        __first = __first.add(1);
    }
    InOutResultScheduleGraphNode { __in: __first, __out: __result }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn copy_if<const N: u8, const M: u8>(
    __first: *mut *mut ScheduleGraphNode,
    __last: *mut *mut ScheduleGraphNode,
    __result: back_insert_iterator<SmallVector<*mut ScheduleGraphNode, 8>>,
    mut __pred: InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<N, M>,
) -> back_insert_iterator<SmallVector<*mut ScheduleGraphNode, 8>> {
    let mut proj = rt::room!(__identity);
    __copy_if::<N, M>(__first, __last, __result, &raw mut __pred, &raw mut proj).__out
}

// `memmove` algorithms implementation.

#[inline]
pub unsafe fn __copy_trivial_impl<_In: Copy>(
    __first: *mut _In,
    __last: *mut _In,
    __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove::<_In>(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in: __last, __out: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_3<_In: Copy>(
    __first: *mut _In,
    __last: *mut _In,
    __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_3::<_In>(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in: __last, __out: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_ptr<_In: Copy>(
    __first: *const _In,
    __last: *const _In,
    __result: *mut _In,
) -> __in_out_result<*const _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_const_ptr::<_In>(__result, __first, n);
    __in_out_result::<*const _In, *mut _In> { __in: __last, __out: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const<_In: Copy>(
    __first: *const _In,
    __last: *const _In,
    __result: *mut _In,
) -> __in_out_result<*const _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_const::<_In>(__result, __first, n);
    __in_out_result::<*const _In, *mut _In> { __in: __last, __out: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_ptr_2<_In: Copy, const N: usize>(
    __first: *const _In,
    __last: *const _In,
    __result: *mut _In,
) -> __in_out_result<*const _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_const_ptr_2::<_In, N>(__result, __first, n);
    __in_out_result::<*const _In, *mut _In> { __in: __last, __out: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2<_In: Copy, const N: usize>(
    __first: *mut _In,
    __last: *mut _In,
    __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_2::<_In, N>(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in: __last, __out: __result.add(n) }
}

impl<_In: Copy> CopyTrivialImpl<_In> for *mut _In {
    #[inline(always)]
    unsafe fn __copy_trivial_impl(__first: Self, __last: Self, __result: Self) -> __in_out_result<*mut _In, *mut _In> {
        __copy_trivial_impl::<_In>(__first, __last, __result)
    }
}

impl<_In: Copy> CopyTrivialImpl<_In> for *const _In {
    #[inline(always)]
    unsafe fn __copy_trivial_impl(
        __first: Self,
        __last: Self,
        __result: *mut _In,
    ) -> __in_out_result<*const _In, *mut _In> {
        __copy_trivial_impl_const_ptr::<_In>(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl<_In: Copy>(
    __first: *mut _In,
    __last: *mut _In,
    mut __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove::<_In>(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in: __last, __out: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_2<_In: Copy>(
    __first: *mut _In,
    __last: *mut _In,
    mut __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_3::<_In>(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in: __last, __out: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_3<_In: Copy, const N: usize>(
    __first: *mut _In,
    __last: *mut _In,
    mut __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_2::<_In, N>(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in: __last, __out: __result }
}

impl<_In: Copy> CopyBackwardTrivialImpl<_In> for *mut _In {
    #[inline(always)]
    unsafe fn __copy_backward_trivial_impl(
        __first: Self,
        __last: Self,
        __result: Self,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_backward_trivial_impl::<_In>(__first, __last, __result)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const usize as CopyBackwardTrivialImpl<usize>: __copy_backward_trivial_impl(__first: Self, __last: Self, __result: *mut usize) -> __in_out_result<*const usize, *mut usize> = algorithm::__copy_backward_trivial_impl);

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_copy_backward_impl<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: CopyBackwardTrivialImpl<T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, _InIter>,
{
    let range = __unwrap_range::<_InIter>(__first, __last);
    let result = rt::zeroed!(__copy_backward_impl).call::<_InIter, T>(
        range.first,
        range.second,
        __unwrap_iter::<*mut T>(__out_first),
    );
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, _InIter, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_5<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*mut T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut T>,
{
    let range = <_InIter as UnwrapRange<*mut T>>::__unwrap_range(__first, __last);
    let result =
        rt::zeroed!(__copy_impl).call_ptr_3::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, *mut T, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters<_InIter: Copy, T: Copy, U: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<U>,
    U: CopyTrivialImpl<T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, U>,
{
    let range = <_InIter as UnwrapRange<U>>::__unwrap_range(__first, __last);
    let result =
        rt::zeroed!(__copy_impl).call_ptr_2::<U, T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, U, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*const T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *const T>,
{
    let range = <_InIter as UnwrapRange<*const T>>::__unwrap_range(__first, __last);
    let result =
        rt::zeroed!(__copy_impl).call_ptr_const::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, *const T, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __copy_move_unwrap_iters_string_back_insert_iterator<_InIter: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: back_insert_iterator<string>,
) -> __in_out_result<_InIter, back_insert_iterator<string>>
where
    _InIter: UnwrapRange<*const i8>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *const i8>,
{
    let range = <_InIter as UnwrapRange<*const i8>>::__unwrap_range(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_string_back_insert_iterator(
        range.first,
        range.second,
        __unwrap_iter_2::<
            back_insert_iterator<string>,
            back_insert_iterator<string>,
            UnwrapIterImplFalse<back_insert_iterator<string>>,
        >(__out_first),
    );
    __in_out_result::<_InIter, back_insert_iterator<string>> {
        __in: __rewrap_range::<_InIter, *const i8, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<
            back_insert_iterator<string>,
            back_insert_iterator<string>,
            UnwrapIterImplFalse<back_insert_iterator<string>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_i8(
    __first: *const i8,
    __last: *const i8,
    __out_first: ostreambuf_iterator,
) -> __in_out_result<*const i8, ostreambuf_iterator> {
    let range: pair<*const i8, *const i8> = __unwrap_range::<*const i8>(__first, __last);
    let result: __in_out_result<*const i8, ostreambuf_iterator> =
        __copy_impl::call_mut::<*const i8, ostreambuf_iterator, SpecializedAlgorithmStr>(
            range.first,
            range.second,
            __unwrap_iter_2::<ostreambuf_iterator, ostreambuf_iterator, UnwrapIterImplFalse<ostreambuf_iterator>>(
                __out_first,
            ),
        );
    __in_out_result::<*const i8, ostreambuf_iterator> {
        __in: __rewrap_range::<*const i8, *const i8, __unwrap_iter_impl<*const i8>>(__first, result.__in),
        __out: __rewrap_iter::<ostreambuf_iterator, ostreambuf_iterator, UnwrapIterImplFalse<ostreambuf_iterator>>(
            __out_first,
            result.__out,
        ),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2<_InIter: Copy, _OutIter: Copy, T: Copy, U: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<_InIter>,
    T: CallWithFirst<_InIter, _OutIter>,
    U: Rewrap<_InIter, _InIter>,
{
    let range = <_InIter as UnwrapRange<_InIter>>::__unwrap_range(__first, __last);
    let result = __copy_impl::call_mut::<_InIter, _OutIter, T>(
        range.first,
        range.second,
        __unwrap_iter_2::<_OutIter, _OutIter, UnwrapIterImplFalse<_OutIter>>(__out_first),
    );
    __in_out_result::<_InIter, _OutIter> {
        __in: __rewrap_range::<_InIter, _InIter, U>(__first, result.__in),
        __out: __rewrap_iter::<_OutIter, _OutIter, UnwrapIterImplFalse<_OutIter>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_2<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*const T>,
    T: AssignMove<*const T, (), (), ()>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *const T>,
{
    let range = <_InIter as UnwrapRange<*const T>>::__unwrap_range(__first, __last);
    let result = rt::zeroed!(__copy_impl).call::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, *const T, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __copy_move_unwrap_iters_vector_ptr<T: Copy>(
    __first: *const T,
    __last: *const T,
    __out_first: back_insert_iterator<vector<T, allocator<T>>>,
) -> __in_out_result<*const T, back_insert_iterator<vector<T, allocator<T>>>>
where
    __split_buffer<T>: rt::Destroy,
{
    let range = __unwrap_range::<*const T>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_vector::<T>(
        range.first,
        range.second,
        __unwrap_iter_2::<
            back_insert_iterator<vector<T, allocator<T>>>,
            back_insert_iterator<vector<T, allocator<T>>>,
            UnwrapIterImplFalse<back_insert_iterator<vector<T, allocator<T>>>>,
        >(__out_first),
    );
    __in_out_result::<*const T, back_insert_iterator<vector<T, allocator<T>>>> {
        __in: __rewrap_range::<*const T, *const T, __unwrap_iter_impl<*const T>>(__first, result.__in),
        __out: __rewrap_iter::<
            back_insert_iterator<vector<T, allocator<T>>>,
            back_insert_iterator<vector<T, allocator<T>>>,
            UnwrapIterImplFalse<back_insert_iterator<vector<T, allocator<T>>>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_4<_InIter: Copy, T: Copy, const N: usize>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*const T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *const T>,
{
    let range = <_InIter as UnwrapRange<*const T>>::__unwrap_range(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_ptr_const_ptr::<T, N>(
        range.first,
        range.second,
        __unwrap_iter::<*mut T>(__out_first),
    );
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, *const T, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_3<_InIter: Copy, T: Copy, U: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<U>,
    U: CopyTrivialImpl<T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, U>,
{
    let range: pair<U, U> = <_InIter as UnwrapRange<U>>::__unwrap_range(__first, __last);
    let result: __in_out_result<U, *mut T> =
        rt::zeroed!(__copy_impl).call_ptr_2::<U, T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, U, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_string_pair<T: Copy>(
    __first: *const pair<string, T>,
    __last: *const pair<string, T>,
    __out_first: *mut pair<string, T>,
) -> __in_out_result<*const pair<string, T>, *mut pair<string, T>>
where
    T: AssignMove<*const T, (), (), ()>,
{
    let range = __unwrap_range::<*const pair<string, T>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_string_pair::<T>(
        range.first,
        range.second,
        __unwrap_iter::<*mut pair<string, T>>(__out_first),
    );
    __in_out_result::<*const pair<string, T>, *mut pair<string, T>> {
        __in: __rewrap_range::<
            *const pair<string, T>,
            *const pair<string, T>,
            __unwrap_iter_impl<*const pair<string, T>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<*mut pair<string, T>, *mut pair<string, T>, __unwrap_iter_impl<*mut pair<string, T>>>(
            __out_first,
            result.__out,
        ),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_6<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*const T>,
    T: AssignMove<*const T, (), (), ()>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *const T>,
{
    let range: pair<*const T, *const T> = <_InIter as UnwrapRange<*const T>>::__unwrap_range(__first, __last);
    let result: __in_out_result<*const T, *mut T> =
        rt::zeroed!(__copy_impl).call::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, *const T, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_wrap_iter_copy_impl<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: __wrap_iter<*mut T>,
) -> __in_out_result<_InIter, __wrap_iter<*mut T>>
where
    _InIter: UnwrapRange<*const T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *const T>,
{
    let range = <_InIter as UnwrapRange<*const T>>::__unwrap_range(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_ptr_const::<T>(
        range.first,
        range.second,
        __unwrap_iter_2::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(__out_first),
    );
    __in_out_result::<_InIter, __wrap_iter<*mut T>> {
        __in: __rewrap_range::<_InIter, *const T, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(
            __out_first,
            result.__out,
        ),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_7<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*mut T>,
    T: AssignMove<*const T, (), (), ()>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut T>,
{
    let range = <_InIter as UnwrapRange<*mut T>>::__unwrap_range(__first, __last);
    let result =
        rt::zeroed!(__copy_impl).call_ptr::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, *mut T, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_wrap_iter_copy_impl_ptr___wrap_iter<T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __out_first: __wrap_iter<*mut T>,
) -> __in_out_result<__wrap_iter<*const T>, __wrap_iter<*mut T>> {
    let range =
        __unwrap_range_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_ptr_2::<*const T, T>(
        range.first,
        range.second,
        __unwrap_iter_2::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(__out_first),
    );
    __in_out_result::<__wrap_iter<*const T>, __wrap_iter<*mut T>> {
        __in: __rewrap_range::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(
            __first,
            result.__in,
        ),
        __out: __rewrap_iter::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(
            __out_first,
            result.__out,
        ),
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __copy_move_unwrap_iters_vector<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: back_insert_iterator<vector<T, allocator<T>>>,
) -> __in_out_result<_InIter, back_insert_iterator<vector<T, allocator<T>>>>
where
    __split_buffer<T>: rt::Destroy,
    _InIter: UnwrapRange<*mut T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut T>,
{
    let range = <_InIter as UnwrapRange<*mut T>>::__unwrap_range(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_vector_2::<T>(
        range.first,
        range.second,
        __unwrap_iter_2::<
            back_insert_iterator<vector<T, allocator<T>>>,
            back_insert_iterator<vector<T, allocator<T>>>,
            UnwrapIterImplFalse<back_insert_iterator<vector<T, allocator<T>>>>,
        >(__out_first),
    );
    __in_out_result::<_InIter, back_insert_iterator<vector<T, allocator<T>>>> {
        __in: __rewrap_range::<_InIter, *mut T, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<
            back_insert_iterator<vector<T, allocator<T>>>,
            back_insert_iterator<vector<T, allocator<T>>>,
            UnwrapIterImplFalse<back_insert_iterator<vector<T, allocator<T>>>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_9<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __out_first: *mut T,
) -> __in_out_result<__wrap_iter<*mut T>, *mut T>
where
    T: AssignMove<*const T, (), (), ()>,
{
    let range: pair<*mut T, *mut T> =
        __unwrap_range_2::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(__first, __last);
    let result: __in_out_result<*mut T, *mut T> =
        rt::zeroed!(__copy_impl).call_ptr::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<__wrap_iter<*mut T>, *mut T> {
        __in: __rewrap_range::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(
            __first,
            result.__in,
        ),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_8<_InIter: Copy, T: Copy, const N: usize>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*mut T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut T>,
{
    let range = <_InIter as UnwrapRange<*mut T>>::__unwrap_range(__first, __last);
    let result =
        rt::zeroed!(__copy_impl).call_ptr_4::<T, N>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, *mut T, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_move_iterator<T: Copy>(
    __first: move_iterator<__wrap_iter<*mut T>>,
    __last: move_iterator<__wrap_iter<*mut T>>,
    __out_first: *mut T,
) -> __in_out_result<move_iterator<__wrap_iter<*mut T>>, *mut T>
where
    T: AssignMove<*mut T, (), (), ()>,
{
    let range = __unwrap_range_2::<
        move_iterator<__wrap_iter<*mut T>>,
        move_iterator<__wrap_iter<*mut T>>,
        UnwrapIterImplFalse<move_iterator<__wrap_iter<*mut T>>>,
    >(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_ptr_wrap_iter::<T>(
        range.first,
        range.second,
        __unwrap_iter::<*mut T>(__out_first),
    );
    __in_out_result::<move_iterator<__wrap_iter<*mut T>>, *mut T> {
        __in: __rewrap_range::<
            move_iterator<__wrap_iter<*mut T>>,
            move_iterator<__wrap_iter<*mut T>>,
            UnwrapIterImplFalse<move_iterator<__wrap_iter<*mut T>>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __unwrap_range::<*mut T>(__first, __last);
    let result =
        rt::zeroed!(__move_backward_impl).call_0::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_2<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T>
where
    T: AssignMove<*mut T, (), (), ()>,
{
    let range = __unwrap_range::<*mut T>(__first, __last);
    let result =
        rt::zeroed!(__move_backward_impl).call::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_3<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __unwrap_range::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl).call_0_2::<T>(
        range.first,
        range.second,
        __unwrap_iter::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_ptr_move_backward_impl<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range: pair<*mut T, *mut T> = __unwrap_range::<*mut T>(__first, __last);
    let result: __in_out_result<*mut T, *mut T> =
        rt::zeroed!(__move_backward_impl).call_0::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_5<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __unwrap_range::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl).call_0_3::<T, N>(
        range.first,
        range.second,
        __unwrap_iter::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_wrap_iter_classic_alg_policy_move_backward_impl<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __out_first: __wrap_iter<*mut T>,
) -> __in_out_result<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
    let range =
        __unwrap_range_2::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl).call_0::<T>(
        range.first,
        range.second,
        __unwrap_iter_2::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(__out_first),
    );
    __in_out_result::<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
        __in: __rewrap_range::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(
            __first,
            result.__in,
        ),
        __out: __rewrap_iter::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(
            __out_first,
            result.__out,
        ),
    }
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __copy_move_unwrap_iters_pair_move_backward_impl<T: Copy, U: Copy>(
    __first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __last: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __out_first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
) -> __in_out_result<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>>
where
    U: Delete<(), (), ()>,
{
    let range = __unwrap_range::<*mut pair<T, unique_ptr<U, default_delete<U>>>>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl).call_pair::<T, U>(
        range.first,
        range.second,
        __unwrap_iter::<*mut pair<T, unique_ptr<U, default_delete<U>>>>(__out_first),
    );
    __in_out_result::<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>> {
        __in: __rewrap_range::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            __unwrap_iter_impl<*mut pair<T, unique_ptr<U, default_delete<U>>>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            __unwrap_iter_impl<*mut pair<T, unique_ptr<U, default_delete<U>>>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_4<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T>
where
    T: AssignMove<*mut T, (), (), ()>,
{
    let range: pair<*mut T, *mut T> = __unwrap_range::<*mut T>(__first, __last);
    let result: __in_out_result<*mut T, *mut T> = rt::zeroed!(__move_backward_impl).call_ptr::<T>(
        range.first,
        range.second,
        __unwrap_iter::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __unwrap_range::<*mut T>(__first, __last);
    let result =
        rt::zeroed!(__move_impl).call_ptr_ptr::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl_4<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __unwrap_range::<*mut T>(__first, __last);
    let result =
        rt::zeroed!(__move_impl).call_ptr_ptr_3::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_ptr_move_impl<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range: pair<*mut T, *mut T> = __unwrap_range::<*mut T>(__first, __last);
    let result: __in_out_result<*mut T, *mut T> =
        rt::zeroed!(__move_impl).call_ptr_ptr::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __copy_move_unwrap_iters_extern_macro<_InIter: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: __wrap_iter<*mut *const ExternMacro>,
) -> __in_out_result<_InIter, __wrap_iter<*mut *const ExternMacro>>
where
    _InIter: UnwrapRange<*mut *const ExternMacro>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut *const ExternMacro>,
{
    let range: pair<*mut *const ExternMacro, *mut *const ExternMacro> =
        <_InIter as UnwrapRange<*mut *const ExternMacro>>::__unwrap_range(__first, __last);
    let result: __in_out_result<*mut *const ExternMacro, *mut *const ExternMacro> = rt::zeroed!(__move_impl)
        .call_ptr_ptr::<*const ExternMacro>(
        range.first,
        range.second,
        __unwrap_iter_2::<
            __wrap_iter<*mut *const ExternMacro>,
            *mut *const ExternMacro,
            __unwrap_iter_impl<__wrap_iter<*mut *const ExternMacro>>,
        >(__out_first),
    );
    __in_out_result::<_InIter, __wrap_iter<*mut *const ExternMacro>> {
        __in: __rewrap_range::<_InIter, *mut *const ExternMacro, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<
            __wrap_iter<*mut *const ExternMacro>,
            *mut *const ExternMacro,
            __unwrap_iter_impl<__wrap_iter<*mut *const ExternMacro>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl_2<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T>
where
    T: AssignMove<*mut T, (), (), ()>,
{
    let range = __unwrap_range::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_impl).call::<T>(range.first, range.second, __unwrap_iter::<*mut T>(__out_first));
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl_3<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __unwrap_range::<*mut T>(__first, __last);
    let result = rt::zeroed!(__move_impl).call_ptr_ptr_2::<T, N>(
        range.first,
        range.second,
        __unwrap_iter::<*mut T>(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_insert_iterator<T: Copy, U: Copy>(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __out_first: insert_iterator<T, U>,
) -> __in_out_result<__wrap_iter<*mut string>, insert_iterator<T, U>>
where
    insert_iterator<T, U>: Assign,
{
    let range = __unwrap_range_2::<__wrap_iter<*mut string>, *mut string, __unwrap_iter_impl<__wrap_iter<*mut string>>>(
        __first, __last,
    );
    let result = rt::zeroed!(__move_impl).call_2::<T, U>(
        range.first,
        range.second,
        __unwrap_iter_2::<insert_iterator<T, U>, insert_iterator<T, U>, UnwrapIterImplFalse<insert_iterator<T, U>>>(
            __out_first,
        ),
    );
    __in_out_result::<__wrap_iter<*mut string>, insert_iterator<T, U>> {
        __in: __rewrap_range::<__wrap_iter<*mut string>, *mut string, __unwrap_iter_impl<__wrap_iter<*mut string>>>(
            __first,
            result.__in,
        ),
        __out: __rewrap_iter::<insert_iterator<T, U>, insert_iterator<T, U>, UnwrapIterImplFalse<insert_iterator<T, U>>>(
            __out_first,
            result.__out,
        ),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_wrap_iter_classic_alg_policy_move_impl<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: __wrap_iter<*mut T>,
) -> __in_out_result<_InIter, __wrap_iter<*mut T>>
where
    _InIter: UnwrapRange<*mut T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut T>,
{
    let range = <_InIter as UnwrapRange<*mut T>>::__unwrap_range(__first, __last);
    let result = rt::zeroed!(__move_impl).call_ptr_ptr::<T>(
        range.first,
        range.second,
        __unwrap_iter_2::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(__out_first),
    );
    __in_out_result::<_InIter, __wrap_iter<*mut T>> {
        __in: __rewrap_range::<_InIter, *mut T, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(
            __out_first,
            result.__out,
        ),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_ptr<T: Copy, U: Copy>(
    __first: *mut pair<T, U>,
    __last: *mut pair<T, U>,
    __out_first: __wrap_iter<*mut pair<T, U>>,
) -> __in_out_result<*mut pair<T, U>, __wrap_iter<*mut pair<T, U>>> {
    let range = __unwrap_range::<*mut pair<T, U>>(__first, __last);
    let result = rt::zeroed!(__move_impl).call::<pair<T, U>>(
        range.first,
        range.second,
        __unwrap_iter_2::<
            __wrap_iter<*mut pair<T, U>>,
            *mut pair<T, U>,
            __unwrap_iter_impl<__wrap_iter<*mut pair<T, U>>>,
        >(__out_first),
    );
    __in_out_result::<*mut pair<T, U>, __wrap_iter<*mut pair<T, U>>> {
        __in: __rewrap_range::<*mut pair<T, U>, *mut pair<T, U>, __unwrap_iter_impl<*mut pair<T, U>>>(
            __first,
            result.__in,
        ),
        __out: __rewrap_iter::<
            __wrap_iter<*mut pair<T, U>>,
            *mut pair<T, U>,
            __unwrap_iter_impl<__wrap_iter<*mut pair<T, U>>>,
        >(__out_first, result.__out),
    }
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __copy_move_unwrap_iters_pair_move_impl<T: Copy, U: Copy>(
    __first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __last: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __out_first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
) -> __in_out_result<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>>
where
    U: Delete<(), (), ()>,
{
    let range = __unwrap_range::<*mut pair<T, unique_ptr<U, default_delete<U>>>>(__first, __last);
    let result = rt::zeroed!(__move_impl).call_pair::<T, U>(
        range.first,
        range.second,
        __unwrap_iter::<*mut pair<T, unique_ptr<U, default_delete<U>>>>(__out_first),
    );
    __in_out_result::<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>> {
        __in: __rewrap_range::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            __unwrap_iter_impl<*mut pair<T, unique_ptr<U, default_delete<U>>>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            __unwrap_iter_impl<*mut pair<T, unique_ptr<U, default_delete<U>>>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_wrap_iter_pair<T: Copy, U: Copy>(
    __first: reverse_iterator<*mut pair<T, U>>,
    __last: reverse_iterator<*mut pair<T, U>>,
    __out_first: reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
) -> __in_out_result<reverse_iterator<*mut pair<T, U>>, reverse_iterator<__wrap_iter<*mut pair<T, U>>>> {
    let range = __unwrap_range_2::<
        reverse_iterator<*mut pair<T, U>>,
        reverse_iterator<*mut pair<T, U>>,
        UnwrapIterImplFalse<reverse_iterator<*mut pair<T, U>>>,
    >(__first, __last);
    let result = rt::zeroed!(__move_impl).call_wrap_iter_pair::<T, U>(
        range.first,
        range.second,
        __unwrap_iter_2::<
            reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
            reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
            UnwrapIterImplFalse<reverse_iterator<__wrap_iter<*mut pair<T, U>>>>,
        >(__out_first),
    );
    __in_out_result::<reverse_iterator<*mut pair<T, U>>, reverse_iterator<__wrap_iter<*mut pair<T, U>>>> {
        __in: __rewrap_range::<
            reverse_iterator<*mut pair<T, U>>,
            reverse_iterator<*mut pair<T, U>>,
            UnwrapIterImplFalse<reverse_iterator<*mut pair<T, U>>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
            reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
            UnwrapIterImplFalse<reverse_iterator<__wrap_iter<*mut pair<T, U>>>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_wrap_iter_ptr<T: Copy>(
    __first: reverse_iterator<*mut T>,
    __last: reverse_iterator<*mut T>,
    __out_first: reverse_iterator<__wrap_iter<*mut T>>,
) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<__wrap_iter<*mut T>>> {
    let range = __unwrap_range_2::<
        reverse_iterator<*mut T>,
        reverse_iterator<*mut T>,
        UnwrapIterImplFalse<reverse_iterator<*mut T>>,
    >(__first, __last);
    let result = rt::zeroed!(__move_impl).call_wrap_iter_ptr::<T>(
        range.first,
        range.second,
        __unwrap_iter_2::<
            reverse_iterator<__wrap_iter<*mut T>>,
            reverse_iterator<__wrap_iter<*mut T>>,
            UnwrapIterImplFalse<reverse_iterator<__wrap_iter<*mut T>>>,
        >(__out_first),
    );
    __in_out_result::<reverse_iterator<*mut T>, reverse_iterator<__wrap_iter<*mut T>>> {
        __in: __rewrap_range::<
            reverse_iterator<*mut T>,
            reverse_iterator<*mut T>,
            UnwrapIterImplFalse<reverse_iterator<*mut T>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            reverse_iterator<__wrap_iter<*mut T>>,
            reverse_iterator<__wrap_iter<*mut T>>,
            UnwrapIterImplFalse<reverse_iterator<__wrap_iter<*mut T>>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_reverse_iterator<T: Copy>(
    __first: reverse_iterator<*mut T>,
    __last: reverse_iterator<*mut T>,
    __out_first: reverse_iterator<*mut T>,
) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<*mut T>> {
    let range = __unwrap_range_2::<
        reverse_iterator<*mut T>,
        reverse_iterator<*mut T>,
        UnwrapIterImplFalse<reverse_iterator<*mut T>>,
    >(__first, __last);
    let result = rt::zeroed!(__move_impl).call_ptr::<T>(
        range.first,
        range.second,
        __unwrap_iter_2::<
            reverse_iterator<*mut T>,
            reverse_iterator<*mut T>,
            UnwrapIterImplFalse<reverse_iterator<*mut T>>,
        >(__out_first),
    );
    __in_out_result::<reverse_iterator<*mut T>, reverse_iterator<*mut T>> {
        __in: __rewrap_range::<
            reverse_iterator<*mut T>,
            reverse_iterator<*mut T>,
            UnwrapIterImplFalse<reverse_iterator<*mut T>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            reverse_iterator<*mut T>,
            reverse_iterator<*mut T>,
            UnwrapIterImplFalse<reverse_iterator<*mut T>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_unique_ptr<T: Copy>(
    __first: *mut unique_ptr<T, default_delete<T>>,
    __last: *mut unique_ptr<T, default_delete<T>>,
    __out_first: *mut unique_ptr<T, default_delete<T>>,
) -> __in_out_result<*mut unique_ptr<T, default_delete<T>>, *mut unique_ptr<T, default_delete<T>>>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    let range = __unwrap_range::<*mut unique_ptr<T, default_delete<T>>>(__first, __last);
    let result = rt::zeroed!(__move_impl).call_unique_ptr::<T>(
        range.first,
        range.second,
        __unwrap_iter::<*mut unique_ptr<T, default_delete<T>>>(__out_first),
    );
    __in_out_result::<*mut unique_ptr<T, default_delete<T>>, *mut unique_ptr<T, default_delete<T>>> {
        __in: __rewrap_range::<
            *mut unique_ptr<T, default_delete<T>>,
            *mut unique_ptr<T, default_delete<T>>,
            __unwrap_iter_impl<*mut unique_ptr<T, default_delete<T>>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            *mut unique_ptr<T, default_delete<T>>,
            *mut unique_ptr<T, default_delete<T>>,
            __unwrap_iter_impl<*mut unique_ptr<T, default_delete<T>>>,
        >(__out_first, result.__out),
    }
}

pub trait UnwrapRange<T>: Sized {
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<T, T>;
}

impl<T: Copy, _InIter: Copy, U: Copy> CopyMoveUnwrapIters<*mut T, U> for _InIter
where
    Self: UnwrapRange<U>,
    U: CopyTrivialImpl<T>,
    __unwrap_iter_impl<Self>: Rewrap<Self, U>,
{
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: *mut T,
    ) -> __in_out_result<_InIter, *mut T> {
        __copy_move_unwrap_iters::<_InIter, T, U>(__first, __last, __out_first)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*const bool as CopyMoveUnwrapIters<__bit_iterator<VectorBool, false, *mut usize>, ()>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: __bit_iterator<VectorBool, false, *mut usize>) -> InOutResultBoolPtr = __copy_move_unwrap_iters_bool);

#[cfg(feature = "v8")]
impl<_InIter: Copy> CopyMoveUnwrapIters<back_insert_iterator<string>, ()> for _InIter
where
    Self: UnwrapRange<*const i8>,
    __unwrap_iter_impl<Self>: Rewrap<Self, *const i8>,
{
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: back_insert_iterator<string>,
    ) -> __in_out_result<_InIter, back_insert_iterator<string>> {
        __copy_move_unwrap_iters_string_back_insert_iterator::<_InIter>(__first, __last, __out_first)
    }
}

rt::forward!(*const i8 as CopyMoveUnwrapIters<ostreambuf_iterator, ()>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: ostreambuf_iterator) -> __in_out_result<*const i8, ostreambuf_iterator> = __copy_move_unwrap_iters_i8);

#[cfg(feature = "unittests")]
impl<T: Copy> CopyMoveUnwrapIters<back_insert_iterator<vector<T, allocator<T>>>, ()> for *const T
where
    __split_buffer<T>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: back_insert_iterator<vector<T, allocator<T>>>,
    ) -> __in_out_result<*const T, back_insert_iterator<vector<T, allocator<T>>>> {
        __copy_move_unwrap_iters_vector_ptr::<T>(__first, __last, __out_first)
    }
}

impl<T: Copy, _InIter: Copy> CopyMoveUnwrapIters<__wrap_iter<*mut T>, ()> for _InIter
where
    Self: UnwrapRange<*const T>,
    __unwrap_iter_impl<Self>: Rewrap<Self, *const T>,
{
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: __wrap_iter<*mut T>,
    ) -> __in_out_result<_InIter, __wrap_iter<*mut T>> {
        __copy_move_unwrap_iters_ptr_wrap_iter_copy_impl::<_InIter, T>(__first, __last, __out_first)
    }
}

#[cfg(feature = "shell")]
rt::forward!(__wrap_iter<*mut string> as CopyMoveUnwrapIters<ostream_iterator, ()>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: ostream_iterator) -> __in_out_result<__wrap_iter<*mut string>, ostream_iterator> = crate::src::d8::copies::lib::algorithm::__copy_move_unwrap_iters);

impl<T: Copy> CopyMoveUnwrapItersFormatterState_2<*mut T> for *mut T {
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: Self,
    ) -> __in_out_result<*mut T, *mut T> {
        __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl::<T>(__first, __last, __out_first)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability> as CopyMoveUnwrapItersFormatterState_2<__deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: Self) -> InOutResultDefaultForegroundTaskRunnerNestabilityDequeIterator = __copy_move_unwrap_iters_default_foreground_task_runner_nestability_deque_iterator_move_backward_impl);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob> as CopyMoveUnwrapItersFormatterState_2<__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob>>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: Self) -> InOutResultTurbofanCompilationJobPtrDequeIterator = __copy_move_unwrap_iters_turbofan_compilation_job_deque_iterator_move_backward_impl);

impl<T: Copy> CopyMoveUnwrapItersFormatterState_2<__wrap_iter<*mut T>> for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: Self,
    ) -> __in_out_result<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
        __copy_move_unwrap_iters_ptr_wrap_iter_classic_alg_policy_move_backward_impl::<T>(__first, __last, __out_first)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut PairDefaultForegroundTaskRunnerNestability as CopyMoveUnwrapItersFormatterState_2<__deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: __deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>) -> InOutResultDefaultForegroundTaskRunnerNestabilityPtr = __copy_move_unwrap_iters_default_foreground_task_runner_nestability_ptr_move_backward_impl);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut TurbofanCompilationJob as CopyMoveUnwrapItersFormatterState_2<__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob>>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: __deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob>) -> InOutResultTurbofanCompilationJobPtrPtr = __copy_move_unwrap_iters_turbofan_compilation_job_ptr_move_backward_impl);

impl<T: Copy> CopyMoveUnwrapItersFormatterState<*mut T> for *mut T {
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: Self,
    ) -> __in_out_result<*mut T, *mut T> {
        __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl::<T>(__first, __last, __out_first)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability> as CopyMoveUnwrapItersFormatterState<__deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: Self) -> InOutResultDefaultForegroundTaskRunnerNestabilityDequeIterator = __copy_move_unwrap_iters_default_foreground_task_runner_nestability_deque_iterator_move_impl);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob> as CopyMoveUnwrapItersFormatterState<__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob>>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: Self) -> InOutResultTurbofanCompilationJobPtrDequeIterator = __copy_move_unwrap_iters_turbofan_compilation_job_deque_iterator_move_impl);

impl<T: Copy, U: Copy> CopyMoveUnwrapItersFormatterState<insert_iterator<T, U>> for __wrap_iter<*mut string>
where
    insert_iterator<T, U>: Assign,
{
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: insert_iterator<T, U>,
    ) -> __in_out_result<__wrap_iter<*mut string>, insert_iterator<T, U>> {
        __copy_move_unwrap_iters_insert_iterator::<T, U>(__first, __last, __out_first)
    }
}

impl<T: Copy, _InIter: Copy> CopyMoveUnwrapItersFormatterState<__wrap_iter<*mut T>> for _InIter
where
    Self: UnwrapRange<*mut T>,
    __unwrap_iter_impl<Self>: Rewrap<Self, *mut T>,
{
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: __wrap_iter<*mut T>,
    ) -> __in_out_result<_InIter, __wrap_iter<*mut T>> {
        __copy_move_unwrap_iters_ptr_wrap_iter_classic_alg_policy_move_impl::<_InIter, T>(__first, __last, __out_first)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut PairDefaultForegroundTaskRunnerNestability as CopyMoveUnwrapItersFormatterState<__deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: __deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>) -> InOutResultDefaultForegroundTaskRunnerNestabilityPtr = __copy_move_unwrap_iters_default_foreground_task_runner_nestability_ptr_move_impl);
#[cfg(feature = "torque_base")]
rt::forward!(reverse_iterator<*mut *const ExternMacro> as CopyMoveUnwrapItersFormatterState<reverse_iterator<__wrap_iter<*mut *const ExternMacro>>>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: reverse_iterator<__wrap_iter<*mut *const ExternMacro>>) -> InOutResultExternMacro = __copy_move_unwrap_iters_extern_macro_reverse_iterator);

impl<T: Copy, U: Copy> CopyMoveUnwrapItersFormatterState<reverse_iterator<__wrap_iter<*mut pair<T, U>>>>
    for reverse_iterator<*mut pair<T, U>>
{
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
    ) -> __in_out_result<reverse_iterator<*mut pair<T, U>>, reverse_iterator<__wrap_iter<*mut pair<T, U>>>> {
        __copy_move_unwrap_iters_wrap_iter_pair::<T, U>(__first, __last, __out_first)
    }
}

impl<T: Copy> CopyMoveUnwrapItersFormatterState<reverse_iterator<*mut T>> for reverse_iterator<*mut T> {
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: Self,
    ) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<*mut T>> {
        __copy_move_unwrap_iters_ptr_reverse_iterator::<T>(__first, __last, __out_first)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut *mut TurbofanCompilationJob as CopyMoveUnwrapItersFormatterState<__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob>>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: __deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob>) -> InOutResultTurbofanCompilationJobPtrPtr = __copy_move_unwrap_iters_turbofan_compilation_job_ptr_move_impl);

#[inline]
pub unsafe fn __copy_n_ptr_2<T: Copy>(
    __first: *mut T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*mut T, *mut T> { __in: __first, __out: __result };
    }
    __copy_7::<*mut T, T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ptr<T: Copy>(
    __first: *const T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in: __first, __out: __result };
    }
    __copy_4::<*const T, T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_2<T: Copy, _OutIter: Copy, U: Copy>(
    __first: *const T,
    __n: isize,
    __result: _OutIter,
) -> __in_out_result<*const T, _OutIter>
where
    *const T: CopyMoveUnwrapIters<_OutIter, U>,
{
    if __n <= 0 {
        return __in_out_result::<*const T, _OutIter> { __in: __first, __out: __result };
    }
    __copy::<*const T, _OutIter, U>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n<T: Copy>(__first: *const T, __n: isize, __result: *mut T) -> __in_out_result<*const T, *mut T>
where
    T: AssignMove<*const T, (), (), ()>,
{
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in: __first, __out: __result };
    }
    __copy_3::<*const T, T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ptr_5<T: Copy, const N: usize>(
    __first: *const T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in: __first, __out: __result };
    }
    __copy_6::<*const T, T, N>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_string<T: Copy>(
    __first: *const pair<string, T>,
    __n: isize,
    __result: *mut pair<string, T>,
) -> __in_out_result<*const pair<string, T>, *mut pair<string, T>>
where
    T: AssignMove<*const T, (), (), ()>,
{
    if __n <= 0 {
        return __in_out_result::<*const pair<string, T>, *mut pair<string, T>> { __in: __first, __out: __result };
    }
    __copy_string::<T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ptr_6<T: Copy>(
    __first: *const T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T>
where
    T: AssignMove<*const T, (), (), ()>,
{
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in: __first, __out: __result };
    }
    __copy_8::<*const T, T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ptr_4<T: Copy>(
    __first: *const T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in: __first, __out: __result };
    }
    __copy_5::<*const T, T, *const T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ptr_3<T: Copy>(
    __first: *mut T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*mut T, *mut T> { __in: __first, __out: __result };
    }
    __copy::<*mut T, *mut T, *mut T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_wrap_iter_ptr_4<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<__wrap_iter<*mut T>, *mut T>
where
    T: AssignMove<*const T, (), (), ()>,
{
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<*mut T>, *mut T> { __in: __first, __out: __result };
    }
    __copy_10::<__wrap_iter<*mut T>, T>(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_str<T: Copy>(
    __first: __wrap_iter<*const T>,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<__wrap_iter<*const T>, *mut T> {
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<*const T>, *mut T> { __in: __first, __out: __result };
    }
    __copy_4::<__wrap_iter<*const T>, T>(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_wrap_iter_ptr<T: Copy>(
    __first: __wrap_iter<*const T>,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<__wrap_iter<*const T>, *mut T>
where
    T: AssignMove<*const T, (), (), ()>,
{
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<*const T>, *mut T> { __in: __first, __out: __result };
    }
    __copy_3::<__wrap_iter<*const T>, T>(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_wrap_iter_wrap_iter<T: Copy, _OutIter: Copy, U: Copy>(
    __first: __wrap_iter<T>,
    __n: isize,
    __result: _OutIter,
) -> __in_out_result<__wrap_iter<T>, _OutIter>
where
    __wrap_iter<T>: AddAssign<0> + CopyMoveUnwrapIters<_OutIter, U>,
{
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<T>, _OutIter> { __in: __first, __out: __result };
    }
    __copy::<__wrap_iter<T>, _OutIter, U>(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_wrap_iter_ptr_2<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<__wrap_iter<*mut T>, *mut T> {
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<*mut T>, *mut T> { __in: __first, __out: __result };
    }
    __copy_7::<__wrap_iter<*mut T>, T>(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_wrap_iter_ptr_3<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<__wrap_iter<*mut T>, *mut T>
where
    T: AssignMove<*const T, (), (), ()>,
{
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<*mut T>, *mut T> { __in: __first, __out: __result };
    }
    __copy_11::<T>(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_move_iterator<T: Copy>(
    __first: move_iterator<__wrap_iter<*mut T>>,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<move_iterator<__wrap_iter<*mut T>>, *mut T>
where
    T: AssignMove<*mut T, (), (), ()>,
{
    if __n <= 0 {
        return __in_out_result::<move_iterator<__wrap_iter<*mut T>>, *mut T> { __in: __first, __out: __result };
    }
    __copy_move_iterator::<T>(__first, __first.add(__n), __result)
}

impl<_OutIter: Copy, T: Copy, U: Copy> CopyN<_OutIter, U> for *const T
where
    Self: CopyMoveUnwrapIters<_OutIter, U>,
{
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: _OutIter) -> __in_out_result<*const T, _OutIter> {
        __copy_n_2::<T, _OutIter, U>(__first, __n, __result)
    }
}

impl<T: Copy> CopyN<*mut T, ()> for *mut T {
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<*mut T, *mut T> {
        __copy_n_ptr_3::<T>(__first, __n, __result)
    }
}

impl<_OutIter: Copy, T: Copy, U: Copy> CopyN<_OutIter, U> for __wrap_iter<T>
where
    Self: AddAssign<0> + CopyMoveUnwrapIters<_OutIter, U>,
{
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: _OutIter) -> __in_out_result<__wrap_iter<T>, _OutIter> {
        __copy_n_wrap_iter_wrap_iter::<T, _OutIter, U>(__first, __n, __result)
    }
}

impl<T: Copy> CopyN<*mut T, ()> for move_iterator<__wrap_iter<*mut T>>
where
    T: AssignMove<*mut T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn __copy_n(
        __first: Self,
        __n: isize,
        __result: *mut T,
    ) -> __in_out_result<move_iterator<__wrap_iter<*mut T>>, *mut T> {
        __copy_n_move_iterator::<T>(__first, __n, __result)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(reverse_iterator<__wrap_iter<*mut string>> as CopyN<*mut string, ()>: __copy_n(__first: Self, __n: isize, __result: *mut string) -> __in_out_result<reverse_iterator<__wrap_iter<*mut string>>, *mut string> = crate::src::torque::copies::lib::algorithm::__copy_n_string);

pub trait CopyN<_OutIter, T>: Sized {
    unsafe fn __copy_n(__first: Self, __n: isize, __result: _OutIter) -> __in_out_result<Self, _OutIter>;
}

#[inline]
pub unsafe fn copy_n_str<T: Copy>(__first: *const T, __n: usize, __result: *mut T) -> *mut T {
    let converted = __n;
    __copy_n_ptr::<T>(__first, converted as isize, __result).__out
}

#[inline]
pub unsafe fn copy_n_ptr<_InputIterator: Copy, T: Copy, U: Copy>(
    __first: _InputIterator,
    __n: usize,
    __result: *mut T,
) -> *mut T
where
    _InputIterator: CopyN<*mut T, U>,
{
    let converted = __n;
    <_InputIterator as CopyN<*mut T, U>>::__copy_n(__first, converted as isize, __result).__out
}

#[inline]
pub unsafe fn copy_n<_InputIterator: Copy, _OutputIterator: Copy>(
    __first: _InputIterator,
    __n: i32,
    __result: _OutputIterator,
) -> _OutputIterator
where
    _InputIterator: CopyN<_OutputIterator, ()>,
{
    let converted = __n;
    <_InputIterator as CopyN<_OutputIterator, ()>>::__copy_n(__first, converted as isize, __result).__out
}

#[cfg(feature = "v8")]
rt::forward!(*const Builtin as Count<*const Builtin>: __count(__first: Self, __last: Self, __value: Self, __proj: __identity) -> isize = __count_builtin);
#[cfg(feature = "unittests")]
rt::forward!(*const InstructionOperand as Count<*const InstructionOperand>: __count(__first: Self, __last: Self, __value: Self, __proj: __identity) -> isize = __count_instruction_operand);
#[cfg(feature = "v8")]
rt::forward!(*const OpIndex as Count<*const OpIndex>: __count(__first: Self, __last: Self, __value: Self, __proj: __identity) -> isize = __count_op_index);
#[cfg(feature = "v8")]
rt::forward!(*const ValueType as Count<*const ValueType>: __count(__first: Self, __last: Self, __value: Self, __proj: __identity) -> isize = __count_value_type);
#[cfg(feature = "unittests")]
rt::forward!(__deque_iterator<i32, *mut i32, *mut *mut i32> as Count<*const i32>: __count(__first: Self, __last: Self, __value: *const i32, __proj: __identity) -> isize = __count_i32_deque_iterator);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<*mut i8> as Count<*const i8>: __count(__first: Self, __last: Self, __value: *const i8, __proj: __identity) -> isize = __count_i8);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*const i8> as Count<*const i8>: __count(__first: Self, __last: Self, __value: *const i8, __proj: __identity) -> isize = __count_str);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<*mut i32> as Count<*const i32>: __count(__first: Self, __last: Self, __value: *const i32, __proj: __identity) -> isize = __count_i32_ptr);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut string> as Count<*const [i8; 18]>: __count(__first: Self, __last: Self, __value: *const [i8; 18], __proj: __identity) -> isize = __count_string);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<*mut *mut rt::c_void> as Count<*const *mut rt::c_void>: __count(__first: Self, __last: Self, __value: *const *mut rt::c_void, __proj: __identity) -> isize = __count_void);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as Count<*const i32>: __count(__first: Self, __last: Self, __value: *const i32, __proj: __identity) -> isize = __count_u8);

/// __bit_iterator implementation
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __count_bool<const N: bool>(mut __first: __bit_iterator<__bitset_1<8>, true>, mut __n: usize) -> isize
where
    usize: InvertIf<N>,
{
    let bits_per_word: i32 = 64;
    let mut r: isize = 0;
    // do first partial word
    if __first.__ctz != 0 {
        let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz) as usize;
        let dn = clz_f.min(__n);
        let m = __middle_mask(clz_f.wrapping_sub(dn) as u32, __first.__ctz);
        r = __popcount_usize(<usize as InvertIf<N>>::__invert_if(*__first.__seg) & m) as isize;
        __n = __n.wrapping_sub(dn);
        __first.__seg = __first.__seg.add(1);
    }
    // do middle whole words
    while __n >= bits_per_word as usize {
        r = r.wrapping_add(__popcount_usize(<usize as InvertIf<N>>::__invert_if(*__first.__seg)) as isize);
        __first.__seg = __first.__seg.add(1);
        __n = __n.wrapping_sub(bits_per_word as usize);
    }
    // do last partial word
    if __n > 0 {
        let m = __trailing_mask((bits_per_word as usize).wrapping_sub(__n) as u32);
        r = r.wrapping_add(__popcount_usize(<usize as InvertIf<N>>::__invert_if(*__first.__seg) & m) as isize);
    }
    r
}

pub trait InvertIf<const INVERT: bool>: Sized {
    unsafe fn __invert_if(__v: usize) -> usize;
}

#[cfg(feature = "v8")]
rt::forward!(__bit_iterator<__bitset_1<8>, true> as Count<bool>: __count(__first: Self, __last: Self, __value: bool, p4: __identity) -> isize = __count_bitset);

pub trait Count<T>: Sized {
    unsafe fn __count(__first: Self, __last: Self, __value: T, __proj: __identity) -> isize;
}

#[inline]
pub unsafe fn count<_InputIterator: Copy, T: Copy>(__first: _InputIterator, __last: _InputIterator, __value: T) -> isize
where
    _InputIterator: Count<T>,
{
    let proj = rt::room!(__identity);
    <_InputIterator as Count<T>>::__count(__first, __last, __value, proj)
}

#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<*mut *const ExternMacro> as CountIf<NameOverloadsClosure_2>: __count_if(__first: Self, __last: Self, __pred: *mut NameOverloadsClosure_2, __proj: __identity) -> isize = __count_if);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut MaybeLocal<Value>> as CountIf<NewInstanceClosure>: __count_if(__first: Self, __last: Self, __pred: *mut NewInstanceClosure, __proj: __identity) -> isize = algorithm::__count_if);

pub trait CountIf<_Pred>: Sized {
    unsafe fn __count_if(__first: Self, __last: Self, __pred: *mut _Pred, __proj: __identity) -> isize;
}

#[inline]
pub unsafe fn count_if<T: Copy, _Predicate: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    mut __pred: _Predicate,
) -> isize
where
    __wrap_iter<*mut T>: CountIf<_Predicate>,
{
    let proj = rt::room!(__identity);
    <__wrap_iter<*mut T> as CountIf<_Predicate>>::__count_if(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn __equal_iter_impl_ptr<_Tp: Copy>(
    __first1: *mut _Tp,
    __last1: *mut _Tp,
    __first2: *mut _Tp,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_2::<_Tp>(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_str<_Tp: Copy>(
    __first1: *mut _Tp,
    __last1: *mut _Tp,
    __first2: *const _Tp,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_2::<_Tp>(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl<_Tp: Copy, _BinaryPredicate: Copy, _Proj1: Copy>(
    __first1: *const _Tp,
    __last1: *const _Tp,
    __first2: *const _Tp,
    p4: _BinaryPredicate,
    p5: _Proj1,
    p6: _Proj1,
) -> bool {
    __constexpr_memcmp_equal_2::<_Tp>(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_ptr_const_2<_Tp: Copy>(
    __first1: *const _Tp,
    __last1: *const _Tp,
    __first2: *const _Tp,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal::<_Tp>(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_ptr_const<_Tp: Copy>(
    __first1: *mut _Tp,
    __last1: *mut _Tp,
    __first2: *const _Tp,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal::<_Tp>(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_ptr_2<_Tp: Copy>(
    __first1: *mut _Tp,
    __last1: *mut _Tp,
    __first2: *mut _Tp,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal::<_Tp>(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

impl<_Tp: Copy> EqualIterImplI32<*mut _Tp, _Tp> for *mut _Tp {
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        p4: __equal_to,
        p5: __identity,
        p6: __identity,
    ) -> bool {
        __equal_iter_impl_ptr::<_Tp>(__first1, __last1, __first2, p4, p5, p6)
    }
}

impl<_Tp: Copy> EqualIterImplI32<*const _Tp, _Tp> for *mut _Tp {
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: *const _Tp,
        p4: __equal_to,
        p5: __identity,
        p6: __identity,
    ) -> bool {
        __equal_iter_impl_str::<_Tp>(__first1, __last1, __first2, p4, p5, p6)
    }
}

impl<_Tp: Copy> EqualIterImplI32<*const _Tp, _Tp> for *const _Tp {
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        p4: __equal_to,
        p5: __identity,
        p6: __identity,
    ) -> bool {
        __equal_iter_impl_ptr_const_2::<_Tp>(__first1, __last1, __first2, p4, p5, p6)
    }
}

#[inline]
pub unsafe fn __equal_iter_impl_identity<T: Copy, U: Copy>(
    mut __first1: *const T,
    __last1: *const T,
    mut __first2: *const U,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool
where
    __equal_to: InvokeI32<T, U, *const T, *const U>,
{
    while __first1 != __last1 {
        if !<__equal_to as InvokeI32<T, U, *const T, *const U>>::__invoke(
            __pred,
            *__invoke_identity::<*const T>(__proj1, __first1),
            *__invoke_identity::<*const U>(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_identity_ptr<T: Copy, _Pred: Copy>(
    mut __first1: *const T,
    __last1: *const T,
    mut __first2: *const T,
    __pred: *mut _Pred,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool
where
    _Pred: InvokeFn<*const T, *const T, bool, *mut _Pred, *const T, *const T>,
{
    while __first1 != __last1 {
        if !<_Pred as InvokeFn<*const T, *const T, bool, *mut _Pred, *const T, *const T>>::__invoke(
            *__pred,
            __invoke_identity::<*const T>(*__proj1, __first1),
            __invoke_identity::<*const T>(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_identity_value_type<T: Copy, U: Copy, V: Copy>(
    mut __first1: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
    __last1: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
    mut __first2: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool
where
    pair<T, U>: EqWithX<T, U>,
    V: GetValue<pair<T, U>>,
{
    while map::ne_tree_const_iterator::<T, U, V>(__first1, __last1) {
        if !__invoke_pair::<pair<T, U>, T, U>(
            __pred,
            *__invoke_identity::<*const pair<T, U>>(
                __proj1,
                __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::deref(&raw const __first1),
            ),
            *__invoke_identity::<*const pair<T, U>>(
                __proj2,
                __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::deref(&raw const __first2),
            ),
        ) {
            return false;
        }
        __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::inc(&raw mut __first1);
        __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_identity_tree_const_iterator<T: Copy, U: Copy>(
    mut __first1: __tree_const_iterator<T, *mut U>,
    __last1: __tree_const_iterator<T, *mut U>,
    mut __first2: __tree_const_iterator<T, *mut U>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool
where
    __equal_to: Invoke<T, *const T, *const T>,
    U: GetValue<T>,
{
    while ne_tree_const_iterator::<T, U>(__first1, __last1) {
        if !<__equal_to as Invoke<T, *const T, *const T>>::__invoke(
            __pred,
            *__invoke_identity::<*const T>(
                __proj1,
                __tree_const_iterator::<T, *mut U>::deref::<T>(&raw const __first1),
            ),
            *__invoke_identity::<*const T>(
                __proj2,
                __tree_const_iterator::<T, *mut U>::deref::<T>(&raw const __first2),
            ),
        ) {
            return false;
        }
        __tree_const_iterator::<T, *mut U>::inc(&raw mut __first1);
        __tree_const_iterator::<T, *mut U>::inc(&raw mut __first2);
    }
    true
}

pub trait InvokeFn<T, U, V, _Args0, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> V;
}

pub trait InvokeI32<T, U, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: __equal_to, __args_2: T, __args_3: U) -> bool;
}

impl<U: Copy, T: Copy> EqualIterImpl<*const U, __equal_to, __identity, __equal_to> for *const T
where
    __equal_to: InvokeI32<T, U, Self, *const U>,
{
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: *const U,
        __pred: __equal_to,
        __proj1: __identity,
        __proj2: __identity,
    ) -> bool {
        __equal_iter_impl_identity::<T, U>(__first1, __last1, __first2, __pred, __proj1, __proj2)
    }
}

impl<T: Copy, _Pred: Copy> EqualIterImpl<*const T, *mut _Pred, *mut __identity, _Pred> for *const T
where
    _Pred: InvokeFn<Self, Self, bool, *mut _Pred, Self, Self>,
{
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __pred: *mut _Pred,
        __proj1: *mut __identity,
        __proj2: *mut __identity,
    ) -> bool {
        __equal_iter_impl_identity_ptr::<T, _Pred>(__first1, __last1, __first2, __pred, __proj1, __proj2)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    EqualIterImpl<
        __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
        __equal_to,
        __identity,
        __equal_to,
    > for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>
where
    pair<T, U>: EqWithX<T, U>,
    V: GetValue<pair<T, U>>,
{
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __pred: __equal_to,
        __proj1: __identity,
        __proj2: __identity,
    ) -> bool {
        __equal_iter_impl_identity_value_type::<T, U, V>(__first1, __last1, __first2, __pred, __proj1, __proj2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(MapConstIteratorFieldInfo_2 as EqualIterImpl<MapConstIteratorFieldInfo_2, *mut __equal_to, *mut __identity, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: *mut __equal_to, __proj1: *mut __identity, __proj2: *mut __identity) -> bool = __equal_iter_impl_node);

impl<T: Copy, U: Copy> EqualIterImpl<__tree_const_iterator<T, *mut U>, __equal_to, __identity, __equal_to>
    for __tree_const_iterator<T, *mut U>
where
    __equal_to: Invoke<T, *const T, *const T>,
    U: GetValue<T>,
{
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __pred: __equal_to,
        __proj1: __identity,
        __proj2: __identity,
    ) -> bool {
        __equal_iter_impl_identity_tree_const_iterator::<T, U>(__first1, __last1, __first2, __pred, __proj1, __proj2)
    }
}

#[cfg(feature = "cctest")]
rt::forward!(*mut string as EqualIterImpl<*const string, __equal_to, __identity, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: *const string, __pred: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = crate::test_::cctest::copies::lib::algorithm::__equal_iter_impl);
#[cfg(feature = "v8")]
rt::forward!(*mut MachineType as EqualIterImpl<*mut MachineType, __equal_to, __identity, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_iter_impl_machine_type);

pub trait EqualIterImpl<_InIter2, T, U, _Pred>: Sized {
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: _InIter2,
        __pred: T,
        __proj1: U,
        __proj2: U,
    ) -> bool;
}

#[inline]
pub unsafe fn equal_with_pred_2<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl::<T, __equal_to, __identity>(
        __unwrap_iter::<*const T>(__first1),
        __unwrap_iter::<*const T>(__last1),
        __unwrap_iter::<*const T>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_pred<_InputIterator1: Copy, _InputIterator2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __first1: _InputIterator1,
    __last1: _InputIterator1,
    __first2: _InputIterator2,
    __pred: __equal_to,
) -> bool
where
    T: EqualIterImpl<U, __equal_to, __identity, __equal_to>,
    V: Unwrap<_InputIterator1, T>,
    W: Unwrap<_InputIterator2, U>,
{
    let proj = rt::room!(__identity);
    <T as EqualIterImpl<U, __equal_to, __identity, __equal_to>>::__equal_iter_impl(
        __unwrap_iter_2::<_InputIterator1, T, V>(__first1),
        __unwrap_iter_2::<_InputIterator1, T, V>(__last1),
        __unwrap_iter_2::<_InputIterator2, U, W>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_pred_3<_InputIterator1: Copy, T: Copy, U: Copy>(
    __first1: _InputIterator1,
    __last1: _InputIterator1,
    __first2: _InputIterator1,
    mut __pred: __equal_to,
) -> bool
where
    T: EqualIterImpl<T, *mut __equal_to, *mut __identity, __equal_to>,
    U: Unwrap<_InputIterator1, T>,
{
    let mut proj = rt::room!(__identity);
    <T as EqualIterImpl<T, *mut __equal_to, *mut __identity, __equal_to>>::__equal_iter_impl(
        __unwrap_iter_2::<_InputIterator1, T, U>(__first1),
        __unwrap_iter_2::<_InputIterator1, T, U>(__last1),
        __unwrap_iter_2::<_InputIterator1, T, U>(__first2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_with_pred_str<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: __wrap_iter<*const T>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl::<T, __equal_to, __identity>(
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__first1),
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__last1),
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_pred_ptr___wrap_iter<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: __wrap_iter<*const T>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_ptr_const_2::<T>(
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__first1),
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__last1),
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_2<T: Copy>(__first1: *const T, __last1: *const T, __first2: *const T) -> bool {
    equal_with_pred_2::<T>(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal<_InputIterator1: Copy, _InputIterator2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __first1: _InputIterator1,
    __last1: _InputIterator1,
    __first2: _InputIterator2,
) -> bool
where
    T: EqualIterImpl<U, __equal_to, __identity, __equal_to>,
    V: Unwrap<_InputIterator1, T>,
    W: Unwrap<_InputIterator2, U>,
{
    equal_with_pred::<_InputIterator1, _InputIterator2, T, U, V, W>(
        __first1,
        __last1,
        __first2,
        rt::zeroed!(__equal_to),
    )
}

#[inline]
pub unsafe fn equal_3<_InputIterator1: Copy, T: Copy, U: Copy>(
    __first1: _InputIterator1,
    __last1: _InputIterator1,
    __first2: _InputIterator1,
) -> bool
where
    T: EqualIterImpl<T, *mut __equal_to, *mut __identity, __equal_to>,
    U: Unwrap<_InputIterator1, T>,
{
    equal_with_pred_3::<_InputIterator1, T, U>(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_str<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: __wrap_iter<*const T>,
) -> bool {
    equal_with_pred_str::<T>(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_ptr___wrap_iter<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: __wrap_iter<*const T>,
) -> bool {
    equal_with_pred_ptr___wrap_iter::<T>(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

pub trait EqualIterImplI32<T, _Tp>: Sized {
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: T,
        p4: __equal_to,
        p5: __identity,
        p6: __identity,
    ) -> bool;
}

#[inline]
pub unsafe fn __equal_impl<_Iter1: Copy, _Iter2: Copy, T: Copy>(
    __first1: _Iter1,
    __last1: _Iter1,
    __first2: _Iter2,
    __last2: _Iter2,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool
where
    _Iter1: EqualIterImplI32<_Iter2, T>,
{
    <_Iter1 as EqualIterImplI32<_Iter2, T>>::__equal_iter_impl(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_str<T: Copy, _Pred: Copy, _Proj1: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __comp: _Pred,
    __proj1: _Proj1,
    __proj2: _Proj1,
) -> bool {
    __equal_iter_impl::<T, _Pred, _Proj1>(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_ptr<_Iter1: Copy, _Iter2: Copy, T: Copy, U: Copy, _Pred: Copy>(
    __first1: _Iter1,
    __last1: _Iter1,
    __first2: _Iter2,
    __last2: _Iter2,
    __comp: T,
    __proj1: U,
    __proj2: U,
) -> bool
where
    _Iter1: EqualIterImpl<_Iter2, T, U, _Pred>,
{
    <_Iter1 as EqualIterImpl<_Iter2, T, U, _Pred>>::__equal_iter_impl(
        __first1, __last1, __first2, __comp, __proj1, __proj2,
    )
}

#[inline]
pub unsafe fn __equal_impl_ptr_equal_to_2<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *const T,
    __last2: *const T,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_ptr_const::<T>(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_ptr_equal_to<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *mut T,
    __last2: *mut T,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_ptr_2::<T>(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

impl<T: Copy> EqualImpl<T, __equal_to, __identity> for *mut i8
where
    Self: EqualIterImplI32<T, i8>,
{
    #[inline(always)]
    unsafe fn __equal_impl(
        __first1: Self,
        __last1: Self,
        __first2: T,
        __last2: T,
        __comp: __equal_to,
        __proj1: __identity,
        __proj2: __identity,
    ) -> bool {
        __equal_impl::<*mut i8, T, i8>(__first1, __last1, __first2, __last2, __comp, __proj1, __proj2)
    }
}

rt::forward!(*const i32 as EqualImpl<*const i32, __equal_to, __identity>: __equal_impl(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __comp: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_impl::<*const i32, *const i32, i32>);
rt::forward!(*const u16 as EqualImpl<*const u16, __equal_to, __identity>: __equal_impl(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __comp: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_impl::<*const u16, *const u16, u16>);

impl<T: Copy> EqualImpl<T, __equal_to, __identity> for *mut u8
where
    Self: EqualIterImplI32<T, u8>,
{
    #[inline(always)]
    unsafe fn __equal_impl(
        __first1: Self,
        __last1: Self,
        __first2: T,
        __last2: T,
        __comp: __equal_to,
        __proj1: __identity,
        __proj2: __identity,
    ) -> bool {
        __equal_impl::<*mut u8, T, u8>(__first1, __last1, __first2, __last2, __comp, __proj1, __proj2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut FrameStateDataInstr as EqualImpl<*mut FrameStateDataInstr, __equal_to, __identity>: __equal_impl(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __comp: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_impl::<*mut FrameStateDataInstr, *mut FrameStateDataInstr, FrameStateDataInstr>);
rt::forward!(*const i8 as EqualImpl<*const i8, __equal_to, __identity>: __equal_impl(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __comp: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_impl_str::<i8, __equal_to, __identity>);

impl<T: Copy, U: Copy> EqualImpl<*const u8, T, U> for *const u8 {
    #[inline(always)]
    unsafe fn __equal_impl(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __comp: T,
        __proj1: U,
        __proj2: U,
    ) -> bool {
        __equal_impl_str::<u8, T, U>(__first1, __last1, __first2, __last2, __comp, __proj1, __proj2)
    }
}

rt::forward!(*mut i32 as EqualImpl<*const i32, __equal_to, __identity>: __equal_impl(__first1: Self, __last1: Self, __first2: *const i32, __last2: *const i32, __comp: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_impl_ptr_equal_to_2::<i32>);
rt::forward!(*mut u16 as EqualImpl<*const u16, __equal_to, __identity>: __equal_impl(__first1: Self, __last1: Self, __first2: *const u16, __last2: *const u16, __comp: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_impl_ptr_equal_to_2::<u16>);
rt::forward!(*mut i32 as EqualImpl<*mut i32, __equal_to, __identity>: __equal_impl(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __comp: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_impl_ptr_equal_to::<i32>);
rt::forward!(*mut u32 as EqualImpl<*mut u32, __equal_to, __identity>: __equal_impl(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __comp: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_impl_ptr_equal_to::<u32>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as EqualImpl<*mut *mut ObjectData, __equal_to, __identity>: __equal_impl(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __comp: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_impl_ptr_equal_to::<*mut ObjectData>);

pub trait EqualImpl<_Iter2, _Pred, _Proj1>: Sized {
    unsafe fn __equal_impl(
        __first1: Self,
        __last1: Self,
        __first2: _Iter2,
        __last2: _Iter2,
        __comp: _Pred,
        __proj1: _Proj1,
        __proj2: _Proj1,
    ) -> bool;
}

#[inline]
pub unsafe fn equal_with_last2_and_pred_ptr_2<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *mut T,
    __last2: *mut T,
    __pred: __equal_to,
) -> bool
where
    *mut T: EqualImpl<*mut T, __equal_to, __identity>,
{
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    <*mut T as EqualImpl<*mut T, __equal_to, __identity>>::__equal_impl(
        __unwrap_iter::<*mut T>(__first1),
        __unwrap_iter::<*mut T>(__last1),
        __unwrap_iter::<*mut T>(__first2),
        __unwrap_iter::<*mut T>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_last2_and_pred_ptr<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *const T,
    __last2: *const T,
    __pred: __equal_to,
) -> bool
where
    *mut T: EqualImpl<*const T, __equal_to, __identity>,
{
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    <*mut T as EqualImpl<*const T, __equal_to, __identity>>::__equal_impl(
        __unwrap_iter::<*mut T>(__first1),
        __unwrap_iter::<*mut T>(__last1),
        __unwrap_iter::<*const T>(__first2),
        __unwrap_iter::<*const T>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_last2_and_pred_2<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __pred: __equal_to,
) -> bool
where
    *const T: EqualImpl<*const T, __equal_to, __identity>,
{
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    <*const T as EqualImpl<*const T, __equal_to, __identity>>::__equal_impl(
        __unwrap_iter::<*const T>(__first1),
        __unwrap_iter::<*const T>(__last1),
        __unwrap_iter::<*const T>(__first2),
        __unwrap_iter::<*const T>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_last2_and_pred_wrap_iter<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: __wrap_iter<*const T>,
    __last2: __wrap_iter<*const T>,
    __pred: __equal_to,
) -> bool
where
    *const T: EqualImpl<*const T, __equal_to, __identity>,
{
    if rt::ptr_diff(__last1, __first1) != sub_wrap_iter::<T>(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    <*const T as EqualImpl<*const T, __equal_to, __identity>>::__equal_impl(
        __unwrap_iter::<*const T>(__first1),
        __unwrap_iter::<*const T>(__last1),
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__first2),
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_last2_and_pred_ptr_3<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __pred: __equal_to,
) -> bool
where
    __equal_to: InvokeI32<T, T, *const T, *const T>,
{
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_ptr::<*const T, *const T, __equal_to, __identity, __equal_to>(
        __unwrap_iter::<*const T>(__first1),
        __unwrap_iter::<*const T>(__last1),
        __unwrap_iter::<*const T>(__first2),
        __unwrap_iter::<*const T>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_last2_and_pred_wrap_iter_ptr___wrap_iter<T: Copy>(
    __first1: __wrap_iter<*mut T>,
    __last1: __wrap_iter<*mut T>,
    __first2: __wrap_iter<*const T>,
    __last2: __wrap_iter<*const T>,
    __pred: __equal_to,
) -> bool
where
    *mut T: EqualImpl<*const T, __equal_to, __identity>,
{
    if sub_wrap_iter_ptr_ptr::<T>(__last1, __first1) != sub_wrap_iter::<T>(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    <*mut T as EqualImpl<*const T, __equal_to, __identity>>::__equal_impl(
        __unwrap_iter_2::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(__first1),
        __unwrap_iter_2::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(__last1),
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__first2),
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_last2_and_pred<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: __wrap_iter<*const T>,
    __last2: __wrap_iter<*const T>,
    mut __pred: Option<unsafe fn(*const T, *const T) -> bool>,
) -> bool {
    if sub_wrap_iter::<T>(__last1, __first1) != sub_wrap_iter::<T>(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_ptr::<
        *const T,
        *const T,
        *mut Option<unsafe fn(*const T, *const T) -> bool>,
        *mut __identity,
        Option<unsafe fn(*const T, *const T) -> bool>,
    >(
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__first1),
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__last1),
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__first2),
        __unwrap_iter_2::<__wrap_iter<*const T>, *const T, __unwrap_iter_impl<__wrap_iter<*const T>>>(__last2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

impl<T: Copy> Equal<*mut T> for *mut T
where
    Self: EqualImpl<Self, __equal_to, __identity>,
{
    #[inline(always)]
    unsafe fn equal(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __pred: __equal_to) -> bool {
        equal_with_last2_and_pred_ptr_2::<T>(__first1, __last1, __first2, __last2, __pred)
    }
}

impl<T: Copy> Equal<*const T> for *mut T
where
    Self: EqualImpl<*const T, __equal_to, __identity>,
{
    #[inline(always)]
    unsafe fn equal(__first1: Self, __last1: Self, __first2: *const T, __last2: *const T, __pred: __equal_to) -> bool {
        equal_with_last2_and_pred_ptr::<T>(__first1, __last1, __first2, __last2, __pred)
    }
}

impl<T: Copy> Equal<*const T> for *const T
where
    Self: EqualImpl<Self, __equal_to, __identity>,
{
    #[inline(always)]
    unsafe fn equal(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __pred: __equal_to) -> bool {
        equal_with_last2_and_pred_2::<T>(__first1, __last1, __first2, __last2, __pred)
    }
}

impl<T: Copy> Equal<__wrap_iter<*const T>> for *const T
where
    Self: EqualImpl<Self, __equal_to, __identity>,
{
    #[inline(always)]
    unsafe fn equal(
        __first1: Self,
        __last1: Self,
        __first2: __wrap_iter<*const T>,
        __last2: __wrap_iter<*const T>,
        __pred: __equal_to,
    ) -> bool {
        equal_with_last2_and_pred_wrap_iter::<T>(__first1, __last1, __first2, __last2, __pred)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut i32 as Equal<__wrap_iter<*const i32>>: equal(__first1: Self, __last1: Self, __first2: __wrap_iter<*const i32>, __last2: __wrap_iter<*const i32>, __pred: __equal_to) -> bool = equal_ptr_i32);

impl<T: Copy> Equal<__wrap_iter<*const T>> for __wrap_iter<*mut T>
where
    *mut T: EqualImpl<*const T, __equal_to, __identity>,
{
    #[inline(always)]
    unsafe fn equal(
        __first1: Self,
        __last1: Self,
        __first2: __wrap_iter<*const T>,
        __last2: __wrap_iter<*const T>,
        __pred: __equal_to,
    ) -> bool {
        equal_with_last2_and_pred_wrap_iter_ptr___wrap_iter::<T>(__first1, __last1, __first2, __last2, __pred)
    }
}

pub trait Equal<_InputIterator2>: Sized {
    unsafe fn equal(
        __first1: Self,
        __last1: Self,
        __first2: _InputIterator2,
        __last2: _InputIterator2,
        __pred: __equal_to,
    ) -> bool;
}

#[inline]
pub unsafe fn equal_with_last2<_InputIterator1: Copy, _InputIterator2: Copy>(
    __first1: _InputIterator1,
    __last1: _InputIterator1,
    __first2: _InputIterator2,
    __last2: _InputIterator2,
) -> bool
where
    _InputIterator1: Equal<_InputIterator2>,
{
    <_InputIterator1 as Equal<_InputIterator2>>::equal(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_with_last2_ptr<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
) -> bool
where
    __equal_to: InvokeI32<T, T, *const T, *const T>,
{
    equal_with_last2_and_pred_ptr_3::<T>(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

pub trait Sub: Sized {
    unsafe fn sub(a: Self, b: Self) -> i32;
}

#[inline]
pub unsafe fn __fill<_Tp: Copy>(__first: *mut _Tp, __last: *mut _Tp, __value: *const _Tp) -> *mut _Tp {
    __fill_n_ptr_isize::<_Tp>(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_ptr<_Tp: Copy>(
    __first: __wrap_iter<*mut _Tp>,
    __last: __wrap_iter<*mut _Tp>,
    __value: *const _Tp,
) -> __wrap_iter<*mut _Tp> {
    __fill_n_ptr_wrap_iter::<_Tp>(__first, sub_wrap_iter_ptr_ptr::<_Tp>(__last, __first), __value)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __fill_unaligned_slot<_Tp: Copy>(
    __first: UnalignedSlot<_Tp>,
    __last: UnalignedSlot<_Tp>,
    __value: *const _Tp,
) -> UnalignedSlot<_Tp>
where
    SlotBase<UnalignedSlot<_Tp>, _Tp, 1>: Inc<UnalignedSlot<_Tp>>,
    UnalignedSlot<_Tp>: Sub,
{
    __fill_n_unaligned_slot::<_Tp>(__first, <UnalignedSlot<_Tp> as Sub>::sub(__last, __first), __value)
}

impl<_Tp: Copy> Fill<_Tp> for *mut _Tp {
    #[inline(always)]
    unsafe fn __fill(__first: Self, __last: Self, __value: *const _Tp) -> Self {
        __fill::<_Tp>(__first, __last, __value)
    }
}

impl<_Tp: Copy> Fill<_Tp> for __wrap_iter<*mut _Tp> {
    #[inline(always)]
    unsafe fn __fill(__first: Self, __last: Self, __value: *const _Tp) -> Self {
        __fill_ptr::<_Tp>(__first, __last, __value)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> Fill<_Tp> for UnalignedSlot<_Tp>
where
    SlotBase<Self, _Tp, 1>: Inc<Self>,
    Self: Sub,
{
    #[inline(always)]
    unsafe fn __fill(__first: Self, __last: Self, __value: *const _Tp) -> Self {
        __fill_unaligned_slot::<_Tp>(__first, __last, __value)
    }
}

pub trait Fill<_Tp>: Sized {
    unsafe fn __fill(__first: Self, __last: Self, __value: *const _Tp) -> Self;
}

#[inline]
pub unsafe fn fill<_ForwardIterator: Copy, _Tp: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: *const _Tp,
) where
    _ForwardIterator: Fill<_Tp>,
{
    <_ForwardIterator as Fill<_Tp>>::__fill(__first, __last, __value);
}

pub trait Inc<Subclass>: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Subclass;
}

// fill_n isn't specialized for std::memset, because the compiler already optimizes the loop to a call to std::memset.

#[inline]
pub unsafe fn __fill_n_ptr_isize<_Tp: Copy>(mut __first: *mut _Tp, mut __n: isize, __value: *const _Tp) -> *mut _Tp {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n<_Tp: Copy>(mut __first: *mut _Tp, mut __n: usize, __value: *const _Tp) -> *mut _Tp {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_ptr_i32<_Tp: Copy>(mut __first: *mut _Tp, mut __n: i32, __value: *const _Tp) -> *mut _Tp {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_hash_node<T: Copy, U: Copy>(
    mut __first: *mut *mut __hash_node_base<*mut __hash_node<T, U>>,
    mut __n: usize,
    __value: *const *mut rt::c_void,
) -> *mut *mut __hash_node_base<*mut __hash_node<T, U>> {
    while __n > 0 {
        *__first = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<T, U>>>();
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_ptr_wrap_iter<_Tp: Copy>(
    mut __first: __wrap_iter<*mut _Tp>,
    mut __n: isize,
    __value: *const _Tp,
) -> __wrap_iter<*mut _Tp> {
    while __n > 0 {
        *__first.deref() = *__value;
        __wrap_iter::<*mut _Tp>::inc(&raw mut __first);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_ptr_usize<_Tp: Copy>(mut __first: *mut _Tp, mut __n: usize, __value: *const _Tp) -> *mut _Tp
where
    _Tp: AssignMove<*const _Tp, (), (), ()>,
{
    while __n > 0 {
        <_Tp as AssignMove<*const _Tp, (), (), ()>>::assign_move(__first, __value);
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __fill_n_unaligned_slot<_Tp: Copy>(
    mut __first: UnalignedSlot<_Tp>,
    mut __n: i32,
    __value: *const _Tp,
) -> UnalignedSlot<_Tp>
where
    SlotBase<UnalignedSlot<_Tp>, _Tp, 1>: Inc<UnalignedSlot<_Tp>>,
{
    while __n > 0 {
        UnalignedSlotReference::<_Tp>::assign_value(&mut __first.deref(), *__value);
        <SlotBase<UnalignedSlot<_Tp>, _Tp, 1> as Inc<UnalignedSlot<_Tp>>>::inc(
            &raw mut __first as *mut SlotBase<UnalignedSlot<_Tp>, _Tp, 1>,
        );
        __n -= 1;
    }
    __first
}

impl<_Tp: Copy> FillN<usize, _Tp> for *mut _Tp {
    #[inline(always)]
    unsafe fn __fill_n(__first: Self, __n: usize, __value: *const _Tp) -> Self {
        __fill_n::<_Tp>(__first, __n, __value)
    }
}

impl<_Tp: Copy> FillN<i32, _Tp> for *mut _Tp {
    #[inline(always)]
    unsafe fn __fill_n(__first: Self, __n: i32, __value: *const _Tp) -> Self {
        __fill_n_ptr_i32::<_Tp>(__first, __n, __value)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut atomic<u32, AtomicBaseTrue<u32>> as FillN<u32, FlagValue<i32>>: __fill_n(__first: Self, __n: u32, __value: *const FlagValue<i32>) -> Self = __fill_n_u32_atomic);
#[cfg(feature = "benchmarks")]
rt::forward!(back_insert_iterator<vector<usize, allocator<usize>>> as FillN<i32, usize>: __fill_n(__first: Self, __n: i32, __value: *const usize) -> Self = crate::test_::benchmarks::cpp::copies::lib::algorithm::__fill_n);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as FillN<u32, i32>: __fill_n(__first: Self, __n: u32, __value: *const i32) -> Self = __fill_n_u8_u32);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as FillN<u32, i32>: __fill_n(__first: Self, __n: u32, __value: *const i32) -> Self = __fill_n_u32_ptr_u32);
#[cfg(feature = "v8")]
rt::forward!(*mut ValueType as FillN<u32, ValueType>: __fill_n(__first: Self, __n: u32, __value: *const ValueType) -> Self = __fill_n_value_type);

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __fill_n_bit_iterator<T: Copy, _Size: Copy, _Tp: Copy>(
    __first: __bit_iterator<T, false, *mut usize>,
    __n: _Size,
    __value: *const _Tp,
) -> __bit_iterator<T, false, *mut usize>
where
    SpecializedAlgorithmBitIteratorSingleIterator<__single_iterator<__bit_iterator<T, false, *mut usize>>>:
        CallWithFirstAndN<T, _Size, _Tp>,
{
    <SpecializedAlgorithmBitIteratorSingleIterator<__single_iterator<__bit_iterator<T, false, *mut usize>>> as CallWithFirstAndN<T, _Size, _Tp>>::call(__first, __n, __value)
}

#[cfg(feature = "v8")]
pub trait CallWithFirstAndN<T, _Size, _Tp>: Sized {
    unsafe fn call(
        __first: __bit_iterator<T, false, *mut usize>,
        __n: _Size,
        __value: *const _Tp,
    ) -> __bit_iterator<T, false, *mut usize>;
}

#[cfg(feature = "v8")]
impl<_Size: Copy, _Tp: Copy, T: Copy> FillN<_Size, _Tp> for __bit_iterator<T, false, *mut usize>
where
    SpecializedAlgorithmBitIteratorSingleIterator<__single_iterator<Self>>: CallWithFirstAndN<T, _Size, _Tp>,
{
    #[inline(always)]
    unsafe fn __fill_n(__first: Self, __n: _Size, __value: *const _Tp) -> Self {
        __fill_n_bit_iterator::<T, _Size, _Tp>(__first, __n, __value)
    }
}

pub trait FillN<_Size, _Tp>: Sized {
    unsafe fn __fill_n(__first: Self, __n: _Size, __value: *const _Tp) -> Self;
}

#[inline]
pub unsafe fn fill_n<_OutputIterator: Copy, _Size: Copy, _Tp: Copy>(
    __first: _OutputIterator,
    __n: _Size,
    __value: *const _Tp,
) -> _OutputIterator
where
    _OutputIterator: FillN<_Size, _Tp>,
{
    <_OutputIterator as FillN<_Size, _Tp>>::__fill_n(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_hash_node<T: Copy, U: Copy>(
    __first: *mut *mut __hash_node_base<*mut __hash_node<T, U>>,
    __n: usize,
    __value: *const *mut rt::c_void,
) -> *mut *mut __hash_node_base<*mut __hash_node<T, U>> {
    __fill_n_hash_node::<T, U>(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_ptr<_Tp: Copy>(__first: *mut _Tp, __n: usize, __value: *const _Tp) -> *mut _Tp
where
    _Tp: AssignMove<*const _Tp, (), (), ()>,
{
    __fill_n_ptr_usize::<_Tp>(__first, __n, __value)
}

/// generic implementation
#[inline]
pub unsafe fn __find_generic<_Iter: Copy, _Tp: Copy, T: Copy>(
    __first: _Iter,
    __last: _Iter,
    __value: *const _Tp,
    __proj: T,
) -> _Iter
where
    _Iter: FindIf<_Tp, T, FindGenericClosure<_Iter, _Tp>>,
{
    <_Iter as FindIf<_Tp, T, FindGenericClosure<_Iter, _Tp>>>::__find_if(
        __first,
        __last,
        &mut FindGenericClosure::<_Iter, _Tp> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_string<_Tp: Copy>(
    __first: *const string,
    __last: *const string,
    __value: *const _Tp,
    __proj: __identity,
) -> *const string
where
    FindGenericClosure<*const string, _Tp>: CallWithArgsAndArgs<*const string, bool, *const string, (), 0, 0, 0>,
{
    __find_if_string::<_Tp>(
        __first,
        __last,
        &mut FindGenericClosure::<*const string, _Tp> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_ptr<T: Copy, U: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *mut U,
    __proj: __identity,
) -> *mut *mut T {
    __find_if_ptr::<T, U>(
        __first,
        __last,
        &mut FindGenericClosure::<*mut *mut T, *mut U> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_2<T: Copy, _Tp: Copy>(
    __first: *mut T,
    __last: *mut T,
    __value: *const _Tp,
    __proj: __identity,
) -> *mut T
where
    FindGenericClosure<*mut T, _Tp>: CallWithArgsAndArgs<*mut T, bool, *mut T, (), 0, 0, 0>,
{
    __find_if_4::<T, _Tp>(
        __first,
        __last,
        &mut FindGenericClosure::<*mut T, _Tp> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_3<_Tp: Copy>(
    __first: *mut _Tp,
    __last: *mut _Tp,
    __value: *const _Tp,
    __proj: __identity,
) -> *mut _Tp
where
    _Tp: Eq,
{
    __find_if_5::<_Tp>(
        __first,
        __last,
        &mut FindGenericClosure::<*mut _Tp, _Tp> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

pub trait FindIf<T, U, _Pred>: Sized {
    unsafe fn __find_if(__first: Self, __last: Self, __pred: *mut _Pred, __proj: U) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindGenericClosure<_Iter, _Tp> {
    pub __value: *const _Tp,
    pub _of: std::marker::PhantomData<_Iter>,
}

impl FindGenericClosure<*const u16, u16> {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: u16) -> bool { __val == *(*this).__value }
}

impl<_Iter: Copy, T: Copy> FindGenericClosure<_Iter, *const T> {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const T) -> bool { __val == *(*this).__value }

    #[inline]
    pub unsafe fn call_2(this: *const Self, __val: *mut T) -> bool { __val as *const T == *(*this).__value }
}

impl<_Iter: Copy> FindGenericClosure<_Iter, string_view> {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: string_view) -> bool { eq(__val, *(*this).__value) }
}

impl<_Iter: Copy> FindGenericClosure<_Iter, usize> {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: usize) -> bool { __val == *(*this).__value }
}

#[cfg(feature = "v8")]
impl<_Iter: Copy> FindGenericClosure<_Iter, MapRef> {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: MapRef) -> bool {
        eq_object_ref(__val.base.base, (*(*this).__value).base.base)
    }
}

impl<_Iter: Copy, T: Copy> FindGenericClosure<_Iter, *mut T> {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *mut T) -> bool { __val == *(*this).__value }
}

impl<T: Copy, U: Copy> FindGenericClosure<*mut *mut T, *mut U> {
    #[inline]
    pub unsafe fn call_ptr(this: *const Self, __val: *mut T) -> bool { __val == *(*this).__value as *mut T }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FindGenericClosure<*mut pair<Option<T>, *mut rt::c_void>, pair<Option<T>, *mut rt::c_void>> {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: pair<Option<T>, *mut rt::c_void>) -> bool {
        eq_fn::<T>(__val, *(*this).__value)
    }
}

impl<const N: usize> FindGenericClosure<*mut string, [i8; N]> {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *mut string) -> bool { eq_str(__val, (*this).__value as *const i8) }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindGenericClosure<*mut Global<T>, Local<T>> {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *mut Global<T>) -> bool {
        PersistentBase::<T>::eq_local(__val as *const PersistentBase<T>, (*this).__value)
    }
}

impl<_Tp: Copy> FindGenericClosure<*mut _Tp, _Tp> {
    #[inline]
    pub unsafe fn call_ref(this: *const Self, __val: *mut _Tp) -> bool
    where
        _Tp: Eq,
    {
        <_Tp as Eq>::eq(__val, (*this).__value)
    }
}

pub trait Eq: Sized {
    unsafe fn eq(this: *const Self, other: *const Self) -> bool;
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type FindGenericClosureFn = FindGenericClosure<
    *mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type FindGenericClosureFn_2 = FindGenericClosure<
    *mut pair<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
    pair<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(feature = "unittests")]
pub type FindGenericClosureGCed =
    FindGenericClosure<*const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, *const GCed>;

#[cfg(feature = "torque_base")]
rt::forward!(FindGenericClosure<*const *const i8, string> as CallWithArgsAndArgs<*const i8, bool, *const *const i8, (), 0, 0, 0>: call(this: *const Self, __val: *const i8) -> bool = FindGenericClosure::<*const *const i8, string>::call);
#[cfg(feature = "torque_base")]
rt::forward!(FindGenericClosure<*const *const i8, string_view> as CallWithArgsAndArgs<*const i8, bool, *const *const i8, (), 0, 0, 0>: call(this: *const Self, __val: *const i8) -> bool = FindGenericClosure::<*const *const i8, string_view>::call_str);

impl CallWithArgsAndArgs<u16, bool, *const u16, (), 0, 0, 0> for FindGenericClosure<*const u16, u16> {
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: u16) -> bool { FindGenericClosure::<*const u16, u16>::call(this, __val) }
}

impl<T: Copy, _Iter: Copy> CallWithArgsAndArgs<*const T, bool, _Iter, (), 0, 0, 0>
    for FindGenericClosure<_Iter, *const T>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: *const T) -> bool {
        FindGenericClosure::<_Iter, *const T>::call(this, __val)
    }
}

#[cfg(feature = "redline")]
rt::forward!(FindGenericClosure<*const string, [i8; 21]> as CallWithArgsAndArgs<*const string, bool, *const string, (), 0, 0, 0>: call(this: *const Self, __val: *const string) -> bool = FindGenericClosure::<*const string, [i8; 21]>::call);
#[cfg(feature = "testing")]
rt::forward!(FindGenericClosure<*const string, string> as CallWithArgsAndArgs<*const string, bool, *const string, (), 0, 0, 0>: call(this: *const Self, __val: *const string) -> bool = FindGenericClosure::<*const string, string>::call);
#[cfg(feature = "redline")]
rt::forward!(FindGenericClosure<*const string_view, string> as CallWithArgsAndArgs<string_view, bool, *const string_view, (), 0, 0, 0>: call(this: *const Self, __val: string_view) -> bool = FindGenericClosure::<*const string_view, string>::call);

impl<_Iter: Copy> CallWithArgsAndArgs<string_view, bool, _Iter, (), 0, 0, 0>
    for FindGenericClosure<_Iter, string_view>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: string_view) -> bool {
        FindGenericClosure::<_Iter, string_view>::call(this, __val)
    }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<*const u8, i8> as CallWithArgsAndArgs<u8, bool, *const u8, (), 0, 0, 0>: call(this: *const Self, __val: u8) -> bool = FindGenericClosure::<*const u8, i8>::call);

impl<_Iter: Copy> CallWithArgsAndArgs<usize, bool, _Iter, (), 0, 0, 0> for FindGenericClosure<_Iter, usize> {
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: usize) -> bool { FindGenericClosure::<_Iter, usize>::call(this, __val) }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<*const u16, i8> as CallWithArgsAndArgs<u16, bool, *const u16, (), 0, 0, 0>: call(this: *const Self, __val: u16) -> bool = FindGenericClosure::<*const u16, i8>::call);

#[cfg(feature = "v8")]
impl<T: Copy, _Iter: Copy> CallWithArgsAndArgs<MapRef, bool, T, (), 0, 0, 0> for FindGenericClosure<_Iter, MapRef> {
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: MapRef) -> bool { FindGenericClosure::<_Iter, MapRef>::call(this, __val) }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<*const OpIndex, OpIndex> as CallWithArgsAndArgs<OpIndex, bool, *const OpIndex, (), 0, 0, 0>: call(this: *const Self, __val: OpIndex) -> bool = FindGenericClosure::<*const OpIndex, OpIndex>::call);

impl<T: Copy, _Iter: Copy> CallWithArgsAndArgs<*mut T, bool, _Iter, (), 0, 0, 0> for FindGenericClosure<_Iter, *mut T> {
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: *mut T) -> bool { FindGenericClosure::<_Iter, *mut T>::call(this, __val) }
}

impl<T: Copy, _Iter: Copy> CallWithArgsAndArgs<*mut T, bool, _Iter, (), 0, 0, 0>
    for FindGenericClosure<_Iter, *const T>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: *mut T) -> bool {
        FindGenericClosure::<_Iter, *const T>::call_2(this, __val)
    }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<*mut PairString16, PairString16> as CallWithArgsAndArgs<*mut PairString16, bool, *mut PairString16, (), 0, 0, 0>: call(this: *const Self, __val: *mut PairString16) -> bool = FindGenericClosure::<*mut PairString16, PairString16>::call);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy>
    CallWithArgsAndArgs<pair<Option<T>, *mut rt::c_void>, bool, *mut pair<Option<T>, *mut rt::c_void>, (), 0, 0, 0>
    for FindGenericClosure<*mut pair<Option<T>, *mut rt::c_void>, pair<Option<T>, *mut rt::c_void>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: pair<Option<T>, *mut rt::c_void>) -> bool {
        FindGenericClosure::<*mut pair<Option<T>, *mut rt::c_void>, pair<Option<T>, *mut rt::c_void>>::call(this, __val)
    }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<*mut shared_ptr<BackingStore>, shared_ptr<BackingStore>> as CallWithArgsAndArgs<shared_ptr<BackingStore>, bool, *mut shared_ptr<BackingStore>, (), 0, 0, 0>: call(this: *const Self, __val: shared_ptr<BackingStore>) -> bool = FindGenericClosure::<*mut shared_ptr<BackingStore>, shared_ptr<BackingStore>>::call);

impl<const N: usize> CallWithArgsAndArgs<*mut string, bool, *mut string, (), 0, 0, 0>
    for FindGenericClosure<*mut string, [i8; N]>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: *mut string) -> bool {
        FindGenericClosure::<*mut string, [i8; N]>::call(this, __val)
    }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<*mut string, string> as CallWithArgsAndArgs<*mut string, bool, *mut string, (), 0, 0, 0>: call(this: *const Self, __val: *mut string) -> bool = FindGenericClosure::<*mut string, string>::call);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithArgsAndArgs<*mut Global<T>, bool, *mut Global<T>, (), 0, 0, 0>
    for FindGenericClosure<*mut Global<T>, Local<T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: *mut Global<T>) -> bool {
        FindGenericClosure::<*mut Global<T>, Local<T>>::call(this, __val)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<*mut Option<unsafe fn(*mut Isolate)>, Option<unsafe fn(*mut Isolate)>> as CallWithArgsAndArgs<Option<unsafe fn(*mut Isolate)>, bool, *mut Option<unsafe fn(*mut Isolate)>, (), 0, 0, 0>: call(this: *const Self, __val: Option<unsafe fn(*mut Isolate)>) -> bool = FindGenericClosure::<*mut Option<unsafe fn(*mut Isolate)>, Option<unsafe fn(*mut Isolate)>>::call);

#[inline]
pub unsafe fn __find<_Iter: Copy, _Tp: Copy, T: Copy>(
    __first: _Iter,
    __last: _Iter,
    __value: *const _Tp,
    __proj: T,
) -> _Iter
where
    _Iter: FindIf<_Tp, T, FindGenericClosure<_Iter, _Tp>>,
{
    __find_generic::<_Iter, _Tp, T>(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string<_Tp: Copy>(
    __first: *const string,
    __last: *const string,
    __value: *const _Tp,
    __proj: __identity,
) -> *const string
where
    FindGenericClosure<*const string, _Tp>: CallWithArgsAndArgs<*const string, bool, *const string, (), 0, 0, 0>,
{
    __find_generic_string::<_Tp>(__first, __last, __value, __proj)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __find_base_page<T: Copy>(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __value: *const *mut T,
    __proj: __identity,
) -> *mut *mut BasePage {
    __find_generic_ptr::<BasePage, T>(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_ptr_2<T: Copy, _Tp: Copy>(
    __first: *mut T,
    __last: *mut T,
    __value: *const _Tp,
    __proj: __identity,
) -> *mut T
where
    FindGenericClosure<*mut T, _Tp>: CallWithArgsAndArgs<*mut T, bool, *mut T, (), 0, 0, 0>,
{
    __find_generic_2::<T, _Tp>(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_ptr<_Tp: Copy>(
    __first: *mut _Tp,
    __last: *mut _Tp,
    __value: *const _Tp,
    __proj: __identity,
) -> *mut _Tp
where
    _Tp: Eq,
{
    __find_generic_3::<_Tp>(__first, __last, __value, __proj)
}

#[cfg(feature = "v8")]
rt::forward!(*const u16 as FindVectorized<u16>: __find_vectorized(__first: Self, __last: Self, __value: u16) -> Self = __find_vectorized_u16);
#[cfg(feature = "v8")]
rt::forward!(*const usize as FindVectorized<usize>: __find_vectorized(__first: Self, __last: Self, __value: usize) -> Self = __find_vectorized_usize_const);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as FindVectorized<usize>: __find_vectorized(__first: Self, __last: Self, __value: usize) -> Self = __find_vectorized_usize);

pub trait FindVectorized<_Tp>: Sized {
    unsafe fn __find_vectorized(__first: Self, __last: Self, __value: _Tp) -> Self;
}

/// trivially equality comparable implementations
#[inline]
pub unsafe fn __find_ptr_4<T: Copy, _Tp: Copy>(__first: T, __last: T, __value: _Tp, p4: __identity) -> T
where
    T: FindVectorized<_Tp>,
{
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    <T as FindVectorized<_Tp>>::__find_vectorized(__first, __last, __value)
}

#[inline]
pub unsafe fn __find_ptr_3<T: Copy, _Up: Copy>(__first: T, __last: T, __value: *const _Up, p4: __identity) -> T
where
    T: FindIf<_Up, __identity, FindGenericClosure<T, _Up>>,
{
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic::<T, _Up, __identity>(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn __find_ptr_const<_Tp: Copy>(
    __first: *const _Tp,
    __last: *const _Tp,
    __value: _Tp,
    p4: __identity,
) -> *const _Tp
where
    *const _Tp: ConstexprWmemchr<_Tp>,
{
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = <*const _Tp as ConstexprWmemchr<_Tp>>::__constexpr_wmemchr(
        __first,
        __value,
        rt::ptr_diff(__last, __first) as usize,
    );
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_ptr_const_2<_Tp: Copy>(
    __first: *const _Tp,
    __last: *const _Tp,
    __value: _Tp,
    p4: __identity,
) -> *const _Tp {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = __constexpr_memchr_const::<_Tp>(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_ptr_5<_Tp: Copy>(__first: *mut _Tp, __last: *mut _Tp, __value: _Tp, p4: __identity) -> *mut _Tp
where
    *mut _Tp: ConstexprWmemchrI32<_Tp>,
{
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = <*mut _Tp as ConstexprWmemchrI32<_Tp>>::__constexpr_wmemchr(
        __first,
        __value,
        rt::ptr_diff(__last, __first) as usize,
    );
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_ptr_void<T: Copy>(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *mut T,
    p4: __identity,
) -> *mut *mut rt::c_void {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic_ptr::<rt::c_void, T>(__first, __last, __value, proj)
}

pub trait ConstexprWmemchr<_Tp>: Sized {
    unsafe fn __constexpr_wmemchr(__str: Self, __value: _Tp, __count: usize) -> Self;
}

pub trait ConstexprWmemchrI32<_Tp>: Sized {
    unsafe fn __constexpr_wmemchr(__str: Self, __value: _Tp, __count: usize) -> Self;
}

#[cfg(feature = "tests")]
rt::forward!(*mut i8 as Find<i8, i8, i8>: __find(__first: Self, __last: Self, __value: i8, p4: __identity) -> Self = crate::test_::shared::copies::lib::algorithm::__find);

impl<_Up: Copy, T: Copy, T_2: Copy> Find<*const _Up, T, _Up> for T_2
where
    Self: FindIf<_Up, __identity, FindGenericClosure<Self, _Up>>,
{
    #[inline(always)]
    unsafe fn __find(__first: Self, __last: Self, __value: *const _Up, p4: __identity) -> Self {
        __find_ptr_3::<T_2, _Up>(__first, __last, __value, p4)
    }
}

/// __bit_iterator implementation
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_bool<_Cp: Copy, const N: bool>(
    mut __first: __bit_iterator<_Cp, true>,
    mut __n: usize,
) -> __bit_iterator<_Cp, true>
where
    usize: InvertIf<N>,
{
    let bits_per_word: i32 = 64;
    // do first partial word
    if __first.__ctz != 0 {
        let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz) as usize;
        let dn = clz_f.min(__n);
        let m = __middle_mask(clz_f.wrapping_sub(dn) as u32, __first.__ctz);
        let b = <usize as InvertIf<N>>::__invert_if(*__first.__seg) & m;
        if b != 0 {
            return <__bit_iterator<_Cp, true>>::new(__first.__seg, __countr_zero(b) as u32);
        }
        if __n == dn {
            return __first.add(__n as isize);
        }
        __n = __n.wrapping_sub(dn);
        __first.__seg = __first.__seg.add(1);
    }
    // do middle whole words
    while __n >= bits_per_word as usize {
        let b = <usize as InvertIf<N>>::__invert_if(*__first.__seg);
        if b != 0 {
            return <__bit_iterator<_Cp, true>>::new(__first.__seg, __countr_zero(b) as u32);
        }
        __first.__seg = __first.__seg.add(1);
        __n = __n.wrapping_sub(bits_per_word as usize);
    }
    // do last partial word
    if __n > 0 {
        let m = __trailing_mask((bits_per_word as usize).wrapping_sub(__n) as u32);
        let b = <usize as InvertIf<N>>::__invert_if(*__first.__seg) & m;
        if b != 0 {
            return <__bit_iterator<_Cp, true>>::new(__first.__seg, __countr_zero(b) as u32);
        }
    }
    <__bit_iterator<_Cp, true>>::new(__first.__seg, __n as u32)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_bit_iterator<_Cp: Copy>(
    __first: __bit_iterator<_Cp, true>,
    __last: __bit_iterator<_Cp, true>,
    __value: bool,
    p4: __identity,
) -> __bit_iterator<_Cp, true> {
    if __value {
        return __find_bool::<_Cp, false>(__first, sub::<_Cp>(__last, __first) as usize);
    }
    __find_bool::<_Cp, true>(__first, sub::<_Cp>(__last, __first) as usize)
}

pub trait Find<T, _Tp, _Up>: Sized {
    unsafe fn __find(__first: Self, __last: Self, __value: T, p4: __identity) -> Self;
}

/// public API
#[inline]
pub unsafe fn find_ptr<_InputIterator: Copy, T: Copy, _Tp: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __value: T,
) -> _InputIterator
where
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, _InputIterator>,
    _InputIterator: Find<T, _Tp, _Tp>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_InputIterator, _InputIterator, __unwrap_iter_impl<_InputIterator>>(
        __first,
        <_InputIterator as Find<T, _Tp, _Tp>>::__find(
            __unwrap_iter::<_InputIterator>(__first),
            __unwrap_iter::<_InputIterator>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find<T: Copy, _Tp: Copy>(__first: *const T, __last: *const T, __value: *const _Tp) -> *const T
where
    FindGenericClosure<*const T, _Tp>: CallWithArgsAndArgs<T, bool, *const T, (), 0, 0, 0>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<*const T, *const T, __unwrap_iter_impl<*const T>>(
        __first,
        __find::<*const T, _Tp, __identity>(
            __unwrap_iter::<*const T>(__first),
            __unwrap_iter::<*const T>(__last),
            __value,
            proj,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_bit_iterator<T: Copy>(
    __first: __bit_iterator<T, true>,
    __last: __bit_iterator<T, true>,
    __value: bool,
) -> __bit_iterator<T, true> {
    let proj = rt::room!(__identity);
    __rewrap_iter::<__bit_iterator<T, true>, __bit_iterator<T, true>, UnwrapIterImplFalse<__bit_iterator<T, true>>>(
        __first,
        __find_bit_iterator::<T>(
            __unwrap_iter_2::<
                __bit_iterator<T, true>,
                __bit_iterator<T, true>,
                UnwrapIterImplFalse<__bit_iterator<T, true>>,
            >(__first),
            __unwrap_iter_2::<
                __bit_iterator<T, true>,
                __bit_iterator<T, true>,
                UnwrapIterImplFalse<__bit_iterator<T, true>>,
            >(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_wrap_iter<T: Copy, _Tp: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __value: *const _Tp,
) -> __wrap_iter<T>
where
    __unwrap_iter_impl<__wrap_iter<T>>: Rewrap<__wrap_iter<T>, T>,
    T: FindIf<_Tp, __identity, FindGenericClosure<T, _Tp>>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<__wrap_iter<T>, T, __unwrap_iter_impl<__wrap_iter<T>>>(
        __first,
        __find_ptr_3::<T, _Tp>(
            __unwrap_iter_2::<__wrap_iter<T>, T, __unwrap_iter_impl<__wrap_iter<T>>>(__first),
            __unwrap_iter_2::<__wrap_iter<T>, T, __unwrap_iter_impl<__wrap_iter<T>>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_wrap_iter_6<_Tp: Copy>(
    __first: __wrap_iter<*const _Tp>,
    __last: __wrap_iter<*const _Tp>,
    __value: _Tp,
) -> __wrap_iter<*const _Tp>
where
    *const _Tp: ConstexprWmemchr<_Tp>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<__wrap_iter<*const _Tp>, *const _Tp, __unwrap_iter_impl<__wrap_iter<*const _Tp>>>(
        __first,
        __find_ptr_const::<_Tp>(
            __unwrap_iter_2::<__wrap_iter<*const _Tp>, *const _Tp, __unwrap_iter_impl<__wrap_iter<*const _Tp>>>(
                __first,
            ),
            __unwrap_iter_2::<__wrap_iter<*const _Tp>, *const _Tp, __unwrap_iter_impl<__wrap_iter<*const _Tp>>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_string<_Tp: Copy>(
    __first: __wrap_iter<*const string>,
    __last: __wrap_iter<*const string>,
    __value: *const _Tp,
) -> __wrap_iter<*const string>
where
    FindGenericClosure<*const string, _Tp>: CallWithArgsAndArgs<*const string, bool, *const string, (), 0, 0, 0>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<__wrap_iter<*const string>, *const string, __unwrap_iter_impl<__wrap_iter<*const string>>>(
        __first,
        __find_string::<_Tp>(
            __unwrap_iter_2::<__wrap_iter<*const string>, *const string, __unwrap_iter_impl<__wrap_iter<*const string>>>(
                __first,
            ),
            __unwrap_iter_2::<__wrap_iter<*const string>, *const string, __unwrap_iter_impl<__wrap_iter<*const string>>>(
                __last,
            ),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_wrap_iter_3<T: Copy, _Tp: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __value: *const _Tp,
) -> __wrap_iter<T>
where
    __unwrap_iter_impl<__wrap_iter<T>>: Rewrap<__wrap_iter<T>, T>,
    T: FindIf<_Tp, __identity, FindGenericClosure<T, _Tp>>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<__wrap_iter<T>, T, __unwrap_iter_impl<__wrap_iter<T>>>(
        __first,
        __find::<T, _Tp, __identity>(
            __unwrap_iter_2::<__wrap_iter<T>, T, __unwrap_iter_impl<__wrap_iter<T>>>(__first),
            __unwrap_iter_2::<__wrap_iter<T>, T, __unwrap_iter_impl<__wrap_iter<T>>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_usize<T: Copy>(__first: __wrap_iter<T>, __last: __wrap_iter<T>, __value: usize) -> __wrap_iter<T>
where
    __unwrap_iter_impl<__wrap_iter<T>>: Rewrap<__wrap_iter<T>, T>,
    T: FindVectorized<usize>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<__wrap_iter<T>, T, __unwrap_iter_impl<__wrap_iter<T>>>(
        __first,
        __find_ptr_4::<T, usize>(
            __unwrap_iter_2::<__wrap_iter<T>, T, __unwrap_iter_impl<__wrap_iter<T>>>(__first),
            __unwrap_iter_2::<__wrap_iter<T>, T, __unwrap_iter_impl<__wrap_iter<T>>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_wrap_iter_5<_Tp: Copy>(
    __first: __wrap_iter<*const _Tp>,
    __last: __wrap_iter<*const _Tp>,
    __value: _Tp,
) -> __wrap_iter<*const _Tp> {
    let proj = rt::room!(__identity);
    __rewrap_iter::<__wrap_iter<*const _Tp>, *const _Tp, __unwrap_iter_impl<__wrap_iter<*const _Tp>>>(
        __first,
        __find_ptr_const_2::<_Tp>(
            __unwrap_iter_2::<__wrap_iter<*const _Tp>, *const _Tp, __unwrap_iter_impl<__wrap_iter<*const _Tp>>>(
                __first,
            ),
            __unwrap_iter_2::<__wrap_iter<*const _Tp>, *const _Tp, __unwrap_iter_impl<__wrap_iter<*const _Tp>>>(__last),
            __value,
            proj,
        ),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn find_base_page<T: Copy>(
    __first: __wrap_iter<*mut *mut BasePage>,
    __last: __wrap_iter<*mut *mut BasePage>,
    __value: *const *mut T,
) -> __wrap_iter<*mut *mut BasePage> {
    let proj = rt::room!(__identity);
    __rewrap_iter::<
        __wrap_iter<*mut *mut BasePage>,
        *mut *mut BasePage,
        __unwrap_iter_impl<__wrap_iter<*mut *mut BasePage>>,
    >(
        __first,
        __find_base_page::<T>(
            __unwrap_iter_2::<
                __wrap_iter<*mut *mut BasePage>,
                *mut *mut BasePage,
                __unwrap_iter_impl<__wrap_iter<*mut *mut BasePage>>,
            >(__first),
            __unwrap_iter_2::<
                __wrap_iter<*mut *mut BasePage>,
                *mut *mut BasePage,
                __unwrap_iter_impl<__wrap_iter<*mut *mut BasePage>>,
            >(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_wrap_iter_4<_Tp: Copy>(
    __first: __wrap_iter<*mut _Tp>,
    __last: __wrap_iter<*mut _Tp>,
    __value: _Tp,
) -> __wrap_iter<*mut _Tp>
where
    *mut _Tp: ConstexprWmemchrI32<_Tp>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<__wrap_iter<*mut _Tp>, *mut _Tp, __unwrap_iter_impl<__wrap_iter<*mut _Tp>>>(
        __first,
        __find_ptr_5::<_Tp>(
            __unwrap_iter_2::<__wrap_iter<*mut _Tp>, *mut _Tp, __unwrap_iter_impl<__wrap_iter<*mut _Tp>>>(__first),
            __unwrap_iter_2::<__wrap_iter<*mut _Tp>, *mut _Tp, __unwrap_iter_impl<__wrap_iter<*mut _Tp>>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_wrap_iter_2<T: Copy, _Tp: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __value: *const _Tp,
) -> __wrap_iter<*mut T>
where
    FindGenericClosure<*mut T, _Tp>: CallWithArgsAndArgs<*mut T, bool, *mut T, (), 0, 0, 0>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(
        __first,
        __find_ptr_2::<T, _Tp>(
            __unwrap_iter_2::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(__first),
            __unwrap_iter_2::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_void<T: Copy>(
    __first: __wrap_iter<*mut *mut rt::c_void>,
    __last: __wrap_iter<*mut *mut rt::c_void>,
    __value: *const *mut T,
) -> __wrap_iter<*mut *mut rt::c_void> {
    let proj = rt::room!(__identity);
    __rewrap_iter::<
        __wrap_iter<*mut *mut rt::c_void>,
        *mut *mut rt::c_void,
        __unwrap_iter_impl<__wrap_iter<*mut *mut rt::c_void>>,
    >(
        __first,
        __find_ptr_void::<T>(
            __unwrap_iter_2::<
                __wrap_iter<*mut *mut rt::c_void>,
                *mut *mut rt::c_void,
                __unwrap_iter_impl<__wrap_iter<*mut *mut rt::c_void>>,
            >(__first),
            __unwrap_iter_2::<
                __wrap_iter<*mut *mut rt::c_void>,
                *mut *mut rt::c_void,
                __unwrap_iter_impl<__wrap_iter<*mut *mut rt::c_void>>,
            >(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn __find_end_impl<T: Copy>(
    __first1: *const T,
    __sent1: *const T,
    __first2: *const T,
    __sent2: *const T,
    __pred: Option<unsafe fn(T, T) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    p8: random_access_iterator_tag,
    p9: random_access_iterator_tag,
) -> pair<*const T, *const T> {
    let last1: *const T = IterOpsClassicAlgPolicy::next::<*const T>(__first1, __sent1);
    let last2: *const T = IterOpsClassicAlgPolicy::next::<*const T>(__first2, __sent2);
    // Take advantage of knowing source and pattern lengths.  Stop short when source is smaller than pattern
    let len2: isize = rt::ptr_diff(last2, __first2);
    if len2 == 0 {
        return make_pair::<*const T, *const T>(last1, last1);
    }
    let len1: isize = rt::ptr_diff(last1, __first1);
    if len1 < len2 {
        return make_pair::<*const T, *const T>(last1, last1);
    }
    let s = __first1.offset(len2.wrapping_sub(1)); // End of pattern match can't go before here
    let mut l1 = last1;
    let mut l2 = last2;
    l2 = l2.sub(1);
    loop {
        loop {
            if s == l1 {
                return make_pair::<*const T, *const T>(last1, last1);
            }
            l1 = l1.sub(1);
            let p = __invoke_identity::<*const T>(*__proj1, l1);
            let p_2 = __invoke_identity::<*const T>(*__proj2, l2);
            if __invoke_14::<T, T, bool>(__pred, *p, *p_2) {
                break;
            }
        }
        let mut last_match = l1;
        let mut m1 = l1;
        let mut m2 = l2;
        loop {
            if m2 == __first2 {
                last_match = last_match.add(1);
                return make_pair::<*const T, *const T>(m1, last_match);
            }
            // no need to check range on __m1 because __s guarantees we have enough source
            m2 = m2.sub(1);
            m1 = m1.sub(1);
            let a = m1;
            let p = __invoke_identity::<*const T>(*__proj1, a);
            let p_2 = __invoke_identity::<*const T>(*__proj2, m2);
            if !__invoke_14::<T, T, bool>(__pred, *p, *p_2) {
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __find_end_impl_2<T: Copy>(
    __first1: *const T,
    __sent1: *const T,
    __first2: *const T,
    __sent2: *const T,
    __pred: Option<unsafe fn(T, T) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    p8: random_access_iterator_tag,
    p9: random_access_iterator_tag,
) -> pair<*const T, *const T> {
    let last1 = IterOpsClassicAlgPolicy::next::<*const T>(__first1, __sent1);
    let last2 = IterOpsClassicAlgPolicy::next::<*const T>(__first2, __sent2);
    // Take advantage of knowing source and pattern lengths.  Stop short when source is smaller than pattern
    let len2: isize = rt::ptr_diff(last2, __first2);
    if len2 == 0 {
        return make_pair::<*const T, *const T>(last1, last1);
    }
    let len1: isize = rt::ptr_diff(last1, __first1);
    if len1 < len2 {
        return make_pair::<*const T, *const T>(last1, last1);
    }
    let s = __first1.offset(len2.wrapping_sub(1)); // End of pattern match can't go before here
    let mut l1 = last1;
    let mut l2 = last2;
    l2 = l2.sub(1);
    loop {
        loop {
            if s == l1 {
                return make_pair::<*const T, *const T>(last1, last1);
            }
            l1 = l1.sub(1);
            let p = __invoke_identity::<*const T>(*__proj1, l1);
            let p_2 = __invoke_identity::<*const T>(*__proj2, l2);
            if __invoke_14::<T, T, bool>(__pred, *p, *p_2) {
                break;
            }
        }
        let mut last_match = l1;
        let mut m1 = l1;
        let mut m2 = l2;
        loop {
            if m2 == __first2 {
                last_match = last_match.add(1);
                return make_pair::<*const T, *const T>(m1, last_match);
            }
            // no need to check range on __m1 because __s guarantees we have enough source
            m2 = m2.sub(1);
            m1 = m1.sub(1);
            let a = m1;
            let p = __invoke_identity::<*const T>(*__proj1, a);
            let p_2 = __invoke_identity::<*const T>(*__proj2, m2);
            if !__invoke_14::<T, T, bool>(__pred, *p, *p_2) {
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __find_end_classic<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __pred: Option<unsafe fn(T, T) -> bool>,
) -> *const T {
    let mut proj: __identity = rt::zeroed!(__identity);
    __find_end_impl::<T>(
        __first1,
        __last1,
        __first2,
        __last2,
        __pred,
        &raw mut proj,
        &raw mut proj,
        rt::zeroed!(random_access_iterator_tag),
        rt::zeroed!(random_access_iterator_tag),
    )
    .first
}

#[inline]
pub unsafe fn __find_end_classic_2<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __pred: Option<unsafe fn(T, T) -> bool>,
) -> *const T {
    let mut proj: __identity = rt::zeroed!(__identity);
    __find_end_impl_2::<T>(
        __first1,
        __last1,
        __first2,
        __last2,
        __pred,
        &raw mut proj,
        &raw mut proj,
        rt::zeroed!(random_access_iterator_tag),
        rt::zeroed!(random_access_iterator_tag),
    )
    .first
}

#[inline]
pub unsafe fn __find_first_of_ce<T: Copy>(
    mut __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __pred: Option<unsafe fn(T, T) -> bool>,
) -> *const T {
    while __first1 != __last1 {
        let mut j = __first2;
        while j != __last2 {
            if rt::known(__pred)(*__first1, *j) {
                return __first1;
            }
            j = j.add(1);
        }
        __first1 = __first1.add(1);
    }
    __last1
}

#[inline]
pub unsafe fn __find_if_2<T: Copy, U: Copy>(
    mut __first: *const T,
    mut __last: *const T,
    __pred: *mut FindGenericClosure<*const T, U>,
    __proj: __identity,
) -> *const T
where
    FindGenericClosure<*const T, U>: CallWithArgsAndArgs<T, bool, *const T, (), 0, 0, 0>,
{
    __assume_valid_range_ref::<*const T>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_17::<FindGenericClosure<*const T, U>, T, bool, *const T, (), 0, 0, 0>(
            __pred,
            *__invoke_identity::<*const T>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string<T: Copy>(
    mut __first: *const string,
    mut __last: *const string,
    __pred: *mut FindGenericClosure<*const string, T>,
    __proj: __identity,
) -> *const string
where
    FindGenericClosure<*const string, T>: CallWithArgsAndArgs<*const string, bool, *const string, (), 0, 0, 0>,
{
    __assume_valid_range_ref::<*const string>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_17::<FindGenericClosure<*const string, T>, *const string, bool, *const string, (), 0, 0, 0>(
            __pred,
            __invoke_identity::<*const string>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_str(
    mut __first: *const u8,
    mut __last: *const u8,
    __pred: impl Fn(u8) -> bool + Copy,
    __proj: *mut __identity,
) -> *const u8 {
    __assume_valid_range_ref::<*const u8>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_closure_2(__pred, *__invoke_identity::<*const u8>(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_str_ref(
    mut __first: *const u8,
    mut __last: *const u8,
    __pred: impl Fn(u8) -> bool + Copy,
    __proj: __identity,
) -> *const u8 {
    __assume_valid_range_ref::<*const u8>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_closure_2(__pred, *__invoke_identity::<*const u8>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_u16_2(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: impl Fn(u16) -> bool + Copy,
    __proj: *mut __identity,
) -> *const u16 {
    __assume_valid_range_ref::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_u16(__pred, *__invoke_identity::<*const u16>(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_u16(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: impl Fn(u16) -> bool + Copy,
    __proj: __identity,
) -> *const u16 {
    __assume_valid_range_ref::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_u16(__pred, *__invoke_identity::<*const u16>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_map_ref(
    mut __first: *const MapRef,
    mut __last: *const MapRef,
    __pred: impl Fn(MapRef) -> bool + Copy,
    __proj: *mut __identity,
) -> *const MapRef {
    __assume_valid_range_ref::<*const MapRef>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_closure_4(__pred, *__invoke_identity::<*const MapRef>(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_op_index(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: impl Fn(OpIndex) -> bool + Copy,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_ref::<*const OpIndex>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_op_index(__pred, *__invoke_identity::<*const OpIndex>(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3<T: Copy, U: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __pred: *mut FindGenericClosure<*mut T, U>,
    __proj: __identity,
) -> *mut T
where
    FindGenericClosure<*mut T, U>: CallWithArgsAndArgs<T, bool, *mut T, (), 0, 0, 0>,
{
    __assume_valid_range_ref::<*mut T>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_17::<FindGenericClosure<*mut T, U>, T, bool, *mut T, (), 0, 0, 0>(
            __pred,
            *__invoke_identity::<*mut T>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_value_type(
    mut __first: *const ValueType,
    mut __last: *const ValueType,
    __pred: impl Fn(ValueType) -> bool + Copy,
    __proj: __identity,
) -> *const ValueType {
    __assume_valid_range_ref::<*const ValueType>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_value_type(__pred, *__invoke_identity::<*const ValueType>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ptr<T: Copy, U: Copy>(
    mut __first: *mut *mut T,
    mut __last: *mut *mut T,
    __pred: *mut FindGenericClosure<*mut *mut T, *mut U>,
    __proj: __identity,
) -> *mut *mut T {
    __assume_valid_range_ref::<*mut *mut T>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_find_generic_closure_ptr::<T, U>(__pred, *__invoke_identity::<*mut *mut T>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_turbofan_compilation_job(
    mut __first: __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    >,
    __last: __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    >,
    __pred: impl Fn(*mut TurbofanCompilationJob) -> bool + Copy,
    __proj: __identity,
) -> __deque_iterator<
    *mut TurbofanCompilationJob,
    *mut *mut TurbofanCompilationJob,
    *mut *mut *mut TurbofanCompilationJob,
> {
    while !deque::eq::<*mut TurbofanCompilationJob>(__first, __last) {
        if __invoke_turbofan_compilation_job(
            __pred,
            *__invoke_identity::<*mut *mut TurbofanCompilationJob>(__proj, __first.deref()),
        ) {
            break;
        }
        __deque_iterator::<
            *mut TurbofanCompilationJob,
            *mut *mut TurbofanCompilationJob,
            *mut *mut *mut TurbofanCompilationJob,
        >::inc::<64>(&raw mut __first);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_cached_script(
    mut __first: __deque_iterator<CachedScript, *mut CachedScript, *mut *mut CachedScript>,
    __last: __deque_iterator<CachedScript, *mut CachedScript, *mut *mut CachedScript>,
    __pred: impl Fn(*const CachedScript) -> bool + Copy,
    __proj: __identity,
) -> __deque_iterator<CachedScript, *mut CachedScript, *mut *mut CachedScript> {
    while !deque::eq::<CachedScript>(__first, __last) {
        if __invoke_cached_script(__pred, __invoke_identity::<*mut CachedScript>(__proj, __first.deref())) {
            break;
        }
        __deque_iterator::<CachedScript, *mut CachedScript, *mut *mut CachedScript>::inc::<5>(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_usize<T: Copy>(
    mut __first: __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeU32Usize>>,
    __last: __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeU32Usize>>,
    __pred: *mut T,
    __proj: *mut __identity,
) -> __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeU32Usize>>
where
    T: CallWithArgsAndArgs<pair<usize, u32>, bool, pair<usize, u32>, (), 0, 0, 0>,
{
    while !eq_hash_const_iterator::<usize, u32>(__first, __last) {
        if __invoke_17::<T, pair<usize, u32>, bool, pair<usize, u32>, (), 0, 0, 0>(
            __pred,
            *__invoke_identity::<*const pair<usize, u32>>(*__proj, __first.deref()),
        ) {
            break;
        }
        __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeU32Usize>>::inc(&raw mut __first);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_elements_kind(
    mut __first: __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>,
    __last: __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>,
    __pred: impl Fn(ElementsKind) -> bool + Copy,
    __proj: __identity,
) -> __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>> {
    while ne_tree_const_iterator::<ElementsKind, __tree_node_2<ElementsKind>>(__first, __last) {
        if __invoke_elements_kind(
            __pred,
            *__invoke_identity::<*const ElementsKind>(
                __proj,
                __tree_const_iterator::<ElementsKind, *mut __tree_node_2<ElementsKind>>::deref::<ElementsKind>(
                    &raw const __first,
                ),
            ),
        ) {
            break;
        }
        __tree_const_iterator::<ElementsKind, *mut __tree_node_2<ElementsKind>>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_str_wrap_iter_2(
    mut __first: __wrap_iter<*const i8>,
    mut __last: __wrap_iter<*const i8>,
    __pred: impl Fn(i8) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*const i8> {
    __assume_valid_range::<*const i8>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
        if __invoke_closure_5(__pred, *__invoke_identity::<*const i8>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*const i8>::inc(&raw mut __first);
    }
    __first
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __find_if_class_member_plan_member(
    mut __first: __wrap_iter<*const ClassMemberPlanMember>,
    mut __last: __wrap_iter<*const ClassMemberPlanMember>,
    __pred: impl Fn(*const ClassMemberPlanMember) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*const ClassMemberPlanMember> {
    __assume_valid_range::<*const ClassMemberPlanMember>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter_wrap_iter::<ClassMemberPlanMember>(__first, __last) {
        if __invoke_class_member_plan_member(
            __pred,
            __invoke_identity::<*const ClassMemberPlanMember>(__proj, __first.deref()),
        ) {
            break;
        }
        __wrap_iter::<*const ClassMemberPlanMember>::inc(&raw mut __first);
    }
    __first
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __find_if_private_name_identity(
    mut __first: __wrap_iter<*const PrivateName>,
    mut __last: __wrap_iter<*const PrivateName>,
    __pred: impl Fn(*const PrivateName) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*const PrivateName> {
    __assume_valid_range::<*const PrivateName>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter_wrap_iter::<PrivateName>(__first, __last) {
        if __invoke_private_name(__pred, __invoke_identity::<*const PrivateName>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*const PrivateName>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_wrap_iter(
    mut __first: __wrap_iter<*const string>,
    mut __last: __wrap_iter<*const string>,
    __pred: impl Fn(*const string) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*const string> {
    __assume_valid_range::<*const string>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter_wrap_iter::<string>(__first, __last) {
        if __invoke_string_2(__pred, __invoke_identity::<*const string>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*const string>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_str_wrap_iter(
    mut __first: __wrap_iter<*const u8>,
    mut __last: __wrap_iter<*const u8>,
    __pred: impl Fn(u8) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*const u8> {
    __assume_valid_range::<*const u8>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter_wrap_iter::<u8>(__first, __last) {
        if __invoke_closure_2(__pred, *__invoke_identity::<*const u8>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*const u8>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ptr_wrap_iter<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    __pred: *mut U,
    __proj: __identity,
) -> __wrap_iter<*mut T>
where
    U: CallWithSeed<T, bool, 0, 0>,
{
    __assume_valid_range::<*mut T>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<T>(__first, __last) {
        if __invoke_ref_7::<U, T, bool, 0, 0>(__pred, *__invoke_identity::<*mut T>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut T>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_f64(
    mut __first: __wrap_iter<*mut f64>,
    mut __last: __wrap_iter<*mut f64>,
    __pred: impl Fn(f64) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*mut f64> {
    __assume_valid_range::<*mut f64>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<f64>(__first, __last) {
        if __invoke_f64(__pred, *__invoke_identity::<*mut f64>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut f64>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_f32(
    mut __first: __wrap_iter<*mut f32>,
    mut __last: __wrap_iter<*mut f32>,
    __pred: impl Fn(f32) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*mut f32> {
    __assume_valid_range::<*mut f32>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<f32>(__first, __last) {
        if __invoke_f32(__pred, *__invoke_identity::<*mut f32>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut f32>::inc(&raw mut __first);
    }
    __first
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __find_if_private_name(
    mut __first: __wrap_iter<*mut PrivateName>,
    mut __last: __wrap_iter<*mut PrivateName>,
    __pred: impl Fn(*const PrivateName) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*mut PrivateName> {
    __assume_valid_range::<*mut PrivateName>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<PrivateName>(__first, __last) {
        if __invoke_private_name_ref(__pred, __invoke_identity::<*mut PrivateName>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut PrivateName>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if(
    mut __first: __wrap_iter<*mut string>,
    mut __last: __wrap_iter<*mut string>,
    __pred: impl Fn(*const string) -> bool + Copy,
    __proj: *mut __identity,
) -> __wrap_iter<*mut string> {
    __assume_valid_range::<*mut string>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<string>(__first, __last) {
        if __invoke_string_ref(__pred, __invoke_identity::<*mut string>(*__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut string>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    __pred: *mut U,
    __proj: __identity,
) -> __wrap_iter<*mut T>
where
    U: CallWithPrefix<T>,
{
    __assume_valid_range::<*mut T>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<T>(__first, __last) {
        if __invoke_ref_ref_ref::<U, T>(__pred, __invoke_identity::<*mut T>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut T>::inc(&raw mut __first);
    }
    __first
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __find_if_memory_range(
    mut __first: __wrap_iter<*mut MemoryRange>,
    mut __last: __wrap_iter<*mut MemoryRange>,
    __pred: impl Fn(MemoryRange) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*mut MemoryRange> {
    __assume_valid_range::<*mut MemoryRange>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<MemoryRange>(__first, __last) {
        if __invoke_memory_range(__pred, *__invoke_identity::<*mut MemoryRange>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut MemoryRange>::inc(&raw mut __first);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_allocation_observer_counter(
    mut __first: __wrap_iter<*mut AllocationObserverCounter>,
    mut __last: __wrap_iter<*mut AllocationObserverCounter>,
    __pred: impl Fn(*const AllocationObserverCounter) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*mut AllocationObserverCounter> {
    __assume_valid_range::<*mut AllocationObserverCounter>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<AllocationObserverCounter>(__first, __last) {
        if __invoke_allocation_observer_counter(
            __pred,
            __invoke_identity::<*mut AllocationObserverCounter>(__proj, __first.deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut AllocationObserverCounter>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_4<T: Copy, U: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __pred: *mut FindGenericClosure<*mut T, U>,
    __proj: __identity,
) -> *mut T
where
    FindGenericClosure<*mut T, U>: CallWithArgsAndArgs<*mut T, bool, *mut T, (), 0, 0, 0>,
{
    __assume_valid_range_ref::<*mut T>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_17::<FindGenericClosure<*mut T, U>, *mut T, bool, *mut T, (), 0, 0, 0>(
            __pred,
            __invoke_identity::<*mut T>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_u32(
    mut __first: *mut u32,
    mut __last: *mut u32,
    __pred: impl Fn(u32) -> bool + Copy,
    __proj: __identity,
) -> *mut u32 {
    __assume_valid_range_ref::<*mut u32>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_closure_3(__pred, *__invoke_identity::<*mut u32>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_const_iterator_identity(
    mut __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: impl Fn(MapRef) -> bool + Copy,
    __proj: *mut __identity,
) -> ZoneCompactSetConstIterator {
    while __first.ne(__last) {
        let mut t = __first.deref();
        if __invoke_closure_4(__pred, *__invoke_identity::<*mut MapRef>(*__proj, &raw mut t)) {
            break;
        }
        ZoneCompactSetConstIterator::inc(&raw mut __first);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_const_iterator_ref<T: Copy>(
    mut __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: *mut T,
    __proj: *mut __identity,
) -> ZoneCompactSetConstIterator
where
    T: CallWithSeed<MapRef, bool, 0, 0>,
{
    while __first.ne(__last) {
        let mut t = __first.deref();
        if __invoke_ref_7::<T, MapRef, bool, 0, 0>(__pred, *__invoke_identity::<*mut MapRef>(*__proj, &raw mut t)) {
            break;
        }
        ZoneCompactSetConstIterator::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_5<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __pred: *mut FindGenericClosure<*mut T, T>,
    __proj: __identity,
) -> *mut T
where
    T: Eq,
{
    __assume_valid_range_ref::<*mut T>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_find_generic_closure_ref::<T>(__pred, __invoke_identity::<*mut T>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_use_interval(
    mut __first: *mut UseInterval,
    mut __last: *mut UseInterval,
    __pred: impl Fn(UseInterval) -> bool + Copy,
    __proj: __identity,
) -> *mut UseInterval {
    __assume_valid_range_ref::<*mut UseInterval>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_use_interval(__pred, *__invoke_identity::<*mut UseInterval>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_use_position(
    mut __first: *const *mut UsePosition,
    mut __last: *const *mut UsePosition,
    __pred: impl Fn(*const UsePosition) -> bool + Copy,
    __proj: __identity,
) -> *const *mut UsePosition {
    __assume_valid_range_ref::<*const *mut UsePosition>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_closure_8(__pred, *__invoke_identity::<*const *mut UsePosition>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_effect_handler(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: impl Fn(*const EffectHandler) -> bool + Copy,
    __proj: __identity,
) -> *mut EffectHandler {
    __assume_valid_range_ref::<*mut EffectHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_effect_handler(__pred, __invoke_identity::<*mut EffectHandler>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_catch_case(
    mut __first: *mut CatchCase,
    mut __last: *mut CatchCase,
    __pred: impl Fn(*const CatchCase) -> bool + Copy,
    __proj: __identity,
) -> *mut CatchCase {
    __assume_valid_range_ref::<*mut CatchCase>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_catch_case(__pred, __invoke_identity::<*mut CatchCase>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

impl<U: Copy, T: Copy> FindIf<U, __identity, FindGenericClosure<*const T, U>> for *const T
where
    FindGenericClosure<Self, U>: CallWithArgsAndArgs<T, bool, Self, (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: *mut FindGenericClosure<*const T, U>,
        __proj: __identity,
    ) -> Self {
        __find_if_2::<T, U>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const MapRef as FindIf<MapRef, *mut __identity, FindGenericClosure<*const MapRef, MapRef>>: __find_if(__first: Self, __last: Self, __pred: *mut FindGenericClosure<*const MapRef, MapRef>, __proj: *mut __identity) -> Self = __find_if_map_ref_find_generic_closure);

impl<U: Copy, T: Copy> FindIf<U, __identity, FindGenericClosure<*mut T, U>> for *mut T
where
    FindGenericClosure<Self, U>: CallWithArgsAndArgs<T, bool, Self, (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: *mut FindGenericClosure<*mut T, U>,
        __proj: __identity,
    ) -> Self {
        __find_if_3::<T, U>(__first, __last, __pred, __proj)
    }
}

impl<T: Copy> FindIfUsize<T, *mut __identity, *mut T, *mut __identity>
    for __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeU32Usize>>
where
    T: CallWithArgsAndArgs<pair<usize, u32>, bool, pair<usize, u32>, (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: *mut T, __proj: *mut __identity) -> Self {
        __find_if_usize::<T>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<*const i8> as FindIfUsize<ExpressionKeyClosure, __identity, *mut ExpressionKeyClosure, *mut __identity>: __find_if(__first: Self, __last: Self, __pred: *mut ExpressionKeyClosure, __proj: __identity) -> Self = __find_if_expression_key_closure);
#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<*const i8> as FindIfUsize<ContainsUpperCaseClosure, __identity, *mut ContainsUpperCaseClosure, *mut __identity>: __find_if(__first: Self, __last: Self, __pred: *mut ContainsUpperCaseClosure, __proj: __identity) -> Self = __find_if_contains_upper_case_closure);

impl<U: Copy, T: Copy, T_2: Copy> FindIfUsize<U, __identity, *mut U, T> for __wrap_iter<*mut T_2>
where
    U: CallWithSeed<T_2, bool, 0, 0>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: *mut U, __proj: __identity) -> Self {
        __find_if_ptr_wrap_iter::<T_2, U>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<*mut string> as FindIfUsize<ReportAllUnusedMacrosClosure, *mut __identity, *mut ReportAllUnusedMacrosClosure, *mut __identity>: __find_if(__first: Self, __last: Self, __pred: *mut ReportAllUnusedMacrosClosure, __proj: *mut __identity) -> Self = __find_if_report_all_unused_macros_closure);
#[cfg(feature = "v8")]
rt::forward!(ZoneCompactSetConstIterator as FindIf<MapRef, *mut __identity, FindGenericClosure<ZoneCompactSetConstIterator, MapRef>>: __find_if(__first: Self, __last: Self, __pred: *mut FindGenericClosure<ZoneCompactSetConstIterator, MapRef>, __proj: *mut __identity) -> Self = __find_if_const_iterator_find_generic_closure);

#[inline]
pub unsafe fn find_if_str(__first: *const u8, __last: *const u8, __pred: impl Fn(u8) -> bool + Copy) -> *const u8 {
    __find_if_str(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_u16(__first: *const u16, __last: *const u16, __pred: impl Fn(u16) -> bool + Copy) -> *const u16 {
    __find_if_u16_2(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_u16_2(
    __first: *const u16,
    __last: *const u16,
    __pred: impl Fn(u16) -> bool + Copy,
) -> *const u16 {
    __find_if_u16(__first, __last, __pred, rt::zeroed!(__identity))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_if_turbofan_compilation_job(
    __first: __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    >,
    __last: __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    >,
    __pred: impl Fn(*mut TurbofanCompilationJob) -> bool + Copy,
) -> __deque_iterator<
    *mut TurbofanCompilationJob,
    *mut *mut TurbofanCompilationJob,
    *mut *mut *mut TurbofanCompilationJob,
> {
    __find_if_turbofan_compilation_job(__first, __last, __pred, rt::zeroed!(__identity))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_if_cached_script(
    __first: __deque_iterator<CachedScript, *mut CachedScript, *mut *mut CachedScript>,
    __last: __deque_iterator<CachedScript, *mut CachedScript, *mut *mut CachedScript>,
    __pred: impl Fn(*const CachedScript) -> bool + Copy,
) -> __deque_iterator<CachedScript, *mut CachedScript, *mut *mut CachedScript> {
    __find_if_cached_script(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_f64(
    __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __pred: impl Fn(f64) -> bool + Copy,
) -> __wrap_iter<*mut f64> {
    __find_if_f64(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_f32(
    __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    __pred: impl Fn(f32) -> bool + Copy,
) -> __wrap_iter<*mut f32> {
    __find_if_f32(__first, __last, __pred, rt::zeroed!(__identity))
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn find_if_private_name(
    __first: __wrap_iter<*mut PrivateName>,
    __last: __wrap_iter<*mut PrivateName>,
    __pred: impl Fn(*const PrivateName) -> bool + Copy,
) -> __wrap_iter<*mut PrivateName> {
    __find_if_private_name(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_string(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __pred: impl Fn(*const string) -> bool + Copy,
) -> __wrap_iter<*mut string> {
    __find_if(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_ptr___wrap_iter<T: Copy, _Predicate: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __pred: *mut _Predicate,
) -> __wrap_iter<*mut T>
where
    _Predicate: CallWithPrefix<T>,
{
    __find_if_wrap_iter::<T, _Predicate>(__first, __last, __pred, rt::zeroed!(__identity))
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn find_if_memory_range(
    __first: __wrap_iter<*mut MemoryRange>,
    __last: __wrap_iter<*mut MemoryRange>,
    __pred: impl Fn(MemoryRange) -> bool + Copy,
) -> __wrap_iter<*mut MemoryRange> {
    __find_if_memory_range(__first, __last, __pred, rt::zeroed!(__identity))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_if_allocation_observer_counter(
    __first: __wrap_iter<*mut AllocationObserverCounter>,
    __last: __wrap_iter<*mut AllocationObserverCounter>,
    __pred: impl Fn(*const AllocationObserverCounter) -> bool + Copy,
) -> __wrap_iter<*mut AllocationObserverCounter> {
    __find_if_allocation_observer_counter(__first, __last, __pred, rt::zeroed!(__identity))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_if_use_interval(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __pred: impl Fn(UseInterval) -> bool + Copy,
) -> *mut UseInterval {
    __find_if_use_interval(__first, __last, __pred, rt::zeroed!(__identity))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_if_use_position(
    __first: *const *mut UsePosition,
    __last: *const *mut UsePosition,
    __pred: impl Fn(*const UsePosition) -> bool + Copy,
) -> *const *mut UsePosition {
    __find_if_use_position(__first, __last, __pred, rt::zeroed!(__identity))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_if(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    __pred: impl Fn(*const EffectHandler) -> bool + Copy,
) -> *mut EffectHandler {
    __find_if_effect_handler(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __for_each_ptr___wrap_iter_2<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    __func: *mut U,
    __proj: *mut __identity,
) -> __wrap_iter<*const T>
where
    U: CallWithArgs<T, ()>,
{
    while !eq_wrap_iter_wrap_iter::<T>(__first, __last) {
        __invoke_18::<U, T, ()>(__func, *__invoke_identity::<*const T>(*__proj, __first.deref()));
        __wrap_iter::<*const T>::inc(&raw mut __first);
    }
    __first
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __for_each_ptr___wrap_iter_3<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __func: *mut U,
    __proj: *mut __identity,
) -> __wrap_iter<*mut T>
where
    U: CallWithAlt<*mut T, T, 0, (), 0, 0>,
{
    while !eq_wrap_iter::<T>(__first, __last) {
        __invoke::<U, *mut T, T, 0, (), 0, 0, 0>(__func, __invoke_identity::<*mut T>(*__proj, __first.deref()));
        __wrap_iter::<*mut T>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_ptr___wrap_iter<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __func: *mut U,
    __proj: *mut __identity,
) -> __wrap_iter<*mut T>
where
    U: CallWithArgs<*mut T, ()>,
{
    while !eq_wrap_iter::<T>(__first, __last) {
        __invoke_18::<U, *mut T, ()>(__func, __invoke_identity::<*mut T>(*__proj, __first.deref()));
        __wrap_iter::<*mut T>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each<T: Copy>(
    mut __first: __wrap_iter<*const *mut T>,
    __last: __wrap_iter<*const *mut T>,
    __func: *mut Option<unsafe fn(*mut T)>,
    __proj: *mut __identity,
) -> __wrap_iter<*const *mut T> {
    while !eq_wrap_iter_wrap_iter::<*mut T>(__first, __last) {
        __invoke_fn_ref::<T>(*__func, *__invoke_identity::<*const *mut T>(*__proj, __first.deref()));
        __wrap_iter::<*const *mut T>::inc(&raw mut __first);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __for_each_instruction<T: Copy>(
    mut __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
    __func: *mut T,
    __proj: *mut __identity,
) -> *mut *mut Instruction
where
    T: CallWithArgs<*mut Instruction, ()>,
{
    while __first != __last {
        __invoke_18::<T, *mut Instruction, ()>(__func, *__invoke_identity::<*mut *mut Instruction>(*__proj, __first));
        __first = __first.add(1);
    }
    __first
}

impl<U: Copy, T: Copy> ForEach<U, *mut U> for __wrap_iter<*mut T>
where
    U: CallWithArgs<*mut T, ()>,
{
    #[inline(always)]
    unsafe fn __for_each(__first: Self, __last: Self, __func: *mut U, __proj: *mut __identity) -> Self {
        __for_each_ptr___wrap_iter::<T, U>(__first, __last, __func, __proj)
    }
}

impl<T: Copy> ForEach<Option<unsafe fn(*mut T)>, *mut Option<unsafe fn(*mut T)>> for __wrap_iter<*const *mut T> {
    #[inline(always)]
    unsafe fn __for_each(
        __first: Self,
        __last: Self,
        __func: *mut Option<unsafe fn(*mut T)>,
        __proj: *mut __identity,
    ) -> Self {
        __for_each::<T>(__first, __last, __func, __proj)
    }
}

#[cfg(feature = "testing")]
rt::forward!(reverse_iterator<__wrap_iter<*mut *mut Environment>> as ForEach<Option<unsafe fn(*mut Environment)>, *mut Option<unsafe fn(*mut Environment)>>: __for_each(__first: Self, __last: Self, __func: *mut Option<unsafe fn(*mut Environment)>, __proj: *mut __identity) -> Self = crate::test_::common::copies::lib::algorithm::__for_each);
#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<*mut *mut Instruction> as ForEach<InstructionSchedulerScheduleClosure, *mut InstructionSchedulerScheduleClosure>: __for_each(__first: Self, __last: Self, __func: *mut InstructionSchedulerScheduleClosure, __proj: *mut __identity) -> Self = algorithm::__for_each);

#[cfg(feature = "v8")]
impl<T: Copy> ForEach<T, *mut T> for *mut *mut Instruction
where
    T: CallWithArgs<*mut Instruction, ()>,
{
    #[inline(always)]
    unsafe fn __for_each(__first: Self, __last: Self, __func: *mut T, __proj: *mut __identity) -> Self {
        __for_each_instruction::<T>(__first, __last, __func, __proj)
    }
}

pub trait ForEach<T, _Func>: Sized {
    unsafe fn __for_each(__first: Self, __last: Self, __func: _Func, __proj: *mut __identity) -> Self;
}

#[inline]
pub unsafe fn for_each_ptr___wrap_iter<T: Copy, _Func: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    mut __f: _Func,
) -> _Func
where
    _Func: CallWithArgs<T, ()>,
{
    let mut proj = rt::room!(__identity);
    __for_each_ptr___wrap_iter_2::<T, _Func>(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each_ptr___wrap_iter_2<T: Copy, _Func: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    mut __f: _Func,
) -> _Func
where
    _Func: CallWithAlt<*mut T, T, 0, (), 0, 0>,
{
    let mut proj = rt::room!(__identity);
    __for_each_ptr___wrap_iter_3::<T, _Func>(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each<_InputIterator: Copy, _Func: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    mut __f: _Func,
) -> _Func
where
    _InputIterator: ForEach<_Func, *mut _Func>,
{
    let mut proj = rt::room!(__identity);
    <_InputIterator as ForEach<_Func, *mut _Func>>::__for_each(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[cfg(feature = "unittests")]
rt::forward!(GenerateClosure as CallWithArgs<*mut u32, ()>: call(this: *const Self, __element: *mut u32) = Self::call);

// Perform division by two quickly for positive integers (llvm.org/PR39129)

#[inline]
pub unsafe fn __half_positive(__value: isize) -> isize { (__value as usize / 2) as isize }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result<_InIter, _OutIter> {
    pub __in: _InIter,
    pub __out: _OutIter,
}

#[cfg(feature = "unittests")]
pub type InOutResultBoolPtr = __in_out_result<*const bool, __bit_iterator<VectorBool, false, *mut usize>>;

#[cfg(feature = "unittests")]
pub type InOutResultI32Vector = __in_out_result<
    *const DictionaryEntry<vector<i32, allocator<i32>>>,
    *mut DictionaryEntry<vector<i32, allocator<i32>>>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultU8DictionaryEntry =
    __in_out_result<*const DictionaryEntry<vector<u8, allocator<u8>>>, *mut DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultU16DictionaryEntry = __in_out_result<
    *const DictionaryEntry<vector<u16, allocator<u16>>>,
    *mut DictionaryEntry<vector<u16, allocator<u16>>>,
>;

pub type InOutResultI32Ptr = __in_out_result<*const i32, back_insert_iterator<vector<i32, allocator<i32>>>>;

pub type InOutResultF64 = __in_out_result<*const array<f64, 8>, *mut array<f64, 8>>;

pub type InOutResultF32 = __in_out_result<*const array<f32, 16>, *mut array<f32, 16>>;

pub type InOutResultF32_2 = __in_out_result<*const array<f32, 8>, *mut array<f32, 8>>;

pub type InOutResultI32Array = __in_out_result<*const array<i32, 4>, *mut array<i32, 4>>;

pub type InOutResultI16 = __in_out_result<*const array<i16, 16>, *mut array<i16, 16>>;

pub type InOutResultI8Array = __in_out_result<*const array<i8, 32>, *mut array<i8, 32>>;

pub type InOutResultU8Array = __in_out_result<*const array<u8, 16>, *mut array<u8, 16>>;

pub type InOutResultU8Array_2 = __in_out_result<*const array<u8, 32>, *mut array<u8, 32>>;

pub type InOutResultUsizeArray = __in_out_result<*const array<usize, 12>, *mut array<usize, 12>>;

pub type InOutResultUsizeArray_2 = __in_out_result<*const array<usize, 4>, *mut array<usize, 4>>;

pub type InOutResultUsizeArray_3 = __in_out_result<*const array<usize, 8>, *mut array<usize, 8>>;

pub type InOutResultU16Array = __in_out_result<*const array<u16, 16>, *mut array<u16, 16>>;

pub type InOutResultI32Pair = __in_out_result<*const pair<i32, i32>, *mut pair<i32, i32>>;

#[cfg(feature = "redline")]
pub type InOutResultStringPair = __in_out_result<*const pair<string, JsonValue>, *mut pair<string, JsonValue>>;

pub type InOutResultStringPair_2 = __in_out_result<*const pair<string, string>, *mut pair<string, string>>;

pub type InOutResultStringView = __in_out_result<*const pair<string_view, i32>, *mut pair<string_view, i32>>;

pub type InOutResultStringView_2 =
    __in_out_result<*const pair<string_view, string_view>, *mut pair<string_view, string_view>>;

pub type InOutResultU32Ptr = __in_out_result<*const pair<u32, u32>, *mut pair<u32, u32>>;

pub type InOutResultUsizePair = __in_out_result<*const pair<usize, *const i8>, *mut pair<usize, *const i8>>;

#[cfg(feature = "v8")]
pub type InOutResultInstanceType = __in_out_result<*const pair<InstanceType, MapRef>, *mut pair<InstanceType, MapRef>>;

#[cfg(feature = "unittests")]
pub type InOutResultI8Variant = __in_out_result<
    *const variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>,
    *mut variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultElementOfImplCorpusType = __in_out_result<
    *const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    *mut variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultElementOfImplCorpusType_2 = __in_out_result<
    *const variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    *mut variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultFlag = __in_out_result<
    *const variant_2<__traits_2<Flag, Flag>, UnionFlag>,
    *mut variant_2<__traits_2<Flag, Flag>, UnionFlag>,
>;

#[cfg(feature = "testing")]
pub type InOutResultWasmValue = __in_out_result<
    *const variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
    *mut variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
>;

pub type InOutResultU8Vector = __in_out_result<*const vector<u8, allocator<u8>>, *mut vector<u8, allocator<u8>>>;

pub type InOutResultStr = __in_out_result<*const u8, back_insert_iterator<vector<u8, allocator<u8>>>>;

pub type InOutResultU16 = __in_out_result<*const u16, back_insert_iterator<vector<u16, allocator<u16>>>>;

#[cfg(feature = "v8")]
pub type InOutResultMicrotaskQueue = __in_out_result<
    *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultI32Vector_2 = __in_out_result<
    *mut DictionaryEntry<vector<i32, allocator<i32>>>,
    *mut DictionaryEntry<vector<i32, allocator<i32>>>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultU8DictionaryEntry_2 =
    __in_out_result<*mut DictionaryEntry<vector<u8, allocator<u8>>>, *mut DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultU16DictionaryEntry_2 = __in_out_result<
    *mut DictionaryEntry<vector<u16, allocator<u16>>>,
    *mut DictionaryEntry<vector<u16, allocator<u16>>>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultBoolVector =
    __in_out_result<__bit_iterator<VectorBool, true>, __bit_iterator<VectorBool, false, *mut usize>>;

#[cfg(feature = "v8")]
pub type InOutResultDefaultForegroundTaskRunnerNestabilityDequeIterator = __in_out_result<
    __deque_iterator<
        PairDefaultForegroundTaskRunnerNestability,
        *mut PairDefaultForegroundTaskRunnerNestability,
        *mut *mut PairDefaultForegroundTaskRunnerNestability,
    >,
    __deque_iterator<
        PairDefaultForegroundTaskRunnerNestability,
        *mut PairDefaultForegroundTaskRunnerNestability,
        *mut *mut PairDefaultForegroundTaskRunnerNestability,
    >,
>;

#[cfg(feature = "v8")]
pub type InOutResultTurbofanCompilationJobPtrDequeIterator = __in_out_result<
    __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    >,
    __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    >,
>;

#[cfg(feature = "v8")]
pub type InOutResultHeapObjectHeader = __in_out_result<
    __tree_const_iterator<*mut HeapObjectHeader, *mut __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>>,
    InsertIteratorHeapObjectHeader,
>;

pub type InOutResultStrWrapIterI8 =
    __in_out_result<__wrap_iter<*const i8>, back_insert_iterator<vector<i8, allocator<i8>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultStringDictionaryEntry =
    __in_out_result<__wrap_iter<*const DictionaryEntry<string>>, *mut DictionaryEntry<string>>;

#[cfg(feature = "unittests")]
pub type InOutResultI32VectorWrapIter = __in_out_result<WrapIterI32, *mut DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultU8PtrVector = __in_out_result<WrapIterU8Vector, *mut DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultU16Ptr = __in_out_result<WrapIterU16, *mut DictionaryEntry<vector<u16, allocator<u16>>>>;

pub type InOutResultI32PtrWrapIter =
    __in_out_result<__wrap_iter<*const i32>, back_insert_iterator<vector<i32, allocator<i32>>>>;

pub type InOutResultStrWrapIterU8 =
    __in_out_result<__wrap_iter<*const u8>, back_insert_iterator<vector<u8, allocator<u8>>>>;

pub type InOutResultU32WrapIter =
    __in_out_result<__wrap_iter<*const u32>, back_insert_iterator<vector<u32, allocator<u32>>>>;

pub type InOutResultStringPtrWrapIter =
    __in_out_result<__wrap_iter<*mut string>, insert_iterator<vector<string, allocator<string>>>>;

pub type InOutResultU32WrapIter_2 =
    __in_out_result<__wrap_iter<*mut u32>, back_insert_iterator<vector<u32, allocator<u32>>>>;

#[cfg(feature = "v8")]
pub type InOutResultMemoryRangeWrapIter =
    __in_out_result<__wrap_iter<*mut MemoryRange>, back_insert_iterator<vector<MemoryRange, allocator<MemoryRange>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultFixedArrayHandle = __in_out_result<__wrap_iter<*mut Handle<FixedArray>>, *mut Handle<FixedArray>>;

#[cfg(feature = "torque_base")]
pub type InOutResultClassFieldExpression = __in_out_result<
    __wrap_iter<*mut ClassFieldExpression>,
    back_insert_iterator<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
>;

#[cfg(feature = "torque_base")]
pub type InOutResultMethod =
    __in_out_result<__wrap_iter<*const *mut Method>, back_insert_iterator<vector<*mut Method, allocator<*mut Method>>>>;

pub type InOutResultTaskWrapIter = __in_out_result<MoveIteratorTask, *mut unique_ptr<Task, default_delete<Task>>>;

#[cfg(feature = "v8")]
pub type InOutResultPendingAssessment =
    __in_out_result<*mut *mut pair<*const PendingAssessment, i32>, *mut *mut pair<*const PendingAssessment, i32>>;

#[cfg(feature = "v8")]
pub type InOutResultPhiOp = __in_out_result<*mut pair<*const PhiOp, OpIndex>, *mut pair<*const PhiOp, OpIndex>>;

pub type InOutResultI32Pair_2 = __in_out_result<*mut pair<i32, usize>, *mut pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type InOutResultI32Pair_3 = __in_out_result<*mut pair<i32, *mut Node>, *mut pair<i32, *mut Node>>;

#[cfg(feature = "v8")]
pub type InOutResultI32PairPtr =
    __in_out_result<*mut *mut pair<i32, V8StackTraceId>, *mut *mut pair<i32, V8StackTraceId>>;

#[cfg(feature = "redline")]
pub type InOutResultBuilderSlotWrapIter =
    __in_out_result<*mut pair<BuilderSlot, *mut Statement>, __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>;

#[cfg(feature = "redline")]
pub type InOutResultBuilderSlot =
    __in_out_result<*mut pair<BuilderSlot, *mut Statement>, *mut pair<BuilderSlot, *mut Statement>>;

pub type InOutResultUsizePairWrapIter = __in_out_result<*mut pair<usize, i32>, __wrap_iter<*mut pair<usize, i32>>>;

pub type InOutResultUsizePair_2 = __in_out_result<*mut pair<usize, i32>, *mut pair<usize, i32>>;

pub type InOutResultUsizePtr = __in_out_result<*mut *mut pair<usize, usize>, *mut *mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type InOutResultInstanceType_2 = __in_out_result<*mut pair<InstanceType, MapRef>, *mut pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type InOutResultString = __in_out_result<*mut *mut pair<Tagged<String>, i32>, *mut *mut pair<Tagged<String>, i32>>;

#[cfg(feature = "v8")]
pub type InOutResultValueNodePair = __in_out_result<*mut pair<*mut ValueNode, Field>, *mut pair<*mut ValueNode, Field>>;

#[cfg(feature = "v8")]
pub type InOutResultDefaultForegroundTaskRunnerNestabilityPtr = __in_out_result<
    *mut PairDefaultForegroundTaskRunnerNestability,
    __deque_iterator<
        PairDefaultForegroundTaskRunnerNestability,
        *mut PairDefaultForegroundTaskRunnerNestability,
        *mut *mut PairDefaultForegroundTaskRunnerNestability,
    >,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type InOutResultFn = __in_out_result<
    *mut pair<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
    *mut pair<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type InOutResultFnPtr = __in_out_result<
    *mut *mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut *mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type InOutResultFn_2 = __in_out_result<
    *mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(feature = "torque_base")]
pub type InOutResultExternMacro =
    __in_out_result<reverse_iterator<*mut *const ExternMacro>, reverse_iterator<__wrap_iter<*mut *const ExternMacro>>>;

#[cfg(feature = "v8")]
pub type InOutResultI32PairReverseIterator =
    __in_out_result<reverse_iterator<*mut pair<i32, *mut Node>>, reverse_iterator<*mut pair<i32, *mut Node>>>;

#[cfg(feature = "redline")]
pub type InOutResultBuilderSlotReverseIterator = __in_out_result<
    reverse_iterator<*mut pair<BuilderSlot, *mut Statement>>,
    reverse_iterator<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>,
>;

pub type InOutResultU8PtrSpan =
    __in_out_result<reverse_iterator<*mut PairU8SpanU8>, reverse_iterator<__wrap_iter<*mut PairU8SpanU8>>>;

#[cfg(feature = "v8")]
pub type InOutResultU8PtrSpan_2 = __in_out_result<
    reverse_iterator<*mut PairU8SpanDomainDispatcher>,
    reverse_iterator<__wrap_iter<*mut PairU8SpanDomainDispatcher>>,
>;

pub type InOutResultUsizeReverseIterator =
    __in_out_result<reverse_iterator<*mut pair<usize, i32>>, reverse_iterator<__wrap_iter<*mut pair<usize, i32>>>>;

#[cfg(feature = "testing")]
pub type InOutResultTestInfo =
    __in_out_result<reverse_iterator<*mut *mut TestInfo>, reverse_iterator<__wrap_iter<*mut *mut TestInfo>>>;

pub type InOutResultU32ReverseIterator =
    __in_out_result<reverse_iterator<*mut u32>, reverse_iterator<__wrap_iter<*mut u32>>>;

#[cfg(feature = "v8")]
pub type InOutResultCaseInfo =
    __in_out_result<reverse_iterator<*mut CaseInfo>, reverse_iterator<__wrap_iter<*mut CaseInfo>>>;

#[cfg(feature = "v8")]
pub type InOutResultWasmExport =
    __in_out_result<reverse_iterator<*mut WasmExport>, reverse_iterator<__wrap_iter<*mut WasmExport>>>;

pub type InOutResultStringPtr = __in_out_result<*mut string, insert_iterator<vector<string, allocator<string>>>>;

pub type InOutResultI32UniquePtr =
    __in_out_result<*mut unique_ptr<i32, default_delete<i32>>, *mut unique_ptr<i32, default_delete<i32>>>;

pub type InOutResultIdleTask = __in_out_result<
    *mut *mut unique_ptr<IdleTask, default_delete<IdleTask>>,
    *mut *mut unique_ptr<IdleTask, default_delete<IdleTask>>,
>;

#[cfg(feature = "shell")]
pub type InOutResultSerializationData = __in_out_result<
    *mut unique_ptr<SerializationData, default_delete<SerializationData>>,
    *mut unique_ptr<SerializationData, default_delete<SerializationData>>,
>;

pub type InOutResultTaskPtr =
    __in_out_result<*mut *mut unique_ptr<Task, default_delete<Task>>, *mut *mut unique_ptr<Task, default_delete<Task>>>;

pub type InOutResultTask =
    __in_out_result<*mut unique_ptr<Task, default_delete<Task>>, *mut unique_ptr<Task, default_delete<Task>>>;

#[cfg(feature = "v8")]
pub type InOutResultCpuProfile = __in_out_result<
    *mut unique_ptr<CpuProfile, default_delete<CpuProfile>>,
    *mut unique_ptr<CpuProfile, default_delete<CpuProfile>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultHeapSnapshot = __in_out_result<
    *mut unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>,
    *mut unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultTurbofanCompilationJobUniquePtr = __in_out_result<
    *mut *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    *mut *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultDelayedEventBase = __in_out_result<
    *mut *mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>,
    *mut *mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultCompilationEventCallback = __in_out_result<
    *mut unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
    *mut unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultV8ConsoleMessage = __in_out_result<
    *mut *mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>,
    *mut *mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultV8InspectorSessionInspectable = __in_out_result<
    *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
>;

#[cfg(feature = "redline")]
pub type InOutResultArgSpec =
    __in_out_result<*mut *mut vector<ArgSpec, allocator<ArgSpec>>, *mut *mut vector<ArgSpec, allocator<ArgSpec>>>;

#[cfg(feature = "v8")]
pub type InOutResultDeserializationUnit = __in_out_result<
    *mut *mut vector<DeserializationUnit, allocator<DeserializationUnit>>,
    *mut *mut vector<DeserializationUnit, allocator<DeserializationUnit>>,
>;

pub type InOutResultU32 = __in_out_result<*mut u32, back_insert_iterator<vector<u32, allocator<u32>>>>;

#[cfg(feature = "v8")]
pub type InOutResultMemoryRange =
    __in_out_result<*mut MemoryRange, back_insert_iterator<vector<MemoryRange, allocator<MemoryRange>>>>;

#[cfg(feature = "v8")]
pub type InOutResultSourceTextModule = __in_out_result<
    *mut *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
    *mut *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
>;

#[cfg(feature = "v8")]
pub type InOutResultPageIterator =
    __in_out_result<PageIterator, back_insert_iterator<vector<*mut NormalPage, allocator<*mut NormalPage>>>>;

#[cfg(feature = "v8")]
pub type InOutResultTurbofanCompilationJobPtrPtr = __in_out_result<
    *mut *mut TurbofanCompilationJob,
    __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    >,
>;

#[cfg(feature = "v8")]
pub type InOutResultScheduleGraphNode =
    __in_out_result<*mut *mut ScheduleGraphNode, back_insert_iterator<SmallVector<*mut ScheduleGraphNode, 8>>>;

#[cfg(feature = "unittests")]
pub type InOutResultSnapshotData = __in_out_result<
    *mut *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
    *mut *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultSnapshotData_2 = __in_out_result<
    *mut *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSnapshotData_3 = __in_out_result<
    *mut *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSnapshotData_4 = __in_out_result<
    *mut *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSnapshotData_5 = __in_out_result<
    *mut *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSnapshotData_6 = __in_out_result<
    *mut *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSnapshotTableSnapshot = __in_out_result<
    *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSnapshotData_7 = __in_out_result<
    *mut *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultBoolSnapshotTableEntry = __in_out_result<
    *mut *mut SnapshotTableEntry<bool, TestBodyKeyData>,
    *mut *mut SnapshotTableEntry<bool, TestBodyKeyData>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultI32SnapshotTableEntry = __in_out_result<
    *mut *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "v8")]
pub type InOutResultOpIndex =
    __in_out_result<*mut *mut SnapshotTableEntry<OpIndex, KeyData>, *mut *mut SnapshotTableEntry<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type InOutResultOpIndex_2 = __in_out_result<
    *mut *mut SnapshotTableEntry<OpIndex, VariableData>,
    *mut *mut SnapshotTableEntry<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type InOutResultOpIndex_3 = __in_out_result<
    *mut *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type InOutResultStoreObservability = __in_out_result<
    *mut *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type InOutResultValueNodeSnapshotTableEntry = __in_out_result<
    *mut *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type InOutResultFixedArrayUnion =
    __in_out_result<*mut V<Union<FixedArray, FixedDoubleArray>>, *mut V<Union<FixedArray, FixedDoubleArray>>>;

#[cfg(feature = "v8")]
pub type InOutResultHeapNumber =
    __in_out_result<*mut V<Union<HeapNumber, Undefined>>, *mut V<Union<HeapNumber, Undefined>>>;

#[cfg(feature = "v8")]
pub type InOutResultSmi =
    __in_out_result<*mut V<Union3<Smi, HeapNumber, Undefined>>, *mut V<Union3<Smi, HeapNumber, Undefined>>>;

pub type InOutResultLeafNode = __in_out_result<*mut *mut LeafNode_2<i32, i32, 4>, *mut *mut LeafNode_2<i32, i32, 4>>;

pub type InOutResultTreeNodeBase =
    __in_out_result<*mut *mut TreeNodeBase<i32, i32, 4>, *mut *mut TreeNodeBase<i32, i32, 4>>;

pub type InOutResultLeafNode_2 = __in_out_result<*mut *mut LeafNode_2<i32, i32>, *mut *mut LeafNode_2<i32, i32>>;

pub type InOutResultTreeNodeBase_2 =
    __in_out_result<*mut *mut TreeNodeBase<i32, i32>, *mut *mut TreeNodeBase<i32, i32>>;

#[cfg(feature = "unittests")]
pub type InOutResultLeafNode_3 =
    __in_out_result<*mut *mut LeafNode_2<i32, MockNodeInfo, 4>, *mut *mut LeafNode_2<i32, MockNodeInfo, 4>>;

#[cfg(feature = "unittests")]
pub type InOutResultTreeNodeBase_3 =
    __in_out_result<*mut *mut TreeNodeBase<i32, MockNodeInfo, 4>, *mut *mut TreeNodeBase<i32, MockNodeInfo, 4>>;

#[cfg(feature = "v8")]
pub type InOutResultLeafNode_4 = __in_out_result<
    *mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
    *mut *mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type InOutResultTreeNodeBase_4 = __in_out_result<
    *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
    *mut *mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type InOutResultLeafNode_5 = __in_out_result<
    *mut *mut LeafNode<TupleValueNode, *mut ValueNode>,
    *mut *mut LeafNode<TupleValueNode, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type InOutResultTreeNodeBase_5 = __in_out_result<
    *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>,
    *mut *mut TreeNodeBase<TupleValueNode, *mut ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultLeafNode_6 = __in_out_result<
    *mut *mut LeafNode_2<u32, MockAvailableExpression, 4>,
    *mut *mut LeafNode_2<u32, MockAvailableExpression, 4>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultTreeNodeBase_6 = __in_out_result<
    *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>,
    *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>,
>;

#[cfg(feature = "v8")]
pub type InOutResultLeafNode_7 =
    __in_out_result<*mut *mut LeafNode<u32, AvailableExpression>, *mut *mut LeafNode<u32, AvailableExpression>>;

#[cfg(feature = "v8")]
pub type InOutResultTreeNodeBase_7 =
    __in_out_result<*mut *mut TreeNodeBase<u32, AvailableExpression>, *mut *mut TreeNodeBase<u32, AvailableExpression>>;

#[cfg(feature = "v8")]
pub type InOutResultLeafNode_8 =
    __in_out_result<*mut *mut LeafNode<*mut ValueNode, NodeInfo>, *mut *mut LeafNode<*mut ValueNode, NodeInfo>>;

#[cfg(feature = "v8")]
pub type InOutResultTreeNodeBase_8 =
    __in_out_result<*mut *mut TreeNodeBase<*mut ValueNode, NodeInfo>, *mut *mut TreeNodeBase<*mut ValueNode, NodeInfo>>;

#[cfg(feature = "v8")]
pub type InOutResultLeafNode_9 = __in_out_result<
    *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
    *mut *mut LeafNode<*mut ValueNode, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type InOutResultTreeNodeBase_9 = __in_out_result<
    *mut *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>,
    *mut *mut TreeNodeBase<*mut ValueNode, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSubgraphBaseVariable = __in_out_result<
    *const *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    *mut *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

#[inline]
pub unsafe fn __includes<T: Copy>(
    mut __first1: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __last1: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    mut __first2: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __last2: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __comp: LessVoid,
    __proj1: __identity,
    __proj2: __identity,
) -> bool
where
    LessVoid: InvokeVoid<T, T, *mut LessVoid, *const T, *const T>,
{
    while ne_tree_const_iterator::<T, __tree_node<T, T>>(__first2, __last2) {
        if eq_tree_const_iterator::<T, __tree_node<T, T>>(__first1, __last1)
            || <LessVoid as InvokeVoid<T, T, *mut LessVoid, *const T, *const T>>::__invoke(
                __comp,
                *__invoke_identity::<*const T>(
                    __proj2,
                    __tree_const_iterator::<T, *mut __tree_node<T, T>>::deref::<T>(&raw const __first2),
                ),
                *__invoke_identity::<*const T>(
                    __proj1,
                    __tree_const_iterator::<T, *mut __tree_node<T, T>>::deref::<T>(&raw const __first1),
                ),
            )
        {
            return false;
        }
        if !<LessVoid as InvokeVoid<T, T, *mut LessVoid, *const T, *const T>>::__invoke(
            __comp,
            *__invoke_identity::<*const T>(
                __proj1,
                __tree_const_iterator::<T, *mut __tree_node<T, T>>::deref::<T>(&raw const __first1),
            ),
            *__invoke_identity::<*const T>(
                __proj2,
                __tree_const_iterator::<T, *mut __tree_node<T, T>>::deref::<T>(&raw const __first2),
            ),
        ) {
            __tree_const_iterator::<T, *mut __tree_node<T, T>>::inc(&raw mut __first2);
        }
        __tree_const_iterator::<T, *mut __tree_node<T, T>>::inc(&raw mut __first1);
    }
    true
}

pub trait InvokeVoid<T, U, _Args0, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> bool;
}

#[inline]
pub unsafe fn includes_with_comp<T: Copy>(
    __first1: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __last1: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __first2: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __last2: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __comp: LessVoid,
) -> bool
where
    LessVoid: InvokeVoid<T, T, *mut LessVoid, *const T, *const T>,
{
    __includes::<T>(__first1, __last1, __first2, __last2, __comp, rt::zeroed!(__identity), rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn includes<T: Copy>(
    __first1: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __last1: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __first2: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __last2: __tree_const_iterator<T, *mut __tree_node<T, T>>,
) -> bool
where
    LessVoid: InvokeVoid<T, T, *mut LessVoid, *const T, *const T>,
{
    includes_with_comp::<T>(__first1, __last1, __first2, __last2, rt::zeroed!(LessVoid))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invert<_Predicate> {
    pub __p: _Predicate,
}

#[cfg(feature = "v8")]
pub type InvertDomainDispatcher =
    __invert<*mut FirstLessThan<unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>>;

impl<T: Copy> __invert<*mut T> {
    #[inline]
    pub unsafe fn new(__p: *mut T) -> Self { Self { __p } }

    #[inline]
    pub unsafe fn call<U: Copy>(this: *mut Self, __x: U, __y: U) -> bool
    where
        T: CallWithContext<U, U, bool>,
    {
        <T as CallWithContext<U, U, bool>>::call((*this).__p, __y, __x)
    }

    #[inline]
    pub unsafe fn call_pair<U: Copy, V: Copy, W: Copy>(this: *mut Self, __x: U, __y: U) -> bool
    where
        T: CallWithOps<U, U, bool, pair<V, *mut W>, pair<V, *mut W>, (), 0, 0, 0, 0, 0, 0, ()>,
    {
        <T as CallWithOps<U, U, bool, pair<V, *mut W>, pair<V, *mut W>, (), 0, 0, 0, 0, 0, 0, ()>>::call(
            (*this).__p,
            __y,
            __x,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __invert<*mut FirstLessThan<T>> {
    #[inline]
    pub unsafe fn call_u8(
        this: *mut Self,
        __x: *const pair<span<u8, *const u8>, T>,
        __y: *const pair<span<u8, *const u8>, T>,
    ) -> bool {
        FirstLessThan::<T>::call((*this).__p, __y, __x)
    }
}

pub trait CallWithContext<T, U, V>: Sized {
    unsafe fn call(this: *const Self, context: T, bigint_value: U) -> V;
}

pub trait CallWithOps<
    T,
    U,
    V,
    ops_auto0,
    ops_auto1,
    W,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    X,
>: Sized
{
    unsafe fn call(this: *const Self, ops: T, ops_2: U) -> V;
}

#[cfg(feature = "redline")]
rt::forward!(__invert<*mut OnAddedClosure> as CallWithX<u32, u32>: call(this: *mut Self, __x: u32, __y: u32) -> bool = Self::call::<u32>);
#[cfg(feature = "v8")]
rt::forward!(__invert<*mut CasesSortedByValueClosure> as CallWithX<CaseInfo, CaseInfo>: call(this: *mut Self, __x: CaseInfo, __y: CaseInfo) -> bool = Self::call::<CaseInfo>);
#[cfg(feature = "v8")]
rt::forward!(__invert<*mut ReduceInputGraphBranchClosure> as CallWithX<SwitchOpCase, SwitchOpCase>: call(this: *mut Self, __x: SwitchOpCase, __y: SwitchOpCase) -> bool = Self::call::<SwitchOpCase>);

impl<T: Copy, U: Copy, V: Copy> CallWithX<*const T, U> for __invert<*mut V>
where
    V: CallWithContext<*const T, *const T, bool>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, __x: *const T, __y: *const T) -> bool {
        __invert::<*mut V>::call::<*const T>(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__invert<*mut DecodeExportSectionClosure> as CallWithX<WasmExport, WasmExport>: call(this: *mut Self, __x: WasmExport, __y: WasmExport) -> bool = Self::call::<WasmExport>);

#[cfg(feature = "redline")]
impl<T: Copy> CallWithXBuilderSlot<*const pair<BuilderSlot, *mut Statement>, pair<BuilderSlot, *mut Statement>>
    for __invert<*mut T>
where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        __x: *const pair<BuilderSlot, *mut Statement>,
        __y: *const pair<BuilderSlot, *mut Statement>,
    ) -> bool {
        __invert::<*mut T>::call_pair::<*const pair<BuilderSlot, *mut Statement>, BuilderSlot, Statement>(
            this, __x, __y,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CallWithXBuilderSlot<pair<i32, *mut Node>, pair<i32, *mut Node>>
    for __invert<*mut FlushNodesToBlockClosure<T>>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, __x: pair<i32, *mut Node>, __y: pair<i32, *mut Node>) -> bool {
        __invert::<*mut FlushNodesToBlockClosure<T>>::call_pair::<pair<i32, *mut Node>, i32, Node>(this, __x, __y)
    }
}

#[cfg(feature = "testing")]
rt::forward!(__invert<*mut TestSuiteRunClosure> as CallWithX<*mut TestInfo, *mut TestInfo>: call(this: *mut Self, __x: *mut TestInfo, __y: *mut TestInfo) -> bool = __invert::<*mut TestSuiteRunClosure>::call_test_info);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithXBuilderSlot<*const pair<span<u8, *const u8>, T>, pair<span<u8, *const u8>, T>>
    for __invert<*mut FirstLessThan<T>>
{
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        __x: *const pair<span<u8, *const u8>, T>,
        __y: *const pair<span<u8, *const u8>, T>,
    ) -> bool {
        __invert::<*mut FirstLessThan<T>>::call_u8(this, __x, __y)
    }
}

pub trait CallWithX<T, _T1>: Sized {
    unsafe fn call(this: *mut Self, __x: T, __y: T) -> bool;
}

pub trait CallWithXBuilderSlot<T, _T1>: Sized {
    unsafe fn call(this: *mut Self, __x: T, __y: T) -> bool;
}

pub unsafe fn __half_inplace_merge_ptr<T: Copy, U: Copy>(
    mut __first1: *mut T,
    __last1: *mut T,
    mut __first2: __wrap_iter<*mut T>,
    __last2: __wrap_iter<*mut T>,
    mut __result: __wrap_iter<*mut T>,
    __comp: *mut U,
) where
    U: CallWithContext<T, T, bool>,
{
    while __first1 != __last1 {
        if eq_wrap_iter::<T>(__first2, __last2) {
            __move::<*mut T, __wrap_iter<*mut T>>(__first1, __last1, __result);
            return;
        }
        if <U as CallWithContext<T, T, bool>>::call(__comp, *__first2.deref(), *__first1) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first2);
            __wrap_iter::<*mut T>::inc(&raw mut __first2);
        } else {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut T>::inc(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

#[cfg(feature = "redline")]
pub unsafe fn __half_inplace_merge_builder_slot<T: Copy>(
    mut __first1: *mut pair<BuilderSlot, *mut Statement>,
    __last1: *mut pair<BuilderSlot, *mut Statement>,
    mut __first2: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    __last2: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    mut __result: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    __comp: *mut T,
) where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
{
    while __first1 != __last1 {
        if eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(__first2, __last2) {
            __move_ptr_pair::<BuilderSlot, *mut Statement>(__first1, __last1, __result);
            return;
        }
        if <T as CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >>::call(__comp, __first2.deref(), __first1)
        {
            pair::<BuilderSlot, *mut Statement>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__first2),
            );
            __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first2);
        } else {
            pair::<BuilderSlot, *mut Statement>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move::<pair<BuilderSlot, *mut Statement>>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

#[cfg(feature = "v8")]
pub unsafe fn __half_inplace_merge_i32<T: Copy>(
    mut __first1: *mut pair<i32, *mut Node>,
    __last1: *mut pair<i32, *mut Node>,
    mut __first2: *mut pair<i32, *mut Node>,
    __last2: *mut pair<i32, *mut Node>,
    mut __result: *mut pair<i32, *mut Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __move_2::<pair<i32, *mut Node>>(__first1, __last1, __result);
            return;
        }
        if FlushNodesToBlockClosure::<T>::call(__comp, *__first2, *__first1) {
            pair::<i32, *mut Node>::assign_move(
                __result,
                IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair::<i32, *mut Node>::assign_move(
                __result,
                IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    // __first2 through __last2 are already in the right spot.
}

#[cfg(feature = "v8")]
pub unsafe fn __half_inplace_merge_tree<T: Copy>(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    mut __first2: *mut *mut Tree,
    __last2: *mut *mut Tree,
    mut __result: *mut *mut Tree,
    __comp: *mut StableSortClosure<T>,
) where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    while __first1 != __last1 {
        if __first2 == __last2 {
            __move::<*mut *mut Tree, *mut *mut Tree>(__first1, __last1, __result);
            return;
        }
        if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
            __comp, __first2, __first1,
        ) {
            *__result = *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result = *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first1);
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge<T: Copy, U: Copy>(
    mut __first1: reverse_iterator<*mut T>,
    __last1: reverse_iterator<*mut T>,
    mut __first2: reverse_iterator<__wrap_iter<*mut T>>,
    __last2: reverse_iterator<__wrap_iter<*mut T>>,
    mut __result: reverse_iterator<__wrap_iter<*mut T>>,
    __comp: *mut __invert<*mut U>,
) where
    __invert<*mut U>: CallWithX<T, T>,
{
    while ne::<T>(__first1, __last1) {
        if eq_reverse_iterator::<T>(__first2, __last2) {
            __move_wrap_iter::<T>(__first1, __last1, __result);
            return;
        }
        if <__invert<*mut U> as CallWithX<T, T>>::call(__comp, *__first2.deref(), *__first1.deref()) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_wrap_iter::<T>(__first2);
            reverse_iterator::<__wrap_iter<*mut T>>::inc_2(&raw mut __first2);
        } else {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator::<T>(__first1);
            reverse_iterator::<*mut T>::inc(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter<*mut T>>::inc_2(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_pair<T: Copy, U: Copy, V: Copy>(
    mut __first1: reverse_iterator<*mut pair<T, U>>,
    __last1: reverse_iterator<*mut pair<T, U>>,
    mut __first2: reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
    __last2: reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
    mut __result: reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
    __comp: *mut __invert<*mut V>,
) where
    __invert<*mut V>: CallWithXBuilderSlot<*const pair<T, U>, pair<T, U>>,
{
    while ne::<pair<T, U>>(__first1, __last1) {
        if eq_reverse_iterator::<pair<T, U>>(__first2, __last2) {
            __move::<reverse_iterator<*mut pair<T, U>>, reverse_iterator<__wrap_iter<*mut pair<T, U>>>>(
                __first1, __last1, __result,
            );
            return;
        }
        if <__invert<*mut V> as CallWithXBuilderSlot<*const pair<T, U>, pair<T, U>>>::call(
            __comp,
            __first2.deref(),
            __first1.deref(),
        ) {
            pair::<T, U>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move_wrap_iter::<pair<T, U>>(__first2),
            );
            reverse_iterator::<__wrap_iter<*mut pair<T, U>>>::inc_2(&raw mut __first2);
        } else {
            pair::<T, U>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move_reverse_iterator::<pair<T, U>>(__first1),
            );
            reverse_iterator::<*mut pair<T, U>>::inc(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter<*mut pair<T, U>>>::inc_2(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

#[cfg(feature = "v8")]
pub unsafe fn __half_inplace_merge_i32_reverse_iterator<T: Copy>(
    mut __first1: reverse_iterator<*mut pair<i32, *mut Node>>,
    __last1: reverse_iterator<*mut pair<i32, *mut Node>>,
    mut __first2: reverse_iterator<*mut pair<i32, *mut Node>>,
    __last2: reverse_iterator<*mut pair<i32, *mut Node>>,
    mut __result: reverse_iterator<*mut pair<i32, *mut Node>>,
    __comp: *mut __invert<*mut FlushNodesToBlockClosure<T>>,
) {
    while ne::<pair<i32, *mut Node>>(__first1, __last1) {
        if eq_reverse_iterator_ptr::<pair<i32, *mut Node>>(__first2, __last2) {
            __move_i32(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut FlushNodesToBlockClosure<T>>::call_pair::<pair<i32, *mut Node>, i32, Node>(
            __comp,
            *__first2.deref(),
            *__first1.deref(),
        ) {
            pair::<i32, *mut Node>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move_reverse_iterator::<pair<i32, *mut Node>>(__first2),
            );
            reverse_iterator::<*mut pair<i32, *mut Node>>::inc(&raw mut __first2);
        } else {
            pair::<i32, *mut Node>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move_reverse_iterator::<pair<i32, *mut Node>>(__first1),
            );
            reverse_iterator::<*mut pair<i32, *mut Node>>::inc(&raw mut __first1);
        }
        reverse_iterator::<*mut pair<i32, *mut Node>>::inc(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

#[cfg(feature = "v8")]
pub unsafe fn __half_inplace_merge_tree_reverse_iterator<T: Copy>(
    mut __first1: reverse_iterator<*mut *mut Tree>,
    __last1: reverse_iterator<*mut *mut Tree>,
    mut __first2: reverse_iterator<*mut *mut Tree>,
    __last2: reverse_iterator<*mut *mut Tree>,
    mut __result: reverse_iterator<*mut *mut Tree>,
    __comp: *mut __invert<*mut StableSortClosure<T>>,
) where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    while ne::<*mut Tree>(__first1, __last1) {
        if eq_reverse_iterator_ptr::<*mut Tree>(__first2, __last2) {
            __move::<reverse_iterator<*mut *mut Tree>, reverse_iterator<*mut *mut Tree>>(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut StableSortClosure<T>>::call::<*const *mut Tree>(__comp, __first2.deref(), __first1.deref()) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator::<*mut Tree>(__first2);
            reverse_iterator::<*mut *mut Tree>::inc(&raw mut __first2);
        } else {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator::<*mut Tree>(__first1);
            reverse_iterator::<*mut *mut Tree>::inc(&raw mut __first1);
        }
        reverse_iterator::<*mut *mut Tree>::inc(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

#[cfg(feature = "redline")]
rt::forward!(*mut u32 as HalfInplaceMerge<OnAddedClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<*mut u32>, __last2: __wrap_iter<*mut u32>, __result: __wrap_iter<*mut u32>, __comp: *mut OnAddedClosure) = __half_inplace_merge_ptr::<u32, OnAddedClosure>);
#[cfg(feature = "v8")]
rt::forward!(*mut CaseInfo as HalfInplaceMerge<CasesSortedByValueClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<*mut CaseInfo>, __last2: __wrap_iter<*mut CaseInfo>, __result: __wrap_iter<*mut CaseInfo>, __comp: *mut CasesSortedByValueClosure) = __half_inplace_merge_ptr::<CaseInfo, CasesSortedByValueClosure>);
#[cfg(feature = "v8")]
rt::forward!(*mut WasmExport as HalfInplaceMerge<DecodeExportSectionClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<*mut WasmExport>, __last2: __wrap_iter<*mut WasmExport>, __result: __wrap_iter<*mut WasmExport>, __comp: *mut DecodeExportSectionClosure) = __half_inplace_merge_ptr::<WasmExport, DecodeExportSectionClosure>);

#[cfg(feature = "redline")]
impl<T: Copy> HalfInplaceMergeBuilderSlot<T> for *mut pair<BuilderSlot, *mut Statement>
where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
{
    #[inline(always)]
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
        __last2: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
        __result: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
        __comp: *mut T,
    ) {
        __half_inplace_merge_builder_slot::<T>(__first1, __last1, __first2, __last2, __result, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut SwitchOpCase as HalfInplaceMergeI32<ReduceInputGraphBranchClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __result: Self, __comp: *mut ReduceInputGraphBranchClosure) = __half_inplace_merge_reduce_input_graph_branch_closure);

#[cfg(feature = "v8")]
impl<T: Copy> HalfInplaceMergeI32<FlushNodesToBlockClosure<T>> for *mut pair<i32, *mut Node> {
    #[inline(always)]
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __result: Self,
        __comp: *mut FlushNodesToBlockClosure<T>,
    ) {
        __half_inplace_merge_i32::<T>(__first1, __last1, __first2, __last2, __result, __comp)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HalfInplaceMergeI32<StableSortClosure<T>> for *mut *mut Tree
where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    #[inline(always)]
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __result: Self,
        __comp: *mut StableSortClosure<T>,
    ) {
        __half_inplace_merge_tree::<T>(__first1, __last1, __first2, __last2, __result, __comp)
    }
}

#[cfg(feature = "testing")]
rt::forward!(*mut *mut TestInfo as HalfInplaceMerge<TestSuiteRunClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<*mut *mut TestInfo>, __last2: __wrap_iter<*mut *mut TestInfo>, __result: __wrap_iter<*mut *mut TestInfo>, __comp: *mut TestSuiteRunClosure) = crate::test_::common::copies::lib::algorithm::__half_inplace_merge);
#[cfg(feature = "redline")]
rt::forward!(reverse_iterator<*mut u32> as HalfInplaceMergeReverseIterator<u32, OnAddedClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<*mut u32>>, __last2: reverse_iterator<__wrap_iter<*mut u32>>, __result: reverse_iterator<__wrap_iter<*mut u32>>, __comp: *mut __invert<*mut OnAddedClosure>) = __half_inplace_merge::<u32, OnAddedClosure>);
#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<*mut CaseInfo> as HalfInplaceMergeReverseIterator<CaseInfo, CasesSortedByValueClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<*mut CaseInfo>>, __last2: reverse_iterator<__wrap_iter<*mut CaseInfo>>, __result: reverse_iterator<__wrap_iter<*mut CaseInfo>>, __comp: *mut __invert<*mut CasesSortedByValueClosure>) = __half_inplace_merge::<CaseInfo, CasesSortedByValueClosure>);
#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<*mut WasmExport> as HalfInplaceMergeReverseIterator<WasmExport, DecodeExportSectionClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<*mut WasmExport>>, __last2: reverse_iterator<__wrap_iter<*mut WasmExport>>, __result: reverse_iterator<__wrap_iter<*mut WasmExport>>, __comp: *mut __invert<*mut DecodeExportSectionClosure>) = __half_inplace_merge::<WasmExport, DecodeExportSectionClosure>);
#[cfg(feature = "testing")]
rt::forward!(reverse_iterator<*mut *mut TestInfo> as HalfInplaceMergeReverseIterator<*mut TestInfo, TestSuiteRunClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<*mut *mut TestInfo>>, __last2: reverse_iterator<__wrap_iter<*mut *mut TestInfo>>, __result: reverse_iterator<__wrap_iter<*mut *mut TestInfo>>, __comp: *mut __invert<*mut TestSuiteRunClosure>) = __half_inplace_merge::<*mut TestInfo, TestSuiteRunClosure>);
#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<*mut SwitchOpCase> as HalfInplaceMergeI32ReverseIterator<ReduceInputGraphBranchClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __result: Self, __comp: *mut __invert<*mut ReduceInputGraphBranchClosure>) = __half_inplace_merge_reduce_input_graph_branch_closure_invert);

#[cfg(feature = "v8")]
impl<T: Copy> HalfInplaceMergeI32ReverseIterator<FlushNodesToBlockClosure<T>>
    for reverse_iterator<*mut pair<i32, *mut Node>>
{
    #[inline(always)]
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __result: Self,
        __comp: *mut __invert<*mut FlushNodesToBlockClosure<T>>,
    ) {
        __half_inplace_merge_i32_reverse_iterator::<T>(__first1, __last1, __first2, __last2, __result, __comp)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HalfInplaceMergeI32ReverseIterator<StableSortClosure<T>> for reverse_iterator<*mut *mut Tree>
where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    #[inline(always)]
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __result: Self,
        __comp: *mut __invert<*mut StableSortClosure<T>>,
    ) {
        __half_inplace_merge_tree_reverse_iterator::<T>(__first1, __last1, __first2, __last2, __result, __comp)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(reverse_iterator<*mut pair<usize, i32>> as HalfInplaceMergeReverseIterator<pair<usize, i32>, LessVoid>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<*mut pair<usize, i32>>>, __last2: reverse_iterator<__wrap_iter<*mut pair<usize, i32>>>, __result: reverse_iterator<__wrap_iter<*mut pair<usize, i32>>>, __comp: *mut __invert<*mut LessVoid>) = __half_inplace_merge_invert);
#[cfg(feature = "unittests")]
rt::forward!(*mut pair<usize, i32> as HalfInplaceMerge<LessVoid>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<*mut pair<usize, i32>>, __last2: __wrap_iter<*mut pair<usize, i32>>, __result: __wrap_iter<*mut pair<usize, i32>>, __comp: *mut LessVoid) = crate::test_::unittests::copies::lib::algorithm::__half_inplace_merge);
#[cfg(feature = "v8")]
rt::forward!(*mut PairU8SpanU8 as HalfInplaceMergeBuilderSlot<FirstLessThan<span<u8, *const u8>>>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<*mut PairU8SpanU8>, __last2: __wrap_iter<*mut PairU8SpanU8>, __result: __wrap_iter<*mut PairU8SpanU8>, __comp: *mut FirstLessThan<span<u8, *const u8>>) = __half_inplace_merge_u8);

pub trait HalfInplaceMerge<T>: Sized {
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: __wrap_iter<Self>,
        __last2: __wrap_iter<Self>,
        __result: __wrap_iter<Self>,
        __comp: *mut T,
    );
}

pub trait HalfInplaceMergeBuilderSlot<T>: Sized {
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: __wrap_iter<Self>,
        __last2: __wrap_iter<Self>,
        __result: __wrap_iter<Self>,
        __comp: *mut T,
    );
}

pub trait HalfInplaceMergeI32<T>: Sized {
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __result: Self,
        __comp: *mut T,
    );
}

pub trait HalfInplaceMergeReverseIterator<T, U>: Sized {
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: reverse_iterator<__wrap_iter<*mut T>>,
        __last2: reverse_iterator<__wrap_iter<*mut T>>,
        __result: reverse_iterator<__wrap_iter<*mut T>>,
        __comp: *mut __invert<*mut U>,
    );
}

pub trait HalfInplaceMergeI32ReverseIterator<T>: Sized {
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __result: Self,
        __comp: *mut __invert<*mut T>,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn __buffered_inplace_merge<T: Copy, U: Copy>(
    __first: __wrap_iter<*mut T>,
    __middle: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __comp: *mut U,
    __len1: isize,
    __len2: isize,
    __buff: *mut T,
) where
    unique_ptr_2<T, *mut __destruct_n>: rt::Destroy,
    *mut T: HalfInplaceMerge<U>,
    reverse_iterator<*mut T>: HalfInplaceMergeReverseIterator<T, U>,
{
    let mut d = __destruct_n::new_2(0);
    let _h2 = rt::scoped(<unique_ptr_2<T, *mut __destruct_n>>::with_p(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !eq_wrap_iter::<T>(i, __middle) {
            __construct_at::<T>(p, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(i));
            __wrap_iter::<*mut T>::inc(&raw mut i);
            p = p.add(1);
        }
        <*mut T as HalfInplaceMerge<U>>::__half_inplace_merge(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p = __buff;
        let mut i = __middle;
        while !eq_wrap_iter::<T>(i, __last) {
            __construct_at::<T>(p, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(i));
            __wrap_iter::<*mut T>::inc(&raw mut i);
            p = p.add(1);
        }
        <reverse_iterator<*mut T> as HalfInplaceMergeReverseIterator<T, U>>::__half_inplace_merge(
            reverse_iterator::<*mut T>::new(p),
            reverse_iterator::<*mut T>::new(__buff),
            reverse_iterator::<__wrap_iter<*mut T>>::new(__middle),
            reverse_iterator::<__wrap_iter<*mut T>>::new(__first),
            reverse_iterator::<__wrap_iter<*mut T>>::new(__last),
            &mut __invert::<*mut U>::new(__comp),
        );
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __buffered_inplace_merge_pair<T: Copy, U: Copy, V: Copy>(
    __first: __wrap_iter<*mut pair<T, U>>,
    __middle: __wrap_iter<*mut pair<T, U>>,
    __last: __wrap_iter<*mut pair<T, U>>,
    __comp: *mut V,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair<T, U>,
) where
    unique_ptr_2<pair<T, U>, *mut __destruct_n>: rt::Destroy,
    *mut pair<T, U>: HalfInplaceMergeBuilderSlot<V>,
    __invert<*mut V>: CallWithXBuilderSlot<*const pair<T, U>, pair<T, U>>,
{
    let mut d = __destruct_n::new_2(0);
    let _h2 = rt::scoped(<unique_ptr_2<pair<T, U>, *mut __destruct_n>>::with_p(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !eq_wrap_iter::<pair<T, U>>(i, __middle) {
            __construct_at_ptr_2::<pair<T, U>>(p, IterOpsClassicAlgPolicy::__iter_move_2::<pair<T, U>>(i));
            __wrap_iter::<*mut pair<T, U>>::inc(&raw mut i);
            p = p.add(1);
        }
        <*mut pair<T, U> as HalfInplaceMergeBuilderSlot<V>>::__half_inplace_merge(
            __buff, p, __middle, __last, __first, __comp,
        );
    } else {
        let mut p = __buff;
        let mut i = __middle;
        while !eq_wrap_iter::<pair<T, U>>(i, __last) {
            __construct_at_ptr_2::<pair<T, U>>(p, IterOpsClassicAlgPolicy::__iter_move_2::<pair<T, U>>(i));
            __wrap_iter::<*mut pair<T, U>>::inc(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_pair::<T, U, V>(
            reverse_iterator::<*mut pair<T, U>>::new(p),
            reverse_iterator::<*mut pair<T, U>>::new(__buff),
            reverse_iterator::<__wrap_iter<*mut pair<T, U>>>::new(__middle),
            reverse_iterator::<__wrap_iter<*mut pair<T, U>>>::new(__first),
            reverse_iterator::<__wrap_iter<*mut pair<T, U>>>::new(__last),
            &mut __invert::<*mut V>::new(__comp),
        );
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __buffered_inplace_merge_ptr<T: Copy, U: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut U,
    __len1: isize,
    __len2: isize,
    __buff: *mut T,
) where
    unique_ptr_2<T, *mut __destruct_n>: rt::Destroy,
    *mut T: HalfInplaceMergeI32<U>,
    reverse_iterator<*mut T>: HalfInplaceMergeI32ReverseIterator<U>,
{
    let mut d = __destruct_n::new_2(0);
    let _h2 = rt::scoped(<unique_ptr_2<T, *mut __destruct_n>>::with_p(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __construct_at::<T>(p, *IterOpsClassicAlgPolicy::__iter_move::<T>(i));
            i = i.add(1);
            p = p.add(1);
        }
        <*mut T as HalfInplaceMergeI32<U>>::__half_inplace_merge(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p = __buff;
        let mut i = __middle;
        while i != __last {
            __construct_at::<T>(p, *IterOpsClassicAlgPolicy::__iter_move::<T>(i));
            i = i.add(1);
            p = p.add(1);
        }
        <reverse_iterator<*mut T> as HalfInplaceMergeI32ReverseIterator<U>>::__half_inplace_merge(
            reverse_iterator::<*mut T>::new(p),
            reverse_iterator::<*mut T>::new(__buff),
            reverse_iterator::<*mut T>::new(__middle),
            reverse_iterator::<*mut T>::new(__first),
            reverse_iterator::<*mut T>::new(__last),
            &mut __invert::<*mut U>::new(__comp),
        );
    }
}

#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut u32> as BufferedInplaceMerge<OnAddedClosure, u32>: __buffered_inplace_merge(__first: Self, __middle: Self, __last: Self, __comp: *mut OnAddedClosure, __len1: isize, __len2: isize, __buff: *mut u32) = __buffered_inplace_merge::<u32, OnAddedClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut CaseInfo> as BufferedInplaceMerge<CasesSortedByValueClosure, CaseInfo>: __buffered_inplace_merge(__first: Self, __middle: Self, __last: Self, __comp: *mut CasesSortedByValueClosure, __len1: isize, __len2: isize, __buff: *mut CaseInfo) = __buffered_inplace_merge::<CaseInfo, CasesSortedByValueClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut WasmExport> as BufferedInplaceMerge<DecodeExportSectionClosure, WasmExport>: __buffered_inplace_merge(__first: Self, __middle: Self, __last: Self, __comp: *mut DecodeExportSectionClosure, __len1: isize, __len2: isize, __buff: *mut WasmExport) = __buffered_inplace_merge::<WasmExport, DecodeExportSectionClosure>);
#[cfg(feature = "testing")]
rt::forward!(__wrap_iter<*mut *mut TestInfo> as BufferedInplaceMerge<TestSuiteRunClosure, *mut TestInfo>: __buffered_inplace_merge(__first: Self, __middle: Self, __last: Self, __comp: *mut TestSuiteRunClosure, __len1: isize, __len2: isize, __buff: *mut *mut TestInfo) = __buffered_inplace_merge::<*mut TestInfo, TestSuiteRunClosure>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<*mut pair<usize, i32>> as BufferedInplaceMerge<LessVoid, pair<usize, i32>>: __buffered_inplace_merge(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid, __len1: isize, __len2: isize, __buff: *mut pair<usize, i32>) = __buffered_inplace_merge::<pair<usize, i32>, LessVoid>);

#[cfg(feature = "redline")]
impl<T: Copy> BufferedInplaceMergeBuilderSlot<T, BuilderSlot, *mut Statement>
    for __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>
where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
{
    #[inline(always)]
    unsafe fn __buffered_inplace_merge(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: *mut T,
        __len1: isize,
        __len2: isize,
        __buff: *mut pair<BuilderSlot, *mut Statement>,
    ) {
        __buffered_inplace_merge_pair::<BuilderSlot, *mut Statement, T>(
            __first, __middle, __last, __comp, __len1, __len2, __buff,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut PairU8SpanU8> as BufferedInplaceMergeBuilderSlot<FirstLessThan<span<u8, *const u8>>, span<u8, *const u8>, span<u8, *const u8>>: __buffered_inplace_merge(__first: Self, __middle: Self, __last: Self, __comp: *mut FirstLessThan<span<u8, *const u8>>, __len1: isize, __len2: isize, __buff: *mut PairU8SpanU8) = __buffered_inplace_merge_pair::<span<u8, *const u8>, span<u8, *const u8>, FirstLessThan<span<u8, *const u8>>>);
#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<*mut *const ExternMacro> as BufferedInplaceMerge<NameOverloadsClosure, *const ExternMacro>: __buffered_inplace_merge(__first: Self, __middle: Self, __last: Self, __comp: *mut NameOverloadsClosure, __len1: isize, __len2: isize, __buff: *mut *const ExternMacro) = crate::src::torque::copies::lib::algorithm::__buffered_inplace_merge);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut PairU8SpanDomainDispatcher> as BufferedInplaceMergeBuilderSlot<FirstLessThan<unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>, span<u8, *const u8>, unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>: __buffered_inplace_merge(__first: Self, __middle: Self, __last: Self, __comp: *mut FirstLessThan<unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>, __len1: isize, __len2: isize, __buff: *mut PairU8SpanDomainDispatcher) = algorithm::__buffered_inplace_merge);

pub trait BufferedInplaceMerge<T, U>: Sized {
    unsafe fn __buffered_inplace_merge(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: *mut T,
        __len1: isize,
        __len2: isize,
        __buff: *mut U,
    );
}

pub trait BufferedInplaceMergeBuilderSlot<T, U, V>: Sized {
    unsafe fn __buffered_inplace_merge(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: *mut T,
        __len1: isize,
        __len2: isize,
        __buff: *mut pair<U, V>,
    );
}

pub unsafe fn __inplace_merge_first<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut T>,
    mut __middle: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    __comp: *mut U,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut T,
    __buff_size: isize,
) where
    __wrap_iter<*mut T>: BufferedInplaceMerge<U, T> + UpperBound<T, U> + LowerBound<T, U> + Rotate,
    U: CallWithContext<T, T, bool>,
{
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            <__wrap_iter<*mut T> as BufferedInplaceMerge<U, T>>::__buffered_inplace_merge(
                __first, __middle, __last, __comp, __len1, __len2, __buff,
            );
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if <U as CallWithContext<T, T, bool>>::call(__comp, *__middle.deref(), *__first.deref()) {
                break;
            }
            __wrap_iter::<*mut T>::inc(&raw mut __first);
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
        let mut m1: __wrap_iter<*mut T>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<*mut T>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut T>>(&raw mut m2, len21);
            m1 = <__wrap_iter<*mut T> as UpperBound<T, U>>::__upper_bound(
                __first,
                __middle,
                m2.deref(),
                __comp,
                &mut rt::zeroed!(__identity),
            );
            len11 = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut T>>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut T>>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut T>>(&raw mut m1, len11);
            m2 = <__wrap_iter<*mut T> as LowerBound<T, U>>::lower_bound(__middle, __last, m1.deref(), *__comp);
            len21 = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut T>>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = <__wrap_iter<*mut T> as Rotate>::__rotate(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_first::<T, U>(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_first::<T, U>(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

#[cfg(feature = "redline")]
pub unsafe fn __inplace_merge_first_mutate_closure<T: Copy>(
    mut __first: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    mut __middle: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    mut __last: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    __comp: *mut T,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair<BuilderSlot, *mut Statement>,
    __buff_size: isize,
) where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
    __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>: LowerBoundMut<pair<BuilderSlot, *mut Statement>, T>,
{
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_pair::<BuilderSlot, *mut Statement, T>(
                __first, __middle, __last, __comp, __len1, __len2, __buff,
            );
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if <T as CallWithOps<
                *const pair<BuilderSlot, *mut Statement>,
                *const pair<BuilderSlot, *mut Statement>,
                bool,
                pair<BuilderSlot, *mut Statement>,
                pair<BuilderSlot, *mut Statement>,
                (),
                0,
                0,
                0,
                0,
                0,
                0,
                (),
            >>::call(__comp, __middle.deref(), __first.deref())
            {
                break;
            }
            __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first);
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
        let mut m1: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>(&raw mut m2, len21);
            m1 = __upper_bound_pair_ptr___wrap_iter::<BuilderSlot, *mut Statement, T>(
                __first,
                __middle,
                m2.deref(),
                __comp,
                &mut rt::zeroed!(__identity),
            );
            len11 =
                IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap_pair::<BuilderSlot, *mut Statement>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>(&raw mut m1, len11);
            m2 = lower_bound_with_comp::<
                __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
                pair<BuilderSlot, *mut Statement>,
                T,
            >(__middle, __last, m1.deref(), *__comp);
            len21 =
                IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate::<pair<BuilderSlot, *mut Statement>>(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_first_mutate_closure::<T>(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_first_mutate_closure::<T>(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __inplace_merge_first_flush_nodes_to_block_closure<T: Copy>(
    mut __first: *mut pair<i32, *mut Node>,
    mut __middle: *mut pair<i32, *mut Node>,
    mut __last: *mut pair<i32, *mut Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair<i32, *mut Node>,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_ptr::<pair<i32, *mut Node>, FlushNodesToBlockClosure<T>>(
                __first, __middle, __last, __comp, __len1, __len2, __buff,
            );
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if FlushNodesToBlockClosure::<T>::call(__comp, *__middle, *__first) {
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
        let mut m1: *mut pair<i32, *mut Node>; // "median" of [__first, __middle)
        let mut m2: *mut pair<i32, *mut Node>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance::<*mut pair<i32, *mut Node>>(&raw mut m2, len21);
            m1 = __upper_bound_i32::<T>(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = IterOpsClassicAlgPolicy::distance::<*mut pair<i32, *mut Node>>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, *mut Node>, i32, *mut Node>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance::<*mut pair<i32, *mut Node>>(&raw mut m1, len11);
            m2 = lower_bound_with_comp::<*mut pair<i32, *mut Node>, pair<i32, *mut Node>, FlushNodesToBlockClosure<T>>(
                __middle, __last, m1, *__comp,
            );
            len21 = IterOpsClassicAlgPolicy::distance::<*mut pair<i32, *mut Node>>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_ptr::<pair<i32, *mut Node>>(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_first_flush_nodes_to_block_closure::<T>(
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
            __inplace_merge_first_flush_nodes_to_block_closure::<T>(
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

#[cfg(feature = "v8")]
pub unsafe fn __inplace_merge_first_stable_sort_closure<T: Copy>(
    mut __first: *mut *mut Tree,
    mut __middle: *mut *mut Tree,
    mut __last: *mut *mut Tree,
    __comp: *mut StableSortClosure<T>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut *mut Tree,
    __buff_size: isize,
) where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_ptr::<*mut Tree, StableSortClosure<T>>(
                __first, __middle, __last, __comp, __len1, __len2, __buff,
            );
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
                __comp, __middle, __first,
            ) {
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
        let mut m1: *mut *mut Tree; // "median" of [__first, __middle)
        let mut m2: *mut *mut Tree; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance::<*mut *mut Tree>(&raw mut m2, len21);
            m1 = __upper_bound_tree::<T>(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = IterOpsClassicAlgPolicy::distance::<*mut *mut Tree>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap::<*mut *mut Tree>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance::<*mut *mut Tree>(&raw mut m1, len11);
            m2 =
                lower_bound_with_comp::<*mut *mut Tree, *mut Tree, StableSortClosure<T>>(__middle, __last, m1, *__comp);
            len21 = IterOpsClassicAlgPolicy::distance::<*mut *mut Tree>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_ptr::<*mut Tree>(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_first_stable_sort_closure::<T>(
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
            __inplace_merge_first_stable_sort_closure::<T>(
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

#[cfg(feature = "v8")]
pub unsafe fn __inplace_merge_first_first_less_than_ref<T: Copy>(
    mut __first: __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
    mut __middle: __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
    mut __last: __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
    __comp: *mut FirstLessThan<T>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair<span<u8, *const u8>, T>,
    __buff_size: isize,
) where
    __wrap_iter<*mut pair<span<u8, *const u8>, T>>:
        BufferedInplaceMergeBuilderSlot<FirstLessThan<T>, span<u8, *const u8>, T>,
    IterOpsClassicAlgPolicy:
        IterSwapBuilderSlot<span<u8, *const u8>, T, *mut __wrap_iter<*mut pair<span<u8, *const u8>, T>>>,
{
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            <__wrap_iter<*mut pair<span<u8, *const u8>, T>> as BufferedInplaceMergeBuilderSlot<
                FirstLessThan<T>,
                span<u8, *const u8>,
                T,
            >>::__buffered_inplace_merge(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if FirstLessThan::<T>::call(__comp, __middle.deref(), __first.deref()) {
                break;
            }
            __wrap_iter::<*mut pair<span<u8, *const u8>, T>>::inc(&raw mut __first);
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
        let mut m1: __wrap_iter<*mut pair<span<u8, *const u8>, T>>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<*mut pair<span<u8, *const u8>, T>>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut pair<span<u8, *const u8>, T>>>(&raw mut m2, len21);
            m1 = __upper_bound_pair_ptr___wrap_iter::<span<u8, *const u8>, T, FirstLessThan<T>>(
                __first,
                __middle,
                m2.deref(),
                __comp,
                &mut rt::zeroed!(__identity),
            );
            len11 = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut pair<span<u8, *const u8>, T>>>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                <IterOpsClassicAlgPolicy as IterSwapBuilderSlot<
                    span<u8, *const u8>,
                    T,
                    *mut __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
                >>::iter_swap(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut pair<span<u8, *const u8>, T>>>(&raw mut m1, len11);
            m2 = lower_bound_with_comp::<
                __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
                pair<span<u8, *const u8>, T>,
                FirstLessThan<T>,
            >(__middle, __last, m1.deref(), *__comp);
            len21 = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut pair<span<u8, *const u8>, T>>>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate::<pair<span<u8, *const u8>, T>>(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_first_first_less_than_ref::<T>(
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
            __inplace_merge_first_first_less_than_ref::<T>(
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

pub trait IterSwapBuilderSlot<T, U, _Iter1>: Sized {
    unsafe fn iter_swap(__a: __wrap_iter<*mut pair<T, U>>, __b: __wrap_iter<*mut pair<T, U>>);
}

pub trait LowerBound<_Tp, _Compare>: Sized {
    unsafe fn lower_bound(__first: Self, __last: Self, __value: *const _Tp, __comp: _Compare) -> Self;
}

pub trait Rotate: Sized {
    unsafe fn __rotate(__first: Self, __middle: Self, __last: Self) -> pair<Self, Self>;
}

pub trait UpperBound<_Tp, T>: Sized {
    unsafe fn __upper_bound(
        __first: Self,
        __last: Self,
        __value: *const _Tp,
        __comp: *mut T,
        __proj: *mut __identity,
    ) -> Self;
}

#[cfg(feature = "v8")]
pub unsafe fn __inplace_merge<T: Copy>(
    __first: __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
    __middle: __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
    __last: __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
    __comp: *mut FirstLessThan<T>,
) where
    unique_ptr_2<pair<span<u8, *const u8>, T>, __temporary_buffer_deleter<pair<span<u8, *const u8>, T>>>: rt::Destroy,
    __wrap_iter<*mut pair<span<u8, *const u8>, T>>:
        BufferedInplaceMergeBuilderSlot<FirstLessThan<T>, span<u8, *const u8>, T>,
    IterOpsClassicAlgPolicy:
        IterSwapBuilderSlot<span<u8, *const u8>, T, *mut __wrap_iter<*mut pair<span<u8, *const u8>, T>>>,
{
    let len1 = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut pair<span<u8, *const u8>, T>>>(__first, __middle);
    let len2 = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut pair<span<u8, *const u8>, T>>>(__middle, __last);
    let buf_size = len1.min(len2);
    rt::scoped!(
        unique_ptr_2<pair<span<u8, *const u8>, T>, __temporary_buffer_deleter<pair<span<u8, *const u8>, T>>>,
        unique_buf = __allocate_unique_temporary_buffer::<pair<span<u8, *const u8>, T>>(buf_size)
    );
    __inplace_merge_first_first_less_than_ref::<T>(__first, __middle, __last, __comp, len1, len2, unique_buf.get_2(), (*<unique_ptr_2<pair<span<u8, *const u8>, T>, __temporary_buffer_deleter<pair<span<u8, *const u8>, T>>>>::get_deleter(&raw mut unique_buf)).__count);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn inplace_merge<T: Copy>(
    __first: __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
    __middle: __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
    __last: __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
    mut __comp: FirstLessThan<T>,
) where
    unique_ptr_2<pair<span<u8, *const u8>, T>, __temporary_buffer_deleter<pair<span<u8, *const u8>, T>>>: rt::Destroy,
    __wrap_iter<*mut pair<span<u8, *const u8>, T>>:
        BufferedInplaceMergeBuilderSlot<FirstLessThan<T>, span<u8, *const u8>, T>,
    IterOpsClassicAlgPolicy:
        IterSwapBuilderSlot<span<u8, *const u8>, T, *mut __wrap_iter<*mut pair<span<u8, *const u8>, T>>>,
{
    __inplace_merge::<T>(__first, __middle, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn iter_swap<T: Copy>(__a: *mut T, __b: *mut T) { swap_mut::<T>(__a, __b); }

#[inline]
pub unsafe fn iter_swap_deque_iterator<T: Copy>(
    __a: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __b: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
) {
    swap_mut::<*mut T>(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_wrap_iter<T: Copy>(__a: __wrap_iter<*mut T>, __b: __wrap_iter<*mut T>) {
    swap_mut::<T>(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_ptr<T: Copy, U: Copy>(__a: __wrap_iter<*mut pair<T, U>>, __b: __wrap_iter<*mut pair<T, U>>) {
    swap::<T, U>(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_string_wrap_iter(__a: __wrap_iter<*mut string>, __b: __wrap_iter<*mut string>) {
    crate::lib::string::swap(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_ptr_2<T: Copy, U: Copy, V: Copy>(__a: *mut T, __b: *mut T)
where
    *mut T: Swap<U, V>,
{
    <*mut T as Swap<U, V>>::swap(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_string_ptr<T: Copy>(__a: *mut pair<string, *mut T>, __b: *mut pair<string, *mut T>) {
    swap_string::<T>(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_string(__a: *mut string, __b: *mut string) { crate::lib::string::swap(__a, __b); }

#[inline]
pub unsafe fn iter_swap_ptr_3<T: Copy>(__a: *mut T, __b: *mut T)
where
    T: AssignMove<*mut T, (), (), ()>,
{
    swap_mut_3::<T>(__a, __b);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn iter_swap_unaligned_slot<T: Copy>(__a: UnalignedSlot<T>, __b: UnalignedSlot<T>) {
    slots::swap::<T>(__a.deref(), __b.deref());
}

pub trait Swap<_T1, _T2>: Sized {
    unsafe fn swap(__x: Self, __y: Self);
}

impl<T: Copy> IterSwap for *mut T {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap::<T>(__a, __b) }
}

impl<T: Copy> IterSwap for __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_deque_iterator::<T>(__a, __b) }
}

impl<T: Copy> IterSwap for __wrap_iter<*mut T> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_wrap_iter::<T>(__a, __b) }
}

#[cfg(feature = "v8")]
rt::forward!(AtomicSlot as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_atomic_slot);

#[cfg(feature = "v8")]
impl<T: Copy> IterSwap for UnalignedSlot<T> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_unaligned_slot::<T>(__a, __b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterOpsRangeAlgPolicy {
    pub _empty: u8,
}

impl IterOpsRangeAlgPolicy {
    pub const ADVANCE: __advance = ADVANCE;

    pub const DISTANCE: __distance = DISTANCE;

    pub const ITER_MOVE: __fn = ITER_MOVE;

    pub const ITER_SWAP: IterSwapFn = ITER_SWAP;

    pub const NEXT: __next = NEXT;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterOpsClassicAlgPolicy {
    pub _empty: u8,
}

impl IterOpsClassicAlgPolicy {
    /// advance
    #[inline]
    pub unsafe fn advance<_Iter: Copy>(__iter: *mut _Iter, __count: isize)
    where
        *mut _Iter: Advance,
    {
        <*mut _Iter as Advance>::advance(__iter, __count);
    }

    /// distance
    #[inline]
    pub unsafe fn distance<_Iter: Copy>(__first: _Iter, __last: _Iter) -> isize
    where
        _Iter: Distance,
    {
        <_Iter as Distance>::distance(__first, __last)
    }

    /// iter_move
    #[inline]
    pub unsafe fn __iter_move<T: Copy>(__i: *mut T) -> *mut T { __i }

    #[inline]
    pub unsafe fn __iter_move_3<T: Copy>(__i: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>) -> *mut *mut T {
        __i.deref()
    }

    #[inline]
    pub unsafe fn __iter_move_2<T: Copy>(__i: __wrap_iter<*mut T>) -> *mut T { __i.deref() }

    #[inline]
    pub unsafe fn __iter_move_reverse_iterator<T: Copy>(__i: reverse_iterator<*mut T>) -> *mut T { __i.deref() }

    #[inline]
    pub unsafe fn __iter_move_wrap_iter<T: Copy>(__i: reverse_iterator<__wrap_iter<*mut T>>) -> *mut T { __i.deref() }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __iter_move_5(__i: AtomicSlot) -> AtomicSlotReference { __i.deref() }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __iter_move_4<T: Copy>(__i: UnalignedSlot<T>) -> UnalignedSlotReference<T> { __i.deref() }

    /// iter_swap
    #[inline]
    pub unsafe fn iter_swap<T: Copy>(__a: T, __b: T)
    where
        T: IterSwap,
    {
        <T as IterSwap>::iter_swap(__a, __b);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn iter_swap_state_transition(__a: *mut StateTransition, __b: *mut StateTransition) {
        iter_swap_state_transition(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_pair<T: Copy, U: Copy>(
        __a: __wrap_iter<*mut pair<T, U>>,
        __b: __wrap_iter<*mut pair<T, U>>,
    ) {
        iter_swap_ptr::<T, U>(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_string_wrap_iter(__a: __wrap_iter<*mut string>, __b: __wrap_iter<*mut string>) {
        iter_swap_string_wrap_iter(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_ptr<T: Copy, U: Copy, V: Copy>(__a: *mut T, __b: *mut T)
    where
        *mut T: Swap<U, V>,
    {
        iter_swap_ptr_2::<T, U, V>(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_string_ptr<T: Copy>(__a: *mut pair<string, *mut T>, __b: *mut pair<string, *mut T>) {
        iter_swap_string_ptr::<T>(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_string_ref(__a: *mut string, __b: *mut string) { iter_swap_string(__a, __b); }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn iter_swap_usize(
        __a: *mut vector<usize, allocator<usize>>,
        __b: *mut vector<usize, allocator<usize>>,
    ) {
        iter_swap_usize(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_ptr_2<T: Copy>(__a: *mut T, __b: *mut T)
    where
        T: AssignMove<*mut T, (), (), ()>,
    {
        iter_swap_ptr_3::<T>(__a, __b);
    }

    /// next
    #[inline]
    pub unsafe fn next<_Iterator: Copy>(p1: _Iterator, __last: _Iterator) -> _Iterator { __last }

    #[inline]
    pub unsafe fn next_mut<T: Copy>(__it: T, __n: isize) -> T
    where
        *mut T: Advance,
    {
        next::<T>(__it, __n)
    }

    /// prev
    #[inline]
    pub unsafe fn prev<T: Copy>(__iter: T, __n: isize) -> T
    where
        *mut T: Advance,
    {
        prev_with_n::<T>(__iter, __n)
    }

    #[inline]
    pub unsafe fn __advance_to<_Iter: Copy>(__first: *mut _Iter, __last: _Iter) { *__first = __last; }

    /// advance with sentinel, a la std::ranges::advance
    #[inline]
    pub unsafe fn __advance_to_isize<_Iter: Copy, T: Copy, U: Copy>(
        __iter: *mut _Iter,
        __count: isize,
        __sentinel: T,
    ) -> isize
    where
        Self: AdvanceTo<_Iter, T, U>,
    {
        <Self as AdvanceTo<_Iter, T, U>>::__advance_to(__iter, __count, __sentinel, rt::zeroed::<U>())
    }
}

pub trait Advance: Sized {
    unsafe fn advance(__i: Self, __orig_n: isize);
}

pub trait IterSwap: Sized {
    unsafe fn iter_swap(__a: Self, __b: Self);
}

#[cfg(feature = "v8")]
impl<T: Copy> IterSwapMut<*mut FastIterateArrayEntry, *mut *mut FastIterateArrayEntry, *mut T>
    for IterOpsClassicAlgPolicy
{
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut FastIterateArrayEntry, __b: *mut FastIterateArrayEntry) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut FastIterateArrayEntry>(__a, __b)
    }
}

rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<*mut bool, *mut *mut bool, *mut *mut bool>: iter_swap(__a: *mut bool, __b: *mut bool) = Self::iter_swap::<*mut bool>);

impl<T: Copy> IterSwapMut<*mut i8, *mut *mut i8, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut i8, __b: *mut i8) { IterOpsClassicAlgPolicy::iter_swap::<*mut i8>(__a, __b) }
}

impl<T: Copy, U: Copy> IterSwapMut<*mut *const T, *mut *mut *const T, *mut U> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut *const T, __b: *mut *const T) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut *const T>(__a, __b)
    }
}

impl<T: Copy, U: Copy> IterSwapMut<*mut *mut T, *mut *mut *mut T, *mut *mut U> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut *mut T, __b: *mut *mut T) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__a, __b)
    }
}

impl<T: Copy> IterSwapMut<*mut f64, *mut *mut f64, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut f64, __b: *mut f64) { IterOpsClassicAlgPolicy::iter_swap::<*mut f64>(__a, __b) }
}

impl<T: Copy> IterSwapMut<*mut f32, *mut *mut f32, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut f32, __b: *mut f32) { IterOpsClassicAlgPolicy::iter_swap::<*mut f32>(__a, __b) }
}

impl<T: Copy> IterSwapMut<*mut i32, *mut *mut i32, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut i32, __b: *mut i32) { IterOpsClassicAlgPolicy::iter_swap::<*mut i32>(__a, __b) }
}

impl<T: Copy> IterSwapMut<*mut isize, *mut *mut isize, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut isize, __b: *mut isize) { IterOpsClassicAlgPolicy::iter_swap::<*mut isize>(__a, __b) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> IterSwapMut<*mut IndexValue<i32>, *mut *mut IndexValue<i32>, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut IndexValue<i32>, __b: *mut IndexValue<i32>) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut IndexValue<i32>>(__a, __b)
    }
}

impl<T: Copy> IterSwapMut<*mut i16, *mut *mut i16, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut i16, __b: *mut i16) { IterOpsClassicAlgPolicy::iter_swap::<*mut i16>(__a, __b) }
}

impl<T: Copy, U: Copy>
    IterSwapMut<
        __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
        *mut __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
        U,
    > for IterOpsClassicAlgPolicy
{
    #[inline(always)]
    unsafe fn iter_swap(
        __a: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
        __b: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    ) {
        IterOpsClassicAlgPolicy::iter_swap::<__deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>>(__a, __b)
    }
}

impl<T: Copy> IterSwapMut<__wrap_iter<*mut *const T>, *mut __wrap_iter<*mut *const T>, *mut __wrap_iter<*mut *const T>>
    for IterOpsClassicAlgPolicy
{
    #[inline(always)]
    unsafe fn iter_swap(__a: __wrap_iter<*mut *const T>, __b: __wrap_iter<*mut *const T>) {
        IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut *const T>>(__a, __b)
    }
}

rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut f64>, *mut __wrap_iter<*mut f64>, *mut __wrap_iter<*mut f64>>: iter_swap(__a: __wrap_iter<*mut f64>, __b: __wrap_iter<*mut f64>) = Self::iter_swap::<__wrap_iter<*mut f64>>);
#[cfg(feature = "unittests")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut RegexpDFAEdge>, *mut __wrap_iter<*mut RegexpDFAEdge>, *mut __wrap_iter<*mut RegexpDFAEdge>>: iter_swap(__a: __wrap_iter<*mut RegexpDFAEdge>, __b: __wrap_iter<*mut RegexpDFAEdge>) = Self::iter_swap::<__wrap_iter<*mut RegexpDFAEdge>>);

impl<T: Copy> IterSwapMut<__wrap_iter<*mut i32>, *mut __wrap_iter<*mut i32>, T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: __wrap_iter<*mut i32>, __b: __wrap_iter<*mut i32>) {
        IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut i32>>(__a, __b)
    }
}

rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut isize>, *mut __wrap_iter<*mut isize>, *mut __wrap_iter<*mut isize>>: iter_swap(__a: __wrap_iter<*mut isize>, __b: __wrap_iter<*mut isize>) = Self::iter_swap::<__wrap_iter<*mut isize>>);
#[cfg(feature = "testing")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut *mut TestInfo>, *mut __wrap_iter<*mut *mut TestInfo>, *mut __wrap_iter<*mut *mut TestInfo>>: iter_swap(__a: __wrap_iter<*mut *mut TestInfo>, __b: __wrap_iter<*mut *mut TestInfo>) = Self::iter_swap::<__wrap_iter<*mut *mut TestInfo>>);
#[cfg(feature = "testing")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut EditType>, *mut __wrap_iter<*mut EditType>, *mut __wrap_iter<*mut EditType>>: iter_swap(__a: __wrap_iter<*mut EditType>, __b: __wrap_iter<*mut EditType>) = Self::iter_swap::<__wrap_iter<*mut EditType>>);
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut u8>, *mut __wrap_iter<*mut u8>, *mut __wrap_iter<*mut u8>>: iter_swap(__a: __wrap_iter<*mut u8>, __b: __wrap_iter<*mut u8>) = Self::iter_swap::<__wrap_iter<*mut u8>>);
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut u32>, *mut __wrap_iter<*mut u32>, *mut __wrap_iter<*mut u32>>: iter_swap(__a: __wrap_iter<*mut u32>, __b: __wrap_iter<*mut u32>) = Self::iter_swap::<__wrap_iter<*mut u32>>);
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut usize>, *mut __wrap_iter<*mut usize>, __wrap_iter<*mut usize>>: iter_swap(__a: __wrap_iter<*mut usize>, __b: __wrap_iter<*mut usize>) = Self::iter_swap::<__wrap_iter<*mut usize>>);
#[cfg(feature = "unittests")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut AllocatedOperand>, *mut __wrap_iter<*mut AllocatedOperand>, __wrap_iter<*mut AllocatedOperand>>: iter_swap(__a: __wrap_iter<*mut AllocatedOperand>, __b: __wrap_iter<*mut AllocatedOperand>) = Self::iter_swap::<__wrap_iter<*mut AllocatedOperand>>);
#[cfg(feature = "v8")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut CaseInfo>, *mut __wrap_iter<*mut CaseInfo>, *mut __wrap_iter<*mut CaseInfo>>: iter_swap(__a: __wrap_iter<*mut CaseInfo>, __b: __wrap_iter<*mut CaseInfo>) = Self::iter_swap::<__wrap_iter<*mut CaseInfo>>);
#[cfg(feature = "v8")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut WasmExport>, *mut __wrap_iter<*mut WasmExport>, *mut __wrap_iter<*mut WasmExport>>: iter_swap(__a: __wrap_iter<*mut WasmExport>, __b: __wrap_iter<*mut WasmExport>) = Self::iter_swap::<__wrap_iter<*mut WasmExport>>);

impl<T: Copy> IterSwapMut<*mut u8, *mut *mut u8, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut u8, __b: *mut u8) { IterOpsClassicAlgPolicy::iter_swap::<*mut u8>(__a, __b) }
}

impl<T: Copy> IterSwapMut<*mut u32, *mut *mut u32, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut u32, __b: *mut u32) { IterOpsClassicAlgPolicy::iter_swap::<*mut u32>(__a, __b) }
}

impl<T: Copy> IterSwapMut<*mut usize, *mut *mut usize, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut usize, __b: *mut usize) { IterOpsClassicAlgPolicy::iter_swap::<*mut usize>(__a, __b) }
}

impl<T: Copy> IterSwapMut<*mut u16, *mut *mut u16, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut u16, __b: *mut u16) { IterOpsClassicAlgPolicy::iter_swap::<*mut u16>(__a, __b) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> IterSwapMut<*mut SnapshotScopeId, *mut *mut SnapshotScopeId, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut SnapshotScopeId, __b: *mut SnapshotScopeId) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__a, __b)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> IterSwapMut<AtomicSlot, *mut AtomicSlot, T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: AtomicSlot, __b: AtomicSlot) { IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__a, __b) }
}

#[cfg(feature = "v8")]
impl<T: Copy> IterSwapMut<*mut BuiltinDensitySlot, *mut *mut BuiltinDensitySlot, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut BuiltinDensitySlot, __b: *mut BuiltinDensitySlot) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut BuiltinDensitySlot>(__a, __b)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> IterSwapMut<*mut CoverageBlock, *mut *mut CoverageBlock, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut CoverageBlock, __b: *mut CoverageBlock) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut CoverageBlock>(__a, __b)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> IterSwapMut<*mut Handle<String>, *mut *mut Handle<String>, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut Handle<String>, __b: *mut Handle<String>) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut Handle<String>>(__a, __b)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> IterSwapMut<*mut NumberFormatSpan, *mut *mut NumberFormatSpan, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut NumberFormatSpan, __b: *mut NumberFormatSpan) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut NumberFormatSpan>(__a, __b)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> IterSwapMut<*mut ObjectStatsObjectData, *mut *mut ObjectStatsObjectData, *mut T>
    for IterOpsClassicAlgPolicy
{
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut ObjectStatsObjectData, __b: *mut ObjectStatsObjectData) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectStatsObjectData>(__a, __b)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> IterSwapMut<*mut TaggedObject, *mut *mut TaggedObject, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut TaggedObject, __b: *mut TaggedObject) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__a, __b)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> IterSwapMut<UnalignedSlot<T>, *mut UnalignedSlot<T>, U> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: UnalignedSlot<T>, __b: UnalignedSlot<T>) {
        IterOpsClassicAlgPolicy::iter_swap::<UnalignedSlot<T>>(__a, __b)
    }
}

#[cfg(feature = "v8")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<*mut RpoNumber, *mut *mut RpoNumber, *mut *mut RpoNumber>: iter_swap(__a: *mut RpoNumber, __b: *mut RpoNumber) = Self::iter_swap::<*mut RpoNumber>);
#[cfg(feature = "v8")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<*mut OpIndex, *mut *mut OpIndex, *mut *mut OpIndex>: iter_swap(__a: *mut OpIndex, __b: *mut OpIndex) = Self::iter_swap::<*mut OpIndex>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    IterSwapMut<
        *mut SnapshotTableSnapshot<T, U>,
        *mut *mut SnapshotTableSnapshot<T, U>,
        *mut *mut SnapshotTableSnapshot<T, U>,
    > for IterOpsClassicAlgPolicy
{
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut SnapshotTableSnapshot<T, U>, __b: *mut SnapshotTableSnapshot<T, U>) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotTableSnapshot<T, U>>(__a, __b)
    }
}

#[cfg(feature = "v8")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<*mut SwitchOpCase, *mut *mut SwitchOpCase, *mut *mut SwitchOpCase>: iter_swap(__a: *mut SwitchOpCase, __b: *mut SwitchOpCase) = Self::iter_swap::<*mut SwitchOpCase>);

#[cfg(feature = "torque_base")]
impl<T: Copy> IterSwapMut<*mut ObjectSlotKind, *mut *mut ObjectSlotKind, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut ObjectSlotKind, __b: *mut ObjectSlotKind) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__a, __b)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy> IterSwapMut<*mut InstructionStatisticsEntry, *mut *mut InstructionStatisticsEntry, *mut T>
    for IterOpsClassicAlgPolicy
{
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut InstructionStatisticsEntry, __b: *mut InstructionStatisticsEntry) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut InstructionStatisticsEntry>(__a, __b)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> IterSwapMut<*mut LiftoffStackSlotsSlot, *mut *mut LiftoffStackSlotsSlot, *mut T>
    for IterOpsClassicAlgPolicy
{
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut LiftoffStackSlotsSlot, __b: *mut LiftoffStackSlotsSlot) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut LiftoffStackSlotsSlot>(__a, __b)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut FuzzTestFuzzerImplInput>, *mut __wrap_iter<*mut FuzzTestFuzzerImplInput>, __wrap_iter<*mut FuzzTestFuzzerImplInput>>: iter_swap(__a: __wrap_iter<*mut FuzzTestFuzzerImplInput>, __b: __wrap_iter<*mut FuzzTestFuzzerImplInput>) = Self::iter_swap_fuzz_test_fuzzer_impl_input);
#[cfg(feature = "redline")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut Variable>, *mut __wrap_iter<*mut Variable>, *mut __wrap_iter<*mut Variable>>: iter_swap(__a: __wrap_iter<*mut Variable>, __b: __wrap_iter<*mut Variable>) = Self::iter_swap_variable);
#[cfg(feature = "redline")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapBuilderSlot<BuilderSlot, *mut Statement, *mut __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>: iter_swap(__a: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>, __b: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>) = Self::iter_swap_pair::<BuilderSlot, *mut Statement>);
rt::forward!(IterOpsClassicAlgPolicy as IterSwapBuilderSlot<span<u8, *const u8>, span<u8, *const u8>, *mut __wrap_iter<*mut PairU8SpanU8>>: iter_swap(__a: __wrap_iter<*mut PairU8SpanU8>, __b: __wrap_iter<*mut PairU8SpanU8>) = Self::iter_swap_pair::<span<u8, *const u8>, span<u8, *const u8>>);
rt::forward!(IterOpsClassicAlgPolicy as IterSwapBuilderSlot<usize, i32, *mut __wrap_iter<*mut pair<usize, i32>>>: iter_swap(__a: __wrap_iter<*mut pair<usize, i32>>, __b: __wrap_iter<*mut pair<usize, i32>>) = Self::iter_swap_pair::<usize, i32>);
#[cfg(feature = "v8")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapBuilderSlot<span<u8, *const u8>, unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>, *mut __wrap_iter<*mut PairU8SpanDomainDispatcher>>: iter_swap(__a: __wrap_iter<*mut PairU8SpanDomainDispatcher>, __b: __wrap_iter<*mut PairU8SpanDomainDispatcher>) = Self::iter_swap_u8);

#[cfg(feature = "v8")]
impl<T: Copy> IterSwapMut<*mut SharedFunctionInfoAndCount, *mut *mut SharedFunctionInfoAndCount, *mut T>
    for IterOpsClassicAlgPolicy
{
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut SharedFunctionInfoAndCount, __b: *mut SharedFunctionInfoAndCount) {
        IterOpsClassicAlgPolicy::iter_swap_ptr_2::<SharedFunctionInfoAndCount>(__a, __b)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> IterSwapMut<*mut BreakLocation, *mut *mut BreakLocation, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut BreakLocation, __b: *mut BreakLocation) {
        IterOpsClassicAlgPolicy::iter_swap_ptr_2::<BreakLocation>(__a, __b)
    }
}

#[cfg(feature = "v8")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<*mut FrameSummary, *mut *mut FrameSummary, *mut *mut FrameSummary>: iter_swap(__a: *mut FrameSummary, __b: *mut FrameSummary) = Self::iter_swap_frame_summary);

pub trait AdvanceTo<_BiDirIter, T, U>: Sized {
    unsafe fn __advance_to(__iter: *mut _BiDirIter, __count: isize, __sentinel: T, p4: U) -> isize;
}

#[cfg(feature = "unittests")]
rt::forward!(IterOpsClassicAlgPolicy as AdvanceTo<__tree_const_iterator<usize, *mut __tree_node<usize, usize>>, *const __tree_const_iterator<usize, *mut __tree_node<usize, usize>>, bidirectional_iterator_tag>: __advance_to(__iter: *mut __tree_const_iterator<usize, *mut __tree_node<usize, usize>>, __count: isize, __sentinel: *const __tree_const_iterator<usize, *mut __tree_node<usize, usize>>, p4: bidirectional_iterator_tag) -> isize = Self::__advance_to_usize);
#[cfg(feature = "redline")]
rt::forward!(IterOpsClassicAlgPolicy as AdvanceTo<__wrap_iter<*mut u32>, __wrap_iter<*mut u32>, random_access_iterator_tag>: __advance_to(__iter: *mut __wrap_iter<*mut u32>, __count: isize, __sentinel: __wrap_iter<*mut u32>, p4: random_access_iterator_tag) -> isize = Self::__advance_to_u32);
#[cfg(feature = "v8")]
rt::forward!(*const u16 as LexicographicalCompare: lexicographical_compare(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __comp: LessVoid) -> bool = algorithm::lexicographical_compare);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<*mut i8> as LexicographicalCompare: lexicographical_compare(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __comp: LessVoid) -> bool = crate::test_::unittests::copies::lib::algorithm::lexicographical_compare);

pub trait LexicographicalCompare: Sized {
    unsafe fn lexicographical_compare(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __comp: LessVoid,
    ) -> bool;
}

#[inline]
pub unsafe fn lexicographical_compare<_InputIterator1: Copy>(
    __first1: _InputIterator1,
    __last1: _InputIterator1,
    __first2: _InputIterator1,
    __last2: _InputIterator1,
) -> bool
where
    _InputIterator1: LexicographicalCompare,
{
    <_InputIterator1 as LexicographicalCompare>::lexicographical_compare(
        __first1,
        __last1,
        __first2,
        __last2,
        rt::zeroed!(LessVoid),
    )
}

#[inline]
pub unsafe fn __lower_bound_bisecting_2<T: Copy, _Type: Copy, _Comp: Copy>(
    mut __first: *mut T,
    __value: *const _Type,
    mut __len: isize,
    __comp: *mut _Comp,
    __proj: *mut __identity,
) -> *mut T
where
    _Comp: InvokeVoid<T, _Type, *mut _Comp, *mut T, *const _Type>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<*mut T>(&raw mut m, l2);
        if <_Comp as InvokeVoid<T, _Type, *mut _Comp, *mut T, *const _Type>>::__invoke(
            *__comp,
            *__invoke_identity::<*mut T>(*__proj, m),
            *__value,
        ) {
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
pub unsafe fn __lower_bound_bisecting_wrap_iter<T: Copy, _Type: Copy, _Comp: Copy, U: Copy>(
    mut __first: __wrap_iter<T>,
    __value: *const _Type,
    mut __len: isize,
    __comp: *mut _Comp,
    __proj: *mut __identity,
) -> __wrap_iter<T>
where
    __wrap_iter<T>: AddAssign<0> + Inc_2,
    *mut _Comp: InvokeMutateClosureMut<T, *const _Type, T, *const _Type, U>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<__wrap_iter<T>>(&raw mut m, l2);
        if <*mut _Comp as InvokeMutateClosureMut<T, *const _Type, T, *const _Type, U>>::__invoke(
            __comp,
            __invoke_identity::<T>(*__proj, m.deref()),
            __value,
        ) {
            __first = *<__wrap_iter<T> as Inc_2>::inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_wrap_iter_void<_Type: Copy>(
    mut __first: __wrap_iter<*const _Type>,
    __value: *const _Type,
    mut __len: isize,
    __comp: *mut LessVoid,
    __proj: *mut __identity,
) -> __wrap_iter<*const _Type>
where
    LessVoid: InvokeVoidI32<_Type, *const _Type, *const _Type>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<__wrap_iter<*const _Type>>(&raw mut m, l2);
        if <LessVoid as InvokeVoidI32<_Type, *const _Type, *const _Type>>::__invoke(
            *__comp,
            *__invoke_identity::<*const _Type>(*__proj, m.deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*const _Type>::inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_wrap_iter_3<_Type: Copy, _Comp: Copy>(
    mut __first: __wrap_iter<*const _Type>,
    __value: *const _Type,
    mut __len: isize,
    __comp: *mut _Comp,
    __proj: *mut __identity,
) -> __wrap_iter<*const _Type>
where
    _Comp: InvokeFn<*const _Type, *const _Type, bool, *mut _Comp, *const _Type, *const _Type>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<__wrap_iter<*const _Type>>(&raw mut m, l2);
        if <_Comp as InvokeFn<*const _Type, *const _Type, bool, *mut _Comp, *const _Type, *const _Type>>::__invoke(
            *__comp,
            __invoke_identity::<*const _Type>(*__proj, m.deref()),
            __value,
        ) {
            __first = *__wrap_iter::<*const _Type>::inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_u32(
    mut __first: __wrap_iter<*const pair<u32, u32>>,
    __value: *const pair<u32, i32>,
    mut __len: isize,
    __comp: impl Fn(pair<u32, u32>, pair<u32, u32>) -> bool + Copy,
    __proj: *mut __identity,
) -> __wrap_iter<*const pair<u32, u32>> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<__wrap_iter<*const pair<u32, u32>>>(&raw mut m, l2);
        if __invoke_closure_u32(__comp, *__invoke_identity::<*const pair<u32, u32>>(*__proj, m.deref()), *__value) {
            __first = *__wrap_iter::<*const pair<u32, u32>>::inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting<_Type: Copy>(
    mut __first: __wrap_iter<*mut _Type>,
    __value: *const _Type,
    mut __len: isize,
    __comp: *mut LessVoid,
    __proj: *mut __identity,
) -> __wrap_iter<*mut _Type>
where
    LessVoid: InvokeVoidI32<_Type, *mut _Type, *const _Type>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut _Type>>(&raw mut m, l2);
        if <LessVoid as InvokeVoidI32<_Type, *mut _Type, *const _Type>>::__invoke(
            *__comp,
            *__invoke_identity::<*mut _Type>(*__proj, m.deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*mut _Type>::inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_wrap_iter_2<_Type: Copy, _Comp: Copy>(
    mut __first: __wrap_iter<*mut _Type>,
    __value: *const _Type,
    mut __len: isize,
    __comp: *mut _Comp,
    __proj: *mut __identity,
) -> __wrap_iter<*mut _Type>
where
    _Comp: CallWithContext<_Type, _Type, bool>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut _Type>>(&raw mut m, l2);
        if __invoke_ref_4::<_Comp, _Type, _Type, bool>(
            __comp,
            *__invoke_identity::<*mut _Type>(*__proj, m.deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*mut _Type>::inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __lower_bound_bisecting_i32<T: Copy>(
    mut __first: *mut pair<i32, *mut Node>,
    __value: *const pair<i32, *mut Node>,
    mut __len: isize,
    __comp: *mut FlushNodesToBlockClosure<T>,
    __proj: *mut __identity,
) -> *mut pair<i32, *mut Node> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<*mut pair<i32, *mut Node>>(&raw mut m, l2);
        if __invoke_13::<
            FlushNodesToBlockClosure<T>,
            pair<i32, *mut Node>,
            pair<i32, *mut Node>,
            bool,
            pair<i32, *mut Node>,
            pair<i32, *mut Node>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >(__comp, *__invoke_identity::<*mut pair<i32, *mut Node>>(*__proj, m), *__value)
        {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __lower_bound_bisecting_use_position(
    mut __first: *mut *mut UsePosition,
    __value: *const LifetimePosition,
    mut __len: isize,
    __comp: impl Fn(*const UsePosition, LifetimePosition) -> bool + Copy,
    __proj: *mut __identity,
) -> *mut *mut UsePosition {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<*mut *mut UsePosition>(&raw mut m, l2);
        if __invoke_closure_use_position(__comp, *__invoke_identity::<*mut *mut UsePosition>(*__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __lower_bound_bisecting_tree<T: Copy>(
    mut __first: *mut *mut Tree,
    __value: *const *mut Tree,
    mut __len: isize,
    __comp: *mut StableSortClosure<T>,
    __proj: *mut __identity,
) -> *mut *mut Tree
where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<*mut *mut Tree>(&raw mut m, l2);
        if __invoke_tree::<T>(__comp, __invoke_identity::<*mut *mut Tree>(*__proj, m), __value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

pub trait Inc_2: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

pub trait InvokeMutateClosureMut<T, U, _Args1, _Args2, V>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> bool;
}

pub trait InvokeVoidI32<T, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: LessVoid, __args_2: T, __args_3: T) -> bool;
}

#[cfg(feature = "v8")]
rt::forward!(LookupReturnIterator as LowerBoundBisecting<i32, LessVoid, ()>: __lower_bound_bisecting(__first: Self, __value: *const i32, __len: isize, __comp: *mut LessVoid, __proj: *mut __identity) -> Self = __lower_bound_bisecting_lookup_return_iterator);
#[cfg(feature = "v8")]
rt::forward!(*const i32 as LowerBoundBisecting<i32, LessVoid, ()>: __lower_bound_bisecting(__first: Self, __value: Self, __len: isize, __comp: *mut LessVoid, __proj: *mut __identity) -> Self = algorithm::__lower_bound_bisecting_i32);
#[cfg(feature = "v8")]
rt::forward!(*const TrappingInstructionData as LowerBoundBisecting<TrappingInstructionData, Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>, ()>: __lower_bound_bisecting(__first: Self, __value: Self, __len: isize, __comp: *mut Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>, __proj: *mut __identity) -> Self = __lower_bound_bisecting_trapping_instruction_data);

impl<_Type: Copy, _Comp: Copy, T: Copy> LowerBoundBisecting<_Type, _Comp, ()> for *mut T
where
    _Comp: InvokeVoid<T, _Type, *mut _Comp, Self, *const _Type>,
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: *const _Type,
        __len: isize,
        __comp: *mut _Comp,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound_bisecting_2::<T, _Type, _Comp>(__first, __value, __len, __comp, __proj)
    }
}

impl<_Type: Copy, _Comp: Copy, T: Copy, U: Copy> LowerBoundBisecting<_Type, _Comp, U> for __wrap_iter<T>
where
    Self: AddAssign<0> + Inc_2,
    *mut _Comp: InvokeMutateClosureMut<T, *const _Type, T, *const _Type, U>,
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: *const _Type,
        __len: isize,
        __comp: *mut _Comp,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound_bisecting_wrap_iter::<T, _Type, _Comp, U>(__first, __value, __len, __comp, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const LoopInfo as LowerBoundBisectingLoopInfo<UpperBoundCallClosure>: __lower_bound_bisecting(__first: Self, __value: *const i32, __len: isize, __comp: *mut UpperBoundCallClosure, __proj: *mut rt::MemberFn) -> Self = __lower_bound_bisecting_loop_info_call_closure);
#[cfg(feature = "v8")]
rt::forward!(*const LoopInfo as LowerBoundBisectingLoopInfo<RangesLess>: __lower_bound_bisecting(__first: Self, __value: *const i32, __len: isize, __comp: *mut RangesLess, __proj: *mut rt::MemberFn) -> Self = __lower_bound_bisecting_loop_info_less);

pub trait LowerBoundBisecting<_Type, _Comp, T>: Sized {
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: *const _Type,
        __len: isize,
        __comp: *mut _Comp,
        __proj: *mut __identity,
    ) -> Self;
}

#[cfg(feature = "v8")]
pub trait LowerBoundBisectingLoopInfo<_Comp>: Sized {
    unsafe fn __lower_bound_bisecting(
        __first: *const LoopInfo,
        __value: *const i32,
        __len: isize,
        __comp: *mut _Comp,
        __proj: *mut rt::MemberFn,
    ) -> *const LoopInfo;
}

#[inline]
pub unsafe fn __lower_bound<_ForwardIterator: Copy, _Type: Copy, _Comp: Copy, T: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: *const _Type,
    __comp: *mut _Comp,
    __proj: *mut __identity,
) -> _ForwardIterator
where
    _ForwardIterator: Distance + LowerBoundBisecting<_Type, _Comp, T>,
{
    let dist = IterOpsClassicAlgPolicy::distance::<_ForwardIterator>(__first, __last);
    <_ForwardIterator as LowerBoundBisecting<_Type, _Comp, T>>::__lower_bound_bisecting(
        __first, __value, dist, __comp, __proj,
    )
}

#[inline]
pub unsafe fn __lower_bound_ptr___wrap_iter_void<_Type: Copy>(
    __first: __wrap_iter<*const _Type>,
    __last: __wrap_iter<*const _Type>,
    __value: *const _Type,
    __comp: *mut LessVoid,
    __proj: *mut __identity,
) -> __wrap_iter<*const _Type>
where
    LessVoid: InvokeVoidI32<_Type, *const _Type, *const _Type>,
{
    let dist = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*const _Type>>(__first, __last);
    __lower_bound_bisecting_wrap_iter_void::<_Type>(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_ptr___wrap_iter_2<_Type: Copy, _Comp: Copy>(
    __first: __wrap_iter<*const _Type>,
    __last: __wrap_iter<*const _Type>,
    __value: *const _Type,
    __comp: *mut _Comp,
    __proj: *mut __identity,
) -> __wrap_iter<*const _Type>
where
    _Comp: InvokeFn<*const _Type, *const _Type, bool, *mut _Comp, *const _Type, *const _Type>,
{
    let dist = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*const _Type>>(__first, __last);
    __lower_bound_bisecting_wrap_iter_3::<_Type, _Comp>(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_u32(
    __first: __wrap_iter<*const pair<u32, u32>>,
    __last: __wrap_iter<*const pair<u32, u32>>,
    __value: *const pair<u32, i32>,
    __comp: impl Fn(pair<u32, u32>, pair<u32, u32>) -> bool + Copy,
    __proj: *mut __identity,
) -> __wrap_iter<*const pair<u32, u32>> {
    let dist = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*const pair<u32, u32>>>(__first, __last);
    __lower_bound_bisecting_u32(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_ptr___wrap_iter_void_2<_Type: Copy>(
    __first: __wrap_iter<*mut _Type>,
    __last: __wrap_iter<*mut _Type>,
    __value: *const _Type,
    __comp: *mut LessVoid,
    __proj: *mut __identity,
) -> __wrap_iter<*mut _Type>
where
    LessVoid: InvokeVoidI32<_Type, *mut _Type, *const _Type>,
{
    let dist = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut _Type>>(__first, __last);
    __lower_bound_bisecting::<_Type>(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_ptr___wrap_iter<_Type: Copy, _Comp: Copy>(
    __first: __wrap_iter<*mut _Type>,
    __last: __wrap_iter<*mut _Type>,
    __value: *const _Type,
    __comp: *mut _Comp,
    __proj: *mut __identity,
) -> __wrap_iter<*mut _Type>
where
    _Comp: CallWithContext<_Type, _Type, bool>,
{
    let dist = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut _Type>>(__first, __last);
    __lower_bound_bisecting_wrap_iter_2::<_Type, _Comp>(__first, __value, dist, __comp, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __lower_bound_i32<T: Copy>(
    __first: *mut pair<i32, *mut Node>,
    __last: *mut pair<i32, *mut Node>,
    __value: *const pair<i32, *mut Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
    __proj: *mut __identity,
) -> *mut pair<i32, *mut Node> {
    let dist = IterOpsClassicAlgPolicy::distance::<*mut pair<i32, *mut Node>>(__first, __last);
    __lower_bound_bisecting_i32::<T>(__first, __value, dist, __comp, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __lower_bound_use_position(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __value: *const LifetimePosition,
    __comp: impl Fn(*const UsePosition, LifetimePosition) -> bool + Copy,
    __proj: *mut __identity,
) -> *mut *mut UsePosition {
    let dist = IterOpsClassicAlgPolicy::distance::<*mut *mut UsePosition>(__first, __last);
    __lower_bound_bisecting_use_position(__first, __value, dist, __comp, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __lower_bound_tree<T: Copy>(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __value: *const *mut Tree,
    __comp: *mut StableSortClosure<T>,
    __proj: *mut __identity,
) -> *mut *mut Tree
where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    let dist = IterOpsClassicAlgPolicy::distance::<*mut *mut Tree>(__first, __last);
    __lower_bound_bisecting_tree::<T>(__first, __value, dist, __comp, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __lower_bound_loop_info<_Comp: Copy>(
    __first: *const LoopInfo,
    __last: *const LoopInfo,
    __value: *const i32,
    __comp: *mut _Comp,
    __proj: *mut rt::MemberFn,
) -> *const LoopInfo
where
    *const LoopInfo: LowerBoundBisectingLoopInfo<_Comp>,
{
    let dist = IterOpsRangeAlgPolicy::DISTANCE.call_loop_info(__first, __last);
    <*const LoopInfo as LowerBoundBisectingLoopInfo<_Comp>>::__lower_bound_bisecting(
        __first, __value, dist, __comp, __proj,
    )
}

#[cfg(feature = "v8")]
rt::forward!(LookupReturnIterator as LowerBoundMut<i32, LessVoid>: __lower_bound(__first: Self, __last: Self, __value: *const i32, __comp: *mut LessVoid, __proj: *mut __identity) -> Self = __lower_bound::<LookupReturnIterator, i32, LessVoid, ()>);
#[cfg(feature = "v8")]
rt::forward!(*const i32 as LowerBoundMut<i32, LessVoid>: __lower_bound(__first: Self, __last: Self, __value: Self, __comp: *mut LessVoid, __proj: *mut __identity) -> Self = __lower_bound::<*const i32, i32, LessVoid, ()>);
#[cfg(feature = "v8")]
rt::forward!(*const TrappingInstructionData as LowerBoundMut<TrappingInstructionData, Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>>: __lower_bound(__first: Self, __last: Self, __value: Self, __comp: *mut Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>, __proj: *mut __identity) -> Self = __lower_bound::<*const TrappingInstructionData, TrappingInstructionData, Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>, ()>);

impl<T: Copy, U: Copy> LowerBoundMut<T, LessVoid> for *mut U
where
    LessVoid: InvokeVoid<U, T, *mut LessVoid, Self, *const T>,
{
    #[inline(always)]
    unsafe fn __lower_bound(
        __first: Self,
        __last: Self,
        __value: *const T,
        __comp: *mut LessVoid,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound::<*mut U, T, LessVoid, ()>(__first, __last, __value, __comp, __proj)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<*const StateTransition> as LowerBoundMut<vector<i16, allocator<i16>>, NextStateClosure>: __lower_bound(__first: Self, __last: Self, __value: *const vector<i16, allocator<i16>>, __comp: *mut NextStateClosure, __proj: *mut __identity) -> Self = __lower_bound::<__wrap_iter<*const StateTransition>, vector<i16, allocator<i16>>, NextStateClosure, StateTransition>);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut pair<BuilderSlot, *mut Statement>> as LowerBoundMut<pair<BuilderSlot, *mut Statement>, ExploreMutatorMutateClosure>: __lower_bound(__first: Self, __last: Self, __value: *const pair<BuilderSlot, *mut Statement>, __comp: *mut ExploreMutatorMutateClosure, __proj: *mut __identity) -> Self = __lower_bound::<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>, pair<BuilderSlot, *mut Statement>, ExploreMutatorMutateClosure, ()>);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut pair<BuilderSlot, *mut Statement>> as LowerBoundMut<pair<BuilderSlot, *mut Statement>, ProbingMutatorMutateClosure_2>: __lower_bound(__first: Self, __last: Self, __value: *const pair<BuilderSlot, *mut Statement>, __comp: *mut ProbingMutatorMutateClosure_2, __proj: *mut __identity) -> Self = __lower_bound::<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>, pair<BuilderSlot, *mut Statement>, ProbingMutatorMutateClosure_2, ()>);

#[cfg(feature = "v8")]
impl<T: Copy> LowerBoundMut<pair<span<u8, *const u8>, T>, FirstLessThan<T>>
    for __wrap_iter<*mut pair<span<u8, *const u8>, T>>
{
    #[inline(always)]
    unsafe fn __lower_bound(
        __first: Self,
        __last: Self,
        __value: *const pair<span<u8, *const u8>, T>,
        __comp: *mut FirstLessThan<T>,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound::<
            __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
            pair<span<u8, *const u8>, T>,
            FirstLessThan<T>,
            (),
        >(__first, __last, __value, __comp, __proj)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> LowerBoundMut<*mut T, LiveRangeOrdering> for *mut *mut T
where
    LiveRangeOrdering: InvokeVoid<*mut T, *mut T, *mut LiveRangeOrdering, Self, *const *mut T>,
{
    #[inline(always)]
    unsafe fn __lower_bound(
        __first: Self,
        __last: Self,
        __value: *const *mut T,
        __comp: *mut LiveRangeOrdering,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound::<*mut *mut T, *mut T, LiveRangeOrdering, ()>(__first, __last, __value, __comp, __proj)
    }
}

impl<_Type: Copy> LowerBoundMut<_Type, LessVoid> for __wrap_iter<*const _Type>
where
    LessVoid: InvokeVoidI32<_Type, *const _Type, *const _Type>,
{
    #[inline(always)]
    unsafe fn __lower_bound(
        __first: Self,
        __last: Self,
        __value: *const _Type,
        __comp: *mut LessVoid,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound_ptr___wrap_iter_void::<_Type>(__first, __last, __value, __comp, __proj)
    }
}

rt::forward!(__wrap_iter<*const pair<i32, i32>> as LowerBoundMut<pair<i32, i32>, Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>>: __lower_bound(__first: Self, __last: Self, __value: *const pair<i32, i32>, __comp: *mut Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>, __proj: *mut __identity) -> Self = __lower_bound_ptr___wrap_iter_2::<pair<i32, i32>, Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const DebugSideTableEntry> as LowerBoundMut<DebugSideTableEntry, EntryPositionLess>: __lower_bound(__first: Self, __last: Self, __value: *const DebugSideTableEntry, __comp: *mut EntryPositionLess, __proj: *mut __identity) -> Self = __lower_bound_ptr___wrap_iter_2::<DebugSideTableEntry, EntryPositionLess>);

impl<_Type: Copy> LowerBoundMut<_Type, LessVoid> for __wrap_iter<*mut _Type>
where
    LessVoid: InvokeVoidI32<_Type, *mut _Type, *const _Type>,
{
    #[inline(always)]
    unsafe fn __lower_bound(
        __first: Self,
        __last: Self,
        __value: *const _Type,
        __comp: *mut LessVoid,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound_ptr___wrap_iter_void_2::<_Type>(__first, __last, __value, __comp, __proj)
    }
}

#[cfg(feature = "testing")]
rt::forward!(__wrap_iter<*mut *mut TestInfo> as LowerBoundMut<*mut TestInfo, TestSuiteRunClosure>: __lower_bound(__first: Self, __last: Self, __value: *const *mut TestInfo, __comp: *mut TestSuiteRunClosure, __proj: *mut __identity) -> Self = crate::test_::common::copies::lib::algorithm::__lower_bound);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut u32> as LowerBoundMut<u32, OnAddedClosure>: __lower_bound(__first: Self, __last: Self, __value: *const u32, __comp: *mut OnAddedClosure, __proj: *mut __identity) -> Self = __lower_bound_ptr___wrap_iter::<u32, OnAddedClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut CaseInfo> as LowerBoundMut<CaseInfo, CasesSortedByValueClosure>: __lower_bound(__first: Self, __last: Self, __value: *const CaseInfo, __comp: *mut CasesSortedByValueClosure, __proj: *mut __identity) -> Self = __lower_bound_ptr___wrap_iter::<CaseInfo, CasesSortedByValueClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut WasmExport> as LowerBoundMut<WasmExport, DecodeExportSectionClosure>: __lower_bound(__first: Self, __last: Self, __value: *const WasmExport, __comp: *mut DecodeExportSectionClosure, __proj: *mut __identity) -> Self = __lower_bound_ptr___wrap_iter::<WasmExport, DecodeExportSectionClosure>);

#[cfg(feature = "v8")]
impl<T: Copy> LowerBoundMut<pair<i32, *mut Node>, FlushNodesToBlockClosure<T>> for *mut pair<i32, *mut Node> {
    #[inline(always)]
    unsafe fn __lower_bound(
        __first: Self,
        __last: Self,
        __value: *const pair<i32, *mut Node>,
        __comp: *mut FlushNodesToBlockClosure<T>,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound_i32::<T>(__first, __last, __value, __comp, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut SwitchOpCase as LowerBoundMut<SwitchOpCase, ReduceInputGraphBranchClosure>: __lower_bound(__first: Self, __last: Self, __value: *const SwitchOpCase, __comp: *mut ReduceInputGraphBranchClosure, __proj: *mut __identity) -> Self = __lower_bound_switch_op_case);

#[cfg(feature = "v8")]
impl<T: Copy> LowerBoundMut<*mut Tree, StableSortClosure<T>> for *mut *mut Tree
where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    #[inline(always)]
    unsafe fn __lower_bound(
        __first: Self,
        __last: Self,
        __value: *const *mut Tree,
        __comp: *mut StableSortClosure<T>,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound_tree::<T>(__first, __last, __value, __comp, __proj)
    }
}

pub trait LowerBoundMut<_Type, _Comp>: Sized {
    unsafe fn __lower_bound(
        __first: Self,
        __last: Self,
        __value: *const _Type,
        __comp: *mut _Comp,
        __proj: *mut __identity,
    ) -> Self;
}

#[inline]
pub unsafe fn lower_bound_with_comp<_ForwardIterator: Copy, _Tp: Copy, _Compare: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: *const _Tp,
    mut __comp: _Compare,
) -> _ForwardIterator
where
    _ForwardIterator: LowerBoundMut<_Tp, _Compare>,
{
    let mut proj: __identity = rt::zeroed!(__identity);
    <_ForwardIterator as LowerBoundMut<_Tp, _Compare>>::__lower_bound(
        __first,
        __last,
        __value,
        &raw mut __comp,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn lower_bound_with_comp_ref<_ForwardIterator: Copy, _Tp: Copy, T: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: *const _Tp,
    __comp: *mut T,
) -> _ForwardIterator
where
    _ForwardIterator: LowerBoundMut<_Tp, T>,
{
    let mut proj: __identity = rt::zeroed!(__identity);
    <_ForwardIterator as LowerBoundMut<_Tp, T>>::__lower_bound(__first, __last, __value, __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_with_comp_u32(
    __first: __wrap_iter<*const pair<u32, u32>>,
    __last: __wrap_iter<*const pair<u32, u32>>,
    __value: *const pair<u32, i32>,
    __comp: impl Fn(pair<u32, u32>, pair<u32, u32>) -> bool + Copy,
) -> __wrap_iter<*const pair<u32, u32>> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_u32(__first, __last, __value, __comp, &raw mut proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn lower_bound_with_comp_use_position(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __value: *const LifetimePosition,
    __comp: impl Fn(*const UsePosition, LifetimePosition) -> bool + Copy,
) -> *mut *mut UsePosition {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_use_position(__first, __last, __value, __comp, &raw mut proj)
}

impl<T: Copy> LowerBound<i32, LessVoid> for T
where
    Self: LowerBoundMut<i32, LessVoid>,
{
    #[inline(always)]
    unsafe fn lower_bound(__first: Self, __last: Self, __value: *const i32, __comp: LessVoid) -> Self {
        lower_bound_with_comp::<T, i32, LessVoid>(__first, __last, __value, __comp)
    }
}

impl<T: Copy> LowerBound<*const T, LessVoid> for *mut *mut T {
    #[inline(always)]
    unsafe fn lower_bound(__first: Self, __last: Self, __value: *const *const T, __comp: LessVoid) -> Self {
        lower_bound_with_comp::<*mut *mut T, *const T, LessVoid>(__first, __last, __value, __comp)
    }
}

impl<T: Copy, U: Copy, V: Copy> LowerBound<*mut T, U> for V
where
    Self: LowerBoundMut<*mut T, U>,
{
    #[inline(always)]
    unsafe fn lower_bound(__first: Self, __last: Self, __value: *const *mut T, __comp: U) -> Self {
        lower_bound_with_comp::<V, *mut T, U>(__first, __last, __value, __comp)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<*const StateTransition> as LowerBound<vector<i16, allocator<i16>>, NextStateClosure>: lower_bound(__first: Self, __last: Self, __value: *const vector<i16, allocator<i16>>, __comp: NextStateClosure) -> Self = lower_bound_with_comp::<__wrap_iter<*const StateTransition>, vector<i16, allocator<i16>>, NextStateClosure>);

impl<T: Copy, U: Copy, V: Copy, W: Copy> LowerBound<pair<T, U>, V> for W
where
    Self: LowerBoundMut<pair<T, U>, V>,
{
    #[inline(always)]
    unsafe fn lower_bound(__first: Self, __last: Self, __value: *const pair<T, U>, __comp: V) -> Self {
        lower_bound_with_comp::<W, pair<T, U>, V>(__first, __last, __value, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const SourcePositionTuple> as LowerBound<SourcePositionTuple, LessVoid>: lower_bound(__first: Self, __last: Self, __value: *const SourcePositionTuple, __comp: LessVoid) -> Self = lower_bound_with_comp::<__wrap_iter<*const SourcePositionTuple>, SourcePositionTuple, LessVoid>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const DebugSideTableEntry> as LowerBound<DebugSideTableEntry, EntryPositionLess>: lower_bound(__first: Self, __last: Self, __value: *const DebugSideTableEntry, __comp: EntryPositionLess) -> Self = lower_bound_with_comp::<__wrap_iter<*const DebugSideTableEntry>, DebugSideTableEntry, EntryPositionLess>);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut u32> as LowerBound<u32, OnAddedClosure>: lower_bound(__first: Self, __last: Self, __value: *const u32, __comp: OnAddedClosure) -> Self = lower_bound_with_comp::<__wrap_iter<*mut u32>, u32, OnAddedClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut CaseInfo> as LowerBound<CaseInfo, CasesSortedByValueClosure>: lower_bound(__first: Self, __last: Self, __value: *const CaseInfo, __comp: CasesSortedByValueClosure) -> Self = lower_bound_with_comp::<__wrap_iter<*mut CaseInfo>, CaseInfo, CasesSortedByValueClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut WasmExport> as LowerBound<WasmExport, DecodeExportSectionClosure>: lower_bound(__first: Self, __last: Self, __value: *const WasmExport, __comp: DecodeExportSectionClosure) -> Self = lower_bound_with_comp::<__wrap_iter<*mut WasmExport>, WasmExport, DecodeExportSectionClosure>);
#[cfg(feature = "v8")]
rt::forward!(*mut UseInterval as LowerBound<UseInterval, LessVoid>: lower_bound(__first: Self, __last: Self, __value: *const UseInterval, __comp: LessVoid) -> Self = lower_bound_with_comp::<*mut UseInterval, UseInterval, LessVoid>);
#[cfg(feature = "v8")]
rt::forward!(*mut SwitchOpCase as LowerBound<SwitchOpCase, ReduceInputGraphBranchClosure>: lower_bound(__first: Self, __last: Self, __value: *const SwitchOpCase, __comp: ReduceInputGraphBranchClosure) -> Self = lower_bound_with_comp::<*mut SwitchOpCase, SwitchOpCase, ReduceInputGraphBranchClosure>);
#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<*mut *const ExternMacro> as LowerBound<*const ExternMacro, NameOverloadsClosure>: lower_bound(__first: Self, __last: Self, __value: *const *const ExternMacro, __comp: NameOverloadsClosure) -> Self = crate::src::torque::copies::lib::algorithm::lower_bound);

#[inline]
pub unsafe fn lower_bound<_ForwardIterator: Copy, _Tp: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: *const _Tp,
) -> _ForwardIterator
where
    _ForwardIterator: LowerBoundMut<_Tp, LessVoid>,
{
    lower_bound_with_comp::<_ForwardIterator, _Tp, LessVoid>(__first, __last, __value, rt::zeroed!(LessVoid))
}

#[inline]
pub unsafe fn __make_heap<T: Copy, U: Copy>(__first: *mut T, __last: *mut T, __comp: *mut U)
where
    *mut T: SiftDown<U>,
{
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
            <*mut T as SiftDown<U>>::__sift_down(__first, comp_ref, sift_down_n, start);
            start -= 1;
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __make_heap_wasm_code(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_wasm_code(__first, __comp_ref, sift_down_n, start);
            start -= 1;
        }
    }
}

#[inline]
pub unsafe fn __make_heap_ptr<T: Copy, U: Copy>(__first: *mut T, __last: *mut T, __comp: *mut U)
where
    *mut T: SiftDownF64<U> + SiftUpPtr<U>,
{
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            <*mut T as SiftDownF64<U>>::__sift_down(__first, comp_ref, sift_down_n, start);
            start -= 1;
        }
        <*mut T as SiftUpPtr<U>>::__sift_up(__first, __last, __comp, n);
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __make_heap_unaligned_slot<T: Copy, U: Copy>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: *mut U,
) where
    UnalignedSlot<T>: Sub + SiftDownF64UnalignedSlot<U> + SiftUp<U>,
{
    let comp_ref = __comp;
    let n = <UnalignedSlot<T> as Sub>::sub(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            <UnalignedSlot<T> as SiftDownF64UnalignedSlot<U>>::__sift_down(__first, comp_ref, sift_down_n, start);
            start -= 1;
        }
        <UnalignedSlot<T> as SiftUp<U>>::__sift_up(__first, __last, __comp, n);
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __make_heap_atomic_slot<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) where
    Dictionary<T, U>: DetailsAt,
{
    let comp_ref = __comp;
    let n = slots_atomic::sub(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_atomic_slot_assume_both_children::<T, U>(__first, comp_ref, sift_down_n, start);
            start -= 1;
        }
        __sift_up_atomic_slot::<T, U>(__first, __last, __comp, n);
    }
}

pub trait SiftUpPtr<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut T, __len: isize);
}

pub trait SiftUp<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut T, __len: i32);
}

pub trait SiftDown<T>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: *mut T, __len: isize, __start: isize);
}

pub trait SiftDownF64<T>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: *mut T, __len: isize, __start: isize);
}

pub trait SiftDownF64UnalignedSlot<T>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: *mut T, __len: i32, __start: i32);
}

#[cfg(feature = "v8")]
rt::forward!(*const f64 as Max: max(__a: Self, __b: Self, __comp: LessVoid) -> Self = max_f64);
#[cfg(feature = "v8")]
rt::forward!(*const i32 as Max: max(__a: Self, __b: Self, __comp: LessVoid) -> Self = max_i32);
#[cfg(feature = "v8")]
rt::forward!(*const usize as Max: max(__a: Self, __b: Self, __comp: LessVoid) -> Self = max_usize);
#[cfg(feature = "v8")]
rt::forward!(*const TimeDelta as Max: max(__a: Self, __b: Self, __comp: LessVoid) -> Self = max_time_delta);
#[cfg(feature = "v8")]
rt::forward!(*const ElementsKind as Max: max(__a: Self, __b: Self, __comp: LessVoid) -> Self = max_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(*const FlagValue<i32> as Max: max(__a: Self, __b: Self, __comp: LessVoid) -> Self = max_i32_flag_value);
#[cfg(feature = "v8")]
rt::forward!(*const LifetimePosition as Max: max(__a: Self, __b: Self, __comp: LessVoid) -> Self = max_lifetime_position);
#[cfg(feature = "v8")]
rt::forward!(*const SlotUseKind as Max: max(__a: Self, __b: Self, __comp: LessVoid) -> Self = max_slot_use_kind);

pub trait Max: Sized {
    unsafe fn max(__a: Self, __b: Self, __comp: LessVoid) -> Self;
}

#[inline]
pub unsafe fn max<_Tp: Copy>(__a: *const _Tp, __b: *const _Tp) -> *const _Tp
where
    *const _Tp: Max,
{
    <*const _Tp as Max>::max(__a, __b, rt::zeroed!(LessVoid))
}

#[cfg(feature = "v8")]
pub trait CallWithL: Sized {
    unsafe fn call(this: *const Self, l: *mut ScheduleGraphNode, r: *mut ScheduleGraphNode) -> bool;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __max_element<const N: u8, const M: u8>(
    mut __first: *mut *mut ScheduleGraphNode,
    __last: *mut *mut ScheduleGraphNode,
    __comp: *mut InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>,
) -> *mut *mut ScheduleGraphNode
where
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>: CallWithL,
{
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if <InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M> as CallWithL>::call(
                __comp, *__first, *i,
            ) {
                __first = i;
            }
        }
    }
    __first
}

#[cfg(feature = "redline")]
rt::forward!(MapConstIteratorUsizeString as MaxElementScheduleGraphNode<PrintAuditClosure, *mut PrintAuditClosure>: __max_element(__first: Self, __last: Self, __comp: *mut PrintAuditClosure) -> Self = crate::experimental::redline::copies::lib::algorithm::__max_element);

#[cfg(feature = "v8")]
impl<const N: u8, const M: u8>
    MaxElementScheduleGraphNode<
        InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>,
        *mut InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>,
    > for *mut *mut ScheduleGraphNode
where
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>: CallWithL,
{
    #[inline(always)]
    unsafe fn __max_element(
        __first: Self,
        __last: Self,
        __comp: *mut InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>,
    ) -> Self {
        __max_element::<N, M>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const u8 as MaxElement: __max_element(__first: Self, __last: Self, __comp: LessVoid) -> Self = __max_element_str);
#[cfg(feature = "v8")]
rt::forward!(*const StoreObservability as MaxElement: __max_element(__first: Self, __last: Self, __comp: LessVoid) -> Self = __max_element_store_observability);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const CanonicalTypeIndex> as MaxElement: __max_element(__first: Self, __last: Self, __comp: LessVoid) -> Self = __max_element_canonical_type_index);
#[cfg(feature = "benchmarks")]
rt::forward!(__wrap_iter<*mut f64> as MaxElement: __max_element(__first: Self, __last: Self, __comp: LessVoid) -> Self = crate::test_::benchmarks::cpp::copies::lib::algorithm::__max_element);

pub trait MaxElementScheduleGraphNode<T, _Compare>: Sized {
    unsafe fn __max_element(__first: Self, __last: Self, __comp: _Compare) -> Self;
}

pub trait MaxElement: Sized {
    unsafe fn __max_element(__first: Self, __last: Self, __comp: LessVoid) -> Self;
}

#[inline]
pub unsafe fn max_element_with_comp_void<_ForwardIterator: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __comp: LessVoid,
) -> _ForwardIterator
where
    _ForwardIterator: MaxElement,
{
    <_ForwardIterator as MaxElement>::__max_element(__first, __last, __comp)
}

#[inline]
pub unsafe fn max_element_with_comp<_ForwardIterator: Copy, _Compare: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    mut __comp: _Compare,
) -> _ForwardIterator
where
    _ForwardIterator: MaxElementScheduleGraphNode<_Compare, *mut _Compare>,
{
    <_ForwardIterator as MaxElementScheduleGraphNode<_Compare, *mut _Compare>>::__max_element(
        __first,
        __last,
        &raw mut __comp,
    )
}

#[inline]
pub unsafe fn max_element<_ForwardIterator: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
) -> _ForwardIterator
where
    _ForwardIterator: MaxElement,
{
    max_element_with_comp_void::<_ForwardIterator>(__first, __last, rt::zeroed!(LessVoid))
}

#[cfg(feature = "unittests")]
rt::forward!(*const Time as Min: min(__a: Self, __b: Self, __comp: LessVoid) -> Self = crate::test_::unittests::copies::lib::algorithm::min);
#[cfg(feature = "v8")]
rt::forward!(*const HeapMarkingType as Min: min(__a: Self, __b: Self, __comp: LessVoid) -> Self = min_marking_type);
#[cfg(feature = "v8")]
rt::forward!(*const HeapSweepingType as Min: min(__a: Self, __b: Self, __comp: LessVoid) -> Self = min_sweeping_type);
#[cfg(feature = "v8")]
rt::forward!(*const f64 as Min: min(__a: Self, __b: Self, __comp: LessVoid) -> Self = min_f64);
#[cfg(feature = "v8")]
rt::forward!(*const i32 as Min: min(__a: Self, __b: Self, __comp: LessVoid) -> Self = min_i32);
#[cfg(feature = "v8")]
rt::forward!(*const usize as Min: min(__a: Self, __b: Self, __comp: LessVoid) -> Self = min_usize);
#[cfg(feature = "v8")]
rt::forward!(*const LifetimePosition as Min: min(__a: Self, __b: Self, __comp: LessVoid) -> Self = min_lifetime_position);

pub trait Min: Sized {
    unsafe fn min(__a: Self, __b: Self, __comp: LessVoid) -> Self;
}

#[inline]
pub unsafe fn min<_Tp: Copy>(__a: *const _Tp, __b: *const _Tp) -> *const _Tp
where
    *const _Tp: Min,
{
    <*const _Tp as Min>::min(__a, __b, rt::zeroed!(LessVoid))
}

#[inline]
pub unsafe fn __min_element_with_proj_lookup_callable_closure<T: Copy>(
    mut __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    __comp: *mut T,
    __proj: *mut __identity,
) -> __wrap_iter<*mut usize>
where
    T: CallWithA,
{
    if eq_wrap_iter::<usize>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p = __wrap_iter::<*mut usize>::inc(&raw mut i) as *const __wrap_iter<*mut usize>;
        eq_wrap_iter::<usize>(*p, __last)
    } {
        if rt::ok!(__invoke_usize_ref::<T>(
            __comp,
            *__invoke_identity::<*mut usize>(*__proj, i.deref()),
            *__invoke_identity::<*mut usize>(*__proj, __first.deref())
        )) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element_with_proj<T: Copy, _Comp: Copy, U: Copy>(
    mut __first: *mut isize,
    __last: *mut isize,
    __comp: T,
    __proj: identity,
) -> *mut isize
where
    T: InvokeDerefClosure<isize, isize, bool, *mut _Comp, *mut isize, *mut isize, U, U, (), 0, 0, 0, 0, 0, 0, ()>,
{
    if __first == __last {
        return __first;
    }
    let mut i = __first;
    while {
        i = i.add(1);
        i
    } != __last
    {
        if <T as InvokeDerefClosure<
            isize,
            isize,
            bool,
            *mut _Comp,
            *mut isize,
            *mut isize,
            U,
            U,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >>::__invoke(
            __comp,
            *__invoke_identity_2::<*mut isize>(__proj, i),
            *__invoke_identity_2::<*mut isize>(__proj, __first),
        ) {
            __first = i;
        }
    }
    __first
}

pub trait InvokeDerefClosure<
    T,
    U,
    V,
    _Args0,
    _Args1,
    _Args2,
    W,
    X,
    Y,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    Z,
>: Sized
{
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> V;
}

#[cfg(feature = "v8")]
rt::forward!(*const u8 as MinElement: __min_element(__first: Self, __last: Self, __comp: LessVoid, __proj: __identity) -> Self = algorithm::__min_element);
#[cfg(feature = "benchmarks")]
rt::forward!(__wrap_iter<*mut f64> as MinElement: __min_element(__first: Self, __last: Self, __comp: LessVoid, __proj: __identity) -> Self = crate::test_::benchmarks::cpp::copies::lib::algorithm::__min_element);

pub trait MinElement: Sized {
    unsafe fn __min_element(__first: Self, __last: Self, __comp: LessVoid, __proj: __identity) -> Self;
}

#[inline]
pub unsafe fn __min_element_lookup_callable_closure<T: Copy>(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    __comp: *mut T,
) -> __wrap_iter<*mut usize>
where
    T: CallWithA,
{
    let mut proj: __identity = rt::zeroed!(__identity);
    rt::ok!(__min_element_with_proj_lookup_callable_closure::<T>(__first, __last, __comp, &raw mut proj))
}

#[inline]
pub unsafe fn __min_element<_Iter: Copy>(__first: _Iter, __last: _Iter, __comp: LessVoid) -> _Iter
where
    _Iter: MinElement,
{
    let proj: __identity = rt::zeroed!(__identity);
    <_Iter as MinElement>::__min_element(__first, __last, __comp, proj)
}

#[inline]
pub unsafe fn min_element<_Compare: Copy>(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    mut __comp: _Compare,
) -> __wrap_iter<*mut usize>
where
    _Compare: CallWithA,
{
    rt::ok!(__min_element_lookup_callable_closure::<_Compare>(__first, __last, &raw mut __comp))
}

#[inline]
pub unsafe fn __mismatch_loop<T: Copy>(
    mut __first1: *const T,
    __last1: *const T,
    mut __first2: *const T,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> pair<*const T, *const T>
where
    __equal_to: Invoke<T, *const T, *const T>,
{
    while __first1 != __last1 {
        if !<__equal_to as Invoke<T, *const T, *const T>>::__invoke(
            __pred,
            *__invoke_identity::<*const T>(__proj1, __first1),
            *__invoke_identity::<*const T>(__proj2, __first2),
        ) {
            break;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    make_pair::<*const T, *const T>(__first1, __first2)
}

#[cfg(feature = "unittests")]
rt::forward!(*mut i8 as MismatchVectorized: __mismatch_vectorized(__first1: Self, __last1: Self, __first2: Self) -> pair<*mut i8, *mut i8> = __mismatch_vectorized);
#[cfg(feature = "v8")]
rt::forward!(*const i8 as MismatchVectorized: __mismatch_vectorized(__first1: Self, __last1: Self, __first2: Self) -> pair<*const i8, *const i8> = __mismatch_vectorized_str);
#[cfg(feature = "v8")]
rt::forward!(*const u16 as MismatchVectorized: __mismatch_vectorized(__first1: Self, __last1: Self, __first2: Self) -> pair<*const u16, *const u16> = __mismatch_vectorized_u16);

pub trait MismatchVectorized: Sized {
    unsafe fn __mismatch_vectorized(__first1: Self, __last1: Self, __first2: Self) -> pair<Self, Self>;
}

#[inline]
pub unsafe fn __mismatch<T: Copy>(
    __first1: T,
    __last1: T,
    __first2: T,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> pair<T, T>
where
    T: MismatchVectorized,
{
    <T as MismatchVectorized>::__mismatch_vectorized(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __mismatch_last2<_Tp: Copy>(
    __first1: *const _Tp,
    __last1: *const _Tp,
    __first2: *const _Tp,
    __last2: *const _Tp,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> pair<*const _Tp, *const _Tp>
where
    *const _Tp: MismatchVectorized,
{
    let len: isize = rt::ptr_diff(__last1, __first1).min(rt::ptr_diff(__last2, __first2));
    __mismatch::<*const _Tp>(__first1, __first1.offset(len), __first2, __pred, __proj1, __proj2)
}

#[cfg(feature = "unittests")]
rt::forward!(*mut i8 as Mismatch<i8>: __mismatch(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __pred: __equal_to, __proj1: __identity, __proj2: __identity) -> pair<*mut i8, *mut i8> = crate::test_::unittests::copies::lib::algorithm::__mismatch);

impl<_Tp: Copy> Mismatch<_Tp> for *const _Tp
where
    Self: MismatchVectorized,
{
    #[inline(always)]
    unsafe fn __mismatch(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __pred: __equal_to,
        __proj1: __identity,
        __proj2: __identity,
    ) -> pair<*const _Tp, *const _Tp> {
        __mismatch_last2::<_Tp>(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2)
    }
}

pub trait Mismatch<_Tp>: Sized {
    unsafe fn __mismatch(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __pred: __equal_to,
        __proj1: __identity,
        __proj2: __identity,
    ) -> pair<Self, Self>;
}

#[inline]
pub unsafe fn mismatch_with_pred<_InputIterator1: Copy, T: Copy>(
    __first1: _InputIterator1,
    __last1: _InputIterator1,
    __first2: _InputIterator1,
    __last2: _InputIterator1,
    __pred: __equal_to,
) -> pair<_InputIterator1, _InputIterator1>
where
    _InputIterator1: Mismatch<T>,
    __unwrap_iter_impl<_InputIterator1>: Rewrap<_InputIterator1, _InputIterator1>,
{
    let proj = rt::room!(__identity);
    let res = <_InputIterator1 as Mismatch<T>>::__mismatch(
        __unwrap_iter::<_InputIterator1>(__first1),
        __unwrap_iter::<_InputIterator1>(__last1),
        __unwrap_iter::<_InputIterator1>(__first2),
        __unwrap_iter::<_InputIterator1>(__last2),
        __pred,
        proj,
        proj,
    );
    pair::with_u1(
        __rewrap_iter::<_InputIterator1, _InputIterator1, __unwrap_iter_impl<_InputIterator1>>(__first1, res.first),
        __rewrap_iter::<_InputIterator1, _InputIterator1, __unwrap_iter_impl<_InputIterator1>>(__first2, res.second),
    )
}

#[inline]
pub unsafe fn mismatch<_InputIterator1: Copy, T: Copy>(
    __first1: _InputIterator1,
    __last1: _InputIterator1,
    __first2: _InputIterator1,
    __last2: _InputIterator1,
) -> pair<_InputIterator1, _InputIterator1>
where
    _InputIterator1: Mismatch<T>,
    __unwrap_iter_impl<_InputIterator1>: Rewrap<_InputIterator1, _InputIterator1>,
{
    mismatch_with_pred::<_InputIterator1, T>(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_impl {
    pub _empty: u8,
}

impl __move_impl {
    #[inline]
    pub unsafe fn call<T: Copy>(
        self,
        mut __first: *mut T,
        __last: *mut T,
        mut __result: *mut T,
    ) -> __in_out_result<*mut T, *mut T>
    where
        T: AssignMove<*mut T, (), (), ()>,
    {
        while __first != __last {
            <T as AssignMove<*mut T, (), (), ()>>::assign_move(
                __result,
                IterOpsClassicAlgPolicy::__iter_move::<T>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut T, *mut T> { __in: __first, __out: __result }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_pair<T: Copy, U: Copy>(
        self,
        mut __first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
        __last: *mut pair<T, unique_ptr<U, default_delete<U>>>,
        mut __result: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    ) -> __in_out_result<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>>
    where
        U: Delete<(), (), ()>,
    {
        while __first != __last {
            pair::<T, unique_ptr<U, default_delete<U>>>::assign_move_pair_move_2(
                __result,
                IterOpsClassicAlgPolicy::__iter_move::<pair<T, unique_ptr<U, default_delete<U>>>>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
        > {
            __in: __first,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_wrap_iter_ptr<T: Copy>(
        self,
        mut __first: reverse_iterator<*mut T>,
        __last: reverse_iterator<*mut T>,
        mut __result: reverse_iterator<__wrap_iter<*mut T>>,
    ) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<__wrap_iter<*mut T>>> {
        while ne::<T>(__first, __last) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator::<T>(__first);
            reverse_iterator::<*mut T>::inc(&raw mut __first);
            reverse_iterator::<__wrap_iter<*mut T>>::inc_2(&raw mut __result);
        }
        __in_out_result::<reverse_iterator<*mut T>, reverse_iterator<__wrap_iter<*mut T>>> {
            __in: __first,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_wrap_iter_pair<T: Copy, U: Copy>(
        self,
        mut __first: reverse_iterator<*mut pair<T, U>>,
        __last: reverse_iterator<*mut pair<T, U>>,
        mut __result: reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
    ) -> __in_out_result<reverse_iterator<*mut pair<T, U>>, reverse_iterator<__wrap_iter<*mut pair<T, U>>>> {
        while ne::<pair<T, U>>(__first, __last) {
            pair::<T, U>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move_reverse_iterator::<pair<T, U>>(__first),
            );
            reverse_iterator::<*mut pair<T, U>>::inc(&raw mut __first);
            reverse_iterator::<__wrap_iter<*mut pair<T, U>>>::inc_2(&raw mut __result);
        }
        __in_out_result::<reverse_iterator<*mut pair<T, U>>, reverse_iterator<__wrap_iter<*mut pair<T, U>>>> {
            __in: __first,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_ptr<T: Copy>(
        self,
        mut __first: reverse_iterator<*mut T>,
        __last: reverse_iterator<*mut T>,
        mut __result: reverse_iterator<*mut T>,
    ) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<*mut T>> {
        while ne::<T>(__first, __last) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator::<T>(__first);
            reverse_iterator::<*mut T>::inc(&raw mut __first);
            reverse_iterator::<*mut T>::inc(&raw mut __result);
        }
        __in_out_result::<reverse_iterator<*mut T>, reverse_iterator<*mut T>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy>(
        self,
        mut __first: *mut string,
        __last: *mut string,
        mut __result: insert_iterator<T, U>,
    ) -> __in_out_result<*mut string, insert_iterator<T, U>>
    where
        insert_iterator<T, U>: Assign,
    {
        while __first != __last {
            <insert_iterator<T, U> as Assign>::assign(
                insert_iterator::<T, U>::deref(&raw mut __result),
                IterOpsClassicAlgPolicy::__iter_move::<string>(__first),
            );
            __first = __first.add(1);
        }
        __in_out_result::<*mut string, insert_iterator<T, U>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_unique_ptr<T: Copy>(
        self,
        mut __first: *mut unique_ptr<T, default_delete<T>>,
        __last: *mut unique_ptr<T, default_delete<T>>,
        mut __result: *mut unique_ptr<T, default_delete<T>>,
    ) -> __in_out_result<*mut unique_ptr<T, default_delete<T>>, *mut unique_ptr<T, default_delete<T>>>
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        while __first != __last {
            unique_ptr::<T, default_delete<T>>::assign_move_unique_ptr(
                __result,
                IterOpsClassicAlgPolicy::__iter_move::<unique_ptr<T, default_delete<T>>>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut unique_ptr<T, default_delete<T>>, *mut unique_ptr<T, default_delete<T>>> {
            __in: __first,
            __out: __result,
        }
    }

    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_ptr_ptr<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_trivial_impl::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ptr_ptr_3<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_trivial_impl_3::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ptr_ptr_2<_In: Copy, const N: usize>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_trivial_impl_2::<_In, N>(__first, __last, __result)
    }
}

pub trait Assign: Sized {
    unsafe fn assign(this: *mut Self, __value: *mut string) -> *mut Self;
}

pub trait CopyMoveUnwrapItersFormatterState<_OutIter>: Sized {
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: _OutIter,
    ) -> __in_out_result<Self, _OutIter>;
}

#[inline]
pub unsafe fn __move<_InIter: Copy, _OutIter: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: CopyMoveUnwrapItersFormatterState<_OutIter>,
{
    <_InIter as CopyMoveUnwrapItersFormatterState<_OutIter>>::__copy_move_unwrap_iters(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_3<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> __in_out_result<*mut T, *mut T> {
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl_4::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ptr_ptr<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __copy_move_unwrap_iters_ptr_ptr_move_impl::<T>(__first, __last, __result)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __move_extern_macro<_InIter: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: __wrap_iter<*mut *const ExternMacro>,
) -> __in_out_result<_InIter, __wrap_iter<*mut *const ExternMacro>>
where
    _InIter: UnwrapRange<*mut *const ExternMacro>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut *const ExternMacro>,
{
    __copy_move_unwrap_iters_extern_macro::<_InIter>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> __in_out_result<*mut T, *mut T>
where
    T: AssignMove<*mut T, (), (), ()>,
{
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl_2::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl_3::<T, N>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ptr_pair<T: Copy, U: Copy>(
    __first: *mut pair<T, U>,
    __last: *mut pair<T, U>,
    __result: __wrap_iter<*mut pair<T, U>>,
) -> __in_out_result<*mut pair<T, U>, __wrap_iter<*mut pair<T, U>>> {
    __copy_move_unwrap_iters_ptr_ptr::<T, U>(__first, __last, __result)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __move_pair<T: Copy, U: Copy>(
    __first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __last: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __result: *mut pair<T, unique_ptr<U, default_delete<U>>>,
) -> __in_out_result<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>>
where
    U: Delete<(), (), ()>,
{
    __copy_move_unwrap_iters_pair_move_impl::<T, U>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_wrap_iter<T: Copy>(
    __first: reverse_iterator<*mut T>,
    __last: reverse_iterator<*mut T>,
    __result: reverse_iterator<__wrap_iter<*mut T>>,
) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<__wrap_iter<*mut T>>> {
    __copy_move_unwrap_iters_wrap_iter_ptr::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_unique_ptr<T: Copy>(
    __first: *mut unique_ptr<T, default_delete<T>>,
    __last: *mut unique_ptr<T, default_delete<T>>,
    __result: *mut unique_ptr<T, default_delete<T>>,
) -> __in_out_result<*mut unique_ptr<T, default_delete<T>>, *mut unique_ptr<T, default_delete<T>>>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    __copy_move_unwrap_iters_unique_ptr::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn move_<_InputIterator: Copy, _OutputIterator: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: _OutputIterator,
) -> _OutputIterator
where
    _InputIterator: CopyMoveUnwrapItersFormatterState<_OutputIterator>,
{
    __move::<_InputIterator, _OutputIterator>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_ptr<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __move_ptr_ptr::<T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move__2<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T
where
    T: AssignMove<*mut T, (), (), ()>,
{
    __move_2::<T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move__3<T: Copy, const N: usize>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __move_4::<T, N>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_unique_ptr<T: Copy>(
    __first: *mut unique_ptr<T, default_delete<T>>,
    __last: *mut unique_ptr<T, default_delete<T>>,
    __result: *mut unique_ptr<T, default_delete<T>>,
) -> *mut unique_ptr<T, default_delete<T>>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    __move_unique_ptr::<T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move__4<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __move_3::<T>(__first, __last, __result).__out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_backward_impl {
    pub _empty: u8,
}

impl __move_backward_impl {
    #[inline]
    pub unsafe fn call<T: Copy>(
        self,
        __first: *mut T,
        __last: *mut T,
        mut __result: *mut T,
    ) -> __in_out_result<*mut T, *mut T>
    where
        T: AssignMove<*mut T, (), (), ()>,
    {
        let mut last_iter = IterOpsClassicAlgPolicy::next::<*mut T>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move::<T>(last_iter);
            __result = __result.sub(1);
            <T as AssignMove<*mut T, (), (), ()>>::assign_move(__result, a);
        }
        __in_out_result::<*mut T, *mut T> { __in: original_last_iter, __out: __result }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_pair<T: Copy, U: Copy>(
        self,
        __first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
        __last: *mut pair<T, unique_ptr<U, default_delete<U>>>,
        mut __result: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    ) -> __in_out_result<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>>
    where
        U: Delete<(), (), ()>,
    {
        let mut last_iter =
            IterOpsClassicAlgPolicy::next::<*mut pair<T, unique_ptr<U, default_delete<U>>>>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move::<pair<T, unique_ptr<U, default_delete<U>>>>(last_iter);
            __result = __result.sub(1);
            pair::<T, unique_ptr<U, default_delete<U>>>::assign_move_pair_move_2(__result, a);
        }
        __in_out_result::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
        > {
            __in: original_last_iter,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_ptr<T: Copy>(
        self,
        __first: *mut T,
        __last: *mut T,
        mut __result: *mut T,
    ) -> __in_out_result<*mut T, *mut T>
    where
        T: AssignMove<*mut T, (), (), ()>,
    {
        let mut last_iter: *mut T = IterOpsClassicAlgPolicy::next::<*mut T>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a = IterOpsClassicAlgPolicy::__iter_move::<T>({
                last_iter = last_iter.sub(1);
                last_iter
            });
            <T as AssignMove<*mut T, (), (), ()>>::assign_move(
                {
                    __result = __result.sub(1);
                    __result
                },
                a,
            );
        }
        __in_out_result::<*mut T, *mut T> { __in: original_last_iter, __out: __result }
    }

    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_0<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_backward_trivial_impl::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_0_2<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_backward_trivial_impl_2::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_0_3<_In: Copy, const N: usize>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_backward_trivial_impl_3::<_In, N>(__first, __last, __result)
    }
}

pub trait CopyMoveUnwrapItersFormatterState_2<_OutIter>: Sized {
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: _OutIter,
    ) -> __in_out_result<Self, _OutIter>;
}

#[inline]
pub unsafe fn __move_backward<_BidirectionalIterator1: Copy, _BidirectionalIterator2: Copy>(
    __first: _BidirectionalIterator1,
    __last: _BidirectionalIterator1,
    __result: _BidirectionalIterator2,
) -> __in_out_result<_BidirectionalIterator1, _BidirectionalIterator2>
where
    _BidirectionalIterator1: CopyMoveUnwrapItersFormatterState_2<_BidirectionalIterator2>,
{
    <_BidirectionalIterator1 as CopyMoveUnwrapItersFormatterState_2<_BidirectionalIterator2>>::__copy_move_unwrap_iters(
        __first, __last, __result,
    )
}

#[inline]
pub unsafe fn __move_backward_3<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T>
where
    T: AssignMove<*mut T, (), (), ()>,
{
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_2::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_2<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_3::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_ptr<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __copy_move_unwrap_iters_ptr_ptr_move_backward_impl::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_5<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_5::<T, N>(__first, __last, __result)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __move_backward_pair<T: Copy, U: Copy>(
    __first: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __last: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __result: *mut pair<T, unique_ptr<U, default_delete<U>>>,
) -> __in_out_result<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>>
where
    U: Delete<(), (), ()>,
{
    __copy_move_unwrap_iters_pair_move_backward_impl::<T, U>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_4<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T>
where
    T: AssignMove<*mut T, (), (), ()>,
{
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_4::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward<_BidirectionalIterator1: Copy>(
    __first: _BidirectionalIterator1,
    __last: _BidirectionalIterator1,
    __result: _BidirectionalIterator1,
) -> _BidirectionalIterator1
where
    _BidirectionalIterator1: CopyMoveUnwrapItersFormatterState_2<_BidirectionalIterator1>,
{
    __move_backward::<_BidirectionalIterator1, _BidirectionalIterator1>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward_2<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T
where
    T: AssignMove<*mut T, (), (), ()>,
{
    __move_backward_3::<T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward_ptr<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __move_backward_ptr::<T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward_3<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __move_backward_2::<T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward_5<T: Copy, const N: usize>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __move_backward_5::<T, N>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward_4<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T
where
    T: AssignMove<*mut T, (), (), ()>,
{
    __move_backward_4::<T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn none_of_wrap_iter<T: Copy, _Predicate: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    mut __pred: _Predicate,
) -> bool
where
    __wrap_iter<T>: EqString<T> + FindIfUsize<_Predicate, __identity, *mut _Predicate, *mut __identity>,
{
    let proj = rt::room!(__identity);
    !__any_of_2::<__wrap_iter<T>, _Predicate, __identity, T>(__first, __last, &raw mut __pred, proj)
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn none_of(
    __first: __wrap_iter<*const PrivateName>,
    __last: __wrap_iter<*const PrivateName>,
    __pred: impl Fn(*const PrivateName) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    !__any_of_private_name(__first, __last, __pred, proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_impl_wasm_code(
    __first: *mut *mut WasmCode,
    __middle: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) -> *mut *mut WasmCode {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut *mut WasmCode>(__middle, __last);
    }
    __make_heap_wasm_code(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(i, __first);
            __sift_down_wasm_code(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_wasm_code(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_2<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> *mut T
where
    *mut T: SiftDown<Option<unsafe fn(*const T, *const T) -> bool>>
        + FloydSiftDown<Option<unsafe fn(*const T, *const T) -> bool>>
        + SiftUpPtr<Option<unsafe fn(*const T, *const T) -> bool>>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    __make_heap::<T, Option<unsafe fn(*const T, *const T) -> bool>>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(i, __first) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut T>(i, __first);
            __sift_down_no___assume_both_children::<T>(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr::<T, Option<unsafe fn(*const T, *const T) -> bool>>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_ptr<T: Copy>(
    __first: *mut *mut T,
    __middle: *mut *mut T,
    __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> *mut *mut T {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut *mut T>(__middle, __last);
    }
    __make_heap::<*mut T, Option<unsafe fn(*const T, *const T) -> bool>>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(i, __first);
            __sift_down_ptr::<T>(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr::<*mut T, Option<unsafe fn(*const T, *const T) -> bool>>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) -> *mut T
where
    *mut T: SiftDownF64<Option<unsafe fn(T, T) -> bool>>
        + SiftUpPtr<Option<unsafe fn(T, T) -> bool>>
        + FloydSiftDown<Option<unsafe fn(T, T) -> bool>>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    __make_heap_ptr::<T, Option<unsafe fn(T, T) -> bool>>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut T>(i, __first);
            __sift_down_no___assume_both_children_2::<T>(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr::<T, Option<unsafe fn(T, T) -> bool>>(__first, __middle, __comp);
    i
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_impl_atomic_slot<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) -> AtomicSlot
where
    Dictionary<T, U>: DetailsAt,
{
    if __first.base.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next::<AtomicSlot>(__middle, __last);
    }
    __make_heap_atomic_slot::<T, U>(__first, __middle, __comp);
    let len = slots_atomic::sub(__middle, __first);
    let mut i = __middle;
    while i.base.ne(__last.base) {
        if EnumIndexComparator::<T>::call::<U>(__comp, i.deref().to_u32(), __first.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(i, __first);
            __sift_down_atomic_slot_no_assume_both_children::<T, U>(__first, __comp, len, 0);
        }
        SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
    }
    __sort_heap_atomic_slot::<T, U>(__first, __middle, __comp);
    i
}

#[cfg(feature = "redline")]
rt::forward!(*mut vector<usize, allocator<usize>> as PartialSortImpl<DataflowReducerReduceClosure>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut DataflowReducerReduceClosure) -> Self = __partial_sort_impl_reduce_closure);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<*const rt::c_void, *const rt::c_void> as PartialSortImpl<GetNodeBoundsClosure>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut GetNodeBoundsClosure) -> Self = __partial_sort_impl_void);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as PartialSortImpl<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) -> Self = __partial_sort_impl_2::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as PartialSortImpl<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) -> Self = __partial_sort_impl_2::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as PartialSortImpl<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) -> Self = __partial_sort_impl_2::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as PartialSortImpl<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) -> Self = __partial_sort_impl_break_location);

impl<T: Copy> PartialSortImpl<Option<unsafe fn(*const T, *const T) -> bool>> for *mut *mut T {
    #[inline(always)]
    unsafe fn __partial_sort_impl(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    ) -> Self {
        __partial_sort_impl_ptr::<T>(__first, __middle, __last, __comp)
    }
}

rt::forward!(*mut f64 as PartialSortImpl<Option<unsafe fn(f64, f64) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(f64, f64) -> bool>) -> Self = __partial_sort_impl::<f64>);
rt::forward!(*mut f32 as PartialSortImpl<Option<unsafe fn(f32, f32) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(f32, f32) -> bool>) -> Self = __partial_sort_impl::<f32>);
rt::forward!(*mut i32 as PartialSortImpl<Option<unsafe fn(i32, i32) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(i32, i32) -> bool>) -> Self = __partial_sort_impl::<i32>);
rt::forward!(*mut isize as PartialSortImpl<Option<unsafe fn(isize, isize) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(isize, isize) -> bool>) -> Self = __partial_sort_impl::<isize>);
rt::forward!(*mut i16 as PartialSortImpl<Option<unsafe fn(i16, i16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(i16, i16) -> bool>) -> Self = __partial_sort_impl::<i16>);
rt::forward!(*mut i8 as PartialSortImpl<Option<unsafe fn(i8, i8) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(i8, i8) -> bool>) -> Self = __partial_sort_impl::<i8>);
rt::forward!(*mut u8 as PartialSortImpl<Option<unsafe fn(u8, u8) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u8, u8) -> bool>) -> Self = __partial_sort_impl::<u8>);
rt::forward!(*mut u32 as PartialSortImpl<Option<unsafe fn(u32, u32) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u32, u32) -> bool>) -> Self = __partial_sort_impl::<u32>);
rt::forward!(*mut usize as PartialSortImpl<Option<unsafe fn(usize, usize) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>) -> Self = __partial_sort_impl::<usize>);
rt::forward!(*mut u16 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl::<u16>);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f64> as PartialSortImplUnalignedSlot<Option<unsafe fn(f64, f64) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(f64, f64) -> bool>) -> Self = __partial_sort_impl_f64_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f32> as PartialSortImplUnalignedSlot<Option<unsafe fn(f32, f32) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(f32, f32) -> bool>) -> Self = __partial_sort_impl_f32_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i32> as PartialSortImplUnalignedSlot<Option<unsafe fn(i32, i32) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(i32, i32) -> bool>) -> Self = __partial_sort_impl_i32_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<isize> as PartialSortImplUnalignedSlot<Option<unsafe fn(isize, isize) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(isize, isize) -> bool>) -> Self = __partial_sort_impl_isize_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i16> as PartialSortImplUnalignedSlot<Option<unsafe fn(i16, i16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(i16, i16) -> bool>) -> Self = __partial_sort_impl_i16_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i8> as PartialSortImplUnalignedSlot<Option<unsafe fn(i8, i8) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(i8, i8) -> bool>) -> Self = __partial_sort_impl_i8_unaligned_slot_fn);
#[cfg(feature = "testing")]
rt::forward!(*mut pair<u32, u32> as PartialSortImpl<Option<unsafe fn(usize, usize) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>) -> Self = __partial_sort_impl_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u8> as PartialSortImplUnalignedSlot<Option<unsafe fn(u8, u8) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u8, u8) -> bool>) -> Self = __partial_sort_impl_u8_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u32> as PartialSortImplUnalignedSlot<Option<unsafe fn(u32, u32) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u32, u32) -> bool>) -> Self = __partial_sort_impl_u32_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<usize> as PartialSortImplUnalignedSlot<Option<unsafe fn(usize, usize) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>) -> Self = __partial_sort_impl_usize_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut f64 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_f64_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut f32 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_f32_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_i32_ptr_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut isize as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_isize_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut i16 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_i16_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut i8 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_i8_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_u8_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_u32_ptr_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_usize_ptr);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u16> as PartialSortImplUnalignedSlot<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_u16_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_compilation_dependency);
#[cfg(feature = "shell")]
rt::forward!(*mut pair<string, *mut Counter> as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = crate::src::d8::copies::lib::algorithm::__partial_sort_impl);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_usize_pair_void);
#[cfg(feature = "torque_base")]
rt::forward!(*mut string as PartialSortImplString: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_string);
#[cfg(feature = "v8")]
rt::forward!(*mut string as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_string_2);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_snapshot_scope_id);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_object);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f64> as PartialSortImplUnalignedSlot<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_f64_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f32> as PartialSortImplUnalignedSlot<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_f32_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i32> as PartialSortImplUnalignedSlot<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_i32_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<isize> as PartialSortImplUnalignedSlot<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_isize_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i16> as PartialSortImplUnalignedSlot<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_i16_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i8> as PartialSortImplUnalignedSlot<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_i8_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u8> as PartialSortImplUnalignedSlot<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_u8_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u32> as PartialSortImplUnalignedSlot<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_u32_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<usize> as PartialSortImplUnalignedSlot<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_usize_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u16> as PartialSortImplUnalignedSlot<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_u16_void);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_object_data_ptr);
#[cfg(feature = "torque_base")]
rt::forward!(*mut ObjectSlotKind as PartialSortImplString: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_object_slot_kind);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut Capture as PartialSortImpl<CaptureIndexLess>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut CaptureIndexLess) -> Self = __partial_sort_impl_capture);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut LiveRange as PartialSortImpl<InactiveLiveRangeOrdering>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut InactiveLiveRangeOrdering) -> Self = __partial_sort_impl_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut TopLevelLiveRange as PartialSortImpl<LiveRangeOrdering>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LiveRangeOrdering) -> Self = __partial_sort_impl_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut LoopInfo as PartialSortImplLoopInfo<ProjectedPred>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut ProjectedPred) -> Self = __partial_sort_impl_loop_info);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as PartialSortImplLoopInfo<greater<i32>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut greater<i32>) -> Self = __partial_sort_impl_i32_ptr_i32_greater);

pub trait PartialSortImpl<T>: Sized {
    unsafe fn __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut T) -> Self;
}

pub trait PartialSortImplUnalignedSlot<T>: Sized {
    unsafe fn __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut T) -> Self;
}

pub trait PartialSortImplString: Sized {
    unsafe fn __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self;
}

pub trait PartialSortImplLoopInfo<T>: Sized {
    unsafe fn __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut T) -> Self;
}

#[inline]
pub unsafe fn __partial_sort<T: Copy, U: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut U,
) -> *mut T
where
    *mut T: PartialSortImpl<U>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    let last_iter = <*mut T as PartialSortImpl<U>>::__partial_sort_impl(__first, __middle, __last, __comp);
    last_iter
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_wasm_code(
    __first: *mut *mut WasmCode,
    __middle: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) -> *mut *mut WasmCode {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut *mut WasmCode>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_wasm_code(__first, __middle, __last, __comp);
    last_iter
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_ref_classic_alg_policy<T: Copy, U: Copy>(
    __first: UnalignedSlot<T>,
    __middle: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: *mut U,
) -> UnalignedSlot<T>
where
    UnalignedSlot<T>: PartialSortImplUnalignedSlot<U>,
{
    if __first.base.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next::<UnalignedSlot<T>>(__middle, __last);
    }
    let last_iter =
        <UnalignedSlot<T> as PartialSortImplUnalignedSlot<U>>::__partial_sort_impl(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_void<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut LessVoid,
) -> *mut T
where
    *mut T: PartialSortImplString,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    let last_iter: *mut T = <*mut T as PartialSortImplString>::__partial_sort_impl(__first, __middle, __last, __comp);
    last_iter
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_enum_index_comparator<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) -> AtomicSlot
where
    Dictionary<T, U>: DetailsAt,
{
    if __first.base.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next::<AtomicSlot>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_atomic_slot::<T, U>(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ref_range_alg_policy<T: Copy, U: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut U,
) -> *mut T
where
    *mut T: PartialSortImplLoopInfo<U>,
{
    if __first == __middle {
        return IterOpsRangeAlgPolicy::NEXT.call::<T>(__middle, __last);
    }
    let last_iter = <*mut T as PartialSortImplLoopInfo<U>>::__partial_sort_impl(__first, __middle, __last, __comp);
    last_iter
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partition_impl(
    mut __first: *mut *mut ScheduleGraphNode,
    __sentinel: *mut *mut ScheduleGraphNode,
    __pred: impl Fn(*mut ScheduleGraphNode) -> bool + Copy,
    p4: bidirectional_iterator_tag,
) -> pair<*mut *mut ScheduleGraphNode, *mut *mut ScheduleGraphNode> {
    let original_last = IterOpsClassicAlgPolicy::next::<*mut *mut ScheduleGraphNode>(__first, __sentinel);
    let mut last = original_last;
    loop {
        loop {
            if __first == last {
                return make_pair::<*mut *mut ScheduleGraphNode, *mut *mut ScheduleGraphNode>(__first, original_last);
            }
            if !__pred(*__first) {
                break;
            }
            __first = __first.add(1);
        }
        loop {
            if __first == {
                last = last.sub(1);
                last
            } {
                return make_pair::<*mut *mut ScheduleGraphNode, *mut *mut ScheduleGraphNode>(__first, original_last);
            }
            if __pred(*last) {
                break;
            }
        }
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut ScheduleGraphNode>(__first, last);
        __first = __first.add(1);
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partition(
    __first: *mut *mut ScheduleGraphNode,
    __last: *mut *mut ScheduleGraphNode,
    __pred: impl Fn(*mut ScheduleGraphNode) -> bool + Copy,
    __iter_category: random_access_iterator_tag,
) -> pair<*mut *mut ScheduleGraphNode, *mut *mut ScheduleGraphNode> {
    __partition_impl(__first, __last, __pred, bidirectional_iterator_tag { _empty: 0 })
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn partition(
    __first: *mut *mut ScheduleGraphNode,
    __last: *mut *mut ScheduleGraphNode,
    __pred: impl Fn(*mut ScheduleGraphNode) -> bool + Copy,
) -> *mut *mut ScheduleGraphNode {
    let result = __partition(__first, __last, __pred, rt::zeroed!(random_access_iterator_tag));
    result.first
}

#[inline]
pub unsafe fn __pop_heap_3<T: Copy, _Compare: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut _Compare,
    __len: isize,
) where
    T: rt::Destroy + NewWithZone<*mut T, (), false, (), (), false> + AssignMove<*mut T, (), (), ()>,
    *mut T: FloydSiftDownUsize<_Compare> + SiftUpUsize<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(
            T,
            top = <T as NewWithZone<*mut T, (), false, (), (), false>>::new(IterOpsClassicAlgPolicy::__iter_move::<T>(
                __first
            ))
        ); // create a hole at __first
        let mut hole = <*mut T as FloydSiftDownUsize<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            <T as AssignMove<*mut T, (), (), ()>>::assign_move(hole, &raw mut top);
        } else {
            <T as AssignMove<*mut T, (), (), ()>>::assign_move(hole, IterOpsClassicAlgPolicy::__iter_move::<T>(__last));
            hole = hole.add(1);
            <T as AssignMove<*mut T, (), (), ()>>::assign_move(__last, &raw mut top);
            <*mut T as SiftUpUsize<_Compare>>::__sift_up(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_2<T: Copy, _Compare: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut _Compare,
    __len: isize,
) where
    *mut T: FloydSiftDownVoid<_Compare> + SiftUpVoid<_Compare>,
    T: AssignMove<*mut T, (), (), ()>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first); // create a hole at __first
        let mut hole = <*mut T as FloydSiftDownVoid<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            <T as AssignMove<*mut T, (), (), ()>>::assign_move(hole, &raw mut top);
        } else {
            <T as AssignMove<*mut T, (), (), ()>>::assign_move(hole, IterOpsClassicAlgPolicy::__iter_move::<T>(__last));
            hole = hole.add(1);
            <T as AssignMove<*mut T, (), (), ()>>::assign_move(__last, &raw mut top);
            <*mut T as SiftUpVoid<_Compare>>::__sift_up(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_wasm_code(
    __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let __comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_wasm_code(__first, __comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_wasm_code(__first, hole, __comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap<T: Copy, _Compare: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut _Compare,
    __len: isize,
) where
    *mut T: FloydSiftDown<_Compare> + SiftUpPtr<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first); // create a hole at __first
        let mut hole = <*mut T as FloydSiftDown<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *IterOpsClassicAlgPolicy::__iter_move::<T>(__last);
            hole = hole.add(1);
            *__last = top;
            <*mut T as SiftUpPtr<_Compare>>::__sift_up(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_f64<_Compare: Copy>(
    __first: UnalignedSlot<f64>,
    mut __last: UnalignedSlot<f64>,
    __comp: *mut _Compare,
    __len: i32,
) where
    UnalignedSlot<f64>: FloydSiftDownUnalignedSlot<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_4::<f64>(__first).to_f64(); // create a hole at __first
        let mut hole =
            <UnalignedSlot<f64> as FloydSiftDownUnalignedSlot<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        SlotBase::<UnalignedSlot<f64>, f64, 1>::dec::<{ SlotBase::<UnalignedSlot<f64>, f64, 1>::SLOT_DATA_SIZE }>(
            &raw mut __last as *mut SlotBase<UnalignedSlot<f64>, f64, 1>,
        );
        if hole.base.eq(__last.base) {
            UnalignedSlotReference::<f64>::assign_value(&mut hole.deref(), top);
        } else {
            UnalignedSlotReference::<f64>::assign(
                &mut hole.deref(),
                IterOpsClassicAlgPolicy::__iter_move_4::<f64>(__last),
            );
            SlotBase::<UnalignedSlot<f64>, f64, 1>::inc(&raw mut hole as *mut SlotBase<UnalignedSlot<f64>, f64, 1>);
            UnalignedSlotReference::<f64>::assign_value(&mut __last.deref(), top);
            <UnalignedSlot<f64> as SiftUp<_Compare>>::__sift_up(
                __first,
                hole,
                comp_ref,
                slots::sub::<f64>(hole, __first),
            );
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_f32<_Compare: Copy>(
    __first: UnalignedSlot<f32>,
    mut __last: UnalignedSlot<f32>,
    __comp: *mut _Compare,
    __len: i32,
) where
    UnalignedSlot<f32>: FloydSiftDownF32<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_4::<f32>(__first).to_f32(); // create a hole at __first
        let mut hole = <UnalignedSlot<f32> as FloydSiftDownF32<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        SlotBase::<UnalignedSlot<f32>, f32, 1>::dec::<{ SlotBase::<UnalignedSlot<f32>, f32, 1>::SLOT_DATA_SIZE }>(
            &raw mut __last as *mut SlotBase<UnalignedSlot<f32>, f32, 1>,
        );
        if hole.base.eq(__last.base) {
            UnalignedSlotReference::<f32>::assign_value(&mut hole.deref(), top);
        } else {
            UnalignedSlotReference::<f32>::assign(
                &mut hole.deref(),
                IterOpsClassicAlgPolicy::__iter_move_4::<f32>(__last),
            );
            SlotBase::<UnalignedSlot<f32>, f32, 1>::inc(&raw mut hole as *mut SlotBase<UnalignedSlot<f32>, f32, 1>);
            UnalignedSlotReference::<f32>::assign_value(&mut __last.deref(), top);
            <UnalignedSlot<f32> as SiftUp<_Compare>>::__sift_up(
                __first,
                hole,
                comp_ref,
                slots::sub::<f32>(hole, __first),
            );
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_i32<_Compare: Copy>(
    __first: UnalignedSlot<i32>,
    mut __last: UnalignedSlot<i32>,
    __comp: *mut _Compare,
    __len: i32,
) where
    UnalignedSlot<i32>: FloydSiftDownI32<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_4::<i32>(__first).to_i32(); // create a hole at __first
        let mut hole = <UnalignedSlot<i32> as FloydSiftDownI32<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        SlotBase::<UnalignedSlot<i32>, i32, 1>::dec::<{ SlotBase::<UnalignedSlot<i32>, i32, 1>::SLOT_DATA_SIZE }>(
            &raw mut __last as *mut SlotBase<UnalignedSlot<i32>, i32, 1>,
        );
        if hole.base.eq(__last.base) {
            UnalignedSlotReference::<i32>::assign_value(&mut hole.deref(), top);
        } else {
            UnalignedSlotReference::<i32>::assign(
                &mut hole.deref(),
                IterOpsClassicAlgPolicy::__iter_move_4::<i32>(__last),
            );
            SlotBase::<UnalignedSlot<i32>, i32, 1>::inc(&raw mut hole as *mut SlotBase<UnalignedSlot<i32>, i32, 1>);
            UnalignedSlotReference::<i32>::assign_value(&mut __last.deref(), top);
            <UnalignedSlot<i32> as SiftUp<_Compare>>::__sift_up(
                __first,
                hole,
                comp_ref,
                slots::sub::<i32>(hole, __first),
            );
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_isize<_Compare: Copy>(
    __first: UnalignedSlot<isize>,
    mut __last: UnalignedSlot<isize>,
    __comp: *mut _Compare,
    __len: i32,
) where
    UnalignedSlot<isize>: FloydSiftDownIsize<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_4::<isize>(__first).to_isize(); // create a hole at __first
        let mut hole =
            <UnalignedSlot<isize> as FloydSiftDownIsize<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        SlotBase::<UnalignedSlot<isize>, isize, 1>::dec::<{ SlotBase::<UnalignedSlot<isize>, isize, 1>::SLOT_DATA_SIZE }>(
            &raw mut __last as *mut SlotBase<UnalignedSlot<isize>, isize, 1>,
        );
        if hole.base.eq(__last.base) {
            UnalignedSlotReference::<isize>::assign_value(&mut hole.deref(), top);
        } else {
            UnalignedSlotReference::<isize>::assign(
                &mut hole.deref(),
                IterOpsClassicAlgPolicy::__iter_move_4::<isize>(__last),
            );
            SlotBase::<UnalignedSlot<isize>, isize, 1>::inc(
                &raw mut hole as *mut SlotBase<UnalignedSlot<isize>, isize, 1>,
            );
            UnalignedSlotReference::<isize>::assign_value(&mut __last.deref(), top);
            <UnalignedSlot<isize> as SiftUp<_Compare>>::__sift_up(
                __first,
                hole,
                comp_ref,
                slots::sub::<isize>(hole, __first),
            );
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_i16<_Compare: Copy>(
    __first: UnalignedSlot<i16>,
    mut __last: UnalignedSlot<i16>,
    __comp: *mut _Compare,
    __len: i32,
) where
    UnalignedSlot<i16>: FloydSiftDownI16<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_4::<i16>(__first).to_i16(); // create a hole at __first
        let mut hole = <UnalignedSlot<i16> as FloydSiftDownI16<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        SlotBase::<UnalignedSlot<i16>, i16, 1>::dec::<{ SlotBase::<UnalignedSlot<i16>, i16, 1>::SLOT_DATA_SIZE }>(
            &raw mut __last as *mut SlotBase<UnalignedSlot<i16>, i16, 1>,
        );
        if hole.base.eq(__last.base) {
            UnalignedSlotReference::<i16>::assign_value(&mut hole.deref(), top);
        } else {
            UnalignedSlotReference::<i16>::assign(
                &mut hole.deref(),
                IterOpsClassicAlgPolicy::__iter_move_4::<i16>(__last),
            );
            SlotBase::<UnalignedSlot<i16>, i16, 1>::inc(&raw mut hole as *mut SlotBase<UnalignedSlot<i16>, i16, 1>);
            UnalignedSlotReference::<i16>::assign_value(&mut __last.deref(), top);
            <UnalignedSlot<i16> as SiftUp<_Compare>>::__sift_up(
                __first,
                hole,
                comp_ref,
                slots::sub::<i16>(hole, __first),
            );
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_i8<_Compare: Copy>(
    __first: UnalignedSlot<i8>,
    mut __last: UnalignedSlot<i8>,
    __comp: *mut _Compare,
    __len: i32,
) where
    UnalignedSlot<i8>: FloydSiftDownI8<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_4::<i8>(__first).to_i8(); // create a hole at __first
        let mut hole = <UnalignedSlot<i8> as FloydSiftDownI8<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        SlotBase::<UnalignedSlot<i8>, i8, 1>::dec::<{ SlotBase::<UnalignedSlot<i8>, i8, 1>::SLOT_DATA_SIZE }>(
            &raw mut __last as *mut SlotBase<UnalignedSlot<i8>, i8, 1>,
        );
        if hole.base.eq(__last.base) {
            UnalignedSlotReference::<i8>::assign_value(&mut hole.deref(), top);
        } else {
            UnalignedSlotReference::<i8>::assign(
                &mut hole.deref(),
                IterOpsClassicAlgPolicy::__iter_move_4::<i8>(__last),
            );
            SlotBase::<UnalignedSlot<i8>, i8, 1>::inc(&raw mut hole as *mut SlotBase<UnalignedSlot<i8>, i8, 1>);
            UnalignedSlotReference::<i8>::assign_value(&mut __last.deref(), top);
            <UnalignedSlot<i8> as SiftUp<_Compare>>::__sift_up(__first, hole, comp_ref, sub_2::<i8>(hole, __first));
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_u8<_Compare: Copy>(
    __first: UnalignedSlot<u8>,
    mut __last: UnalignedSlot<u8>,
    __comp: *mut _Compare,
    __len: i32,
) where
    UnalignedSlot<u8>: FloydSiftDownU8<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_4::<u8>(__first).to_u8(); // create a hole at __first
        let mut hole = <UnalignedSlot<u8> as FloydSiftDownU8<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        SlotBase::<UnalignedSlot<u8>, u8, 1>::dec::<{ SlotBase::<UnalignedSlot<u8>, u8, 1>::SLOT_DATA_SIZE }>(
            &raw mut __last as *mut SlotBase<UnalignedSlot<u8>, u8, 1>,
        );
        if hole.base.eq(__last.base) {
            UnalignedSlotReference::<u8>::assign_value(&mut hole.deref(), top);
        } else {
            UnalignedSlotReference::<u8>::assign(
                &mut hole.deref(),
                IterOpsClassicAlgPolicy::__iter_move_4::<u8>(__last),
            );
            SlotBase::<UnalignedSlot<u8>, u8, 1>::inc(&raw mut hole as *mut SlotBase<UnalignedSlot<u8>, u8, 1>);
            UnalignedSlotReference::<u8>::assign_value(&mut __last.deref(), top);
            <UnalignedSlot<u8> as SiftUp<_Compare>>::__sift_up(__first, hole, comp_ref, sub_2::<u8>(hole, __first));
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_u32<_Compare: Copy>(
    __first: UnalignedSlot<u32>,
    mut __last: UnalignedSlot<u32>,
    __comp: *mut _Compare,
    __len: i32,
) where
    UnalignedSlot<u32>: FloydSiftDownU32<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_4::<u32>(__first).to_u32(); // create a hole at __first
        let mut hole = <UnalignedSlot<u32> as FloydSiftDownU32<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        SlotBase::<UnalignedSlot<u32>, u32, 1>::dec::<{ SLOT_DATA_SIZE_U32 }>(
            &raw mut __last as *mut SlotBase<UnalignedSlot<u32>, u32, 1>,
        );
        if hole.base.eq(__last.base) {
            UnalignedSlotReference::<u32>::assign_value(&mut hole.deref(), top);
        } else {
            UnalignedSlotReference::<u32>::assign(
                &mut hole.deref(),
                IterOpsClassicAlgPolicy::__iter_move_4::<u32>(__last),
            );
            SlotBase::<UnalignedSlot<u32>, u32, 1>::inc(&raw mut hole as *mut SlotBase<UnalignedSlot<u32>, u32, 1>);
            UnalignedSlotReference::<u32>::assign_value(&mut __last.deref(), top);
            <UnalignedSlot<u32> as SiftUp<_Compare>>::__sift_up(
                __first,
                hole,
                comp_ref,
                slots::sub::<u32>(hole, __first),
            );
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_usize<_Compare: Copy>(
    __first: UnalignedSlot<usize>,
    mut __last: UnalignedSlot<usize>,
    __comp: *mut _Compare,
    __len: i32,
) where
    UnalignedSlot<usize>: FloydSiftDownUsizeUnalignedSlot<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_4::<usize>(__first).to_usize(); // create a hole at __first
        let mut hole = <UnalignedSlot<usize> as FloydSiftDownUsizeUnalignedSlot<_Compare>>::__floyd_sift_down(
            __first, comp_ref, __len,
        );
        SlotBase::<UnalignedSlot<usize>, usize, 1>::dec::<{ SLOT_DATA_SIZE_USIZE }>(
            &raw mut __last as *mut SlotBase<UnalignedSlot<usize>, usize, 1>,
        );
        if hole.base.eq(__last.base) {
            UnalignedSlotReference::<usize>::assign_value(&mut hole.deref(), top);
        } else {
            UnalignedSlotReference::<usize>::assign(
                &mut hole.deref(),
                IterOpsClassicAlgPolicy::__iter_move_4::<usize>(__last),
            );
            SlotBase::<UnalignedSlot<usize>, usize, 1>::inc(
                &raw mut hole as *mut SlotBase<UnalignedSlot<usize>, usize, 1>,
            );
            UnalignedSlotReference::<usize>::assign_value(&mut __last.deref(), top);
            <UnalignedSlot<usize> as SiftUp<_Compare>>::__sift_up(
                __first,
                hole,
                comp_ref,
                slots::sub::<usize>(hole, __first),
            );
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_u16<_Compare: Copy>(
    __first: UnalignedSlot<u16>,
    mut __last: UnalignedSlot<u16>,
    __comp: *mut _Compare,
    __len: i32,
) where
    UnalignedSlot<u16>: FloydSiftDownU16<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_4::<u16>(__first).to_u16(); // create a hole at __first
        let mut hole = <UnalignedSlot<u16> as FloydSiftDownU16<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        SlotBase::<UnalignedSlot<u16>, u16, 1>::dec::<{ SlotBase::<UnalignedSlot<u16>, u16, 1>::SLOT_DATA_SIZE }>(
            &raw mut __last as *mut SlotBase<UnalignedSlot<u16>, u16, 1>,
        );
        if hole.base.eq(__last.base) {
            UnalignedSlotReference::<u16>::assign_value(&mut hole.deref(), top);
        } else {
            UnalignedSlotReference::<u16>::assign(
                &mut hole.deref(),
                IterOpsClassicAlgPolicy::__iter_move_4::<u16>(__last),
            );
            SlotBase::<UnalignedSlot<u16>, u16, 1>::inc(&raw mut hole as *mut SlotBase<UnalignedSlot<u16>, u16, 1>);
            UnalignedSlotReference::<u16>::assign_value(&mut __last.deref(), top);
            <UnalignedSlot<u16> as SiftUp<_Compare>>::__sift_up(
                __first,
                hole,
                comp_ref,
                slots::sub::<u16>(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_wrap_iter<T: Copy, _Compare: Copy>(
    __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    __comp: *mut _Compare,
    __len: isize,
) where
    __wrap_iter<*mut T>: FloydSiftDownRarityStateEntry<_Compare> + SiftUpRarityStateEntry<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first); // create a hole at __first
        let mut hole = <__wrap_iter<*mut T> as FloydSiftDownRarityStateEntry<_Compare>>::__floyd_sift_down(
            __first, comp_ref, __len,
        );
        __wrap_iter::<*mut T>::dec(&raw mut __last);
        if eq_wrap_iter::<T>(hole, __last) {
            *hole.deref() = top;
        } else {
            *hole.deref() = *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__last);
            __wrap_iter::<*mut T>::inc(&raw mut hole);
            *__last.deref() = top;
            <__wrap_iter<*mut T> as SiftUpRarityStateEntry<_Compare>>::__sift_up(
                __first,
                hole,
                comp_ref,
                sub_wrap_iter_ptr_ptr::<T>(hole, __first),
            );
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_atomic_slot<T: Copy, U: Copy>(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
    __len: i32,
) where
    Dictionary<T, U>: DetailsAt,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_5(__first).to_u32(); // create a hole at __first
        let mut hole = __floyd_sift_down_atomic_slot::<T, U>(__first, comp_ref, __len);
        SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
            &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
        );
        if hole.base.eq(__last.base) {
            AtomicSlotReference::assign_u32(&mut hole.deref(), top);
        } else {
            AtomicSlotReference::assign(&mut hole.deref(), IterOpsClassicAlgPolicy::__iter_move_5(__last));
            SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut hole as *mut SlotBase<AtomicSlot, u32, 4>);
            AtomicSlotReference::assign_u32(&mut __last.deref(), top);
            __sift_up_atomic_slot::<T, U>(__first, hole, comp_ref, slots_atomic::sub(hole, __first));
        }
    }
}

pub trait SiftUpUsize<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut T, __len: isize);
}

pub trait SiftUpVoid<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut T, __len: isize);
}

pub trait SiftUpRarityStateEntry<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut T, __len: isize);
}

pub trait FloydSiftDownUsize<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: *mut T, __len: isize) -> Self;
}

pub trait FloydSiftDownVoid<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: *mut T, __len: isize) -> Self;
}

pub trait FloydSiftDown<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: *mut T, __len: isize) -> Self;
}

#[cfg(feature = "v8")]
pub trait FloydSiftDownUnalignedSlot<T>: Sized {
    unsafe fn __floyd_sift_down(__first: UnalignedSlot<f64>, __comp: *mut T, __len: i32) -> UnalignedSlot<f64>;
}

#[cfg(feature = "v8")]
pub trait FloydSiftDownF32<T>: Sized {
    unsafe fn __floyd_sift_down(__first: UnalignedSlot<f32>, __comp: *mut T, __len: i32) -> UnalignedSlot<f32>;
}

#[cfg(feature = "v8")]
pub trait FloydSiftDownI32<T>: Sized {
    unsafe fn __floyd_sift_down(__first: UnalignedSlot<i32>, __comp: *mut T, __len: i32) -> UnalignedSlot<i32>;
}

#[cfg(feature = "v8")]
pub trait FloydSiftDownIsize<T>: Sized {
    unsafe fn __floyd_sift_down(__first: UnalignedSlot<isize>, __comp: *mut T, __len: i32) -> UnalignedSlot<isize>;
}

#[cfg(feature = "v8")]
pub trait FloydSiftDownI16<T>: Sized {
    unsafe fn __floyd_sift_down(__first: UnalignedSlot<i16>, __comp: *mut T, __len: i32) -> UnalignedSlot<i16>;
}

#[cfg(feature = "v8")]
pub trait FloydSiftDownI8<T>: Sized {
    unsafe fn __floyd_sift_down(__first: UnalignedSlot<i8>, __comp: *mut T, __len: i32) -> UnalignedSlot<i8>;
}

#[cfg(feature = "v8")]
pub trait FloydSiftDownU8<T>: Sized {
    unsafe fn __floyd_sift_down(__first: UnalignedSlot<u8>, __comp: *mut T, __len: i32) -> UnalignedSlot<u8>;
}

#[cfg(feature = "v8")]
pub trait FloydSiftDownU32<T>: Sized {
    unsafe fn __floyd_sift_down(__first: UnalignedSlot<u32>, __comp: *mut T, __len: i32) -> UnalignedSlot<u32>;
}

#[cfg(feature = "v8")]
pub trait FloydSiftDownUsizeUnalignedSlot<T>: Sized {
    unsafe fn __floyd_sift_down(__first: UnalignedSlot<usize>, __comp: *mut T, __len: i32) -> UnalignedSlot<usize>;
}

#[cfg(feature = "v8")]
pub trait FloydSiftDownU16<T>: Sized {
    unsafe fn __floyd_sift_down(__first: UnalignedSlot<u16>, __comp: *mut T, __len: i32) -> UnalignedSlot<u16>;
}

pub trait FloydSiftDownRarityStateEntry<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: *mut T, __len: isize) -> Self;
}

#[cfg(feature = "v8")]
impl<_Compare: Copy> PopHeap<_Compare> for UnalignedSlot<f64>
where
    Self: FloydSiftDownUnalignedSlot<_Compare> + SiftUp<_Compare>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: i32) {
        __pop_heap_f64::<_Compare>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
impl<_Compare: Copy> PopHeap<_Compare> for UnalignedSlot<f32>
where
    Self: FloydSiftDownF32<_Compare> + SiftUp<_Compare>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: i32) {
        __pop_heap_f32::<_Compare>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
impl<_Compare: Copy> PopHeap<_Compare> for UnalignedSlot<i32>
where
    Self: FloydSiftDownI32<_Compare> + SiftUp<_Compare>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: i32) {
        __pop_heap_i32::<_Compare>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
impl<_Compare: Copy> PopHeap<_Compare> for UnalignedSlot<isize>
where
    Self: FloydSiftDownIsize<_Compare> + SiftUp<_Compare>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: i32) {
        __pop_heap_isize::<_Compare>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
impl<_Compare: Copy> PopHeap<_Compare> for UnalignedSlot<i16>
where
    Self: FloydSiftDownI16<_Compare> + SiftUp<_Compare>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: i32) {
        __pop_heap_i16::<_Compare>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
impl<_Compare: Copy> PopHeap<_Compare> for UnalignedSlot<i8>
where
    Self: FloydSiftDownI8<_Compare> + SiftUp<_Compare>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: i32) {
        __pop_heap_i8::<_Compare>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
impl<_Compare: Copy> PopHeap<_Compare> for UnalignedSlot<u8>
where
    Self: FloydSiftDownU8<_Compare> + SiftUp<_Compare>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: i32) {
        __pop_heap_u8::<_Compare>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
impl<_Compare: Copy> PopHeap<_Compare> for UnalignedSlot<u32>
where
    Self: FloydSiftDownU32<_Compare> + SiftUp<_Compare>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: i32) {
        __pop_heap_u32::<_Compare>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
impl<_Compare: Copy> PopHeap<_Compare> for UnalignedSlot<usize>
where
    Self: FloydSiftDownUsizeUnalignedSlot<_Compare> + SiftUp<_Compare>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: i32) {
        __pop_heap_usize::<_Compare>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
impl<_Compare: Copy> PopHeap<_Compare> for UnalignedSlot<u16>
where
    Self: FloydSiftDownU16<_Compare> + SiftUp<_Compare>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: i32) {
        __pop_heap_u16::<_Compare>(__first, __last, __comp, __len)
    }
}

impl<T: Copy> PopHeapRarityStateEntry<less<T>> for __wrap_iter<*mut T>
where
    Self: FloydSiftDownRarityStateEntry<less<T>> + SiftUpRarityStateEntry<less<T>>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut less<T>, __len: isize) {
        __pop_heap_wrap_iter::<T, less<T>>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut *mut InliningTree> as PopHeapRarityStateEntry<TreeNodeOrdering>: __pop_heap(__first: Self, __last: Self, __comp: *mut TreeNodeOrdering, __len: isize) = __pop_heap_wrap_iter::<*mut InliningTree, TreeNodeOrdering>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut DelayedEntry> as PopHeapRarityStateEntry<DelayedEntryCompare>: __pop_heap(__first: Self, __last: Self, __comp: *mut DelayedEntryCompare, __len: isize) = __pop_heap_delayed_entry_compare);

pub trait PopHeapRarityStateEntry<_Compare>: Sized {
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: isize);
}

#[inline]
pub unsafe fn pop_heap<T: Copy, _Compare: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    mut __comp: _Compare,
) where
    __wrap_iter<*mut T>: PopHeapRarityStateEntry<_Compare>,
{
    let len = sub_wrap_iter_ptr_ptr::<T>(__last, __first);
    <__wrap_iter<*mut T> as PopHeapRarityStateEntry<_Compare>>::__pop_heap(__first, __last, &raw mut __comp, len);
}

impl<_Compare: Copy, T: Copy> queue::PopHeap<_Compare> for __wrap_iter<*mut T>
where
    Self: PopHeapRarityStateEntry<_Compare>,
{
    #[inline(always)]
    unsafe fn pop_heap(__first: Self, __last: Self, __comp: _Compare) {
        pop_heap::<T, _Compare>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut *mut MaglevCallSiteInfo as queue::PopHeap<MaglevCallSiteInfoCompare>: pop_heap(__first: Self, __last: Self, __comp: MaglevCallSiteInfoCompare) = algorithm::pop_heap);

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_up_wasm_code(
    __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(ptr);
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
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_2<T: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<T>(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move::<T>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(ptr, &raw const t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_ptr<T: Copy>(
    __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up<T: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<T>(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move::<T>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_up_atomic_slot<T: Copy, U: Copy>(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
    mut __len: i32,
) where
    Dictionary<T, U>: DetailsAt,
{
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.base.add(__len as u32);
        if EnumIndexComparator::<T>::call::<U>(
            __comp,
            ptr.deref().to_u32(),
            (*SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
            ))
            .deref()
            .to_u32(),
        ) {
            let t = IterOpsClassicAlgPolicy::__iter_move_5(__last).to_u32();
            loop {
                AtomicSlotReference::assign(&mut __last.deref(), IterOpsClassicAlgPolicy::__iter_move_5(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.add(__len as u32);
                if !EnumIndexComparator::<T>::call::<U>(__comp, ptr.deref().to_u32(), t) {
                    break;
                }
            }
            AtomicSlotReference::assign_u32(&mut __last.deref(), t);
        }
    }
}

#[cfg(feature = "redline")]
rt::forward!(*mut vector<usize, allocator<usize>> as SiftUpUsize<DataflowReducerReduceClosure>: __sift_up(__first: Self, __last: Self, __comp: *mut DataflowReducerReduceClosure, __len: isize) = __sift_up_reduce_closure);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<*const rt::c_void, *const rt::c_void> as SiftUpVoid<GetNodeBoundsClosure>: __sift_up(__first: Self, __last: Self, __comp: *mut GetNodeBoundsClosure, __len: isize) = __sift_up_void);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as SiftUpPtr<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>, __len: isize) = __sift_up_2::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as SiftUpPtr<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>, __len: isize) = __sift_up_2::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as SiftUpPtr<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>, __len: isize) = __sift_up_2::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as SiftUpVoid<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>, __len: isize) = __sift_up_break_location);

impl<T: Copy> SiftUpPtr<Option<unsafe fn(*const T, *const T) -> bool>> for *mut *mut T {
    #[inline(always)]
    unsafe fn __sift_up(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
        __len: isize,
    ) {
        __sift_up_ptr::<T>(__first, __last, __comp, __len)
    }
}

rt::forward!(*mut f64 as SiftUpPtr<Option<unsafe fn(f64, f64) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(f64, f64) -> bool>, __len: isize) = __sift_up::<f64>);
rt::forward!(*mut f32 as SiftUpPtr<Option<unsafe fn(f32, f32) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(f32, f32) -> bool>, __len: isize) = __sift_up::<f32>);
rt::forward!(*mut i32 as SiftUpPtr<Option<unsafe fn(i32, i32) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i32, i32) -> bool>, __len: isize) = __sift_up::<i32>);
rt::forward!(*mut isize as SiftUpPtr<Option<unsafe fn(isize, isize) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(isize, isize) -> bool>, __len: isize) = __sift_up::<isize>);
rt::forward!(*mut i16 as SiftUpPtr<Option<unsafe fn(i16, i16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i16, i16) -> bool>, __len: isize) = __sift_up::<i16>);
rt::forward!(*mut i8 as SiftUpPtr<Option<unsafe fn(i8, i8) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i8, i8) -> bool>, __len: isize) = __sift_up::<i8>);
rt::forward!(*mut u8 as SiftUpPtr<Option<unsafe fn(u8, u8) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u8, u8) -> bool>, __len: isize) = __sift_up::<u8>);
rt::forward!(*mut u32 as SiftUpPtr<Option<unsafe fn(u32, u32) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u32, u32) -> bool>, __len: isize) = __sift_up::<u32>);
rt::forward!(*mut usize as SiftUpPtr<Option<unsafe fn(usize, usize) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: isize) = __sift_up::<usize>);
rt::forward!(*mut u16 as SiftUpPtr<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up::<u16>);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f64> as SiftUp<Option<unsafe fn(f64, f64) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(f64, f64) -> bool>, __len: i32) = __sift_up_f64_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f32> as SiftUp<Option<unsafe fn(f32, f32) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(f32, f32) -> bool>, __len: i32) = __sift_up_f32_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i32> as SiftUp<Option<unsafe fn(i32, i32) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i32, i32) -> bool>, __len: i32) = __sift_up_i32_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<isize> as SiftUp<Option<unsafe fn(isize, isize) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(isize, isize) -> bool>, __len: i32) = __sift_up_isize_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i16> as SiftUp<Option<unsafe fn(i16, i16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i16, i16) -> bool>, __len: i32) = __sift_up_i16_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i8> as SiftUp<Option<unsafe fn(i8, i8) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i8, i8) -> bool>, __len: i32) = __sift_up_i8_unaligned_slot_fn);
#[cfg(feature = "testing")]
rt::forward!(*mut pair<u32, u32> as SiftUpVoid<Option<unsafe fn(usize, usize) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: isize) = __sift_up_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u8> as SiftUp<Option<unsafe fn(u8, u8) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u8, u8) -> bool>, __len: i32) = __sift_up_u8_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u32> as SiftUp<Option<unsafe fn(u32, u32) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u32, u32) -> bool>, __len: i32) = __sift_up_u32_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<usize> as SiftUp<Option<unsafe fn(usize, usize) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: i32) = __sift_up_usize_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut f64 as SiftUpPtr<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_f64_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut f32 as SiftUpPtr<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_f32_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as SiftUpPtr<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_i32_ptr_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut isize as SiftUpPtr<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_isize_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut i16 as SiftUpPtr<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_i16_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut i8 as SiftUpPtr<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_i8_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as SiftUpPtr<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_u8_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as SiftUpPtr<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_u32_ptr_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as SiftUpPtr<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_usize_ptr);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u16> as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: i32) = __sift_up_u16_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as SiftUpPtr<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: isize) = __sift_up_compilation_dependency);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as SiftUpVoid<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: isize) = __sift_up_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(*mut string as SiftUpUsize<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: isize) = __sift_up_string_2);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as SiftUpVoid<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: isize) = __sift_up_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as SiftUpPtr<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: isize) = __sift_up_snapshot_scope_id);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as SiftUpPtr<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: isize) = __sift_up_object);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f64> as SiftUp<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: i32) = __sift_up_f64_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f32> as SiftUp<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: i32) = __sift_up_f32_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i32> as SiftUp<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: i32) = __sift_up_i32_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<isize> as SiftUp<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: i32) = __sift_up_isize_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i16> as SiftUp<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: i32) = __sift_up_i16_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i8> as SiftUp<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: i32) = __sift_up_i8_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u8> as SiftUp<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: i32) = __sift_up_u8_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u32> as SiftUp<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: i32) = __sift_up_u32_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<usize> as SiftUp<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: i32) = __sift_up_usize_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u16> as SiftUp<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: i32) = __sift_up_u16_void);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as SiftUpPtr<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: isize) = __sift_up_object_data_ptr);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut RarityStateEntry> as SiftUpRarityStateEntry<less<RarityStateEntry>>: __sift_up(__first: Self, __last: Self, __comp: *mut less<RarityStateEntry>, __len: isize) = __sift_up_rarity_state_entry);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut BigUnit> as SiftUpRarityStateEntry<less<BigUnit>>: __sift_up(__first: Self, __last: Self, __comp: *mut less<BigUnit>, __len: isize) = __sift_up_big_unit);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut NonblockingPriorityUnit> as SiftUpRarityStateEntry<less<NonblockingPriorityUnit>>: __sift_up(__first: Self, __last: Self, __comp: *mut less<NonblockingPriorityUnit>, __len: isize) = __sift_up_nonblocking_priority_unit);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut Capture as SiftUpPtr<CaptureIndexLess>: __sift_up(__first: Self, __last: Self, __comp: *mut CaptureIndexLess, __len: isize) = __sift_up_capture);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut LiveRange as SiftUpPtr<InactiveLiveRangeOrdering>: __sift_up(__first: Self, __last: Self, __comp: *mut InactiveLiveRangeOrdering, __len: isize) = __sift_up_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut TopLevelLiveRange as SiftUpPtr<LiveRangeOrdering>: __sift_up(__first: Self, __last: Self, __comp: *mut LiveRangeOrdering, __len: isize) = __sift_up_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut MaglevCallSiteInfo as SiftUpPtr<MaglevCallSiteInfoCompare>: __sift_up(__first: Self, __last: Self, __comp: *mut MaglevCallSiteInfoCompare, __len: isize) = __sift_up_maglev_call_site_info);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut *mut InliningTree> as SiftUpRarityStateEntry<TreeNodeOrdering>: __sift_up(__first: Self, __last: Self, __comp: *mut TreeNodeOrdering, __len: isize) = __sift_up_inlining_tree);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut DelayedEntry> as SiftUpRarityStateEntry<DelayedEntryCompare>: __sift_up(__first: Self, __last: Self, __comp: *mut DelayedEntryCompare, __len: isize) = __sift_up_delayed_entry);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as SiftUpPtr<greater<i32>>: __sift_up(__first: Self, __last: Self, __comp: *mut greater<i32>, __len: isize) = __sift_up_i32_ptr_i32_greater);

#[inline]
pub unsafe fn __push_heap<T: Copy, _Compare: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __comp: *mut _Compare,
) where
    __wrap_iter<*mut T>: SiftUpRarityStateEntry<_Compare>,
{
    let len = sub_wrap_iter_ptr_ptr::<T>(__last, __first);
    <__wrap_iter<*mut T> as SiftUpRarityStateEntry<_Compare>>::__sift_up(__first, __last, __comp, len);
}

impl<_Compare: Copy, T: Copy> PushHeap<_Compare> for __wrap_iter<*mut T>
where
    Self: SiftUpRarityStateEntry<_Compare>,
{
    #[inline(always)]
    unsafe fn __push_heap(__first: Self, __last: Self, __comp: *mut _Compare) {
        __push_heap::<T, _Compare>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut *mut MaglevCallSiteInfo as PushHeap<MaglevCallSiteInfoCompare>: __push_heap(__first: Self, __last: Self, __comp: *mut MaglevCallSiteInfoCompare) = algorithm::__push_heap);

pub trait PushHeap<_Compare>: Sized {
    unsafe fn __push_heap(__first: Self, __last: Self, __comp: *mut _Compare);
}

#[inline]
pub unsafe fn push_heap<_RandomAccessIterator: Copy, _Compare: Copy>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
    mut __comp: _Compare,
) where
    _RandomAccessIterator: PushHeap<_Compare>,
{
    <_RandomAccessIterator as PushHeap<_Compare>>::__push_heap(__first, __last, &raw mut __comp);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __any_of {
    pub _empty: u8,
}

pub const ANY_OF: __any_of = __any_of { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __equal {
    pub _empty: u8,
}

pub const EQUAL: __equal = __equal { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fill {
    pub _empty: u8,
}

impl __fill {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call<const N: usize>(
        self,
        __range: *mut [StubCacheEntry; N],
        __value: *const StubCacheEntry,
    ) -> *mut StubCacheEntry {
        self.call_ptr(BEGIN.call::<StubCacheEntry, N>(__range), END.call::<StubCacheEntry, N>(__range), __value)
    }
}

pub const FILL: __fill = __fill { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lower_bound {
    pub _empty: u8,
}

pub const LOWER_BOUND: __lower_bound = __lower_bound { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __max_element {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
rt::forward!(MaxElementCallClosure as CallWithOps<isize, isize, bool, *mut isize, *mut isize, (), 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, __lhs: isize, __rhs: isize) -> bool = Self::call);

pub const MAX_ELEMENT: __max_element = __max_element { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __min_element {
    pub _empty: u8,
}

pub const MIN_ELEMENT: __min_element = __min_element { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __sort {
    pub _empty: u8,
}

impl __sort {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call<T: Copy, _Comp: Copy, _Proj: Copy>(
        self,
        __r: *mut ZoneVector<T>,
        mut __comp: _Comp,
        mut __proj: _Proj,
    ) -> *mut T
    where
        Self: SortFnImpl<T, _Comp, _Proj, *mut T>,
    {
        <Self as SortFnImpl<T, _Comp, _Proj, *mut T>>::__sort_fn_impl(
            BEGIN.call_2::<*mut ZoneVector<T>, *mut T, T>(__r),
            END.call_2::<*mut ZoneVector<T>, *mut T, T>(__r),
            &raw mut __comp,
            &raw mut __proj,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__sort as SortFnImpl<i32, greater<i32>, identity, *mut i32>: __sort_fn_impl(__first: *mut i32, __last: *mut i32, __comp: *mut greater<i32>, __proj: *mut identity) -> *mut i32 = Self::__sort_fn_impl_i32);
#[cfg(feature = "v8")]
rt::forward!(__sort as SortFnImpl<LoopInfo, RangesLess, rt::MemberFn, *mut LoopInfo>: __sort_fn_impl(__first: *mut LoopInfo, __last: *mut LoopInfo, __comp: *mut RangesLess, __proj: *mut rt::MemberFn) -> *mut LoopInfo = Self::__sort_fn_impl_loop_info);

pub trait SortFnImpl<T, _Comp, _Proj, _Iter>: Sized {
    unsafe fn __sort_fn_impl(__first: _Iter, __last: _Iter, __comp: *mut _Comp, __proj: *mut _Proj) -> _Iter;
}

pub const SORT: __sort = __sort { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __transform {
    pub _empty: u8,
}

pub const TRANSFORM: __transform = __transform { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __upper_bound {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
rt::forward!(UpperBoundCallClosure as CallWithOps<i32, i32, bool, i32, i32, (), 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, __lhs: i32, __rhs: i32) -> bool = Self::call);

pub const UPPER_BOUND: __upper_bound = __upper_bound { _empty: 0 };

#[inline]
pub unsafe fn remove<T: Copy>(
    mut __first: __wrap_iter<*mut *mut T>,
    __last: __wrap_iter<*mut *mut T>,
    __value: *const *mut T,
) -> __wrap_iter<*mut *mut T> {
    __first = find_wrap_iter::<*mut *mut T, *mut T>(__first, __last, __value);
    if !eq_wrap_iter::<*mut T>(__first, __last) {
        let mut i = __first;
        while !eq_wrap_iter::<*mut T>(*__wrap_iter::<*mut *mut T>::inc(&raw mut i), __last) {
            if *i.deref() != *__value {
                *__first.deref() = *i.deref();
                __wrap_iter::<*mut *mut T>::inc(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __pred: impl Fn(f64) -> bool + Copy,
) -> __wrap_iter<*mut f64> {
    __first = find_if_f64(__first, __last, __pred);
    if !eq_wrap_iter::<f64>(__first, __last) {
        let mut i = __first;
        while !eq_wrap_iter::<f64>(*__wrap_iter::<*mut f64>::inc(&raw mut i), __last) {
            if !__pred(*i.deref()) {
                *__first.deref() = *i.deref();
                __wrap_iter::<*mut f64>::inc(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_f32(
    mut __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    __pred: impl Fn(f32) -> bool + Copy,
) -> __wrap_iter<*mut f32> {
    __first = find_if_f32(__first, __last, __pred);
    if !eq_wrap_iter::<f32>(__first, __last) {
        let mut i = __first;
        while !eq_wrap_iter::<f32>(*__wrap_iter::<*mut f32>::inc(&raw mut i), __last) {
            if !__pred(*i.deref()) {
                *__first.deref() = *i.deref();
                __wrap_iter::<*mut f32>::inc(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn replace(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __old_value: *const i8,
    __new_value: *const i8,
) {
    while !eq_wrap_iter::<i8>(__first, __last) {
        if *__first.deref() == *__old_value {
            *__first.deref() = *__new_value;
        }
        __wrap_iter::<*mut i8>::inc(&raw mut __first);
    }
}

pub trait IterSwapMut<T, _Iter1, _Iter2>: Sized {
    unsafe fn iter_swap(__a: T, __b: T);
}

#[inline]
pub unsafe fn __reverse_impl<T: Copy>(mut __first: *mut T, mut __last: *mut T, p3: random_access_iterator_tag)
where
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_ptr<T: Copy>(
    mut __first: __wrap_iter<*mut *const T>,
    mut __last: __wrap_iter<*mut *const T>,
    p3: random_access_iterator_tag,
) {
    if !eq_wrap_iter::<*const T>(__first, __last) {
        while lt_strong_ordering(
            {
                let p = __wrap_iter::<*mut *const T>::dec(&raw mut __last) as *const __wrap_iter<*mut *const T>;
                cmp_ptr::<*const T>(__first, *p)
            },
            CmpUnspecifiedParam { _empty: 0 },
        ) {
            IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut *const T>>(__first, __last);
            __wrap_iter::<*mut *const T>::inc(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_wrap_iter<T: Copy>(
    mut __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    p3: random_access_iterator_tag,
) where
    IterOpsClassicAlgPolicy: IterSwapMut<__wrap_iter<*mut T>, *mut __wrap_iter<*mut T>, *mut __wrap_iter<*mut T>>,
{
    if !eq_wrap_iter::<T>(__first, __last) {
        while lt_strong_ordering_2(
            {
                let p = __wrap_iter::<*mut T>::dec(&raw mut __last) as *const __wrap_iter<*mut T>;
                cmp_ptr::<T>(__first, *p)
            },
            CmpUnspecifiedParam { _empty: 0 },
        ) {
            <IterOpsClassicAlgPolicy as IterSwapMut<
                __wrap_iter<*mut T>,
                *mut __wrap_iter<*mut T>,
                *mut __wrap_iter<*mut T>,
            >>::iter_swap(__first, __last);
            __wrap_iter::<*mut T>::inc(&raw mut __first);
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __reverse_impl_2<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    p3: random_access_iterator_tag,
) where
    SlotBase<UnalignedSlot<T>, T, 1>: Inc<UnalignedSlot<T>>,
{
    if __first.base.ne(__last.base) {
        while {
            let a = (*SlotBase::<UnalignedSlot<T>, T, 1>::dec::<N>(
                &raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>,
            ))
            .base;
            __first.base.lt(a)
        } {
            IterOpsClassicAlgPolicy::iter_swap::<UnalignedSlot<T>>(__first, __last);
            <SlotBase<UnalignedSlot<T>, T, 1> as Inc<UnalignedSlot<T>>>::inc(
                &raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>,
            );
        }
    }
}

impl<T: Copy> ReverseImpl<0> for *mut T
where
    IterOpsClassicAlgPolicy: IterSwapMut<Self, *mut Self, *mut Self>,
{
    #[inline(always)]
    unsafe fn __reverse_impl(__first: Self, __last: Self, p3: random_access_iterator_tag) {
        __reverse_impl::<T>(__first, __last, p3)
    }
}

impl<T: Copy> ReverseImpl<0> for __wrap_iter<*mut T>
where
    IterOpsClassicAlgPolicy: IterSwapMut<Self, *mut Self, *mut Self>,
{
    #[inline(always)]
    unsafe fn __reverse_impl(__first: Self, __last: Self, p3: random_access_iterator_tag) {
        __reverse_impl_wrap_iter::<T>(__first, __last, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> ReverseImpl<N> for UnalignedSlot<T>
where
    SlotBase<Self, T, 1>: Inc<Self>,
{
    #[inline(always)]
    unsafe fn __reverse_impl(__first: Self, __last: Self, p3: random_access_iterator_tag) {
        __reverse_impl_2::<T, N>(__first, __last, p3)
    }
}

pub trait ReverseImpl<const N: usize>: Sized {
    unsafe fn __reverse_impl(__first: Self, __last: Self, p3: random_access_iterator_tag);
}

#[inline]
pub unsafe fn __reverse<_BidirectionalIterator: Copy, const N: usize>(
    __first: _BidirectionalIterator,
    __last: _BidirectionalIterator,
) where
    _BidirectionalIterator: ReverseImpl<N>,
{
    <_BidirectionalIterator as ReverseImpl<N>>::__reverse_impl(
        __first,
        __last,
        rt::zeroed!(random_access_iterator_tag),
    );
}

#[inline]
pub unsafe fn __reverse_ptr_ptr___wrap_iter<T: Copy>(
    __first: __wrap_iter<*mut *const T>,
    __last: __wrap_iter<*mut *const T>,
) {
    __reverse_impl_ptr::<T>(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn reverse<_BidirectionalIterator: Copy, const N: usize>(
    __first: _BidirectionalIterator,
    __last: _BidirectionalIterator,
) where
    _BidirectionalIterator: ReverseImpl<N>,
{
    __reverse::<_BidirectionalIterator, N>(__first, __last);
}

#[inline]
pub unsafe fn reverse_ptr_ptr___wrap_iter<T: Copy>(
    __first: __wrap_iter<*mut *const T>,
    __last: __wrap_iter<*mut *const T>,
) {
    __reverse_ptr_ptr___wrap_iter::<T>(__first, __last);
}

#[inline]
pub unsafe fn __rotate_left_ptr___wrap_iter<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
) -> __wrap_iter<*mut T> {
    let tmp = *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first);
    let lm1 = __move::<__wrap_iter<*mut T>, __wrap_iter<*mut T>>(
        IterOpsClassicAlgPolicy::next_mut::<__wrap_iter<*mut T>>(__first, 1),
        __last,
        __first,
    )
    .__out;
    *lm1.deref() = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_left<T: Copy>(__first: *mut T, __last: *mut T) -> *mut T {
    let tmp = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first);
    let lm1 = __move::<*mut T, *mut T>(IterOpsClassicAlgPolicy::next_mut::<*mut T>(__first, 1), __last, __first).__out;
    *lm1 = tmp;
    lm1
}

#[cfg(feature = "tests")]
rt::forward!(*mut i8 as RotateLeft: __rotate_left(__first: Self, __last: Self) -> Self = crate::test_::shared::copies::lib::algorithm::__rotate_left);

impl<T: Copy> RotateLeft for *mut *mut T {
    #[inline(always)]
    unsafe fn __rotate_left(__first: Self, __last: Self) -> Self { __rotate_left::<*mut T>(__first, __last) }
}

#[cfg(feature = "v8")]
rt::forward!(*mut SwitchOpCase as RotateLeft: __rotate_left(__first: Self, __last: Self) -> Self = __rotate_left::<SwitchOpCase>);

#[inline]
pub unsafe fn __rotate_right_ptr___wrap_iter<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
) -> __wrap_iter<*mut T> {
    let lm1 = IterOpsClassicAlgPolicy::prev::<__wrap_iter<*mut T>>(__last, 1);
    let tmp = *IterOpsClassicAlgPolicy::__iter_move_2::<T>(lm1);
    let fp1 = __move_backward::<__wrap_iter<*mut T>, __wrap_iter<*mut T>>(__first, lm1, __last).__out;
    *__first.deref() = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_right<T: Copy>(__first: *mut T, __last: *mut T) -> *mut T {
    let lm1 = IterOpsClassicAlgPolicy::prev::<*mut T>(__last, 1);
    let tmp = *IterOpsClassicAlgPolicy::__iter_move::<T>(lm1);
    let fp1 = __move_backward::<*mut T, *mut T>(__first, lm1, __last).__out;
    *__first = tmp;
    fp1
}

#[cfg(feature = "tests")]
rt::forward!(*mut i8 as RotateRight: __rotate_right(__first: Self, __last: Self) -> Self = crate::test_::shared::copies::lib::algorithm::__rotate_right);

impl<T: Copy> RotateRight for *mut *mut T {
    #[inline(always)]
    unsafe fn __rotate_right(__first: Self, __last: Self) -> Self { __rotate_right::<*mut T>(__first, __last) }
}

#[cfg(feature = "v8")]
rt::forward!(*mut SwitchOpCase as RotateRight: __rotate_right(__first: Self, __last: Self) -> Self = __rotate_right::<SwitchOpCase>);

#[inline]
pub unsafe fn __rotate_forward<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut pair<T, U>>,
    mut __middle: __wrap_iter<*mut pair<T, U>>,
    __last: __wrap_iter<*mut pair<T, U>>,
) -> __wrap_iter<*mut pair<T, U>>
where
    IterOpsClassicAlgPolicy: IterSwapBuilderSlot<T, U, *mut __wrap_iter<*mut pair<T, U>>>,
{
    let mut i = __middle;
    loop {
        <IterOpsClassicAlgPolicy as IterSwapBuilderSlot<T, U, *mut __wrap_iter<*mut pair<T, U>>>>::iter_swap(
            __first, i,
        );
        __wrap_iter::<*mut pair<T, U>>::inc(&raw mut __first);
        if eq_wrap_iter::<pair<T, U>>(*__wrap_iter::<*mut pair<T, U>>::inc(&raw mut i), __last) {
            break;
        }
        if eq_wrap_iter::<pair<T, U>>(__first, __middle) {
            __middle = i;
        }
    }
    let r = __first;
    if !eq_wrap_iter::<pair<T, U>>(__first, __middle) {
        i = __middle;
        loop {
            <IterOpsClassicAlgPolicy as IterSwapBuilderSlot<T, U, *mut __wrap_iter<*mut pair<T, U>>>>::iter_swap(
                __first, i,
            );
            __wrap_iter::<*mut pair<T, U>>::inc(&raw mut __first);
            if eq_wrap_iter::<pair<T, U>>(*__wrap_iter::<*mut pair<T, U>>::inc(&raw mut i), __last) {
                if eq_wrap_iter::<pair<T, U>>(__first, __middle) {
                    break;
                }
                i = __middle;
            } else if eq_wrap_iter::<pair<T, U>>(__first, __middle) {
                __middle = i;
            }
        }
    }
    r
}

impl<T: Copy, U: Copy> RotateForward for __wrap_iter<*mut pair<T, U>>
where
    IterOpsClassicAlgPolicy: IterSwapBuilderSlot<T, U, *mut Self>,
{
    #[inline(always)]
    unsafe fn __rotate_forward(__first: Self, __middle: Self, __last: Self) -> Self {
        __rotate_forward::<T, U>(__first, __middle, __last)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut pair<i32, *mut Node> as RotateForward: __rotate_forward(__first: Self, __middle: Self, __last: Self) -> Self = algorithm::__rotate_forward);

#[inline]
pub unsafe fn __rotate_random_access<T: Copy>(mut __first: *mut T, __middle: *mut T, __sent: *mut T) -> *mut T {
    let mut left = IterOpsClassicAlgPolicy::distance::<*mut T>(__first, __middle);
    let mut right = IterOpsClassicAlgPolicy::distance::<*mut T>(__middle, __sent);
    let last = __first.offset(right);
    let mut min_len = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges_ptr::<T>(__first, __first.offset(left), __first.offset(left));
                __first = __first.offset(left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges_ptr::<T>(
                    __first.offset(left.wrapping_sub(right)),
                    __first.offset(left),
                    __first.offset(left),
                );
                left = left.wrapping_sub(right);
                if left <= right {
                    break;
                }
            }
            min_len = left;
        }
    }
    last
}

#[inline]
pub unsafe fn __rotate_random_access_ptr___wrap_iter<T: Copy>(
    mut __first: __wrap_iter<*mut T>,
    __middle: __wrap_iter<*mut T>,
    __sent: __wrap_iter<*mut T>,
) -> __wrap_iter<*mut T> {
    let mut left = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut T>>(__first, __middle);
    let mut right = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut T>>(__middle, __sent);
    let last = __first.add(right);
    let mut min_len = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges::<T>(__first, __first.add(left), __first.add(left));
                __wrap_iter::<*mut T>::add_assign(&raw mut __first, left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges::<T>(__first.add(left.wrapping_sub(right)), __first.add(left), __first.add(left));
                left = left.wrapping_sub(right);
                if left <= right {
                    break;
                }
            }
            min_len = left;
        }
    }
    last
}

pub trait RotateLeft: Sized {
    unsafe fn __rotate_left(__first: Self, __last: Self) -> Self;
}

pub trait RotateRight: Sized {
    unsafe fn __rotate_right(__first: Self, __last: Self) -> Self;
}

pub trait RotateForward: Sized {
    unsafe fn __rotate_forward(__first: Self, __middle: Self, __last: Self) -> Self;
}

#[inline]
pub unsafe fn __rotate_impl_ptr<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    p4: random_access_iterator_tag,
) -> *mut T
where
    *mut T: RotateLeft + RotateRight,
{
    if IterOpsClassicAlgPolicy::next_mut::<*mut T>(__first, 1) == __middle {
        return <*mut T as RotateLeft>::__rotate_left(__first, __last);
    }
    if IterOpsClassicAlgPolicy::next_mut::<*mut T>(__middle, 1) == __last {
        return <*mut T as RotateRight>::__rotate_right(__first, __last);
    }
    __rotate_random_access::<T>(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_impl_2<_RandomAccessIterator: Copy>(
    __first: _RandomAccessIterator,
    __middle: _RandomAccessIterator,
    __last: _RandomAccessIterator,
    p4: random_access_iterator_tag,
) -> _RandomAccessIterator
where
    _RandomAccessIterator: RotateForward,
{
    <_RandomAccessIterator as RotateForward>::__rotate_forward(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_impl<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __middle: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    p4: random_access_iterator_tag,
) -> __wrap_iter<*mut T> {
    if eq_wrap_iter::<T>(IterOpsClassicAlgPolicy::next_mut::<__wrap_iter<*mut T>>(__first, 1), __middle) {
        return __rotate_left_ptr___wrap_iter::<T>(__first, __last);
    }
    if eq_wrap_iter::<T>(IterOpsClassicAlgPolicy::next_mut::<__wrap_iter<*mut T>>(__middle, 1), __last) {
        return __rotate_right_ptr___wrap_iter::<T>(__first, __last);
    }
    __rotate_random_access_ptr___wrap_iter::<T>(__first, __middle, __last)
}

#[cfg(feature = "tests")]
rt::forward!(*mut i8 as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl_ptr::<i8>);

impl<T: Copy> RotateImpl for *mut *mut T {
    #[inline(always)]
    unsafe fn __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self {
        __rotate_impl_ptr::<*mut T>(__first, __middle, __last, p4)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut SwitchOpCase as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl_ptr::<SwitchOpCase>);

impl<T: Copy, U: Copy> RotateImpl for __wrap_iter<*mut pair<T, U>>
where
    IterOpsClassicAlgPolicy: IterSwapBuilderSlot<T, U, *mut Self>,
{
    #[inline(always)]
    unsafe fn __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self {
        __rotate_impl_2::<__wrap_iter<*mut pair<T, U>>>(__first, __middle, __last, p4)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut pair<i32, *mut Node> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl_2::<*mut pair<i32, *mut Node>>);
#[cfg(feature = "testing")]
rt::forward!(__wrap_iter<*mut *mut TestInfo> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl::<*mut TestInfo>);
rt::forward!(__wrap_iter<*mut u32> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl::<u32>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut CaseInfo> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl::<CaseInfo>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut WasmExport> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl::<WasmExport>);

pub trait RotateImpl: Sized {
    unsafe fn __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self;
}

#[inline]
pub unsafe fn __rotate_ptr<T: Copy>(__first: *mut T, __middle: *mut T, __last: *mut T) -> pair<*mut T, *mut T>
where
    *mut T: RotateImpl,
{
    let last_iter = IterOpsClassicAlgPolicy::next::<*mut T>(__middle, __last);
    if __first == __middle {
        return pair::with_u1(last_iter, last_iter);
    }
    if __middle == __last {
        return pair::with_u1(__first, last_iter);
    }
    let result =
        <*mut T as RotateImpl>::__rotate_impl(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair::with_u1(result, last_iter)
}

#[inline]
pub unsafe fn __rotate<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __middle: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
) -> pair<__wrap_iter<*mut T>, __wrap_iter<*mut T>>
where
    __wrap_iter<*mut T>: RotateImpl,
{
    let last_iter = IterOpsClassicAlgPolicy::next::<__wrap_iter<*mut T>>(__middle, __last);
    if eq_wrap_iter::<T>(__first, __middle) {
        return pair::with_u1(last_iter, last_iter);
    }
    if eq_wrap_iter::<T>(__middle, __last) {
        return pair::with_u1(__first, last_iter);
    }
    let result = <__wrap_iter<*mut T> as RotateImpl>::__rotate_impl(
        __first,
        __middle,
        last_iter,
        rt::zeroed!(random_access_iterator_tag),
    );
    pair::with_u1(result, last_iter)
}

#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<*mut *const ExternMacro> as Rotate: __rotate(__first: Self, __middle: Self, __last: Self) -> pair<__wrap_iter<*mut *const ExternMacro>, __wrap_iter<*mut *const ExternMacro>> = crate::src::torque::copies::lib::algorithm::__rotate);

impl<T: Copy, U: Copy> Rotate for __wrap_iter<*mut pair<T, U>>
where
    IterOpsClassicAlgPolicy: IterSwapBuilderSlot<T, U, *mut Self>,
{
    #[inline(always)]
    unsafe fn __rotate(
        __first: Self,
        __middle: Self,
        __last: Self,
    ) -> pair<__wrap_iter<*mut pair<T, U>>, __wrap_iter<*mut pair<T, U>>> {
        __rotate::<pair<T, U>>(__first, __middle, __last)
    }
}

#[cfg(feature = "testing")]
rt::forward!(__wrap_iter<*mut *mut TestInfo> as Rotate: __rotate(__first: Self, __middle: Self, __last: Self) -> pair<__wrap_iter<*mut *mut TestInfo>, __wrap_iter<*mut *mut TestInfo>> = __rotate::<*mut TestInfo>);
rt::forward!(__wrap_iter<*mut u32> as Rotate: __rotate(__first: Self, __middle: Self, __last: Self) -> pair<__wrap_iter<*mut u32>, __wrap_iter<*mut u32>> = __rotate::<u32>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut CaseInfo> as Rotate: __rotate(__first: Self, __middle: Self, __last: Self) -> pair<__wrap_iter<*mut CaseInfo>, __wrap_iter<*mut CaseInfo>> = __rotate::<CaseInfo>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut WasmExport> as Rotate: __rotate(__first: Self, __middle: Self, __last: Self) -> pair<__wrap_iter<*mut WasmExport>, __wrap_iter<*mut WasmExport>> = __rotate::<WasmExport>);

#[inline]
pub unsafe fn rotate<T: Copy>(__first: *mut T, __middle: *mut T, __last: *mut T) -> *mut T
where
    *mut T: RotateImpl,
{
    __rotate_ptr::<T>(__first, __middle, __last).first
}

#[inline]
pub unsafe fn __search_random_access_impl<T: Copy>(
    mut __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: *const T,
    __last2: *const T,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    __size1: isize,
    __size2: isize,
) -> pair<__wrap_iter<*const T>, __wrap_iter<*const T>>
where
    __equal_to: Invoke<T, *const T, *const T>,
{
    let s = __first1.add(__size1).sub(__size2.wrapping_sub(1)); // Start of pattern match can't go beyond here
    loop {
        loop {
            if eq_wrap_iter_wrap_iter::<T>(__first1, s) {
                IterOpsClassicAlgPolicy::__advance_to::<__wrap_iter<*const T>>(&raw mut __first1, __last1);
                return make_pair::<__wrap_iter<*const T>, __wrap_iter<*const T>>(__first1, __first1);
            }
            if <__equal_to as Invoke<T, *const T, *const T>>::__invoke(
                *__pred,
                *__invoke_identity::<*const T>(*__proj1, __first1.deref()),
                *__invoke_identity::<*const T>(*__proj2, __first2),
            ) {
                break;
            }
            __wrap_iter::<*const T>::inc(&raw mut __first1);
        }
        let mut m1 = __first1;
        let mut m2 = __first2;
        loop {
            m2 = m2.add(1);
            if m2 == __last2 {
                return make_pair::<__wrap_iter<*const T>, __wrap_iter<*const T>>(__first1, __first1.add(__size2));
            }
            __wrap_iter::<*const T>::inc(&raw mut m1); // no need to check range on __m1 because __s guarantees we have enough source
            if !<__equal_to as Invoke<T, *const T, *const T>>::__invoke(
                *__pred,
                *__invoke_identity::<*const T>(*__proj1, m1.deref()),
                *__invoke_identity::<*const T>(*__proj2, m2),
            ) {
                __wrap_iter::<*const T>::inc(&raw mut __first1);
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_impl<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: *const T,
    __last2: *const T,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> pair<__wrap_iter<*const T>, __wrap_iter<*const T>>
where
    __equal_to: Invoke<T, *const T, *const T>,
{
    let size2: isize = rt::ptr_diff(__last2, __first2);
    if size2 == 0 {
        return make_pair::<__wrap_iter<*const T>, __wrap_iter<*const T>>(__first1, __first1);
    }
    let size1 = sub_wrap_iter::<T>(__last1, __first1);
    if size1 < size2 {
        return make_pair::<__wrap_iter<*const T>, __wrap_iter<*const T>>(__last1, __last1);
    }
    __search_random_access_impl::<T>(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[cfg(feature = "v8")]
rt::forward!(*const i8 as SearchImpl<*mut i8>: __search_impl(__first1: Self, __last1: Self, __first2: *mut i8, __last2: *mut i8, __pred: *mut __equal_to, __proj1: *mut __identity, __proj2: *mut __identity) -> pair<*const i8, *const i8> = algorithm::__search_impl);
#[cfg(feature = "testing")]
rt::forward!(__wrap_iter<*const i8> as SearchImpl<*mut i8>: __search_impl(__first1: Self, __last1: Self, __first2: *mut i8, __last2: *mut i8, __pred: *mut __equal_to, __proj1: *mut __identity, __proj2: *mut __identity) -> pair<__wrap_iter<*const i8>, __wrap_iter<*const i8>> = crate::test_::common::copies::lib::algorithm::__search_impl);

impl<T: Copy> SearchImpl<*const T> for __wrap_iter<*const T>
where
    __equal_to: Invoke<T, *const T, *const T>,
{
    #[inline(always)]
    unsafe fn __search_impl(
        __first1: Self,
        __last1: Self,
        __first2: *const T,
        __last2: *const T,
        __pred: *mut __equal_to,
        __proj1: *mut __identity,
        __proj2: *mut __identity,
    ) -> pair<__wrap_iter<*const T>, __wrap_iter<*const T>> {
        __search_impl::<T>(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<*mut u8> as SearchImpl<__wrap_iter<*mut u8>>: __search_impl(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __pred: *mut __equal_to, __proj1: *mut __identity, __proj2: *mut __identity) -> pair<__wrap_iter<*mut u8>, __wrap_iter<*mut u8>> = crate::test_::unittests::copies::lib::algorithm::__search_impl);

pub trait SearchImpl<_Iter2>: Sized {
    unsafe fn __search_impl(
        __first1: Self,
        __last1: Self,
        __first2: _Iter2,
        __last2: _Iter2,
        __pred: *mut __equal_to,
        __proj1: *mut __identity,
        __proj2: *mut __identity,
    ) -> pair<Self, Self>;
}

#[inline]
pub unsafe fn search_with_pred<_ForwardIterator1: Copy, _ForwardIterator2: Copy>(
    __first1: _ForwardIterator1,
    __last1: _ForwardIterator1,
    __first2: _ForwardIterator2,
    __last2: _ForwardIterator2,
    mut __pred: __equal_to,
) -> _ForwardIterator1
where
    _ForwardIterator1: SearchImpl<_ForwardIterator2>,
{
    let mut proj: __identity = rt::zeroed!(__identity);
    <_ForwardIterator1 as SearchImpl<_ForwardIterator2>>::__search_impl(
        __first1,
        __last1,
        __first2,
        __last2,
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
    .first
}

#[inline]
pub unsafe fn search<_ForwardIterator1: Copy, _ForwardIterator2: Copy>(
    __first1: _ForwardIterator1,
    __last1: _ForwardIterator1,
    __first2: _ForwardIterator2,
    __last2: _ForwardIterator2,
) -> _ForwardIterator1
where
    _ForwardIterator1: SearchImpl<_ForwardIterator2>,
{
    search_with_pred::<_ForwardIterator1, _ForwardIterator2>(
        __first1,
        __last1,
        __first2,
        __last2,
        rt::zeroed!(__equal_to),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __set_intersection_result<_InIter1, _OutIter> {
    pub __in1: _InIter1,
    pub __in2: _InIter1,
    pub __out: _OutIter,
}

pub type SetIntersectionResultUsize = __set_intersection_result<
    __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
    back_insert_iterator<vector<usize, allocator<usize>>>,
>;

pub type SetIntersectionResultU32 =
    __set_intersection_result<__wrap_iter<*mut u32>, back_insert_iterator<vector<u32, allocator<u32>>>>;

impl<_InIter1: Copy, T: Copy> __set_intersection_result<_InIter1, back_insert_iterator<vector<T, allocator<T>>>> {
    /// need a constructor as C++03 aggregate init is hard
    #[inline]
    pub unsafe fn new(
        __in_iter1: _InIter1,
        __in_iter2: _InIter1,
        __out_iter: back_insert_iterator<vector<T, allocator<T>>>,
    ) -> Self {
        Self { __in1: __in_iter1, __in2: __in_iter2, __out: __out_iter }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__tree_const_iterator<usize, *mut __tree_node<usize, usize>> as SetIntersection<usize>: __set_intersection(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __result: back_insert_iterator<vector<usize, allocator<usize>>>, __comp: *mut LessVoid, p7: forward_iterator_tag, p8: forward_iterator_tag) -> SetIntersectionResultUsize = crate::test_::unittests::copies::lib::algorithm::__set_intersection);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut u32> as SetIntersection<u32>: __set_intersection(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __result: back_insert_iterator<vector<u32, allocator<u32>>>, __comp: *mut LessVoid, p7: forward_iterator_tag, p8: forward_iterator_tag) -> SetIntersectionResultU32 = crate::experimental::redline::copies::lib::algorithm::__set_intersection);

pub trait SetIntersection<T>: Sized {
    unsafe fn __set_intersection(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __result: back_insert_iterator<vector<T, allocator<T>>>,
        __comp: *mut LessVoid,
        p7: forward_iterator_tag,
        p8: forward_iterator_tag,
    ) -> __set_intersection_result<Self, back_insert_iterator<vector<T, allocator<T>>>>;
}

#[inline]
pub unsafe fn __set_intersection<_InIter1: Copy, T: Copy>(
    __first1: _InIter1,
    __last1: _InIter1,
    __first2: _InIter1,
    __last2: _InIter1,
    __result: back_insert_iterator<vector<T, allocator<T>>>,
    __comp: *mut LessVoid,
) -> __set_intersection_result<_InIter1, back_insert_iterator<vector<T, allocator<T>>>>
where
    _InIter1: SetIntersection<T>,
{
    <_InIter1 as SetIntersection<T>>::__set_intersection(
        __first1,
        __last1,
        __first2,
        __last2,
        __result,
        __comp,
        forward_iterator_tag { _empty: 0 },
        forward_iterator_tag { _empty: 0 },
    )
}

#[inline]
pub unsafe fn set_intersection<_InputIterator1: Copy, T: Copy>(
    __first1: _InputIterator1,
    __last1: _InputIterator1,
    __first2: _InputIterator1,
    __last2: _InputIterator1,
    __result: back_insert_iterator<vector<T, allocator<T>>>,
) -> back_insert_iterator<vector<T, allocator<T>>>
where
    _InputIterator1: SetIntersection<T>,
{
    __set_intersection::<_InputIterator1, T>(__first1, __last1, __first2, __last2, __result, &mut rt::zeroed!(LessVoid))
        .__out
}

#[cfg(feature = "testing")]
pub unsafe fn __shuffle<T: Copy, U: Copy, V: Copy>(
    mut __first: __wrap_iter<*mut T>,
    __last_sentinel: __wrap_iter<*mut T>,
    __g: *mut U,
) -> __wrap_iter<*mut T>
where
    __independent_bits_engine<U, usize, V>: Construct<U> + random::Call<usize>,
    IterOpsClassicAlgPolicy: IterSwapMut<__wrap_iter<*mut T>, *mut __wrap_iter<*mut T>, __wrap_iter<*mut T>>,
{
    let original_last = IterOpsClassicAlgPolicy::next::<__wrap_iter<*mut T>>(__first, __last_sentinel);
    let mut last = original_last;
    let mut d = sub_wrap_iter_ptr_ptr::<T>(last, __first);
    if d > 1 {
        let mut uid = uniform_int_distribution::<isize>::new();
        __wrap_iter::<*mut T>::dec(&raw mut last);
        d = d.wrapping_sub(1);
        while lt_strong_ordering_2(cmp_ptr::<T>(__first, last), CmpUnspecifiedParam { _empty: 0 }) {
            let i = uniform_int_distribution::<isize>::call_g::<U, V>(
                &raw mut uid,
                __g,
                &uniform_int_distribution_param_type::<isize>::new(0, d),
            );
            if i != 0 {
                <IterOpsClassicAlgPolicy as IterSwapMut<
                    __wrap_iter<*mut T>,
                    *mut __wrap_iter<*mut T>,
                    __wrap_iter<*mut T>,
                >>::iter_swap(__first, __first.add(i));
            }
            __wrap_iter::<*mut T>::inc(&raw mut __first);
            d = d.wrapping_sub(1);
        }
    }
    original_last
}

#[cfg(feature = "v8")]
pub unsafe fn __shuffle_string<T: Copy>(
    mut __first: __wrap_iter<*mut string>,
    __last_sentinel: __wrap_iter<*mut string>,
    __g: *mut T,
) -> __wrap_iter<*mut string>
where
    __independent_bits_engine<T, usize>: Construct<T> + random::Call<usize>,
{
    let original_last = IterOpsClassicAlgPolicy::next::<__wrap_iter<*mut string>>(__first, __last_sentinel);
    let mut last = original_last;
    let mut d = sub_wrap_iter_ptr_ptr::<string>(last, __first);
    if d > 1 {
        let mut uid = uniform_int_distribution::<isize>::new();
        __wrap_iter::<*mut string>::dec(&raw mut last);
        d = d.wrapping_sub(1);
        while lt_strong_ordering_2(cmp_ptr::<string>(__first, last), CmpUnspecifiedParam { _empty: 0 }) {
            let i = uniform_int_distribution::<isize>::call_g::<T, usize>(
                &raw mut uid,
                __g,
                &uniform_int_distribution_param_type::<isize>::new(0, d),
            );
            if i != 0 {
                IterOpsClassicAlgPolicy::iter_swap_string_wrap_iter(__first, __first.add(i));
            }
            __wrap_iter::<*mut string>::inc(&raw mut __first);
            d = d.wrapping_sub(1);
        }
    }
    original_last
}

#[cfg(feature = "testing")]
pub unsafe fn shuffle<T: Copy, U: Copy, V: Copy>(__first: __wrap_iter<*mut T>, __last: __wrap_iter<*mut T>, __g: *mut U)
where
    __independent_bits_engine<U, usize, V>: Construct<U> + random::Call<usize>,
    IterOpsClassicAlgPolicy: IterSwapMut<__wrap_iter<*mut T>, *mut __wrap_iter<*mut T>, __wrap_iter<*mut T>>,
{
    __shuffle::<T, U, V>(__first, __last, __g);
}

#[cfg(feature = "v8")]
pub unsafe fn shuffle_string<T: Copy>(__first: __wrap_iter<*mut string>, __last: __wrap_iter<*mut string>, __g: *mut T)
where
    __independent_bits_engine<T, usize>: Construct<T> + random::Call<usize>,
{
    __shuffle_string::<T>(__first, __last, __g);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_wasm_code(
    __first: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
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
    let top = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(__first.offset(child));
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
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_no___assume_both_children<T: Copy>(
    __first: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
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
    if child.wrapping_add(1) < __len && rt::known(*__comp)(__first.offset(child), __first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.offset(child), __first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.offset(child), &raw const top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_ptr<T: Copy>(
    __first: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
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
        && rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_no___assume_both_children_2<T: Copy>(
    __first: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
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
        && rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_atomic_slot_no_assume_both_children<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
    __len: i32,
    mut __start: i32,
) where
    Dictionary<T, U>: DetailsAt,
{
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && EnumIndexComparator::<T>::call::<U>(
            __comp,
            __first.index(child).to_u32(),
            __first.index(child.wrapping_add(1)).to_u32(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if EnumIndexComparator::<T>::call::<U>(__comp, __first.index(child).to_u32(), __first.index(__start).to_u32()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = IterOpsClassicAlgPolicy::__iter_move_5(__first.base.add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlotReference::assign(
            &mut __first.index(__start),
            IterOpsClassicAlgPolicy::__iter_move_5(__first.base.add(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && EnumIndexComparator::<T>::call::<U>(
                __comp,
                __first.index(child).to_u32(),
                __first.index(child.wrapping_add(1)).to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if EnumIndexComparator::<T>::call::<U>(__comp, __first.index(child).to_u32(), top) {
            break;
        }
    }
    AtomicSlotReference::assign_u32(&mut __first.index(__start), top);
}

#[inline]
pub unsafe fn __sift_down<T: Copy>(
    __first: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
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
        child.wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_atomic_slot_assume_both_children<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
    __len: i32,
    mut __start: i32,
) where
    Dictionary<T, U>: DetailsAt,
{
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(EnumIndexComparator::<T>::call::<U>(
        __comp,
        __first.index(child).to_u32(),
        __first.index(child.wrapping_add(1)).to_u32(),
    ) as i32);
    // check if we are in heap-order
    if EnumIndexComparator::<T>::call::<U>(__comp, __first.index(child).to_u32(), __first.index(__start).to_u32()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = IterOpsClassicAlgPolicy::__iter_move_5(__first.base.add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlotReference::assign(
            &mut __first.index(__start),
            IterOpsClassicAlgPolicy::__iter_move_5(__first.base.add(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(EnumIndexComparator::<T>::call::<U>(
            __comp,
            __first.index(child).to_u32(),
            __first.index(child.wrapping_add(1)).to_u32(),
        ) as i32);
        // check if we are in heap-order
        if EnumIndexComparator::<T>::call::<U>(__comp, __first.index(child).to_u32(), top) {
            break;
        }
    }
    AtomicSlotReference::assign_u32(&mut __first.index(__start), top);
}

#[cfg(feature = "redline")]
rt::forward!(*mut vector<usize, allocator<usize>> as SiftDown<DataflowReducerReduceClosure>: __sift_down(__first: Self, __comp: *mut DataflowReducerReduceClosure, __len: isize, __start: isize) = __sift_down_reduce_closure);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<*const rt::c_void, *const rt::c_void> as SiftDown<GetNodeBoundsClosure>: __sift_down(__first: Self, __comp: *mut GetNodeBoundsClosure, __len: isize, __start: isize) = __sift_down_void);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as SiftDown<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>, __len: isize, __start: isize) = __sift_down_no___assume_both_children::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as SiftDown<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>, __len: isize, __start: isize) = __sift_down_no___assume_both_children::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as SiftDown<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>, __len: isize, __start: isize) = __sift_down_no___assume_both_children::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as SiftDown<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>, __len: isize, __start: isize) = __sift_down_break_location);

impl<T: Copy> SiftDown<Option<unsafe fn(*const T, *const T) -> bool>> for *mut *mut T {
    #[inline(always)]
    unsafe fn __sift_down(
        __first: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
        __len: isize,
        __start: isize,
    ) {
        __sift_down_ptr::<T>(__first, __comp, __len, __start)
    }
}

#[cfg(feature = "testing")]
rt::forward!(*mut pair<u32, u32> as SiftDown<Option<unsafe fn(usize, usize) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: isize, __start: isize) = __sift_down_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_compilation_dependency);
#[cfg(feature = "shell")]
rt::forward!(*mut pair<string, *mut Counter> as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = crate::src::d8::copies::lib::algorithm::__sift_down);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_usize_pair_void);
#[cfg(feature = "torque_base")]
rt::forward!(*mut string as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_string);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_snapshot_scope_id);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_object);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_object_data_ptr);
#[cfg(feature = "torque_base")]
rt::forward!(*mut ObjectSlotKind as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_object_slot_kind);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut Capture as SiftDown<CaptureIndexLess>: __sift_down(__first: Self, __comp: *mut CaptureIndexLess, __len: isize, __start: isize) = __sift_down_capture);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut LiveRange as SiftDown<InactiveLiveRangeOrdering>: __sift_down(__first: Self, __comp: *mut InactiveLiveRangeOrdering, __len: isize, __start: isize) = __sift_down_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut TopLevelLiveRange as SiftDown<LiveRangeOrdering>: __sift_down(__first: Self, __comp: *mut LiveRangeOrdering, __len: isize, __start: isize) = __sift_down_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut MaglevCallSiteInfo as SiftDown<MaglevCallSiteInfoCompare>: __sift_down(__first: Self, __comp: *mut MaglevCallSiteInfoCompare, __len: isize, __start: isize) = __sift_down_maglev_call_site_info);
rt::forward!(*mut f64 as SiftDownF64<Option<unsafe fn(f64, f64) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(f64, f64) -> bool>, __len: isize, __start: isize) = __sift_down::<f64>);
rt::forward!(*mut f32 as SiftDownF64<Option<unsafe fn(f32, f32) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(f32, f32) -> bool>, __len: isize, __start: isize) = __sift_down::<f32>);
rt::forward!(*mut i32 as SiftDownF64<Option<unsafe fn(i32, i32) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(i32, i32) -> bool>, __len: isize, __start: isize) = __sift_down::<i32>);
rt::forward!(*mut isize as SiftDownF64<Option<unsafe fn(isize, isize) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(isize, isize) -> bool>, __len: isize, __start: isize) = __sift_down::<isize>);
rt::forward!(*mut i16 as SiftDownF64<Option<unsafe fn(i16, i16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(i16, i16) -> bool>, __len: isize, __start: isize) = __sift_down::<i16>);
rt::forward!(*mut i8 as SiftDownF64<Option<unsafe fn(i8, i8) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(i8, i8) -> bool>, __len: isize, __start: isize) = __sift_down::<i8>);
rt::forward!(*mut u8 as SiftDownF64<Option<unsafe fn(u8, u8) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u8, u8) -> bool>, __len: isize, __start: isize) = __sift_down::<u8>);
rt::forward!(*mut u32 as SiftDownF64<Option<unsafe fn(u32, u32) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u32, u32) -> bool>, __len: isize, __start: isize) = __sift_down::<u32>);
rt::forward!(*mut usize as SiftDownF64<Option<unsafe fn(usize, usize) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: isize, __start: isize) = __sift_down::<usize>);
rt::forward!(*mut u16 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down::<u16>);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f64> as SiftDownF64UnalignedSlot<Option<unsafe fn(f64, f64) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(f64, f64) -> bool>, __len: i32, __start: i32) = __sift_down_f64_unaligned_slot_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f32> as SiftDownF64UnalignedSlot<Option<unsafe fn(f32, f32) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(f32, f32) -> bool>, __len: i32, __start: i32) = __sift_down_f32_unaligned_slot_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i32> as SiftDownF64UnalignedSlot<Option<unsafe fn(i32, i32) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(i32, i32) -> bool>, __len: i32, __start: i32) = __sift_down_i32_unaligned_slot_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<isize> as SiftDownF64UnalignedSlot<Option<unsafe fn(isize, isize) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(isize, isize) -> bool>, __len: i32, __start: i32) = __sift_down_isize_unaligned_slot_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i16> as SiftDownF64UnalignedSlot<Option<unsafe fn(i16, i16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(i16, i16) -> bool>, __len: i32, __start: i32) = __sift_down_i16_unaligned_slot_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i8> as SiftDownF64UnalignedSlot<Option<unsafe fn(i8, i8) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(i8, i8) -> bool>, __len: i32, __start: i32) = __sift_down_i8_unaligned_slot_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u8> as SiftDownF64UnalignedSlot<Option<unsafe fn(u8, u8) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u8, u8) -> bool>, __len: i32, __start: i32) = __sift_down_u8_unaligned_slot_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u32> as SiftDownF64UnalignedSlot<Option<unsafe fn(u32, u32) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u32, u32) -> bool>, __len: i32, __start: i32) = __sift_down_u32_unaligned_slot_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<usize> as SiftDownF64UnalignedSlot<Option<unsafe fn(usize, usize) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: i32, __start: i32) = __sift_down_usize_unaligned_slot_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut f64 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_f64_ptr_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut f32 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_f32_ptr_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_i32_ptr_fn_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut isize as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_isize_ptr_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut i16 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_i16_ptr_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut i8 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_i8_ptr_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_u8_ptr_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_u32_ptr_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_usize_ptr_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u16> as SiftDownF64UnalignedSlot<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: i32, __start: i32) = __sift_down_u16_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f64> as SiftDownF64UnalignedSlot<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: i32, __start: i32) = __sift_down_f64_unaligned_slot_assume_both_children_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f32> as SiftDownF64UnalignedSlot<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: i32, __start: i32) = __sift_down_f32_unaligned_slot_assume_both_children_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i32> as SiftDownF64UnalignedSlot<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: i32, __start: i32) = __sift_down_i32_unaligned_slot_assume_both_children_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<isize> as SiftDownF64UnalignedSlot<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: i32, __start: i32) = __sift_down_isize_unaligned_slot_assume_both_children_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i16> as SiftDownF64UnalignedSlot<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: i32, __start: i32) = __sift_down_i16_unaligned_slot_assume_both_children_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i8> as SiftDownF64UnalignedSlot<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: i32, __start: i32) = __sift_down_i8_unaligned_slot_assume_both_children_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u8> as SiftDownF64UnalignedSlot<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: i32, __start: i32) = __sift_down_u8_unaligned_slot_assume_both_children_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u32> as SiftDownF64UnalignedSlot<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: i32, __start: i32) = __sift_down_u32_unaligned_slot_assume_both_children_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<usize> as SiftDownF64UnalignedSlot<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: i32, __start: i32) = __sift_down_usize_unaligned_slot_assume_both_children_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u16> as SiftDownF64UnalignedSlot<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: i32, __start: i32) = __sift_down_u16_assume_both_children_void);
#[cfg(feature = "v8")]
rt::forward!(*mut LoopInfo as SiftDown<ProjectedPred>: __sift_down(__first: Self, __comp: *mut ProjectedPred, __len: isize, __start: isize) = __sift_down_loop_info);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as SiftDownF64<greater<i32>>: __sift_down(__first: Self, __comp: *mut greater<i32>, __len: isize, __start: isize) = __sift_down_i32_ptr_i32_greater_assume_both_children);

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __floyd_sift_down_wasm_code(
    __first: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
    __len: isize,
) -> *mut *mut WasmCode {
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
        *hole = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_2<T: Copy>(
    __first: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    __len: isize,
) -> *mut T {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *IterOpsClassicAlgPolicy::__iter_move::<T>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_ptr<T: Copy>(
    __first: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    __len: isize,
) -> *mut *mut T {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down<T: Copy>(
    __first: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
    __len: isize,
) -> *mut T {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *IterOpsClassicAlgPolicy::__iter_move::<T>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __floyd_sift_down_atomic_slot<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
    __len: i32,
) -> AtomicSlot
where
    Dictionary<T, U>: DetailsAt,
{
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase::<AtomicSlot, u32, 4>::add_assign::<{ SLOT_DATA_SIZE_U32 }>(
            &raw mut child_i as *mut SlotBase<AtomicSlot, u32, 4>,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && EnumIndexComparator::<T>::call::<U>(
                __comp,
                child_i.deref().to_u32(),
                child_i.base.add(1).deref().to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut child_i as *mut SlotBase<AtomicSlot, u32, 4>);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        AtomicSlotReference::assign(&mut hole.deref(), IterOpsClassicAlgPolicy::__iter_move_5(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[cfg(feature = "redline")]
rt::forward!(*mut vector<usize, allocator<usize>> as FloydSiftDownUsize<DataflowReducerReduceClosure>: __floyd_sift_down(__first: Self, __comp: *mut DataflowReducerReduceClosure, __len: isize) -> Self = __floyd_sift_down_reduce_closure);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<*const rt::c_void, *const rt::c_void> as FloydSiftDownVoid<GetNodeBoundsClosure>: __floyd_sift_down(__first: Self, __comp: *mut GetNodeBoundsClosure, __len: isize) -> Self = __floyd_sift_down_void);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as FloydSiftDown<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>, __len: isize) -> Self = __floyd_sift_down_2::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as FloydSiftDown<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>, __len: isize) -> Self = __floyd_sift_down_2::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as FloydSiftDown<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>, __len: isize) -> Self = __floyd_sift_down_2::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as FloydSiftDownVoid<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>, __len: isize) -> Self = __floyd_sift_down_break_location);

impl<T: Copy> FloydSiftDown<Option<unsafe fn(*const T, *const T) -> bool>> for *mut *mut T {
    #[inline(always)]
    unsafe fn __floyd_sift_down(
        __first: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
        __len: isize,
    ) -> Self {
        __floyd_sift_down_ptr::<T>(__first, __comp, __len)
    }
}

rt::forward!(*mut f64 as FloydSiftDown<Option<unsafe fn(f64, f64) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(f64, f64) -> bool>, __len: isize) -> Self = __floyd_sift_down::<f64>);
rt::forward!(*mut f32 as FloydSiftDown<Option<unsafe fn(f32, f32) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(f32, f32) -> bool>, __len: isize) -> Self = __floyd_sift_down::<f32>);
rt::forward!(*mut i32 as FloydSiftDown<Option<unsafe fn(i32, i32) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(i32, i32) -> bool>, __len: isize) -> Self = __floyd_sift_down::<i32>);
rt::forward!(*mut isize as FloydSiftDown<Option<unsafe fn(isize, isize) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(isize, isize) -> bool>, __len: isize) -> Self = __floyd_sift_down::<isize>);
rt::forward!(*mut i16 as FloydSiftDown<Option<unsafe fn(i16, i16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(i16, i16) -> bool>, __len: isize) -> Self = __floyd_sift_down::<i16>);
rt::forward!(*mut i8 as FloydSiftDown<Option<unsafe fn(i8, i8) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(i8, i8) -> bool>, __len: isize) -> Self = __floyd_sift_down::<i8>);
rt::forward!(*mut u8 as FloydSiftDown<Option<unsafe fn(u8, u8) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u8, u8) -> bool>, __len: isize) -> Self = __floyd_sift_down::<u8>);
rt::forward!(*mut u32 as FloydSiftDown<Option<unsafe fn(u32, u32) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u32, u32) -> bool>, __len: isize) -> Self = __floyd_sift_down::<u32>);
rt::forward!(*mut usize as FloydSiftDown<Option<unsafe fn(usize, usize) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: isize) -> Self = __floyd_sift_down::<usize>);
rt::forward!(*mut u16 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down::<u16>);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f64> as FloydSiftDownUnalignedSlot<Option<unsafe fn(f64, f64) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(f64, f64) -> bool>, __len: i32) -> Self = __floyd_sift_down_f64_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f32> as FloydSiftDownF32<Option<unsafe fn(f32, f32) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(f32, f32) -> bool>, __len: i32) -> Self = __floyd_sift_down_f32_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i32> as FloydSiftDownI32<Option<unsafe fn(i32, i32) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(i32, i32) -> bool>, __len: i32) -> Self = __floyd_sift_down_i32_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<isize> as FloydSiftDownIsize<Option<unsafe fn(isize, isize) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(isize, isize) -> bool>, __len: i32) -> Self = __floyd_sift_down_isize_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i16> as FloydSiftDownI16<Option<unsafe fn(i16, i16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(i16, i16) -> bool>, __len: i32) -> Self = __floyd_sift_down_i16_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i8> as FloydSiftDownI8<Option<unsafe fn(i8, i8) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(i8, i8) -> bool>, __len: i32) -> Self = __floyd_sift_down_i8_unaligned_slot_fn);
#[cfg(feature = "testing")]
rt::forward!(*mut pair<u32, u32> as FloydSiftDownVoid<Option<unsafe fn(usize, usize) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: isize) -> Self = __floyd_sift_down_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u8> as FloydSiftDownU8<Option<unsafe fn(u8, u8) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u8, u8) -> bool>, __len: i32) -> Self = __floyd_sift_down_u8_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u32> as FloydSiftDownU32<Option<unsafe fn(u32, u32) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u32, u32) -> bool>, __len: i32) -> Self = __floyd_sift_down_u32_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<usize> as FloydSiftDownUsizeUnalignedSlot<Option<unsafe fn(usize, usize) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: i32) -> Self = __floyd_sift_down_usize_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut f64 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_f64_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut f32 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_f32_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_i32_ptr_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut isize as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_isize_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut i16 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_i16_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut i8 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_i8_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_u8_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_u32_ptr_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_usize_ptr);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u16> as FloydSiftDownU16<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: i32) -> Self = __floyd_sift_down_u16_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as FloydSiftDown<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: isize) -> Self = __floyd_sift_down_compilation_dependency);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as FloydSiftDownVoid<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: isize) -> Self = __floyd_sift_down_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(*mut string as FloydSiftDownUsize<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: isize) -> Self = __floyd_sift_down_string_2);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as FloydSiftDownVoid<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: isize) -> Self = __floyd_sift_down_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as FloydSiftDown<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: isize) -> Self = __floyd_sift_down_snapshot_scope_id);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as FloydSiftDown<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: isize) -> Self = __floyd_sift_down_object);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f64> as FloydSiftDownUnalignedSlot<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: i32) -> Self = __floyd_sift_down_f64_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f32> as FloydSiftDownF32<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: i32) -> Self = __floyd_sift_down_f32_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i32> as FloydSiftDownI32<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: i32) -> Self = __floyd_sift_down_i32_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<isize> as FloydSiftDownIsize<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: i32) -> Self = __floyd_sift_down_isize_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i16> as FloydSiftDownI16<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: i32) -> Self = __floyd_sift_down_i16_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i8> as FloydSiftDownI8<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: i32) -> Self = __floyd_sift_down_i8_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u8> as FloydSiftDownU8<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: i32) -> Self = __floyd_sift_down_u8_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u32> as FloydSiftDownU32<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: i32) -> Self = __floyd_sift_down_u32_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<usize> as FloydSiftDownUsizeUnalignedSlot<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: i32) -> Self = __floyd_sift_down_usize_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u16> as FloydSiftDownU16<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: i32) -> Self = __floyd_sift_down_u16_void);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as FloydSiftDown<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: isize) -> Self = __floyd_sift_down_object_data_ptr);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut RarityStateEntry> as FloydSiftDownRarityStateEntry<less<RarityStateEntry>>: __floyd_sift_down(__first: Self, __comp: *mut less<RarityStateEntry>, __len: isize) -> Self = __floyd_sift_down_rarity_state_entry);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut BigUnit> as FloydSiftDownRarityStateEntry<less<BigUnit>>: __floyd_sift_down(__first: Self, __comp: *mut less<BigUnit>, __len: isize) -> Self = __floyd_sift_down_big_unit);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut NonblockingPriorityUnit> as FloydSiftDownRarityStateEntry<less<NonblockingPriorityUnit>>: __floyd_sift_down(__first: Self, __comp: *mut less<NonblockingPriorityUnit>, __len: isize) -> Self = __floyd_sift_down_nonblocking_priority_unit);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut Capture as FloydSiftDown<CaptureIndexLess>: __floyd_sift_down(__first: Self, __comp: *mut CaptureIndexLess, __len: isize) -> Self = __floyd_sift_down_capture);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut LiveRange as FloydSiftDown<InactiveLiveRangeOrdering>: __floyd_sift_down(__first: Self, __comp: *mut InactiveLiveRangeOrdering, __len: isize) -> Self = __floyd_sift_down_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut TopLevelLiveRange as FloydSiftDown<LiveRangeOrdering>: __floyd_sift_down(__first: Self, __comp: *mut LiveRangeOrdering, __len: isize) -> Self = __floyd_sift_down_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut MaglevCallSiteInfo as FloydSiftDown<MaglevCallSiteInfoCompare>: __floyd_sift_down(__first: Self, __comp: *mut MaglevCallSiteInfoCompare, __len: isize) -> Self = __floyd_sift_down_maglev_call_site_info);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut *mut InliningTree> as FloydSiftDownRarityStateEntry<TreeNodeOrdering>: __floyd_sift_down(__first: Self, __comp: *mut TreeNodeOrdering, __len: isize) -> Self = __floyd_sift_down_inlining_tree);

/// This isn't inlined without always_inline when loading chars.
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn __load_vector<_Iter: Copy>(__iter: _Iter) -> rt::Vector<i8, 32>
where
    LoadVectorClosure<rt::Vector<i8, 32>, _Iter>: Call,
{
    <LoadVectorClosure<rt::Vector<i8, 32>, _Iter> as Call>::call(
        &LoadVectorClosure::<rt::Vector<i8, 32>, _Iter> { __iter, _of: std::marker::PhantomData },
        integer_sequence_32 { _empty: 0 },
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn __load_vector_u16x16(__iter: *const u16) -> rt::Vector<u16, 16> {
    LoadVectorClosure::<rt::Vector<u16, 16>, *const u16>::call(
        &LoadVectorClosure::<rt::Vector<u16, 16>, *const u16> { __iter, _of: std::marker::PhantomData },
        integer_sequence_16 { _empty: 0 },
    )
}

#[inline(always)]
pub unsafe fn __load_vector_usizex4<_Iter: Copy>(__iter: _Iter) -> rt::Vector<u64, 4>
where
    LoadVectorClosure<rt::Vector<u64, 4>, _Iter>: Call_2,
{
    <LoadVectorClosure<rt::Vector<u64, 4>, _Iter> as Call_2>::call(
        &LoadVectorClosure::<rt::Vector<u64, 4>, _Iter> { __iter, _of: std::marker::PhantomData },
        integer_sequence_4::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

#[cfg(feature = "v8")]
pub trait Call: Sized {
    unsafe fn call(this: *const Self, p1: integer_sequence_32) -> rt::Vector<i8, 32>;
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, p1: integer_sequence_4<usize>) -> rt::Vector<u64, 4>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadVectorClosure<_VecT, _Iter> {
    pub __iter: _Iter,
    pub _of: std::marker::PhantomData<_VecT>,
}

impl LoadVectorClosure<rt::Vector<u16, 16>, *const u16> {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call(this: *const Self, p1: integer_sequence_16) -> rt::Vector<u16, 16> {
        rt::vector::of([
            *(*this).__iter.add(0),
            *(*this).__iter.add(1),
            *(*this).__iter.add(2),
            *(*this).__iter.add(3),
            *(*this).__iter.add(4),
            *(*this).__iter.add(5),
            *(*this).__iter.add(6),
            *(*this).__iter.add(7),
            *(*this).__iter.add(8),
            *(*this).__iter.add(9),
            *(*this).__iter.add(10),
            *(*this).__iter.add(11),
            *(*this).__iter.add(12),
            *(*this).__iter.add(13),
            *(*this).__iter.add(14),
            *(*this).__iter.add(15),
        ])
    }
}

#[cfg(feature = "unittests")]
rt::forward!(LoadVectorClosure<rt::Vector<i8, 32>, *mut i8> as Call: call(this: *const Self, p1: integer_sequence_32) -> rt::Vector<i8, 32> = LoadVectorClosure::<rt::Vector<i8, 32>, *mut i8>::call);
#[cfg(feature = "v8")]
rt::forward!(LoadVectorClosure<rt::Vector<i8, 32>, *const i8> as Call: call(this: *const Self, p1: integer_sequence_32) -> rt::Vector<i8, 32> = LoadVectorClosure::<rt::Vector<i8, 32>, *const i8>::call);
#[cfg(feature = "v8")]
rt::forward!(LoadVectorClosure<rt::Vector<u64, 4>, *const usize> as Call_2: call(this: *const Self, p1: integer_sequence_4<usize>) -> rt::Vector<u64, 4> = LoadVectorClosure::<rt::Vector<u64, 4>, *const usize>::call);
#[cfg(feature = "v8")]
rt::forward!(LoadVectorClosure<rt::Vector<u64, 4>, *mut usize> as Call_2: call(this: *const Self, p1: integer_sequence_4<usize>) -> rt::Vector<u64, 4> = LoadVectorClosure::<rt::Vector<u64, 4>, *mut usize>::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindFirstSetClosure<_Tp, const NP: usize, T = rt::Vector<i16, 16>> {
    pub __vec: *mut T,
    pub _of: std::marker::PhantomData<_Tp>,
}

/// Size in bits for the bitset in use.
pub type Enum = u32;
pub const BLOCK_SIZE: Enum = (size_of::<usize>() * 8) as u32;

#[cfg(feature = "benchmarks")]
rt::forward!(__wrap_iter<*mut f64> as CondSwap<LessVoid, *mut LessVoid>: __cond_swap(__x: Self, __y: Self, __c: LessVoid) -> bool = __cond_swap);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as CondSwap<greater<i32>, *mut greater<i32>>: __cond_swap(__x: Self, __y: Self, __c: greater<i32>) -> bool = algorithm::__cond_swap);
#[cfg(feature = "benchmarks")]
rt::forward!(__wrap_iter<*mut f64> as PartiallySortedSwap<LessVoid, *mut LessVoid>: __partially_sorted_swap(__x: Self, __y: Self, __z: Self, __c: *mut LessVoid) -> bool = __partially_sorted_swap);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as PartiallySortedSwap<greater<i32>, *mut greater<i32>>: __partially_sorted_swap(__x: Self, __y: Self, __z: Self, __c: *mut greater<i32>) -> bool = algorithm::__partially_sorted_swap);

pub trait CondSwap<T, _Compare>: Sized {
    unsafe fn __cond_swap(__x: Self, __y: Self, __c: T) -> bool;
}

pub trait PartiallySortedSwap<T, _Compare>: Sized {
    unsafe fn __partially_sorted_swap(__x: Self, __y: Self, __z: Self, __c: _Compare) -> bool;
}

// stable, 2-3 compares, 0-2 swaps

#[inline]
pub unsafe fn __sort3<_RandomAccessIterator: Copy, T: Copy>(
    __x1: _RandomAccessIterator,
    __x2: _RandomAccessIterator,
    __x3: _RandomAccessIterator,
    __c: *mut T,
) -> bool
where
    _RandomAccessIterator: CondSwap<T, *mut T> + PartiallySortedSwap<T, *mut T>,
{
    let swapped1 = <_RandomAccessIterator as CondSwap<T, *mut T>>::__cond_swap(__x2, __x3, *__c);
    let swapped2 =
        <_RandomAccessIterator as PartiallySortedSwap<T, *mut T>>::__partially_sorted_swap(__x1, __x2, __x3, __c);
    swapped1 || swapped2
}

/// x <= y && y <= z
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort3_classic_alg_policy_0(
    __x: *mut *mut WasmCode,
    __y: *mut *mut WasmCode,
    __z: *mut *mut WasmCode,
    __c: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(*__y, *__x) {
        // if y <= z
        if !__c(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__y, __z); // x <= z && y < z
        // if x > y
        if __c(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_classic_alg_policy<T: Copy>(
    __x: *mut T,
    __y: *mut T,
    __z: *mut T,
    __c: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> bool
where
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    // if x <= y
    if !rt::known(*__c)(__y, __x) {
        // if y <= z
        if !rt::known(*__c)(__z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(__y, __x) {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(__z, __y) {
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(__z, __y) {
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_classic_alg_policy_ptr<T: Copy>(
    __x: *mut *mut T,
    __y: *mut *mut T,
    __z: *mut *mut T,
    __c: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(*__y, *__x) {
        // if y <= z
        if !rt::known(*__c)(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_classic_alg_policy_2<T: Copy>(
    __x: *mut T,
    __y: *mut T,
    __z: *mut T,
    __c: *mut Option<unsafe fn(T, T) -> bool>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(*__y, *__x) {
        // if y <= z
        if !rt::known(*__c)(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__y, __z); // x <= y && y < z
    }
    true
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort3_classic_alg_policy_atomic_slot<T: Copy, U: Copy>(
    __x: AtomicSlot,
    __y: AtomicSlot,
    __z: AtomicSlot,
    __c: *mut EnumIndexComparator<T>,
) -> bool
where
    Dictionary<T, U>: DetailsAt,
{
    // if x <= y
    if !EnumIndexComparator::<T>::call::<U>(__c, __y.deref().to_u32(), __x.deref().to_u32()) {
        // if y <= z
        if !EnumIndexComparator::<T>::call::<U>(__c, __z.deref().to_u32(), __y.deref().to_u32()) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__y, __z); // x <= z && y < z
        // if x > y
        if EnumIndexComparator::<T>::call::<U>(__c, __y.deref().to_u32(), __x.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if EnumIndexComparator::<T>::call::<U>(__c, __z.deref().to_u32(), __y.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if EnumIndexComparator::<T>::call::<U>(__c, __z.deref().to_u32(), __y.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__y, __z); // x <= y && y < z
    }
    true
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort4_0(
    __x1: *mut *mut WasmCode,
    __x2: *mut *mut WasmCode,
    __x3: *mut *mut WasmCode,
    __x4: *mut *mut WasmCode,
    __c: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) {
    __sort3_classic_alg_policy_0(__x1, __x2, __x3, __c);
    if __c(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__x3, __x4);
        if __c(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__x2, __x3);
            if __c(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4<T: Copy>(
    __x1: *mut T,
    __x2: *mut T,
    __x3: *mut T,
    __x4: *mut T,
    __c: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) where
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    __sort3_classic_alg_policy::<T>(__x1, __x2, __x3, __c);
    if rt::known(*__c)(__x4, __x3) {
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x3, __x4);
        if rt::known(*__c)(__x3, __x2) {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x2, __x3);
            if rt::known(*__c)(__x2, __x1) {
                <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_ptr<T: Copy>(
    __x1: *mut *mut T,
    __x2: *mut *mut T,
    __x3: *mut *mut T,
    __x4: *mut *mut T,
    __c: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) {
    __sort3_classic_alg_policy_ptr::<T>(__x1, __x2, __x3, __c);
    if rt::known(*__c)(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__x3, __x4);
        if rt::known(*__c)(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__x2, __x3);
            if rt::known(*__c)(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_2<T: Copy>(
    __x1: *mut T,
    __x2: *mut T,
    __x3: *mut T,
    __x4: *mut T,
    __c: *mut Option<unsafe fn(T, T) -> bool>,
) {
    __sort3_classic_alg_policy_2::<T>(__x1, __x2, __x3, __c);
    if rt::known(*__c)(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__x3, __x4);
        if rt::known(*__c)(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__x2, __x3);
            if rt::known(*__c)(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__x1, __x2);
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort4_atomic_slot<T: Copy, U: Copy>(
    __x1: AtomicSlot,
    __x2: AtomicSlot,
    __x3: AtomicSlot,
    __x4: AtomicSlot,
    __c: *mut EnumIndexComparator<T>,
) where
    Dictionary<T, U>: DetailsAt,
{
    __sort3_classic_alg_policy_atomic_slot::<T, U>(__x1, __x2, __x3, __c);
    if EnumIndexComparator::<T>::call::<U>(__c, __x4.deref().to_u32(), __x3.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__x3, __x4);
        if EnumIndexComparator::<T>::call::<U>(__c, __x3.deref().to_u32(), __x2.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__x2, __x3);
            if EnumIndexComparator::<T>::call::<U>(__c, __x2.deref().to_u32(), __x1.deref().to_u32()) {
                IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__x1, __x2);
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort5_0(
    __x1: *mut *mut WasmCode,
    __x2: *mut *mut WasmCode,
    __x3: *mut *mut WasmCode,
    __x4: *mut *mut WasmCode,
    __x5: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) {
    __sort4_0(__x1, __x2, __x3, __x4, __comp);
    if __comp(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__x4, __x5);
        if __comp(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__x3, __x4);
            if __comp(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__x2, __x3);
                if __comp(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5<T: Copy>(
    __x1: *mut T,
    __x2: *mut T,
    __x3: *mut T,
    __x4: *mut T,
    __x5: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) where
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    __sort4::<T>(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(__x5, __x4) {
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x4, __x5);
        if rt::known(*__comp)(__x4, __x3) {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x3, __x4);
            if rt::known(*__comp)(__x3, __x2) {
                <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x2, __x3);
                if rt::known(*__comp)(__x2, __x1) {
                    <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_ptr<T: Copy>(
    __x1: *mut *mut T,
    __x2: *mut *mut T,
    __x3: *mut *mut T,
    __x4: *mut *mut T,
    __x5: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) {
    __sort4_ptr::<T>(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__x4, __x5);
        if rt::known(*__comp)(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__x3, __x4);
            if rt::known(*__comp)(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__x2, __x3);
                if rt::known(*__comp)(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_2<T: Copy>(
    __x1: *mut T,
    __x2: *mut T,
    __x3: *mut T,
    __x4: *mut T,
    __x5: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) {
    __sort4_2::<T>(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__x4, __x5);
        if rt::known(*__comp)(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__x3, __x4);
            if rt::known(*__comp)(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__x2, __x3);
                if rt::known(*__comp)(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__x1, __x2);
                }
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort5_atomic_slot<T: Copy, U: Copy>(
    __x1: AtomicSlot,
    __x2: AtomicSlot,
    __x3: AtomicSlot,
    __x4: AtomicSlot,
    __x5: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) where
    Dictionary<T, U>: DetailsAt,
{
    __sort4_atomic_slot::<T, U>(__x1, __x2, __x3, __x4, __comp);
    if EnumIndexComparator::<T>::call::<U>(__comp, __x5.deref().to_u32(), __x4.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__x4, __x5);
        if EnumIndexComparator::<T>::call::<U>(__comp, __x4.deref().to_u32(), __x3.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__x3, __x4);
            if EnumIndexComparator::<T>::call::<U>(__comp, __x3.deref().to_u32(), __x2.deref().to_u32()) {
                IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__x2, __x3);
                if EnumIndexComparator::<T>::call::<U>(__comp, __x2.deref().to_u32(), __x1.deref().to_u32()) {
                    IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__x1, __x2);
                }
            }
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_wrap_iter<T: Copy, U: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __comp: *mut U,
) where
    U: CallWithContext<T, T, bool>,
{
    if eq_wrap_iter::<T>(__first, __last) {
        return;
    }
    let mut i = __first;
    __wrap_iter::<*mut T>::inc(&raw mut i);
    while !eq_wrap_iter::<T>(i, __last) {
        let mut j = i;
        __wrap_iter::<*mut T>::dec(&raw mut j);
        if <U as CallWithContext<T, T, bool>>::call(__comp, *i.deref(), *j.deref()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_2::<T>(i);
            let mut k = j;
            j = i;
            loop {
                *j.deref() = *IterOpsClassicAlgPolicy::__iter_move_2::<T>(k);
                j = k;
                if !(!eq_wrap_iter::<T>(j, __first)
                    && <U as CallWithContext<T, T, bool>>::call(
                        __comp,
                        t,
                        *(*__wrap_iter::<*mut T>::dec(&raw mut k)).deref(),
                    ))
                {
                    break;
                }
            }
            *j.deref() = t;
        }
        __wrap_iter::<*mut T>::inc(&raw mut i);
    }
}

#[cfg(feature = "redline")]
pub unsafe fn __insertion_sort_builder_slot<T: Copy>(
    __first: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    __last: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    __comp: *mut T,
) where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
{
    if eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(__first, __last) {
        return;
    }
    let mut i = __first;
    __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut i);
    while !eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(i, __last) {
        let mut j = i;
        __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::dec(&raw mut j);
        if <T as CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >>::call(__comp, i.deref(), j.deref())
        {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(i);
            let mut k = j;
            j = i;
            loop {
                pair::<BuilderSlot, *mut Statement>::assign_move(
                    j.deref(),
                    IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(k),
                );
                j = k;
                if !(!eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(j, __first)
                    && <T as CallWithOps<
                        *const pair<BuilderSlot, *mut Statement>,
                        *const pair<BuilderSlot, *mut Statement>,
                        bool,
                        pair<BuilderSlot, *mut Statement>,
                        pair<BuilderSlot, *mut Statement>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        (),
                    >>::call(
                        __comp,
                        &raw const t,
                        (*__wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::dec(&raw mut k)).deref(),
                    ))
                {
                    break;
                }
            }
            pair::<BuilderSlot, *mut Statement>::assign_move(j.deref(), &raw mut t);
        }
        __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut i);
    }
}

pub unsafe fn __insertion_sort_ptr_pair<T: Copy, U: Copy, V: Copy>(
    __first: *mut pair<T, U>,
    __last: *mut pair<T, U>,
    __comp: *mut V,
) where
    V: CallWithOps<pair<T, U>, pair<T, U>, bool, pair<T, U>, pair<T, U>, (), 0, 0, 0, 0, 0, 0, ()>,
{
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if <V as CallWithOps<pair<T, U>, pair<T, U>, bool, pair<T, U>, pair<T, U>, (), 0, 0, 0, 0, 0, 0, ()>>::call(
            __comp, *i, *j,
        ) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move::<pair<T, U>>(i);
            let mut k = j;
            j = i;
            loop {
                pair::<T, U>::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<pair<T, U>>(k));
                j = k;
                if !(j != __first
                    && {
                        k = k.sub(1);
                        let p = k as *const pair<T, U>;
                        <V as CallWithOps<
                            pair<T, U>,
                            pair<T, U>,
                            bool,
                            pair<T, U>,
                            pair<T, U>,
                            (),
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            (),
                        >>::call(__comp, t, *p)
                    })
                {
                    break;
                }
            }
            pair::<T, U>::assign_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_wasm_code(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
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
            let t = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(k);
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
            *j = t;
        }
        i = i.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_tree<T: Copy>(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __comp: *mut StableSortClosure<T>,
) where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(__comp, i, j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(k);
                j = k;
                if !(j != __first
                    && <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
                        __comp,
                        &raw const t,
                        {
                            k = k.sub(1);
                            k
                        },
                    ))
                {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(i, j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<T>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<T>(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(&raw const t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_ptr_ptr<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_2<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<T>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<T>(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_atomic_slot<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) where
    Dictionary<T, U>: DetailsAt,
{
    if __first.base.eq(__last.base) {
        return;
    }
    let mut i = __first;
    SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
    while i.base.ne(__last.base) {
        let mut j = i;
        SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut j as *mut SlotBase<AtomicSlot, u32, 4>);
        if EnumIndexComparator::<T>::call::<U>(__comp, i.deref().to_u32(), j.deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_5(i).to_u32();
            let mut k = j;
            j = i;
            loop {
                AtomicSlotReference::assign(&mut j.deref(), IterOpsClassicAlgPolicy::__iter_move_5(k));
                j = k;
                if !(j.base.ne(__first.base)
                    && EnumIndexComparator::<T>::call::<U>(
                        __comp,
                        t,
                        (*SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                            &raw mut k as *mut SlotBase<AtomicSlot, u32, 4>,
                        ))
                        .deref()
                        .to_u32(),
                    ))
                {
                    break;
                }
            }
            AtomicSlotReference::assign_u32(&mut j.deref(), t);
        }
        SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as InsertionSort<IndexValue<i32>>: __insertion_sort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) = __insertion_sort::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as InsertionSort<CoverageBlock>: __insertion_sort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) = __insertion_sort::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as InsertionSort<NumberFormatSpan>: __insertion_sort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) = __insertion_sort::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as InsertionSort<BreakLocation>: __insertion_sort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) = __insertion_sort_break_location);

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_unguarded_wasm_code(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                if !__comp(t, *{
                    k = k.sub(1);
                    k
                }) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(i, j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<T>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<T>(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                if !rt::known(*__comp)(&raw const t, {
                    k = k.sub(1);
                    k
                }) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_ptr<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                if !rt::known(*__comp)(t, *{
                    k = k.sub(1);
                    k
                }) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_2<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<T>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<T>(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                if !rt::known(*__comp)(t, *{
                    k = k.sub(1);
                    k
                }) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_unguarded_atomic_slot<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) where
    Dictionary<T, U>: DetailsAt,
{
    if __first.base.eq(__last.base) {
        return;
    }
    let leftmost = __first.base.sub_u32::<{ SLOT_DATA_SIZE_U32 }>(1);
    let mut i = __first.base.add(1);
    while i.base.ne(__last.base) {
        let mut j = SlotBase::<AtomicSlot, u32, 4>::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
            &raw mut i as *mut SlotBase<AtomicSlot, u32, 4>,
            1,
        );
        if EnumIndexComparator::<T>::call::<U>(__comp, i.deref().to_u32(), j.deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_5(i).to_u32();
            let mut k = j;
            j = i;
            loop {
                AtomicSlotReference::assign(&mut j.deref(), IterOpsClassicAlgPolicy::__iter_move_5(k));
                j = k;
                rt::check!(k.base.ne(leftmost.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                if !EnumIndexComparator::<T>::call::<U>(
                    __comp,
                    t,
                    (*SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                        &raw mut k as *mut SlotBase<AtomicSlot, u32, 4>,
                    ))
                    .deref()
                    .to_u32(),
                ) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            AtomicSlotReference::assign_u32(&mut j.deref(), t);
        }
        SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as InsertionSortUnguarded<IndexValue<i32>>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) = __insertion_sort_unguarded::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as InsertionSortUnguarded<CoverageBlock>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) = __insertion_sort_unguarded::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as InsertionSortUnguarded<NumberFormatSpan>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) = __insertion_sort_unguarded::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as InsertionSortUnguarded<BreakLocation>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) = __insertion_sort_unguarded_break_location);

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_incomplete_wasm_code(
    __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(*__last, *__first) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy_0(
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
            __sort4_0(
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
            __sort5_0(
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
    __sort3_classic_alg_policy_0(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(k);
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
            *j = t;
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

pub unsafe fn __insertion_sort_incomplete<T: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> bool
where
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                {
                    __last = __last.sub(1);
                    __last
                },
                __first,
            ) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy::<T>(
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
            __sort4::<T>(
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
            __sort5::<T>(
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
    __sort3_classic_alg_policy::<T>(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(i, j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<T>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<T>(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(&raw const t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j = t;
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

pub unsafe fn __insertion_sort_incomplete_ptr<T: Copy>(
    __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                },
                *__first,
            ) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy_ptr::<T>(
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
            __sort4_ptr::<T>(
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
            __sort5_ptr::<T>(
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
    __sort3_classic_alg_policy_ptr::<T>(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j = t;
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

pub unsafe fn __insertion_sort_incomplete_2<T: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                *{
                    __last = __last.sub(1);
                    __last
                },
                *__first,
            ) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy_2::<T>(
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
            __sort4_2::<T>(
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
            __sort5_2::<T>(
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
    __sort3_classic_alg_policy_2::<T>(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<T>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<T>(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(t, *{
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            *j = t;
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

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_incomplete_atomic_slot<T: Copy, U: Copy>(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) -> bool
where
    Dictionary<T, U>: DetailsAt,
{
    match slots_atomic::sub(__last, __first) {
        0 | 1 => return true,
        2 => {
            if EnumIndexComparator::<T>::call::<U>(
                __comp,
                (*SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                ))
                .deref()
                .to_u32(),
                __first.deref().to_u32(),
            ) {
                IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy_atomic_slot::<T, U>(
                __first,
                __first.base.add(1),
                *SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                ),
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_atomic_slot::<T, U>(
                __first,
                __first.base.add(1),
                __first.base.add(2),
                *SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                ),
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_atomic_slot::<T, U>(
                __first,
                __first.base.add(1),
                __first.base.add(2),
                __first.base.add(3),
                *SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                ),
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.base.add(2);
    __sort3_classic_alg_policy_atomic_slot::<T, U>(__first, __first.base.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.base.add(1);
    while i.base.ne(__last.base) {
        if EnumIndexComparator::<T>::call::<U>(__comp, i.deref().to_u32(), j.deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_5(i).to_u32();
            let mut k = j;
            j = i;
            loop {
                AtomicSlotReference::assign(&mut j.deref(), IterOpsClassicAlgPolicy::__iter_move_5(k));
                j = k;
                if !(j.base.ne(__first.base)
                    && EnumIndexComparator::<T>::call::<U>(
                        __comp,
                        t,
                        (*SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                            &raw mut k as *mut SlotBase<AtomicSlot, u32, 4>,
                        ))
                        .deref()
                        .to_u32(),
                    ))
                {
                    break;
                }
            }
            AtomicSlotReference::assign_u32(&mut j.deref(), t);
            count = count.wrapping_add(1);
            if count == limit {
                return (*SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>))
                    .base
                    .eq(__last.base);
            }
        }
        j = i;
        SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
    }
    true
}

#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as InsertionSortIncomplete<IndexValue<i32>>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) -> bool = __insertion_sort_incomplete::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as InsertionSortIncomplete<CoverageBlock>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) -> bool = __insertion_sort_incomplete::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as InsertionSortIncomplete<NumberFormatSpan>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) -> bool = __insertion_sort_incomplete::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as InsertionSortIncomplete<BreakLocation>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) -> bool = __insertion_sort_incomplete_break_location);

/// Partition [__first, __last) using the comparator __comp.  *__first has the
/// chosen pivot.  Elements that are equivalent are kept to the right of the
/// pivot.  Returns the iterator for the pivot and a bool value which is true if
/// the provided range is already sorted, false otherwise.  We assume that the
/// length of the range is at least three elements.
pub unsafe fn __partition_with_equals_on_right_2<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) -> pair<*mut T, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !rt::known(*__comp)(*__first, pivot) {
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
                },
                pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last, pivot) {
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
        IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !rt::known(*__comp)(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<T>(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair::<*mut T, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> pair<*mut T, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !rt::known(*__comp)(__first, &raw const pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                {
                    __last = __last.sub(1);
                    __last
                },
                &raw const pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if rt::known(*__comp)(__last, &raw const pivot) {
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
        IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !rt::known(*__comp)(__first, &raw const pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if rt::known(*__comp)(__last, &raw const pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<T>(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair::<*mut T, bool>(pivot_pos, already_partitioned)
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_right_atomic_slot<T: Copy, U: Copy>(
    mut __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) -> pair<AtomicSlot, bool>
where
    Dictionary<T, U>: DetailsAt,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_5(__first).to_u32();
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>);
        rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !EnumIndexComparator::<T>::call::<U>(__comp, __first.deref().to_u32(), pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin.base.eq(SlotBase::<AtomicSlot, u32, 4>::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
        &raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>,
        1,
    )
    .base)
    {
        while __first.base.lt(__last.base)
            && !EnumIndexComparator::<T>::call::<U>(
                __comp,
                (*SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                ))
                .deref()
                .to_u32(),
                pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
            );
            if EnumIndexComparator::<T>::call::<U>(__comp, __last.deref().to_u32(), pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first.base.ge(__last.base);
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first.base.lt(__last.base) {
        IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__first, __last);
        loop {
            SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>);
            rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !EnumIndexComparator::<T>::call::<U>(__comp, __first.deref().to_u32(), pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
            );
            if EnumIndexComparator::<T>::call::<U>(__comp, __last.deref().to_u32(), pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = SlotBase::<AtomicSlot, u32, 4>::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
        &raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>,
        1,
    );
    if begin.base.ne(pivot_pos.base) {
        AtomicSlotReference::assign(&mut begin.deref(), IterOpsClassicAlgPolicy::__iter_move_5(pivot_pos));
    }
    AtomicSlotReference::assign_u32(&mut pivot_pos.deref(), pivot);
    make_pair::<AtomicSlot, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_ptr<T: Copy>(
    mut __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> pair<*mut *mut T, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !rt::known(*__comp)(*__first, pivot) {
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
                },
                pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last, pivot) {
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
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !rt::known(*__comp)(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair::<*mut *mut T, bool>(pivot_pos, already_partitioned)
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_right_wasm_code(
    mut __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) -> pair<*mut *mut WasmCode, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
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
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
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
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !__comp(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if __comp(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair::<*mut *mut WasmCode, bool>(pivot_pos, already_partitioned)
}

#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as PartitionWithEqualsOnRight<IndexValue<i32>>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) -> pair<*mut IndexValue<i32>, bool> = __partition_with_equals_on_right::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as PartitionWithEqualsOnRight<CoverageBlock>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) -> pair<*mut CoverageBlock, bool> = __partition_with_equals_on_right::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as PartitionWithEqualsOnRight<NumberFormatSpan>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) -> pair<*mut NumberFormatSpan, bool> = __partition_with_equals_on_right::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as PartitionWithEqualsOnRight<BreakLocation>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) -> pair<*mut BreakLocation, bool> = __partition_with_equals_on_right_break_location);

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left_2<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) -> *mut T {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first);
    if rt::known(*__comp)(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if rt::known(*__comp)(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if rt::known(*__comp)(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<T>(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> *mut T {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first);
    if rt::known(*__comp)(&raw const pivot, __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if rt::known(*__comp)(&raw const pivot, __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(&raw const pivot, __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !rt::known(*__comp)(&raw const pivot, __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if rt::known(*__comp)(&raw const pivot, __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !rt::known(*__comp)(&raw const pivot, __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<T>(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_left_atomic_slot<T: Copy, U: Copy>(
    mut __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) -> AtomicSlot
where
    Dictionary<T, U>: DetailsAt,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_5(__first).to_u32();
    if EnumIndexComparator::<T>::call::<U>(
        __comp,
        pivot,
        SlotBase::<AtomicSlot, u32, 4>::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
            &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
            1,
        )
        .deref()
        .to_u32(),
    ) {
        // Guarded.
        loop {
            SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>);
            rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if EnumIndexComparator::<T>::call::<U>(__comp, pivot, __first.deref().to_u32()) {
                break;
            }
        }
    } else {
        while (*SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>))
            .base
            .lt(__last.base)
            && !EnumIndexComparator::<T>::call::<U>(__comp, pivot, __first.deref().to_u32())
        {}
    }
    if __first.base.lt(__last.base) {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
            );
            if !EnumIndexComparator::<T>::call::<U>(__comp, pivot, __last.deref().to_u32()) {
                break;
            }
        }
    }
    while __first.base.lt(__last.base) {
        IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__first, __last);
        loop {
            SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>);
            rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if EnumIndexComparator::<T>::call::<U>(__comp, pivot, __first.deref().to_u32()) {
                break;
            }
        }
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
            );
            if !EnumIndexComparator::<T>::call::<U>(__comp, pivot, __last.deref().to_u32()) {
                break;
            }
        }
    }
    let pivot_pos = SlotBase::<AtomicSlot, u32, 4>::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
        &raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>,
        1,
    );
    if begin.base.ne(pivot_pos.base) {
        AtomicSlotReference::assign(&mut begin.deref(), IterOpsClassicAlgPolicy::__iter_move_5(pivot_pos));
    }
    AtomicSlotReference::assign_u32(&mut pivot_pos.deref(), pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_ptr<T: Copy>(
    mut __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> *mut *mut T {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(__first);
    if rt::known(*__comp)(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if rt::known(*__comp)(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if rt::known(*__comp)(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<*mut T>(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_left_wasm_code(
    mut __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) -> *mut *mut WasmCode {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(__first);
    if __comp(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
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
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if __comp(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !__comp(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<*mut WasmCode>(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as PartitionWithEqualsOnLeft<IndexValue<i32>>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) -> Self = __partition_with_equals_on_left::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as PartitionWithEqualsOnLeft<CoverageBlock>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) -> Self = __partition_with_equals_on_left::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as PartitionWithEqualsOnLeft<NumberFormatSpan>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) -> Self = __partition_with_equals_on_left::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as PartitionWithEqualsOnLeft<BreakLocation>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) -> Self = __partition_with_equals_on_left_break_location);

pub trait InsertionSort<T>: Sized {
    unsafe fn __insertion_sort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>);
}

pub trait InsertionSortUnguarded<T>: Sized {
    unsafe fn __insertion_sort_unguarded(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    );
}

pub trait InsertionSortIncomplete<T>: Sized {
    unsafe fn __insertion_sort_incomplete(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    ) -> bool;
}

pub trait PartitionWithEqualsOnRight<T>: Sized {
    unsafe fn __partition_with_equals_on_right(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    ) -> pair<Self, bool>;
}

pub trait PartitionWithEqualsOnLeft<T>: Sized {
    unsafe fn __partition_with_equals_on_left(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    ) -> Self;
}

/// The main sorting function.  Implements introsort combined with other ideas:
///  - option of using block quick sort for partitioning,
///  - guarded and unguarded insertion sort for small lengths,
///  - Tuckey's ninther technique for computing the pivot,
///  - check on whether partition was not required.
/// The implementation is partly based on Orson Peters' pattern-defeating
/// quicksort, published at: <https://github.com/orlp/pdqsort>.
#[cfg(feature = "v8")]
pub unsafe fn __introsort_no_use_bit_set_partition(
    mut __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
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
                    IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy_0(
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
                __sort4_0(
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
                __sort5_0(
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
            __partial_sort_wasm_code(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_0(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_classic_alg_policy_0(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_classic_alg_policy_0(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_classic_alg_policy_0(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap::<*mut *mut WasmCode>(__first, __first.offset(half_len));
        } else {
            __sort3_classic_alg_policy_0(__first.offset(half_len), __first, __last.sub(1), __comp);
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
        __introsort_no_use_bit_set_partition(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_2<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    mut __depth: isize,
    mut __leftmost: bool,
) where
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T> + IterSwapMut<*mut T, *mut *mut T, *mut T>,
    *mut T: InsertionSort<T>
        + InsertionSortUnguarded<T>
        + PartialSortImpl<Option<unsafe fn(*const T, *const T) -> bool>>
        + PartitionWithEqualsOnLeft<T>
        + PartitionWithEqualsOnRight<T>
        + InsertionSortIncomplete<T>,
{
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
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __first,
                ) {
                    <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(
                        __first, __last,
                    );
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy::<T>(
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
                __sort4::<T>(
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
                __sort5::<T>(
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
                <*mut T as InsertionSort<T>>::__insertion_sort(__first, __last, __comp);
            } else {
                <*mut T as InsertionSortUnguarded<T>>::__insertion_sort_unguarded(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort::<T, Option<unsafe fn(*const T, *const T) -> bool>>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy::<T>(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_classic_alg_policy::<T>(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_classic_alg_policy::<T>(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_classic_alg_policy::<T>(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut T>>::iter_swap(
                __first,
                __first.offset(half_len),
            );
        } else {
            __sort3_classic_alg_policy::<T>(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(__first.sub(1), __first) {
            __first =
                <*mut T as PartitionWithEqualsOnLeft<T>>::__partition_with_equals_on_left(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = <*mut T as PartitionWithEqualsOnRight<T>>::__partition_with_equals_on_right(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = <*mut T as InsertionSortIncomplete<T>>::__insertion_sort_incomplete(__first, i, __comp);
            if <*mut T as InsertionSortIncomplete<T>>::__insertion_sort_incomplete(i.add(1), __last, __comp) {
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
        __introsort_2::<T>(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_ptr<T: Copy>(
    mut __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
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
                    },
                    *__first,
                ) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy_ptr::<T>(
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
                __sort4_ptr::<T>(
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
                __sort5_ptr::<T>(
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
                __insertion_sort_ptr_ptr::<T>(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_ptr::<T>(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort::<*mut T, Option<unsafe fn(*const T, *const T) -> bool>>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_ptr::<T>(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_classic_alg_policy_ptr::<T>(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_classic_alg_policy_ptr::<T>(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_classic_alg_policy_ptr::<T>(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap::<*mut *mut T>(__first, __first.offset(half_len));
        } else {
            __sort3_classic_alg_policy_ptr::<T>(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_ptr::<T>(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_ptr::<T>(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_ptr::<T>(__first, i, __comp);
            if __insertion_sort_incomplete_ptr::<T>(i.add(1), __last, __comp) {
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
        __introsort_ptr::<T>(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
    mut __depth: isize,
    mut __leftmost: bool,
) where
    *mut T: PartialSortImpl<Option<unsafe fn(T, T) -> bool>>,
{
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
                    },
                    *__first,
                ) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy_2::<T>(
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
                __sort4_2::<T>(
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
                __sort5_2::<T>(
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
                __insertion_sort_2::<T>(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_2::<T>(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort::<T, Option<unsafe fn(T, T) -> bool>>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_2::<T>(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_classic_alg_policy_2::<T>(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_classic_alg_policy_2::<T>(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_classic_alg_policy_2::<T>(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__first, __first.offset(half_len));
        } else {
            __sort3_classic_alg_policy_2::<T>(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_2::<T>(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_2::<T>(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_2::<T>(__first, i, __comp);
            if __insertion_sort_incomplete_2::<T>(i.add(1), __last, __comp) {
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
        __introsort::<T>(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __introsort_atomic_slot<T: Copy, U: Copy>(
    mut __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
    mut __depth: i32,
    mut __leftmost: bool,
) where
    Dictionary<T, U>: DetailsAt,
{
    // Upper bound for using insertion sort for sorting.
    let limit: i32 = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: i32 = 128;
    loop {
        let len = slots_atomic::sub(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if EnumIndexComparator::<T>::call::<U>(
                    __comp,
                    (*SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                        &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                    ))
                    .deref()
                    .to_u32(),
                    __first.deref().to_u32(),
                ) {
                    IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy_atomic_slot::<T, U>(
                    __first,
                    __first.base.add(1),
                    *SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                        &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                    ),
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_atomic_slot::<T, U>(
                    __first,
                    __first.base.add(1),
                    __first.base.add(2),
                    *SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                        &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                    ),
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_atomic_slot::<T, U>(
                    __first,
                    __first.base.add(1),
                    __first.base.add(2),
                    __first.base.add(3),
                    *SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
                        &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                    ),
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_atomic_slot::<T, U>(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_atomic_slot::<T, U>(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_enum_index_comparator::<T, U>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_atomic_slot::<T, U>(
                __first,
                __first.base.add(half_len as u32),
                SlotBase::<AtomicSlot, u32, 4>::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                    1,
                ),
                __comp,
            );
            __sort3_classic_alg_policy_atomic_slot::<T, U>(
                __first.base.add(1),
                __first.base.add((half_len - 1) as u32),
                SlotBase::<AtomicSlot, u32, 4>::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                    2,
                ),
                __comp,
            );
            __sort3_classic_alg_policy_atomic_slot::<T, U>(
                __first.base.add(2),
                __first.base.add((half_len + 1) as u32),
                SlotBase::<AtomicSlot, u32, 4>::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                    3,
                ),
                __comp,
            );
            __sort3_classic_alg_policy_atomic_slot::<T, U>(
                __first.base.add((half_len - 1) as u32),
                __first.base.add(half_len as u32),
                __first.base.add((half_len + 1) as u32),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap::<AtomicSlot>(__first, __first.base.add(half_len as u32));
        } else {
            __sort3_classic_alg_policy_atomic_slot::<T, U>(
                __first.base.add(half_len as u32),
                __first,
                SlotBase::<AtomicSlot, u32, 4>::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                    1,
                ),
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
            && !EnumIndexComparator::<T>::call::<U>(
                __comp,
                SlotBase::<AtomicSlot, u32, 4>::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>,
                    1,
                )
                .deref()
                .to_u32(),
                __first.deref().to_u32(),
            )
        {
            __first = __partition_with_equals_on_left_atomic_slot::<T, U>(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_atomic_slot::<T, U>(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_atomic_slot::<T, U>(__first, i, __comp);
            if __insertion_sort_incomplete_atomic_slot::<T, U>(i.base.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                __first = *SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_atomic_slot::<T, U>(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        __first = *SlotBase::<AtomicSlot, u32, 4>::inc(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
    }
}

#[cfg(feature = "redline")]
rt::forward!(*mut vector<usize, allocator<usize>> as Introsort<DataflowReducerReduceClosure>: __introsort(__first: Self, __last: Self, __comp: *mut DataflowReducerReduceClosure, __depth: isize, __leftmost: bool) = __introsort_reduce_closure);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<*const rt::c_void, *const rt::c_void> as Introsort<GetNodeBoundsClosure>: __introsort(__first: Self, __last: Self, __comp: *mut GetNodeBoundsClosure, __depth: isize, __leftmost: bool) = __introsort_void);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as Introsort<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>, __depth: isize, __leftmost: bool) = __introsort_2::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as Introsort<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>, __depth: isize, __leftmost: bool) = __introsort_2::<BreakLocation>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as Introsort<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>, __depth: isize, __leftmost: bool) = __introsort_2::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as Introsort<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>, __depth: isize, __leftmost: bool) = __introsort_2::<NumberFormatSpan>);

impl<T: Copy> Introsort<Option<unsafe fn(*const T, *const T) -> bool>> for *mut *mut T {
    #[inline(always)]
    unsafe fn __introsort(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
        __depth: isize,
        __leftmost: bool,
    ) {
        __introsort_ptr::<T>(__first, __last, __comp, __depth, __leftmost)
    }
}

rt::forward!(*mut f64 as Introsort<Option<unsafe fn(f64, f64) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(f64, f64) -> bool>, __depth: isize, __leftmost: bool) = __introsort::<f64>);
rt::forward!(*mut f32 as Introsort<Option<unsafe fn(f32, f32) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(f32, f32) -> bool>, __depth: isize, __leftmost: bool) = __introsort::<f32>);
rt::forward!(*mut i32 as Introsort<Option<unsafe fn(i32, i32) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i32, i32) -> bool>, __depth: isize, __leftmost: bool) = __introsort::<i32>);
rt::forward!(*mut isize as Introsort<Option<unsafe fn(isize, isize) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(isize, isize) -> bool>, __depth: isize, __leftmost: bool) = __introsort::<isize>);
rt::forward!(*mut i16 as Introsort<Option<unsafe fn(i16, i16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i16, i16) -> bool>, __depth: isize, __leftmost: bool) = __introsort::<i16>);
rt::forward!(*mut i8 as Introsort<Option<unsafe fn(i8, i8) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i8, i8) -> bool>, __depth: isize, __leftmost: bool) = __introsort::<i8>);
rt::forward!(*mut u8 as Introsort<Option<unsafe fn(u8, u8) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u8, u8) -> bool>, __depth: isize, __leftmost: bool) = __introsort::<u8>);
rt::forward!(*mut u32 as Introsort<Option<unsafe fn(u32, u32) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u32, u32) -> bool>, __depth: isize, __leftmost: bool) = __introsort::<u32>);
rt::forward!(*mut usize as Introsort<Option<unsafe fn(usize, usize) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __depth: isize, __leftmost: bool) = __introsort::<usize>);
rt::forward!(*mut u16 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort::<u16>);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f64> as IntrosortUnalignedSlot<Option<unsafe fn(f64, f64) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(f64, f64) -> bool>, __depth: i32, __leftmost: bool) = __introsort_f64_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f32> as IntrosortUnalignedSlot<Option<unsafe fn(f32, f32) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(f32, f32) -> bool>, __depth: i32, __leftmost: bool) = __introsort_f32_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i32> as IntrosortUnalignedSlot<Option<unsafe fn(i32, i32) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i32, i32) -> bool>, __depth: i32, __leftmost: bool) = __introsort_i32_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<isize> as IntrosortUnalignedSlot<Option<unsafe fn(isize, isize) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(isize, isize) -> bool>, __depth: i32, __leftmost: bool) = __introsort_isize_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i16> as IntrosortUnalignedSlot<Option<unsafe fn(i16, i16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i16, i16) -> bool>, __depth: i32, __leftmost: bool) = __introsort_i16_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i8> as IntrosortUnalignedSlot<Option<unsafe fn(i8, i8) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i8, i8) -> bool>, __depth: i32, __leftmost: bool) = __introsort_i8_unaligned_slot_fn);
#[cfg(feature = "testing")]
rt::forward!(*mut pair<u32, u32> as Introsort<Option<unsafe fn(usize, usize) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __depth: isize, __leftmost: bool) = __introsort_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u8> as IntrosortUnalignedSlot<Option<unsafe fn(u8, u8) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u8, u8) -> bool>, __depth: i32, __leftmost: bool) = __introsort_u8_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u32> as IntrosortUnalignedSlot<Option<unsafe fn(u32, u32) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u32, u32) -> bool>, __depth: i32, __leftmost: bool) = __introsort_u32_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<usize> as IntrosortUnalignedSlot<Option<unsafe fn(usize, usize) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __depth: i32, __leftmost: bool) = __introsort_usize_unaligned_slot_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut f64 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_f64_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut f32 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_f32_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_i32_ptr_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut isize as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_isize_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut i16 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_i16_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut i8 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_i8_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_u8_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_u32_ptr_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_usize_ptr);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u16> as IntrosortUnalignedSlot<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: i32, __leftmost: bool) = __introsort_u16_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_compilation_dependency);
#[cfg(feature = "shell")]
rt::forward!(*mut pair<string, *mut Counter> as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = crate::src::d8::copies::lib::algorithm::__introsort);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_usize_pair_void);
#[cfg(feature = "torque_base")]
rt::forward!(*mut string as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_string);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_snapshot_scope_id);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_object);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f64> as IntrosortUnalignedSlot<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: i32, __leftmost: bool) = __introsort_f64_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<f32> as IntrosortUnalignedSlot<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: i32, __leftmost: bool) = __introsort_f32_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i32> as IntrosortUnalignedSlot<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: i32, __leftmost: bool) = __introsort_i32_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<isize> as IntrosortUnalignedSlot<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: i32, __leftmost: bool) = __introsort_isize_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i16> as IntrosortUnalignedSlot<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: i32, __leftmost: bool) = __introsort_i16_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<i8> as IntrosortUnalignedSlot<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: i32, __leftmost: bool) = __introsort_i8_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u8> as IntrosortUnalignedSlot<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: i32, __leftmost: bool) = __introsort_u8_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u32> as IntrosortUnalignedSlot<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: i32, __leftmost: bool) = __introsort_u32_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<usize> as IntrosortUnalignedSlot<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: i32, __leftmost: bool) = __introsort_usize_unaligned_slot_void);
#[cfg(feature = "v8")]
rt::forward!(UnalignedSlot<u16> as IntrosortUnalignedSlot<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: i32, __leftmost: bool) = __introsort_u16_void);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_object_data_ptr);
#[cfg(feature = "torque_base")]
rt::forward!(*mut ObjectSlotKind as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_object_slot_kind);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut Capture as Introsort<CaptureIndexLess>: __introsort(__first: Self, __last: Self, __comp: *mut CaptureIndexLess, __depth: isize, __leftmost: bool) = __introsort_capture);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut LiveRange as Introsort<InactiveLiveRangeOrdering>: __introsort(__first: Self, __last: Self, __comp: *mut InactiveLiveRangeOrdering, __depth: isize, __leftmost: bool) = __introsort_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut TopLevelLiveRange as Introsort<LiveRangeOrdering>: __introsort(__first: Self, __last: Self, __comp: *mut LiveRangeOrdering, __depth: isize, __leftmost: bool) = __introsort_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut LoopInfo as Introsort<ProjectedPred>: __introsort(__first: Self, __last: Self, __comp: *mut ProjectedPred, __depth: isize, __leftmost: bool) = __introsort_loop_info);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as Introsort<greater<i32>>: __introsort(__first: Self, __last: Self, __comp: *mut greater<i32>, __depth: isize, __leftmost: bool) = __introsort_i32_ptr_i32_greater);

pub trait Introsort<T>: Sized {
    unsafe fn __introsort(__first: Self, __last: Self, __comp: *mut T, __depth: isize, __leftmost: bool);
}

pub trait IntrosortUnalignedSlot<T>: Sized {
    unsafe fn __introsort(__first: Self, __last: Self, __comp: *mut T, __depth: i32, __leftmost: bool);
}

#[inline]
pub unsafe fn __sort_dispatch<T: Copy, _Comp: Copy>(__first: *mut T, __last: *mut T, __comp: *mut _Comp)
where
    *mut T: Introsort<_Comp>,
{
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    <*mut T as Introsort<_Comp>>::__introsort(__first, __last, __comp, depth_limit, true);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_dispatch_atomic_slot<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) where
    Dictionary<T, U>: DetailsAt,
{
    // log(0) is undefined, so don't try computing the depth
    if __first.base.eq(__last.base) {
        return;
    }
    let depth_limit =
        2u32.wrapping_mul(__bit_log2_u32(__to_unsigned_like_i32(slots_atomic::sub(__last, __first)))) as i32;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_atomic_slot::<T, U>(__first, __last, __comp, depth_limit, true);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_dispatch_unaligned_slot<T: Copy, _Comp: Copy>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: *mut _Comp,
) where
    UnalignedSlot<T>: Sub + IntrosortUnalignedSlot<_Comp>,
{
    // log(0) is undefined, so don't try computing the depth
    if __first.base.eq(__last.base) {
        return;
    }
    let depth_limit = 2u32
        .wrapping_mul(__bit_log2_u32(__to_unsigned_like_i32(<UnalignedSlot<T> as Sub>::sub(__last, __first))))
        as i32;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    <UnalignedSlot<T> as IntrosortUnalignedSlot<_Comp>>::__introsort(__first, __last, __comp, depth_limit, true);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_dispatch_wasm_code(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_no_use_bit_set_partition(__first, __last, __comp, depth_limit, true);
}

impl<_Comp: Copy, T: Copy> SortDispatchCompilationDependency<_Comp, ()> for *mut T
where
    Self: Introsort<_Comp>,
{
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: *mut _Comp) {
        __sort_dispatch::<T, _Comp>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> SortDispatchCompilationDependency<EnumIndexComparator<T>, U> for AtomicSlot
where
    Dictionary<T, U>: DetailsAt,
{
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: *mut EnumIndexComparator<T>) {
        __sort_dispatch_atomic_slot::<T, U>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
impl<_Comp: Copy, T: Copy> SortDispatchCompilationDependency<_Comp, ()> for UnalignedSlot<T>
where
    Self: Sub + IntrosortUnalignedSlot<_Comp>,
{
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: *mut _Comp) {
        __sort_dispatch_unaligned_slot::<T, _Comp>(__first, __last, __comp)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut i8 as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_i8);
#[cfg(feature = "v8")]
rt::forward!(*mut f64 as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_f64);
#[cfg(feature = "v8")]
rt::forward!(*mut f32 as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_f32);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_i32);
#[cfg(feature = "v8")]
rt::forward!(*mut isize as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_isize);
#[cfg(feature = "v8")]
rt::forward!(*mut i16 as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_i16);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_u8);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_u32);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_usize);
#[cfg(feature = "v8")]
rt::forward!(*mut u16 as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_u16);

pub trait SortDispatchCompilationDependency<_Comp, T>: Sized {
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: *mut _Comp);
}

pub trait SortDispatch: Sized {
    unsafe fn __sort_dispatch(__first: Self, __last: Self, p3: LessVoid);
}

#[inline]
pub unsafe fn __sort_impl<T: Copy, _Comp: Copy>(__first: *mut T, __last: *mut T, __comp: *mut _Comp)
where
    *mut T: Introsort<_Comp>,
{
    __sort_dispatch::<T, _Comp>(__unwrap_iter::<*mut T>(__first), __unwrap_iter::<*mut T>(__last), __comp);
}

#[inline]
pub unsafe fn __sort_impl_classic_alg_policy<T: Copy>(__first: *mut T, __last: *mut T, __comp: *mut LessVoid)
where
    *mut T: SortDispatch,
{
    <*mut T as SortDispatch>::__sort_dispatch(
        __unwrap_iter::<*mut T>(__first),
        __unwrap_iter::<*mut T>(__last),
        *__comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_wrap_iter<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __comp: *mut LessVoid,
) where
    *mut T: SortDispatch,
{
    <*mut T as SortDispatch>::__sort_dispatch(
        __unwrap_iter_2::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(__first),
        __unwrap_iter_2::<__wrap_iter<*mut T>, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(__last),
        *__comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_2<_RandomAccessIterator: Copy, _Comp: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
    __comp: *mut _Comp,
) where
    T: SortDispatchCompilationDependency<_Comp, U>,
    V: Unwrap<_RandomAccessIterator, T>,
{
    <T as SortDispatchCompilationDependency<_Comp, U>>::__sort_dispatch(
        __unwrap_iter_2::<_RandomAccessIterator, T, V>(__first),
        __unwrap_iter_2::<_RandomAccessIterator, T, V>(__last),
        __comp,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_impl_wasm_code(
    __first: __wrap_iter<*mut *mut WasmCode>,
    __last: __wrap_iter<*mut *mut WasmCode>,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) {
    __sort_dispatch_wasm_code(
        __unwrap_iter_2::<
            __wrap_iter<*mut *mut WasmCode>,
            *mut *mut WasmCode,
            __unwrap_iter_impl<__wrap_iter<*mut *mut WasmCode>>,
        >(__first),
        __unwrap_iter_2::<
            __wrap_iter<*mut *mut WasmCode>,
            *mut *mut WasmCode,
            __unwrap_iter_impl<__wrap_iter<*mut *mut WasmCode>>,
        >(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn sort_with_comp_2<T: Copy, _Comp: Copy>(__first: *mut T, __last: *mut T, mut __comp: _Comp)
where
    *mut T: Introsort<_Comp>,
{
    __sort_impl::<T, _Comp>(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_with_comp_void<T: Copy>(__first: *mut T, __last: *mut T, mut __comp: LessVoid)
where
    *mut T: SortDispatch,
{
    __sort_impl_classic_alg_policy::<T>(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_with_comp_wrap_iter<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    mut __comp: LessVoid,
) where
    *mut T: SortDispatch,
{
    __sort_impl_wrap_iter::<T>(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_with_comp<_RandomAccessIterator: Copy, _Comp: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
    mut __comp: _Comp,
) where
    T: SortDispatchCompilationDependency<_Comp, U>,
    V: Unwrap<_RandomAccessIterator, T>,
{
    __sort_impl_2::<_RandomAccessIterator, _Comp, T, U, V>(__first, __last, &raw mut __comp);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn sort_with_comp_wasm_code(
    __first: __wrap_iter<*mut *mut WasmCode>,
    __last: __wrap_iter<*mut *mut WasmCode>,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) {
    __sort_impl_wasm_code(__first, __last, __comp);
}

#[inline]
pub unsafe fn sort_2<T: Copy>(__first: *mut T, __last: *mut T)
where
    *mut T: SortDispatch,
{
    sort_with_comp_void::<T>(__first, __last, rt::zeroed!(LessVoid));
}

#[inline]
pub unsafe fn sort_wrap_iter<T: Copy>(__first: __wrap_iter<*mut T>, __last: __wrap_iter<*mut T>)
where
    *mut T: SortDispatch,
{
    sort_with_comp_wrap_iter::<T>(__first, __last, rt::zeroed!(LessVoid));
}

#[inline]
pub unsafe fn sort<_RandomAccessIterator: Copy, T: Copy, U: Copy>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
) where
    T: SortDispatchCompilationDependency<LessVoid, ()>,
    U: Unwrap<_RandomAccessIterator, T>,
{
    sort_with_comp::<_RandomAccessIterator, LessVoid, T, (), U>(__first, __last, rt::zeroed!(LessVoid));
}

#[cfg(feature = "v8")]
impl<T: Copy> Sort for *mut T
where
    Self: SortDispatch,
{
    #[inline(always)]
    unsafe fn sort(__first: Self, __last: Self) { sort_2::<T>(__first, __last) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Sort for __wrap_iter<*mut T>
where
    *mut T: SortDispatch,
{
    #[inline(always)]
    unsafe fn sort(__first: Self, __last: Self) { sort_wrap_iter::<T>(__first, __last) }
}

pub trait PopHeap<_Compare>: Sized {
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: i32);
}

#[inline]
pub unsafe fn __sort_heap_ptr_3<T: Copy, U: Copy>(__first: *mut T, mut __last: *mut T, __comp: *mut U)
where
    T: rt::Destroy + NewWithZone<*mut T, (), false, (), (), false> + AssignMove<*mut T, (), (), ()>,
    *mut T: FloydSiftDownUsize<U> + SiftUpUsize<U>,
{
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_3::<T, U>(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap_ptr_2<T: Copy, U: Copy>(__first: *mut T, mut __last: *mut T, __comp: *mut U)
where
    *mut T: FloydSiftDownVoid<U> + SiftUpVoid<U>,
    T: AssignMove<*mut T, (), (), ()>,
{
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_2::<T, U>(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_heap_wasm_code(
    __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_wasm_code(__first, __last, __comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap_ptr<T: Copy, U: Copy>(__first: *mut T, mut __last: *mut T, __comp: *mut U)
where
    *mut T: FloydSiftDown<U> + SiftUpPtr<U>,
{
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap::<T, U>(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_heap<T: Copy, U: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut U,
) where
    UnalignedSlot<T>: Sub + PopHeap<U>,
{
    let comp_ref = __comp;
    let mut n = <UnalignedSlot<T> as Sub>::sub(__last, __first);
    while n > 1 {
        <UnalignedSlot<T> as PopHeap<U>>::__pop_heap(__first, __last, comp_ref, n);
        SlotBase::<UnalignedSlot<T>, T, 1>::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>);
        n -= 1;
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_heap_atomic_slot<T: Copy, U: Copy>(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) where
    Dictionary<T, U>: DetailsAt,
{
    let comp_ref = __comp;
    let mut n = slots_atomic::sub(__last, __first);
    while n > 1 {
        __pop_heap_atomic_slot::<T, U>(__first, __last, comp_ref, n);
        SlotBase::<AtomicSlot, u32, 4>::dec::<{ SLOT_DATA_SIZE_U32 }>(
            &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
        );
        n -= 1;
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_move<T: Copy, U: Copy>(
    mut __first1: __wrap_iter<*mut T>,
    __last1: __wrap_iter<*mut T>,
    __first2: *mut T,
    __comp: *mut U,
) where
    unique_ptr_2<T, *mut __destruct_n>: rt::Destroy,
    U: CallWithContext<T, T, bool>,
{
    if !eq_wrap_iter::<T>(__first1, __last1) {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(unique_ptr_2<T, *mut __destruct_n>, h = <unique_ptr_2<T, *mut __destruct_n>>::with_p(__first2, &raw mut d));
        let mut last2 = __first2;
        __construct_at::<T>(last2, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first1));
        last2 = last2.add(1);
        while !eq_wrap_iter::<T>(*__wrap_iter::<*mut T>::inc(&raw mut __first1), __last1) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if <U as CallWithContext<T, T, bool>>::call(__comp, *__first1.deref(), *i2) {
                __construct_at::<T>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && <U as CallWithContext<T, T, bool>>::call(__comp, *__first1.deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first1);
            } else {
                __construct_at::<T>(j2, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first1));
            }
            last2 = last2.add(1);
        }
        <unique_ptr_2<T, *mut __destruct_n>>::release(&raw mut h);
    }
}

#[cfg(feature = "redline")]
pub unsafe fn __insertion_sort_move_mutate_closure<T: Copy>(
    mut __first1: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    __last1: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    __first2: *mut pair<BuilderSlot, *mut Statement>,
    __comp: *mut T,
) where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
{
    if !eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(__first1, __last1) {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(
            unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>,
            h = <unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>>::with_p(__first2, &raw mut d)
        );
        let mut last2 = __first2;
        __construct_at_ptr_2::<pair<BuilderSlot, *mut Statement>>(
            last2,
            IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__first1),
        );
        last2 = last2.add(1);
        while !eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(
            *__wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first1),
            __last1,
        ) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if <T as CallWithOps<
                *const pair<BuilderSlot, *mut Statement>,
                *const pair<BuilderSlot, *mut Statement>,
                bool,
                pair<BuilderSlot, *mut Statement>,
                pair<BuilderSlot, *mut Statement>,
                (),
                0,
                0,
                0,
                0,
                0,
                0,
                (),
            >>::call(__comp, __first1.deref(), i2)
            {
                __construct_at_ptr_2::<pair<BuilderSlot, *mut Statement>>(j2, i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && <T as CallWithOps<
                        *const pair<BuilderSlot, *mut Statement>,
                        *const pair<BuilderSlot, *mut Statement>,
                        bool,
                        pair<BuilderSlot, *mut Statement>,
                        pair<BuilderSlot, *mut Statement>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        (),
                    >>::call(__comp, __first1.deref(), {
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair::<BuilderSlot, *mut Statement>::assign_move(j2, i2);
                    j2 = j2.sub(1);
                }
                pair::<BuilderSlot, *mut Statement>::assign_move(
                    j2,
                    IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__first1),
                );
            } else {
                __construct_at_ptr_2::<pair<BuilderSlot, *mut Statement>>(
                    j2,
                    IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__first1),
                );
            }
            last2 = last2.add(1);
        }
        <unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>>::release(&raw mut h);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_move_flush_nodes_to_block_closure<T: Copy>(
    mut __first1: *mut pair<i32, *mut Node>,
    __last1: *mut pair<i32, *mut Node>,
    __first2: *mut pair<i32, *mut Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(
            unique_ptr_2<pair<i32, *mut Node>, *mut __destruct_n>,
            h = <unique_ptr_2<pair<i32, *mut Node>, *mut __destruct_n>>::with_p(__first2, &raw mut d)
        );
        let mut last2 = __first2;
        __construct_at::<pair<i32, *mut Node>>(
            last2,
            *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first1),
        );
        last2 = last2.add(1);
        while {
            __first1 = __first1.add(1);
            __first1
        } != __last1
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if FlushNodesToBlockClosure::<T>::call(__comp, *__first1, *i2) {
                __construct_at::<pair<i32, *mut Node>>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && FlushNodesToBlockClosure::<T>::call(__comp, *__first1, *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair::<i32, *mut Node>::assign_move(j2, i2);
                    j2 = j2.sub(1);
                }
                pair::<i32, *mut Node>::assign_move(
                    j2,
                    IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first1),
                );
            } else {
                __construct_at::<pair<i32, *mut Node>>(
                    j2,
                    *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first1),
                );
            }
            last2 = last2.add(1);
        }
        <unique_ptr_2<pair<i32, *mut Node>, *mut __destruct_n>>::release(&raw mut h);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_move_stable_sort_closure<T: Copy>(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    __first2: *mut *mut Tree,
    __comp: *mut StableSortClosure<T>,
) where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    if __first1 != __last1 {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(
            unique_ptr_2<*mut Tree, *mut __destruct_n>,
            h = <unique_ptr_2<*mut Tree, *mut __destruct_n>>::with_p(__first2, &raw mut d)
        );
        let mut last2 = __first2;
        __construct_at::<*mut Tree>(last2, *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first1));
        last2 = last2.add(1);
        while {
            __first1 = __first1.add(1);
            __first1
        } != __last1
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
                __comp, __first1, i2,
            ) {
                __construct_at::<*mut Tree>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
                        __comp,
                        __first1,
                        {
                            i2 = i2.sub(1);
                            i2
                        },
                    )
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first1);
            } else {
                __construct_at::<*mut Tree>(j2, *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first1));
            }
            last2 = last2.add(1);
        }
        <unique_ptr_2<*mut Tree, *mut __destruct_n>>::release(&raw mut h);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __merge_move_construct<T: Copy, U: Copy>(
    mut __first1: __wrap_iter<*mut T>,
    __last1: __wrap_iter<*mut T>,
    mut __first2: __wrap_iter<*mut T>,
    __last2: __wrap_iter<*mut T>,
    mut __result: *mut T,
    __comp: *mut U,
) where
    unique_ptr_2<T, *mut __destruct_n>: rt::Destroy,
    U: CallWithContext<T, T, bool>,
{
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(unique_ptr_2<T, *mut __destruct_n>, h = <unique_ptr_2<T, *mut __destruct_n>>::with_p(__result, &raw mut d));
    loop {
        if eq_wrap_iter::<T>(__first1, __last1) {
            while !eq_wrap_iter::<T>(__first2, __last2) {
                __construct_at::<T>(__result, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first2));
                __wrap_iter::<*mut T>::inc(&raw mut __first2);
                __result = __result.add(1);
            }
            <unique_ptr_2<T, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if eq_wrap_iter::<T>(__first2, __last2) {
            while !eq_wrap_iter::<T>(__first1, __last1) {
                __construct_at::<T>(__result, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first1));
                __wrap_iter::<*mut T>::inc(&raw mut __first1);
                __result = __result.add(1);
            }
            <unique_ptr_2<T, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if <U as CallWithContext<T, T, bool>>::call(__comp, *__first2.deref(), *__first1.deref()) {
            __construct_at::<T>(__result, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first2));
            __wrap_iter::<*mut T>::inc(&raw mut __first2);
        } else {
            __construct_at::<T>(__result, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first1));
            __wrap_iter::<*mut T>::inc(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

#[cfg(feature = "redline")]
pub unsafe fn __merge_move_construct_mutate_closure<T: Copy>(
    mut __first1: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    __last1: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    mut __first2: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    __last2: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    mut __result: *mut pair<BuilderSlot, *mut Statement>,
    __comp: *mut T,
) where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
{
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(
        unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>,
        h = <unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>>::with_p(__result, &raw mut d)
    );
    loop {
        if eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(__first1, __last1) {
            while !eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(__first2, __last2) {
                __construct_at_ptr_2::<pair<BuilderSlot, *mut Statement>>(
                    __result,
                    IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__first2),
                );
                __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first2);
                __result = __result.add(1);
            }
            <unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(__first2, __last2) {
            while !eq_wrap_iter::<pair<BuilderSlot, *mut Statement>>(__first1, __last1) {
                __construct_at_ptr_2::<pair<BuilderSlot, *mut Statement>>(
                    __result,
                    IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__first1),
                );
                __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first1);
                __result = __result.add(1);
            }
            <unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if <T as CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >>::call(__comp, __first2.deref(), __first1.deref())
        {
            __construct_at_ptr_2::<pair<BuilderSlot, *mut Statement>>(
                __result,
                IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__first2),
            );
            __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first2);
        } else {
            __construct_at_ptr_2::<pair<BuilderSlot, *mut Statement>>(
                __result,
                IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__first1),
            );
            __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __merge_move_construct_flush_nodes_to_block_closure<T: Copy>(
    mut __first1: *mut pair<i32, *mut Node>,
    __last1: *mut pair<i32, *mut Node>,
    mut __first2: *mut pair<i32, *mut Node>,
    __last2: *mut pair<i32, *mut Node>,
    mut __result: *mut pair<i32, *mut Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
) {
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(
        unique_ptr_2<pair<i32, *mut Node>, *mut __destruct_n>,
        h = <unique_ptr_2<pair<i32, *mut Node>, *mut __destruct_n>>::with_p(__result, &raw mut d)
    );
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at::<pair<i32, *mut Node>>(
                    __result,
                    *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            <unique_ptr_2<pair<i32, *mut Node>, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at::<pair<i32, *mut Node>>(
                    __result,
                    *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            <unique_ptr_2<pair<i32, *mut Node>, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if FlushNodesToBlockClosure::<T>::call(__comp, *__first2, *__first1) {
            __construct_at::<pair<i32, *mut Node>>(
                __result,
                *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __construct_at::<pair<i32, *mut Node>>(
                __result,
                *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __merge_move_construct_stable_sort_closure<T: Copy>(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    mut __first2: *mut *mut Tree,
    __last2: *mut *mut Tree,
    mut __result: *mut *mut Tree,
    __comp: *mut StableSortClosure<T>,
) where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(
        unique_ptr_2<*mut Tree, *mut __destruct_n>,
        h = <unique_ptr_2<*mut Tree, *mut __destruct_n>>::with_p(__result, &raw mut d)
    );
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at::<*mut Tree>(__result, *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first2));
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            <unique_ptr_2<*mut Tree, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at::<*mut Tree>(__result, *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first1));
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            <unique_ptr_2<*mut Tree, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
            __comp, __first2, __first1,
        ) {
            __construct_at::<*mut Tree>(__result, *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first2));
            __first2 = __first2.add(1);
        } else {
            __construct_at::<*mut Tree>(__result, *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first1));
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign<T: Copy, U: Copy>(
    mut __first1: *mut T,
    __last1: *mut T,
    mut __first2: *mut T,
    __last2: *mut T,
    mut __result: __wrap_iter<*mut T>,
    __comp: *mut U,
) where
    U: CallWithContext<T, T, bool>,
{
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first1);
                __first1 = __first1.add(1);
                __wrap_iter::<*mut T>::inc(&raw mut __result);
            }
            return;
        }
        if <U as CallWithContext<T, T, bool>>::call(__comp, *__first2, *__first1) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut T>::inc(&raw mut __result);
    }
    while __first2 != __last2 {
        *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move::<T>(__first2);
        __first2 = __first2.add(1);
        __wrap_iter::<*mut T>::inc(&raw mut __result);
    }
}

#[cfg(feature = "redline")]
pub unsafe fn __merge_move_assign_mutate_closure<T: Copy>(
    mut __first1: *mut pair<BuilderSlot, *mut Statement>,
    __last1: *mut pair<BuilderSlot, *mut Statement>,
    mut __first2: *mut pair<BuilderSlot, *mut Statement>,
    __last2: *mut pair<BuilderSlot, *mut Statement>,
    mut __result: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    __comp: *mut T,
) where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
{
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair::<BuilderSlot, *mut Statement>::assign_move(
                    __result.deref(),
                    IterOpsClassicAlgPolicy::__iter_move::<pair<BuilderSlot, *mut Statement>>(__first1),
                );
                __first1 = __first1.add(1);
                __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __result);
            }
            return;
        }
        if <T as CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >>::call(__comp, __first2, __first1)
        {
            pair::<BuilderSlot, *mut Statement>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move::<pair<BuilderSlot, *mut Statement>>(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair::<BuilderSlot, *mut Statement>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move::<pair<BuilderSlot, *mut Statement>>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __result);
    }
    while __first2 != __last2 {
        pair::<BuilderSlot, *mut Statement>::assign_move(
            __result.deref(),
            IterOpsClassicAlgPolicy::__iter_move::<pair<BuilderSlot, *mut Statement>>(__first2),
        );
        __first2 = __first2.add(1);
        __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __result);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __merge_move_assign_flush_nodes_to_block_closure<T: Copy>(
    mut __first1: *mut pair<i32, *mut Node>,
    __last1: *mut pair<i32, *mut Node>,
    mut __first2: *mut pair<i32, *mut Node>,
    __last2: *mut pair<i32, *mut Node>,
    mut __result: *mut pair<i32, *mut Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair::<i32, *mut Node>::assign_move(
                    __result,
                    IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if FlushNodesToBlockClosure::<T>::call(__comp, *__first2, *__first1) {
            pair::<i32, *mut Node>::assign_move(
                __result,
                IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair::<i32, *mut Node>::assign_move(
                __result,
                IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        pair::<i32, *mut Node>::assign_move(
            __result,
            IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first2),
        );
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __merge_move_assign_stable_sort_closure<T: Copy>(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    mut __first2: *mut *mut Tree,
    __last2: *mut *mut Tree,
    mut __result: *mut *mut Tree,
    __comp: *mut StableSortClosure<T>,
) where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result = *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first1);
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
            __comp, __first2, __first1,
        ) {
            *__result = *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result = *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first1);
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        *__result = *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first2);
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_move_ref<T: Copy, U: Copy>(
    __first1: __wrap_iter<*mut T>,
    mut __last1: __wrap_iter<*mut T>,
    __comp: *mut U,
    __len: isize,
    mut __first2: *mut T,
) where
    unique_ptr_2<T, *mut __destruct_n>: rt::Destroy,
    U: CallWithContext<T, T, bool>,
    __wrap_iter<*mut T>: BufferedInplaceMerge<U, T> + UpperBound<T, U> + LowerBound<T, U> + Rotate,
{
    match __len {
        0 => return,
        1 => {
            __construct_at::<T>(__first2, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(unique_ptr_2<T, *mut __destruct_n>, h2 = <unique_ptr_2<T, *mut __destruct_n>>::with_p(__first2, &raw mut d));
            if <U as CallWithContext<T, T, bool>>::call(
                __comp,
                *(*__wrap_iter::<*mut T>::dec(&raw mut __last1)).deref(),
                *__first1.deref(),
            ) {
                __construct_at::<T>(__first2, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__last1));
                __first2 = __first2.add(1);
                __construct_at::<T>(__first2, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first1));
            } else {
                __construct_at::<T>(__first2, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__first1));
                __first2 = __first2.add(1);
                __construct_at::<T>(__first2, *IterOpsClassicAlgPolicy::__iter_move_2::<T>(__last1));
            }
            <unique_ptr_2<T, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move::<T, U>(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.add(l2);
    __stable_sort::<T, U>(__first1, m, __comp, l2, __first2, l2);
    __stable_sort::<T, U>(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct::<T, U>(__first1, m, m, __last1, __first2, __comp);
}

#[cfg(feature = "redline")]
pub unsafe fn __stable_sort_move_mutate_closure<T: Copy>(
    __first1: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    mut __last1: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    __comp: *mut T,
    __len: isize,
    mut __first2: *mut pair<BuilderSlot, *mut Statement>,
) where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
    __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>: LowerBoundMut<pair<BuilderSlot, *mut Statement>, T>,
{
    match __len {
        0 => return,
        1 => {
            __construct_at_ptr_2::<pair<BuilderSlot, *mut Statement>>(
                __first2,
                IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(
                unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>,
                h2 = <unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>>::with_p(__first2, &raw mut d)
            );
            if <T as CallWithOps<
                *const pair<BuilderSlot, *mut Statement>,
                *const pair<BuilderSlot, *mut Statement>,
                bool,
                pair<BuilderSlot, *mut Statement>,
                pair<BuilderSlot, *mut Statement>,
                (),
                0,
                0,
                0,
                0,
                0,
                0,
                (),
            >>::call(
                __comp,
                (*__wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::dec(&raw mut __last1)).deref(),
                __first1.deref(),
            ) {
                __construct_at_ptr_2::<pair<BuilderSlot, *mut Statement>>(
                    __first2,
                    IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_ptr_2::<pair<BuilderSlot, *mut Statement>>(
                    __first2,
                    IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__first1),
                );
            } else {
                __construct_at_ptr_2::<pair<BuilderSlot, *mut Statement>>(
                    __first2,
                    IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_ptr_2::<pair<BuilderSlot, *mut Statement>>(
                    __first2,
                    IterOpsClassicAlgPolicy::__iter_move_2::<pair<BuilderSlot, *mut Statement>>(__last1),
                );
            }
            <unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_mutate_closure::<T>(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.add(l2);
    __stable_sort_mutate_closure::<T>(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_mutate_closure::<T>(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct_mutate_closure::<T>(__first1, m, m, __last1, __first2, __comp);
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_move<T: Copy>(
    __first1: *mut pair<i32, *mut Node>,
    mut __last1: *mut pair<i32, *mut Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
    __len: isize,
    mut __first2: *mut pair<i32, *mut Node>,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at::<pair<i32, *mut Node>>(
                __first2,
                *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(
                unique_ptr_2<pair<i32, *mut Node>, *mut __destruct_n>,
                h2 = <unique_ptr_2<pair<i32, *mut Node>, *mut __destruct_n>>::with_p(__first2, &raw mut d)
            );
            __last1 = __last1.sub(1);
            let p = __last1 as *const pair<i32, *mut Node>;
            let p_2 = __first1 as *const pair<i32, *mut Node>;
            if FlushNodesToBlockClosure::<T>::call(__comp, *p, *p_2) {
                __construct_at::<pair<i32, *mut Node>>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at::<pair<i32, *mut Node>>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first1),
                );
            } else {
                __construct_at::<pair<i32, *mut Node>>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at::<pair<i32, *mut Node>>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move::<pair<i32, *mut Node>>(__last1),
                );
            }
            <unique_ptr_2<pair<i32, *mut Node>, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_flush_nodes_to_block_closure::<T>(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.offset(l2);
    __stable_sort_flush_nodes_to_block_closure::<T>(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_flush_nodes_to_block_closure::<T>(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct_flush_nodes_to_block_closure::<T>(__first1, m, m, __last1, __first2, __comp);
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_move_stable_sort_closure<T: Copy>(
    __first1: *mut *mut Tree,
    mut __last1: *mut *mut Tree,
    __comp: *mut StableSortClosure<T>,
    __len: isize,
    mut __first2: *mut *mut Tree,
) where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    match __len {
        0 => return,
        1 => {
            __construct_at::<*mut Tree>(__first2, *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(
                unique_ptr_2<*mut Tree, *mut __destruct_n>,
                h2 = <unique_ptr_2<*mut Tree, *mut __destruct_n>>::with_p(__first2, &raw mut d)
            );
            __last1 = __last1.sub(1);
            if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
                __comp, __last1, __first1,
            ) {
                __construct_at::<*mut Tree>(__first2, *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__last1));
                __first2 = __first2.add(1);
                __construct_at::<*mut Tree>(__first2, *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first1));
            } else {
                __construct_at::<*mut Tree>(__first2, *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__first1));
                __first2 = __first2.add(1);
                __construct_at::<*mut Tree>(__first2, *IterOpsClassicAlgPolicy::__iter_move::<*mut Tree>(__last1));
            }
            <unique_ptr_2<*mut Tree, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_stable_sort_closure::<T>(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.offset(l2);
    __stable_sort_stable_sort_closure::<T>(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_stable_sort_closure::<T>(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct_stable_sort_closure::<T>(__first1, m, m, __last1, __first2, __comp);
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort<T: Copy, U: Copy>(
    __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    __comp: *mut U,
    __len: isize,
    __buff: *mut T,
    __buff_size: isize,
) where
    unique_ptr_2<T, *mut __destruct_n>: rt::Destroy,
    U: CallWithContext<T, T, bool>,
    __wrap_iter<*mut T>: BufferedInplaceMerge<U, T> + UpperBound<T, U> + LowerBound<T, U> + Rotate,
{
    match __len {
        0 | 1 => return,
        2 => {
            if <U as CallWithContext<T, T, bool>>::call(
                __comp,
                *(*__wrap_iter::<*mut T>::dec(&raw mut __last)).deref(),
                *__first.deref(),
            ) {
                IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut T>>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_wrap_iter::<T, U>(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(<unique_ptr_2<T, *mut __destruct_n>>::with_p(__buff, &raw mut d));
        __stable_sort_move_ref::<T, U>(__first, m, __comp, l2, __buff);
        __stable_sort_move_ref::<T, U>(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign::<T, U>(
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
    __stable_sort::<T, U>(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort::<T, U>(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_first::<T, U>(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
}

#[cfg(feature = "redline")]
pub unsafe fn __stable_sort_mutate_closure<T: Copy>(
    __first: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    mut __last: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>,
    __comp: *mut T,
    __len: isize,
    __buff: *mut pair<BuilderSlot, *mut Statement>,
    __buff_size: isize,
) where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
    __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>: LowerBoundMut<pair<BuilderSlot, *mut Statement>, T>,
{
    match __len {
        0 | 1 => return,
        2 => {
            if <T as CallWithOps<
                *const pair<BuilderSlot, *mut Statement>,
                *const pair<BuilderSlot, *mut Statement>,
                bool,
                pair<BuilderSlot, *mut Statement>,
                pair<BuilderSlot, *mut Statement>,
                (),
                0,
                0,
                0,
                0,
                0,
                0,
                (),
            >>::call(
                __comp,
                (*__wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::dec(&raw mut __last)).deref(),
                __first.deref(),
            ) {
                IterOpsClassicAlgPolicy::iter_swap_pair::<BuilderSlot, *mut Statement>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_builder_slot::<T>(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(<unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>>::with_p(
            __buff, &raw mut d,
        ));
        __stable_sort_move_mutate_closure::<T>(__first, m, __comp, l2, __buff);
        __stable_sort_move_mutate_closure::<T>(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign_mutate_closure::<T>(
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
    __stable_sort_mutate_closure::<T>(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_mutate_closure::<T>(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_first_mutate_closure::<T>(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_flush_nodes_to_block_closure<T: Copy>(
    __first: *mut pair<i32, *mut Node>,
    mut __last: *mut pair<i32, *mut Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
    __len: isize,
    __buff: *mut pair<i32, *mut Node>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            let p = __last as *const pair<i32, *mut Node>;
            let p_2 = __first as *const pair<i32, *mut Node>;
            if FlushNodesToBlockClosure::<T>::call(__comp, *p, *p_2) {
                IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, *mut Node>, i32, *mut Node>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_ptr_pair::<i32, *mut Node, FlushNodesToBlockClosure<T>>(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(<unique_ptr_2<pair<i32, *mut Node>, *mut __destruct_n>>::with_p(__buff, &raw mut d));
        __stable_sort_move::<T>(__first, m, __comp, l2, __buff);
        __stable_sort_move::<T>(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign_flush_nodes_to_block_closure::<T>(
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
    __stable_sort_flush_nodes_to_block_closure::<T>(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_flush_nodes_to_block_closure::<T>(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_first_flush_nodes_to_block_closure::<T>(
        __first,
        m,
        __last,
        __comp,
        l2,
        __len - l2,
        __buff,
        __buff_size,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_stable_sort_closure<T: Copy>(
    __first: *mut *mut Tree,
    mut __last: *mut *mut Tree,
    __comp: *mut StableSortClosure<T>,
    __len: isize,
    __buff: *mut *mut Tree,
    __buff_size: isize,
) where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
                __comp, __last, __first,
            ) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut *mut Tree>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_tree::<T>(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(<unique_ptr_2<*mut Tree, *mut __destruct_n>>::with_p(__buff, &raw mut d));
        __stable_sort_move_stable_sort_closure::<T>(__first, m, __comp, l2, __buff);
        __stable_sort_move_stable_sort_closure::<T>(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign_stable_sort_closure::<T>(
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
    __stable_sort_stable_sort_closure::<T>(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_stable_sort_closure::<T>(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_first_stable_sort_closure::<T>(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
}

#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut u32> as StableSort<OnAddedClosure, u32>: __stable_sort(__first: Self, __last: Self, __comp: *mut OnAddedClosure, __len: isize, __buff: *mut u32, __buff_size: isize) = __stable_sort::<u32, OnAddedClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut CaseInfo> as StableSort<CasesSortedByValueClosure, CaseInfo>: __stable_sort(__first: Self, __last: Self, __comp: *mut CasesSortedByValueClosure, __len: isize, __buff: *mut CaseInfo, __buff_size: isize) = __stable_sort::<CaseInfo, CasesSortedByValueClosure>);

#[cfg(feature = "redline")]
impl<T: Copy> StableSort<T, pair<BuilderSlot, *mut Statement>> for __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>
where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
    Self: LowerBoundMut<pair<BuilderSlot, *mut Statement>, T>,
{
    #[inline(always)]
    unsafe fn __stable_sort(
        __first: Self,
        __last: Self,
        __comp: *mut T,
        __len: isize,
        __buff: *mut pair<BuilderSlot, *mut Statement>,
        __buff_size: isize,
    ) {
        __stable_sort_mutate_closure::<T>(__first, __last, __comp, __len, __buff, __buff_size)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut SwitchOpCase as StableSortI32<ReduceInputGraphBranchClosure>: __stable_sort(__first: Self, __last: Self, __comp: *mut ReduceInputGraphBranchClosure, __len: isize, __buff: Self, __buff_size: isize) = __stable_sort_reduce_input_graph_branch_closure);

#[cfg(feature = "v8")]
impl<T: Copy> StableSortI32<FlushNodesToBlockClosure<T>> for *mut pair<i32, *mut Node> {
    #[inline(always)]
    unsafe fn __stable_sort(
        __first: Self,
        __last: Self,
        __comp: *mut FlushNodesToBlockClosure<T>,
        __len: isize,
        __buff: Self,
        __buff_size: isize,
    ) {
        __stable_sort_flush_nodes_to_block_closure::<T>(__first, __last, __comp, __len, __buff, __buff_size)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut WasmExport> as StableSort<DecodeExportSectionClosure, WasmExport>: __stable_sort(__first: Self, __last: Self, __comp: *mut DecodeExportSectionClosure, __len: isize, __buff: *mut WasmExport, __buff_size: isize) = __stable_sort_decode_export_section_closure);

#[cfg(feature = "v8")]
impl<T: Copy> StableSortI32<StableSortClosure<T>> for *mut *mut Tree
where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    #[inline(always)]
    unsafe fn __stable_sort(
        __first: Self,
        __last: Self,
        __comp: *mut StableSortClosure<T>,
        __len: isize,
        __buff: Self,
        __buff_size: isize,
    ) {
        __stable_sort_stable_sort_closure::<T>(__first, __last, __comp, __len, __buff, __buff_size)
    }
}

#[cfg(feature = "testing")]
rt::forward!(__wrap_iter<*mut *mut TestInfo> as StableSort<TestSuiteRunClosure, *mut TestInfo>: __stable_sort(__first: Self, __last: Self, __comp: *mut TestSuiteRunClosure, __len: isize, __buff: *mut *mut TestInfo, __buff_size: isize) = crate::test_::common::copies::lib::algorithm::__stable_sort);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<*mut pair<usize, i32>> as StableSort<LessVoid, pair<usize, i32>>: __stable_sort(__first: Self, __last: Self, __comp: *mut LessVoid, __len: isize, __buff: *mut pair<usize, i32>, __buff_size: isize) = crate::test_::unittests::copies::lib::algorithm::__stable_sort);

pub trait StableSort<T, U>: Sized {
    unsafe fn __stable_sort(
        __first: Self,
        __last: Self,
        __comp: *mut T,
        __len: isize,
        __buff: *mut U,
        __buff_size: isize,
    );
}

pub trait StableSortI32<T>: Sized {
    unsafe fn __stable_sort(
        __first: Self,
        __last: Self,
        __comp: *mut T,
        __len: isize,
        __buff: Self,
        __buff_size: isize,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_impl_ptr___wrap_iter<T: Copy, _Compare: Copy, const N: isize>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __comp: *mut _Compare,
) where
    unique_ptr_2<T, __temporary_buffer_deleter<T>>: rt::Destroy,
    __wrap_iter<*mut T>: StableSort<_Compare, T>,
{
    let len = sub_wrap_iter_ptr_ptr::<T>(__last, __first);
    rt::scoped!(unique_ptr_2<T, __temporary_buffer_deleter<T>>, unique_buf = <unique_ptr_2<T, __temporary_buffer_deleter<T>>>::new());
    let mut buf = pair::<*mut T, isize>::with_t1(std::ptr::null_mut::<T>(), 0);
    if len > N {
        <unique_ptr_2<T, __temporary_buffer_deleter<T>>>::assign_move(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<T>(len)).0,
        );
        buf.first = unique_buf.get_2();
        buf.second = (*<unique_ptr_2<T, __temporary_buffer_deleter<T>>>::get_deleter(&raw mut unique_buf)).__count;
    }
    <__wrap_iter<*mut T> as StableSort<_Compare, T>>::__stable_sort(
        __first, __last, __comp, len, buf.first, buf.second,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_impl<T: Copy, _Compare: Copy, const N: isize>(
    __first: *mut T,
    __last: *mut T,
    __comp: *mut _Compare,
) where
    unique_ptr_2<T, __temporary_buffer_deleter<T>>: rt::Destroy,
    *mut T: StableSortI32<_Compare>,
{
    let len: isize = rt::ptr_diff(__last, __first);
    rt::scoped!(unique_ptr_2<T, __temporary_buffer_deleter<T>>, unique_buf = <unique_ptr_2<T, __temporary_buffer_deleter<T>>>::new());
    let mut buf = pair::<*mut T, isize>::with_t1(std::ptr::null_mut::<T>(), 0);
    if len > N {
        <unique_ptr_2<T, __temporary_buffer_deleter<T>>>::assign_move(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<T>(len)).0,
        );
        buf.first = unique_buf.get_2();
        buf.second = (*<unique_ptr_2<T, __temporary_buffer_deleter<T>>>::get_deleter(&raw mut unique_buf)).__count;
    }
    <*mut T as StableSortI32<_Compare>>::__stable_sort(__first, __last, __comp, len, buf.first, buf.second);
}

#[cfg(feature = "v8")]
impl<_Compare: Copy, T: Copy, const N: isize> StableSortImpl<_Compare, N> for __wrap_iter<*mut T>
where
    unique_ptr_2<T, __temporary_buffer_deleter<T>>: rt::Destroy,
    Self: StableSort<_Compare, T>,
{
    #[inline(always)]
    unsafe fn __stable_sort_impl(__first: Self, __last: Self, __comp: *mut _Compare) {
        __stable_sort_impl_ptr___wrap_iter::<T, _Compare, N>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
impl<_Compare: Copy, T: Copy, const N: isize> StableSortImpl<_Compare, N> for *mut T
where
    unique_ptr_2<T, __temporary_buffer_deleter<T>>: rt::Destroy,
    Self: StableSortI32<_Compare>,
{
    #[inline(always)]
    unsafe fn __stable_sort_impl(__first: Self, __last: Self, __comp: *mut _Compare) {
        __stable_sort_impl::<T, _Compare, N>(__first, __last, __comp)
    }
}

pub trait StableSortImpl<_Compare, const N: isize>: Sized {
    unsafe fn __stable_sort_impl(__first: Self, __last: Self, __comp: *mut _Compare);
}

pub unsafe fn stable_sort<_RandomAccessIterator: Copy, _Compare: Copy, const N: isize>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
    mut __comp: _Compare,
) where
    _RandomAccessIterator: StableSortImpl<_Compare, N>,
{
    <_RandomAccessIterator as StableSortImpl<_Compare, N>>::__stable_sort_impl(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn __swap_ranges_ptr<T: Copy>(
    mut __first1: *mut T,
    __last1: *mut T,
    mut __first2: *mut T,
) -> pair<*mut T, *mut T> {
    while __first1 != __last1 {
        IterOpsClassicAlgPolicy::iter_swap::<*mut T>(__first1, __first2);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    pair::with_u1(__first1, __first2)
}

#[inline]
pub unsafe fn __swap_ranges<T: Copy>(
    mut __first1: __wrap_iter<*mut T>,
    __last1: __wrap_iter<*mut T>,
    mut __first2: __wrap_iter<*mut T>,
) -> pair<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
    while !eq_wrap_iter::<T>(__first1, __last1) {
        IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut T>>(__first1, __first2);
        __wrap_iter::<*mut T>::inc(&raw mut __first1);
        __wrap_iter::<*mut T>::inc(&raw mut __first2);
    }
    pair::with_u1(__first1, __first2)
}

#[inline]
pub unsafe fn transform_i8(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: __wrap_iter<*mut i8>,
    __op: impl Fn(u8) -> i32 + Copy,
) -> __wrap_iter<*mut i8> {
    while !eq_wrap_iter::<i8>(__first, __last) {
        *__result.deref() = __op(*__first.deref() as u8) as i8;
        __wrap_iter::<*mut i8>::inc(&raw mut __first);
        __wrap_iter::<*mut i8>::inc(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_i8_2(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: __wrap_iter<*mut i8>,
    __op: impl Fn(u8) -> i8 + Copy,
) -> __wrap_iter<*mut i8> {
    while !eq_wrap_iter::<i8>(__first, __last) {
        *__result.deref() = __op(*__first.deref() as u8);
        __wrap_iter::<*mut i8>::inc(&raw mut __first);
        __wrap_iter::<*mut i8>::inc(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: __wrap_iter<*mut i8>,
    __op: Option<unsafe fn(i32) -> i32>,
) -> __wrap_iter<*mut i8> {
    while !eq_wrap_iter::<i8>(__first, __last) {
        *__result.deref() = rt::known(__op)(*__first.deref() as i32) as i8;
        __wrap_iter::<*mut i8>::inc(&raw mut __first);
        __wrap_iter::<*mut i8>::inc(&raw mut __result);
    }
    __result
}

#[cfg(feature = "v8")]
rt::forward!(*mut f64 as Unique: __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<*mut f64, *mut f64> = __unique_f64);
#[cfg(feature = "v8")]
rt::forward!(*mut f32 as Unique: __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<*mut f32, *mut f32> = __unique_f32);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<*mut i8> as Unique: __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<__wrap_iter<*mut i8>, __wrap_iter<*mut i8>> = __unique_i8);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut f64> as Unique: __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<__wrap_iter<*mut f64>, __wrap_iter<*mut f64>> = __unique_f64_wrap_iter);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut f32> as Unique: __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<__wrap_iter<*mut f32>, __wrap_iter<*mut f32>> = __unique_f32_wrap_iter);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut i32> as Unique: __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<__wrap_iter<*mut i32>, __wrap_iter<*mut i32>> = __unique_i32);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<*mut string> as Unique: __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<__wrap_iter<*mut string>, __wrap_iter<*mut string>> = __unique_string);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut u32> as Unique: __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<__wrap_iter<*mut u32>, __wrap_iter<*mut u32>> = __unique_u32_wrap_iter);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut usize> as Unique: __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<__wrap_iter<*mut usize>, __wrap_iter<*mut usize>> = __unique_usize_wrap_iter);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as Unique: __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<*mut u32, *mut u32> = __unique_u32);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as Unique: __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<*mut usize, *mut usize> = __unique_usize);

pub trait Unique: Sized {
    unsafe fn __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<Self, Self>;
}

#[inline]
pub unsafe fn unique_with_pred<_ForwardIterator: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    mut __pred: __equal_to,
) -> _ForwardIterator
where
    _ForwardIterator: Unique,
{
    <_ForwardIterator as Unique>::__unique(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique<_ForwardIterator: Copy>(__first: _ForwardIterator, __last: _ForwardIterator) -> _ForwardIterator
where
    _ForwardIterator: Unique,
{
    unique_with_pred::<_ForwardIterator>(__first, __last, rt::zeroed!(__equal_to))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __reread_from_input_tag {
    pub _empty: u8,
}

// TODO: Change the name of __unwrap_iter_impl to something more appropriate
// The job of __unwrap_iter is to remove iterator wrappers (like reverse_iterator or __wrap_iter),
// to reduce the number of template instantiations and to enable pointer-based optimizations e.g. in std::copy.
//
// Some algorithms (e.g. std::copy, but not std::sort) need to convert an
// "unwrapped" result back into the original iterator type. Doing that is the job of __rewrap_iter.

/// Default case - we can't unwrap anything
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwrapIterImplFalse<_Iter> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Iter>,
}

#[cfg(feature = "v8")]
pub type UnwrapIterImplBitset = UnwrapIterImplFalse<__bit_iterator<__bitset<2, 128>, true>>;

#[cfg(feature = "torque_base")]
pub type UnwrapIterImplType =
    UnwrapIterImplFalse<__tree_const_iterator<*const Type, *mut __tree_node<*const Type, *const Type>>>;

pub type UnwrapIterImplUsizeTreeConstIterator =
    UnwrapIterImplFalse<__tree_const_iterator<usize, *mut __tree_node<usize, usize>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplNode =
    UnwrapIterImplFalse<__tree_const_iterator<*mut node::Node, *mut __tree_node<*mut node::Node, *mut node::Node>>>;

pub type UnwrapIterImplVoid =
    UnwrapIterImplFalse<__tree_const_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>>;

pub type UnwrapIterImplI32BackInsertIterator = UnwrapIterImplFalse<back_insert_iterator<vector<i32, allocator<i32>>>>;

pub type UnwrapIterImplU8BackInsertIterator = UnwrapIterImplFalse<back_insert_iterator<vector<u8, allocator<u8>>>>;

pub type UnwrapIterImplU32 = UnwrapIterImplFalse<back_insert_iterator<vector<u32, allocator<u32>>>>;

pub type UnwrapIterImplU16BackInsertIterator = UnwrapIterImplFalse<back_insert_iterator<vector<u16, allocator<u16>>>>;

#[cfg(feature = "v8")]
pub type UnwrapIterImplMemoryRange =
    UnwrapIterImplFalse<back_insert_iterator<vector<MemoryRange, allocator<MemoryRange>>>>;

pub type UnwrapIterImplStringVector = UnwrapIterImplFalse<insert_iterator<vector<string, allocator<string>>>>;

#[cfg(feature = "redline")]
pub type UnwrapIterImplBuilderSlot =
    UnwrapIterImplFalse<reverse_iterator<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>>;

pub type UnwrapIterImplUsizePair = UnwrapIterImplFalse<reverse_iterator<__wrap_iter<*mut pair<usize, i32>>>>;

impl<_Iter: Copy> UnwrapIterImplFalse<_Iter> {
    #[inline]
    pub unsafe fn __rewrap(p1: _Iter, __iter: _Iter) -> _Iter { __iter }

    #[inline]
    pub unsafe fn __unwrap(__i: _Iter) -> _Iter { __i }
}

impl<_Iter: Copy> Rewrap<_Iter, _Iter> for UnwrapIterImplFalse<_Iter> {
    #[inline(always)]
    unsafe fn __rewrap(p1: _Iter, __iter: _Iter) -> _Iter { UnwrapIterImplFalse::<_Iter>::__rewrap(p1, __iter) }
}

impl<_Iter: Copy> Unwrap<_Iter, _Iter> for UnwrapIterImplFalse<_Iter> {
    #[inline(always)]
    unsafe fn __unwrap(__i: _Iter) -> _Iter { UnwrapIterImplFalse::<_Iter>::__unwrap(__i) }
}

// TODO(hardening): make sure that the following unwrapping doesn't unexpectedly turn hardened iterators into raw
// pointers.

/// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl<_Iter> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Iter>,
}

#[cfg(feature = "unittests")]
pub type UnwrapIterImplI8 = __unwrap_iter_impl<*const variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeVariant =
    __unwrap_iter_impl<*const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeVariant_2 =
    __unwrap_iter_impl<*const variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplFlag = __unwrap_iter_impl<*const variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "testing")]
pub type UnwrapIterImplWasmValue =
    __unwrap_iter_impl<*const variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplI32DictionaryEntry = __unwrap_iter_impl<*mut DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplU8DictionaryEntry = __unwrap_iter_impl<*mut DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplU16DictionaryEntry = __unwrap_iter_impl<*mut DictionaryEntry<vector<u16, allocator<u16>>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplGCed =
    __unwrap_iter_impl<__wrap_iter<*const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type UnwrapIterImplFnWrapIter =
    __unwrap_iter_impl<__wrap_iter<*mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>>;

#[cfg(feature = "v8")]
pub type UnwrapIterImplWasmCode = __unwrap_iter_impl<__wrap_iter<*mut unique_ptr<WasmCode, default_delete<WasmCode>>>>;

pub type UnwrapIterImplUsizeVector = __unwrap_iter_impl<__wrap_iter<*mut vector<usize, allocator<usize>>>>;

pub type UnwrapIterImplU8Pair = __unwrap_iter_impl<*mut pair<span<u8, *const u8>, rt::MemberFn>>;

#[cfg(feature = "v8")]
pub type UnwrapIterImplString = __unwrap_iter_impl<*mut pair<Handle<String>, Handle<Object>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type UnwrapIterImplFn = __unwrap_iter_impl<
    *mut pair<Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplCopyableAnyTuple =
    __unwrap_iter_impl<*mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeTuplePtr =
    __unwrap_iter_impl<*mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>;

pub type UnwrapIterImplElementOfImplCorpusTypeTuplePtr_2 =
    __unwrap_iter_impl<*mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplCopyableAnyList = __unwrap_iter_impl<*mut TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type UnwrapIterImplI32Tuple = __unwrap_iter_impl<*mut TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplStringTuple = __unwrap_iter_impl<
    *mut TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeTupleVariant = __unwrap_iter_impl<
    *mut TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplVariant = __unwrap_iter_impl<
    *mut TupleList<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplTuple = __unwrap_iter_impl<*mut TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplI8_2 = __unwrap_iter_impl<*mut variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeVariant_3 =
    __unwrap_iter_impl<*mut variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeVariant_4 =
    __unwrap_iter_impl<*mut variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplFlag_2 = __unwrap_iter_impl<*mut variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "testing")]
pub type UnwrapIterImplWasmValue_2 =
    __unwrap_iter_impl<*mut variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>;

#[cfg(feature = "v8")]
pub type UnwrapIterImplSourceTextModule = __unwrap_iter_impl<
    *mut *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
>;

impl<T: Copy> __unwrap_iter_impl<*mut T> {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut T, __unwrapped_iter: *mut T) -> *mut T {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __orig_iter))
    }
}

impl<T: Copy> __unwrap_iter_impl<*const T> {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const T, __unwrapped_iter: *const T) -> *const T {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __orig_iter))
    }
}

impl<T: Copy> __unwrap_iter_impl<__wrap_iter<*mut T>> {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: __wrap_iter<*mut T>, __unwrapped_iter: *mut T) -> __wrap_iter<*mut T> {
        __orig_iter.add(rt::ptr_diff(__unwrapped_iter, __to_address::<*mut T>(__orig_iter)))
    }
}

impl<T: Copy> __unwrap_iter_impl<__wrap_iter<*const T>> {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: __wrap_iter<*const T>, __unwrapped_iter: *const T) -> __wrap_iter<*const T> {
        __orig_iter.add(rt::ptr_diff(__unwrapped_iter, __to_address::<*const T>(__orig_iter)))
    }
}

impl<T: Copy> __unwrap_iter_impl<__wrap_iter<T>> {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter<T>) -> T { __to_address::<T>(__i) }
}

impl<T: Copy> Rewrap<*mut T, *mut T> for __unwrap_iter_impl<*mut T> {
    #[inline(always)]
    unsafe fn __rewrap(__orig_iter: *mut T, __unwrapped_iter: *mut T) -> *mut T {
        __unwrap_iter_impl::<*mut T>::__rewrap(__orig_iter, __unwrapped_iter)
    }
}

impl<T: Copy> Rewrap<*const T, *const T> for __unwrap_iter_impl<*const T> {
    #[inline(always)]
    unsafe fn __rewrap(__orig_iter: *const T, __unwrapped_iter: *const T) -> *const T {
        __unwrap_iter_impl::<*const T>::__rewrap(__orig_iter, __unwrapped_iter)
    }
}

impl<T: Copy> Rewrap<__wrap_iter<*mut T>, *mut T> for __unwrap_iter_impl<__wrap_iter<*mut T>> {
    #[inline(always)]
    unsafe fn __rewrap(__orig_iter: __wrap_iter<*mut T>, __unwrapped_iter: *mut T) -> __wrap_iter<*mut T> {
        __unwrap_iter_impl::<__wrap_iter<*mut T>>::__rewrap(__orig_iter, __unwrapped_iter)
    }
}

impl<T: Copy> Rewrap<__wrap_iter<*const T>, *const T> for __unwrap_iter_impl<__wrap_iter<*const T>> {
    #[inline(always)]
    unsafe fn __rewrap(__orig_iter: __wrap_iter<*const T>, __unwrapped_iter: *const T) -> __wrap_iter<*const T> {
        __unwrap_iter_impl::<__wrap_iter<*const T>>::__rewrap(__orig_iter, __unwrapped_iter)
    }
}

impl<T: Copy> Unwrap<__wrap_iter<T>, T> for __unwrap_iter_impl<__wrap_iter<T>> {
    #[inline(always)]
    unsafe fn __unwrap(__i: __wrap_iter<T>) -> T { __unwrap_iter_impl::<__wrap_iter<T>>::__unwrap(__i) }
}

pub trait Unwrap<_Iter, T>: Sized {
    unsafe fn __unwrap(__i: _Iter) -> T;
}

#[inline]
pub unsafe fn __unwrap_iter<_Iter: Copy>(__i: _Iter) -> _Iter {
    // Allow input_iterators to be passed to __unwrap_iter (but not __rewrap_iter)

    __i
}

#[inline]
pub unsafe fn __unwrap_iter_2<_Iter: Copy, T: Copy, _Impl: Copy>(__i: _Iter) -> T
where
    _Impl: Unwrap<_Iter, T>,
{
    // Allow input_iterators to be passed to __unwrap_iter (but not __rewrap_iter)

    <_Impl as Unwrap<_Iter, T>>::__unwrap(__i)
}

pub trait Rewrap<_Iter, T>: Sized {
    unsafe fn __rewrap(__orig_iter: _Iter, __unwrapped_iter: T) -> _Iter;
}

#[inline]
pub unsafe fn __rewrap_iter<_OrigIter: Copy, _Iter: Copy, _Impl: Copy>(
    __orig_iter: _OrigIter,
    __iter: _Iter,
) -> _OrigIter
where
    _Impl: Rewrap<_OrigIter, _Iter>,
{
    <_Impl as Rewrap<_OrigIter, _Iter>>::__rewrap(__orig_iter, __iter)
}

// __unwrap_range and __rewrap_range are used to unwrap ranges which may have different iterator and sentinel types.
// __unwrap_iter and __rewrap_iter don't work for this, because they assume that the iterator and sentinel have
// the same type. __unwrap_range tries to get two iterators and then forward to __unwrap_iter.

#[inline]
pub unsafe fn __unwrap_range<_Iter: Copy>(__first: _Iter, __last: _Iter) -> pair<_Iter, _Iter> {
    pair::<_Iter, _Iter>::with_u1(__unwrap_iter::<_Iter>(__first), __unwrap_iter::<_Iter>(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2<_Iter: Copy, T: Copy, U: Copy>(__first: _Iter, __last: _Iter) -> pair<T, T>
where
    U: Unwrap<_Iter, T>,
{
    pair::<T, T>::with_u1(__unwrap_iter_2::<_Iter, T, U>(__first), __unwrap_iter_2::<_Iter, T, U>(__last))
}

impl<T: Copy> UnwrapRange<*mut T> for *mut T {
    #[inline(always)]
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<*mut T, *mut T> {
        __unwrap_range::<*mut T>(__first, __last)
    }
}

impl<T: Copy> UnwrapRange<*const T> for *const T {
    #[inline(always)]
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<*const T, *const T> {
        __unwrap_range::<*const T>(__first, __last)
    }
}

impl<T: Copy> UnwrapRange<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>>
    for raw_hash_set_iterator<FlatHashSetPolicy<T>, T>
{
    #[inline(always)]
    unsafe fn __unwrap_range(
        __first: Self,
        __last: Self,
    ) -> pair<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>, raw_hash_set_iterator<FlatHashSetPolicy<T>, T>> {
        __unwrap_range_2::<
            raw_hash_set_iterator<FlatHashSetPolicy<T>, T>,
            raw_hash_set_iterator<FlatHashSetPolicy<T>, T>,
            UnwrapIterImplFalse<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>>,
        >(__first, __last)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: bool, U: Copy> UnwrapRange<__bit_iterator<T, N, U>> for __bit_iterator<T, N, U> {
    #[inline(always)]
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<__bit_iterator<T, N, U>, __bit_iterator<T, N, U>> {
        __unwrap_range_2::<__bit_iterator<T, N, U>, __bit_iterator<T, N, U>, UnwrapIterImplFalse<__bit_iterator<T, N, U>>>(
            __first, __last,
        )
    }
}

impl<T: Copy> UnwrapRange<__deque_iterator<T, *mut T, *mut *mut T>> for __deque_iterator<T, *mut T, *mut *mut T> {
    #[inline(always)]
    unsafe fn __unwrap_range(
        __first: Self,
        __last: Self,
    ) -> pair<__deque_iterator<T, *mut T, *mut *mut T>, __deque_iterator<T, *mut T, *mut *mut T>> {
        __unwrap_range_2::<
            __deque_iterator<T, *mut T, *mut *mut T>,
            __deque_iterator<T, *mut T, *mut *mut T>,
            UnwrapIterImplFalse<__deque_iterator<T, *mut T, *mut *mut T>>,
        >(__first, __last)
    }
}

impl<T: Copy> UnwrapRange<__hash_const_iterator<*mut __hash_node<T, T>>>
    for __hash_const_iterator<*mut __hash_node<T, T>>
{
    #[inline(always)]
    unsafe fn __unwrap_range(
        __first: Self,
        __last: Self,
    ) -> pair<__hash_const_iterator<*mut __hash_node<T, T>>, __hash_const_iterator<*mut __hash_node<T, T>>> {
        __unwrap_range_2::<
            __hash_const_iterator<*mut __hash_node<T, T>>,
            __hash_const_iterator<*mut __hash_node<T, T>>,
            UnwrapIterImplFalse<__hash_const_iterator<*mut __hash_node<T, T>>>,
        >(__first, __last)
    }
}

#[cfg(feature = "shell")]
rt::forward!(__hash_map_iterator<__hash_iterator<*mut HashNodeCounter>> as UnwrapRange<__hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>>: __unwrap_range(__first: Self, __last: Self) -> PairStringHashValueTypeHashMapIteratorString = __unwrap_range_2::<__hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>, __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>, UnwrapIterImplFalse<__hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>>>);
rt::forward!(MapIteratorU32U32 as UnwrapRange<MapIteratorU32U32>: __unwrap_range(__first: Self, __last: Self) -> pair<MapIteratorU32U32, MapIteratorU32U32> = __unwrap_range_2::<MapIteratorU32U32, MapIteratorU32U32, UnwrapIterImplFalse<MapIteratorU32U32>>);
rt::forward!(__tree_const_iterator<i32, *mut __tree_node_2<i32>> as UnwrapRange<__tree_const_iterator<i32, *mut __tree_node_2<i32>>>: __unwrap_range(__first: Self, __last: Self) -> PairI32TreeConstIteratorI32 = __unwrap_range_2::<__tree_const_iterator<i32, *mut __tree_node_2<i32>>, __tree_const_iterator<i32, *mut __tree_node_2<i32>>, UnwrapIterImplFalse<__tree_const_iterator<i32, *mut __tree_node_2<i32>>>>);

impl<T: Copy> UnwrapRange<T> for __wrap_iter<T> {
    #[inline(always)]
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<T, T> {
        __unwrap_range_2::<__wrap_iter<T>, T, __unwrap_iter_impl<__wrap_iter<T>>>(__first, __last)
    }
}

impl<T: Copy> UnwrapRange<move_iterator<__wrap_iter<*mut T>>> for move_iterator<__wrap_iter<*mut T>> {
    #[inline(always)]
    unsafe fn __unwrap_range(
        __first: Self,
        __last: Self,
    ) -> pair<move_iterator<__wrap_iter<*mut T>>, move_iterator<__wrap_iter<*mut T>>> {
        __unwrap_range_2::<
            move_iterator<__wrap_iter<*mut T>>,
            move_iterator<__wrap_iter<*mut T>>,
            UnwrapIterImplFalse<move_iterator<__wrap_iter<*mut T>>>,
        >(__first, __last)
    }
}

impl<T: Copy> UnwrapRange<reverse_iterator<T>> for reverse_iterator<T> {
    #[inline(always)]
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<reverse_iterator<T>, reverse_iterator<T>> {
        __unwrap_range_2::<reverse_iterator<T>, reverse_iterator<T>, UnwrapIterImplFalse<reverse_iterator<T>>>(
            __first, __last,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SparseBitVectorIterator as UnwrapRange<SparseBitVectorIterator>: __unwrap_range(__first: Self, __last: Self) -> pair<SparseBitVectorIterator, SparseBitVectorIterator> = __unwrap_range_2::<SparseBitVectorIterator, SparseBitVectorIterator, UnwrapIterImplFalse<SparseBitVectorIterator>>);

#[inline]
pub unsafe fn __rewrap_range<_Sent: Copy, _Unwrapped: Copy, T: Copy>(__orig_iter: _Sent, __iter: _Unwrapped) -> _Sent
where
    T: Rewrap<_Sent, _Unwrapped>,
{
    __rewrap_iter::<_Sent, _Unwrapped, T>(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __upper_bound<_Tp: Copy, T: Copy>(
    mut __first: __wrap_iter<*mut _Tp>,
    __last: __wrap_iter<*mut _Tp>,
    __value: *const _Tp,
    __comp: *mut T,
    __proj: *mut __identity,
) -> __wrap_iter<*mut _Tp>
where
    T: CallWithContext<_Tp, _Tp, bool>,
{
    let mut len = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut _Tp>>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut::<__wrap_iter<*mut _Tp>>(__first, half_len);
        if __invoke_ref_4::<T, _Tp, _Tp, bool>(__comp, *__value, *__invoke_identity::<*mut _Tp>(*__proj, mid.deref())) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut _Tp>::inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_pair_ptr___wrap_iter<T: Copy, U: Copy, V: Copy>(
    mut __first: __wrap_iter<*mut pair<T, U>>,
    __last: __wrap_iter<*mut pair<T, U>>,
    __value: *const pair<T, U>,
    __comp: *mut V,
    __proj: *mut __identity,
) -> __wrap_iter<*mut pair<T, U>>
where
    *mut V: InvokeMutateClosure<T, U, *const pair<T, U>, *mut pair<T, U>>,
{
    let mut len = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut pair<T, U>>>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut::<__wrap_iter<*mut pair<T, U>>>(__first, half_len);
        if <*mut V as InvokeMutateClosure<T, U, *const pair<T, U>, *mut pair<T, U>>>::__invoke(
            __comp,
            __value,
            __invoke_identity::<*mut pair<T, U>>(*__proj, mid.deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut pair<T, U>>::inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __upper_bound_block(
    mut __first: *const *mut Block,
    __last: *const *mut Block,
    __value: *const OpIndex,
    __comp: impl Fn(OpIndex, *const Block) -> bool + Copy,
    __proj: *mut __identity,
) -> *const *mut Block {
    let mut len = IterOpsClassicAlgPolicy::distance::<*const *mut Block>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut::<*const *mut Block>(__first, half_len);
        if __invoke_closure_op_index(__comp, *__value, *__invoke_identity::<*const *mut Block>(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __upper_bound_i32<T: Copy>(
    mut __first: *mut pair<i32, *mut Node>,
    __last: *mut pair<i32, *mut Node>,
    __value: *const pair<i32, *mut Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
    __proj: *mut __identity,
) -> *mut pair<i32, *mut Node> {
    let mut len = IterOpsClassicAlgPolicy::distance::<*mut pair<i32, *mut Node>>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut::<*mut pair<i32, *mut Node>>(__first, half_len);
        if __invoke_13::<
            FlushNodesToBlockClosure<T>,
            pair<i32, *mut Node>,
            pair<i32, *mut Node>,
            bool,
            pair<i32, *mut Node>,
            pair<i32, *mut Node>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >(__comp, *__value, *__invoke_identity::<*mut pair<i32, *mut Node>>(*__proj, mid))
        {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __upper_bound_tree<T: Copy>(
    mut __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __value: *const *mut Tree,
    __comp: *mut StableSortClosure<T>,
    __proj: *mut __identity,
) -> *mut *mut Tree
where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    let mut len = IterOpsClassicAlgPolicy::distance::<*mut *mut Tree>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut::<*mut *mut Tree>(__first, half_len);
        if __invoke_tree_ref::<T>(__comp, __value, __invoke_identity::<*mut *mut Tree>(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __upper_bound_live_range<_Compare: Copy>(
    mut __first: *mut *mut LiveRange,
    __last: *mut *mut LiveRange,
    __value: *const *mut LiveRange,
    __comp: *mut _Compare,
    __proj: *mut __identity,
) -> *mut *mut LiveRange
where
    _Compare: InvokeVoid<*mut LiveRange, *mut LiveRange, *mut _Compare, *const *mut LiveRange, *mut *mut LiveRange>,
{
    let mut len = IterOpsClassicAlgPolicy::distance::<*mut *mut LiveRange>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut::<*mut *mut LiveRange>(__first, half_len);
        if <_Compare as InvokeVoid<
            *mut LiveRange,
            *mut LiveRange,
            *mut _Compare,
            *const *mut LiveRange,
            *mut *mut LiveRange,
        >>::__invoke(*__comp, *__value, *__invoke_identity::<*mut *mut LiveRange>(*__proj, mid))
        {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

pub trait InvokeMutateClosure<T, U, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2) -> bool;
}

#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut u32> as UpperBound<u32, OnAddedClosure>: __upper_bound(__first: Self, __last: Self, __value: *const u32, __comp: *mut OnAddedClosure, __proj: *mut __identity) -> Self = __upper_bound::<u32, OnAddedClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut CaseInfo> as UpperBound<CaseInfo, CasesSortedByValueClosure>: __upper_bound(__first: Self, __last: Self, __value: *const CaseInfo, __comp: *mut CasesSortedByValueClosure, __proj: *mut __identity) -> Self = __upper_bound::<CaseInfo, CasesSortedByValueClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut WasmExport> as UpperBound<WasmExport, DecodeExportSectionClosure>: __upper_bound(__first: Self, __last: Self, __value: *const WasmExport, __comp: *mut DecodeExportSectionClosure, __proj: *mut __identity) -> Self = __upper_bound::<WasmExport, DecodeExportSectionClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const pair<*const rt::c_void, *const rt::c_void>> as UpperBoundLiveRange<*const rt::c_void, TryFindNodeClosure>: __upper_bound(__first: Self, __last: Self, __value: *const *const rt::c_void, __comp: *mut TryFindNodeClosure, __proj: *mut __identity) -> Self = __upper_bound_try_find_node_closure);
#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<*mut *const ExternMacro> as UpperBound<*const ExternMacro, NameOverloadsClosure>: __upper_bound(__first: Self, __last: Self, __value: *const *const ExternMacro, __comp: *mut NameOverloadsClosure, __proj: *mut __identity) -> Self = crate::src::torque::copies::lib::algorithm::__upper_bound);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const pair<i32, i32>> as UpperBoundLiveRange<pair<i32, i32>, Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>>: __upper_bound(__first: Self, __last: Self, __value: *const pair<i32, i32>, __comp: *mut Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>, __proj: *mut __identity) -> Self = __upper_bound_fn);
#[cfg(feature = "tests")]
rt::forward!(*const u32 as UpperBoundLiveRange<u32, LessVoid>: __upper_bound(__first: Self, __last: Self, __value: Self, __comp: *mut LessVoid, __proj: *mut __identity) -> Self = crate::test_::shared::copies::lib::algorithm::__upper_bound);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const usize> as UpperBoundLiveRange<usize, LessVoid>: __upper_bound(__first: Self, __last: Self, __value: *const usize, __comp: *mut LessVoid, __proj: *mut __identity) -> Self = __upper_bound_void);

#[cfg(feature = "v8")]
impl<_Compare: Copy> UpperBoundLiveRange<*mut LiveRange, _Compare> for *mut *mut LiveRange
where
    _Compare: InvokeVoid<*mut LiveRange, *mut LiveRange, *mut _Compare, *const *mut LiveRange, Self>,
{
    #[inline(always)]
    unsafe fn __upper_bound(
        __first: Self,
        __last: Self,
        __value: *const *mut LiveRange,
        __comp: *mut _Compare,
        __proj: *mut __identity,
    ) -> Self {
        __upper_bound_live_range::<_Compare>(__first, __last, __value, __comp, __proj)
    }
}

pub trait UpperBoundLiveRange<_Tp, _Compare>: Sized {
    unsafe fn __upper_bound(
        __first: Self,
        __last: Self,
        __value: *const _Tp,
        __comp: *mut _Compare,
        __proj: *mut __identity,
    ) -> Self;
}

#[inline]
pub unsafe fn upper_bound_with_comp<_ForwardIterator: Copy, _Tp: Copy, _Compare: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: *const _Tp,
    mut __comp: _Compare,
) -> _ForwardIterator
where
    _ForwardIterator: UpperBoundLiveRange<_Tp, _Compare>,
{
    <_ForwardIterator as UpperBoundLiveRange<_Tp, _Compare>>::__upper_bound(
        __first,
        __last,
        __value,
        &raw mut __comp,
        &mut rt::zeroed!(__identity),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn upper_bound_with_comp_block(
    __first: *const *mut Block,
    __last: *const *mut Block,
    __value: *const OpIndex,
    __comp: impl Fn(OpIndex, *const Block) -> bool + Copy,
) -> *const *mut Block {
    __upper_bound_block(__first, __last, __value, __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound<_ForwardIterator: Copy, _Tp: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: *const _Tp,
) -> _ForwardIterator
where
    _ForwardIterator: UpperBoundLiveRange<_Tp, LessVoid>,
{
    upper_bound_with_comp::<_ForwardIterator, _Tp, LessVoid>(__first, __last, __value, rt::zeroed!(LessVoid))
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/algorithm.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
