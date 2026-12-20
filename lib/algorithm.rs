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
// From third_party/libc++/src/include/__algorithm/adjacent_find.h, third_party/libc++/src/include/__algorithm/all_of.h, third_party/libc++/src/include/__algorithm/any_of.h, third_party/libc++/src/include/__algorithm/binary_search.h, third_party/libc++/src/include/__algorithm/clamp.h, third_party/libc++/src/include/__algorithm/comp.h, third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/copy_backward.h, third_party/libc++/src/include/__algorithm/copy_if.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/count.h, third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/equal.h, third_party/libc++/src/include/__algorithm/fill.h, third_party/libc++/src/include/__algorithm/fill_n.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/find_end.h, third_party/libc++/src/include/__algorithm/find_first_of.h, third_party/libc++/src/include/__algorithm/find_if.h, third_party/libc++/src/include/__algorithm/for_each.h, third_party/libc++/src/include/__algorithm/for_each_segment.h, third_party/libc++/src/include/__algorithm/generate.h, third_party/libc++/src/include/__algorithm/half_positive.h, third_party/libc++/src/include/__algorithm/in_out_result.h, third_party/libc++/src/include/__algorithm/includes.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/iter_swap.h, third_party/libc++/src/include/__algorithm/iterator_operations.h, third_party/libc++/src/include/__algorithm/lexicographical_compare.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/make_heap.h, third_party/libc++/src/include/__algorithm/max.h, third_party/libc++/src/include/__algorithm/max_element.h, third_party/libc++/src/include/__algorithm/min.h, third_party/libc++/src/include/__algorithm/min_element.h, third_party/libc++/src/include/__algorithm/mismatch.h, third_party/libc++/src/include/__algorithm/move.h, third_party/libc++/src/include/__algorithm/move_backward.h, third_party/libc++/src/include/__algorithm/none_of.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/partition.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/ranges_any_of.h, third_party/libc++/src/include/__algorithm/ranges_equal.h, third_party/libc++/src/include/__algorithm/ranges_fill.h, third_party/libc++/src/include/__algorithm/ranges_lower_bound.h, third_party/libc++/src/include/__algorithm/ranges_max_element.h, third_party/libc++/src/include/__algorithm/ranges_min_element.h, third_party/libc++/src/include/__algorithm/ranges_sort.h, third_party/libc++/src/include/__algorithm/ranges_transform.h, third_party/libc++/src/include/__algorithm/ranges_upper_bound.h, third_party/libc++/src/include/__algorithm/remove.h, third_party/libc++/src/include/__algorithm/remove_if.h, third_party/libc++/src/include/__algorithm/replace.h, third_party/libc++/src/include/__algorithm/reverse.h, third_party/libc++/src/include/__algorithm/rotate.h, third_party/libc++/src/include/__algorithm/search.h, third_party/libc++/src/include/__algorithm/set_intersection.h, third_party/libc++/src/include/__algorithm/shuffle.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/simd_utils.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/sort_heap.h, third_party/libc++/src/include/__algorithm/stable_sort.h, third_party/libc++/src/include/__algorithm/swap_ranges.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/unique.h, third_party/libc++/src/include/__algorithm/unique_copy.h, third_party/libc++/src/include/__algorithm/unwrap_iter.h, third_party/libc++/src/include/__algorithm/unwrap_range.h, third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe::{Dtor, NewWithZone, OpAssign};
use crate::include::v8_platform::{IdleTask, Task};
use crate::lib::{compare, deque, map, queue};
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseTrue, atomic};
use crate::lib::bit::{__bit_log2, __countr_zero};
use crate::lib::compare::{Closure, CmpUnspecifiedParam, lt_strong_ordering, lt_strong_ordering_2, strong_ordering};
use crate::lib::deque::__deque_iterator;
use crate::lib::functional::{RangesLess, __identity, greater, identity, less};
use crate::lib::hash_table::{HashNodeU32Usize, __hash_const_iterator, __hash_node, __hash_node_base};
use crate::lib::iterator::{
    ADVANCE, AddAssign, DISTANCE, ITER_MOVE, ITER_SWAP, IterSwapFn, MoveIteratorTask, NEXT, SpecializedAlgorithmStr,
    __advance, __distance, __fn, __next, __wrap_iter, back_insert_iterator, bidirectional_iterator_tag, cmp_ptr,
    eq_ptr, eq_reverse_iterator, eq_reverse_iterator_ptr, eq_wrap_iter, eq_wrap_iter_wrap_iter, forward_iterator_tag,
    insert_iterator, move_iterator, ne_2, ne_wrap_iter, next, ostreambuf_iterator, prev_with_n,
    random_access_iterator_tag, reverse_iterator, sub_wrap_iter, sub_wrap_iter_ptr_ptr,
};
use crate::lib::list::list;
use crate::lib::map::{MapIteratorU32U32, __map_const_iterator};
use crate::lib::memory::{
    __allocate_unique_temporary_buffer, __assume_valid_range, __assume_valid_range_wrap_iter_ref,
    __construct_at_with_arg, __construct_at_with_arg_2, __destruct_n, __temporary_buffer_deleter, __to_address,
    allocator, default_delete, shared_ptr, unique_ptr, unique_ptr_2,
};
use crate::lib::span::span;
use crate::lib::string::{
    __constexpr_memchr_const, __constexpr_memcmp_equal, __constexpr_memmove, __constexpr_memmove_2,
    __constexpr_memmove_const, __constexpr_memmove_const_ptr, eq_str, string,
};
use crate::lib::string_view::{eq, string_view};
use crate::lib::tree::{
    GetValue, __tree_const_iterator, __tree_node, __tree_node_2, eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::tuple::{TupleListList, tuple_4};
use crate::lib::type_traits::{
    CallWithAlt, CallWithArgs, CallWithArgsAndArgs, CallWithI8, CallWithPrefix, CallWithSeed, CallWithUsize, __invoke,
    __invoke_closure_3, __invoke_closure_u32, __invoke_find_generic_closure_ptr, __invoke_find_generic_closure_ref,
    __invoke_fn_ref, __invoke_ref_2, __invoke_ref_7, __invoke_usize_ref, __invoke_with_2_args, __invoke_with_2_args_2,
    __invoke_with_2_args_3, __invoke_with_2_args_6, __invoke_with_3_args, __invoke_with_3_args_2,
    __invoke_with_3_args_3, __to_unsigned_like, __to_unsigned_like_i32,
};
use crate::lib::unordered_map::{__hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::utility::{
    CallWithCounter, PairI32TreeConstIteratorI32, PairU8SpanU8, __element_count, eq_fn, integer_sequence_4, make_pair,
    pair, swap, swap_mut, swap_mut_3, swap_string,
};
use crate::lib::vector::{RemoveIfBuiltinFunction, vector};
use crate::opaque::{__single_iterator, __value_type};
use crate::src::base::flags;
use crate::src::base::logging::{EqString, NeWithValue};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::{Distance, SmallVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_iterator;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::Deref;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::Ne;
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::copies::lib::algorithm::{__cond_swap, __count_if, __partially_sorted_swap};
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporterRun;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::mutate_command::PrintAuditClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::algorithm::{
    __count_str, __count_string, __floyd_sift_down_reduce_closure, __floyd_sift_down_tunable,
    __introsort_reduce_closure, __introsort_tunable, __partial_sort_impl_reduce_closure, __partial_sort_impl_tunable,
    __sift_down_reduce_closure, __sift_down_tunable, __sift_up_reduce_closure, __sift_up_tunable, iter_swap_usize,
    remove_if_builtin_function,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{BuilderSlot, Variable};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::{ArgSpec, BuiltinFunction};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::tunable::Tunable;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::OnAddedClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "redline")]
use crate::experimental::redline::minimizer::minimizer::DataflowReducerReduceClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::ExploreMutatorMutateClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::ProbingMutatorMutateClosure_2;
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
    __floyd_sift_down_fn, __floyd_sift_down_i32, __floyd_sift_down_instruction_statistics_entry, __introsort_fn,
    __introsort_i32, __introsort_instruction_statistics_entry, __partial_sort_impl_fn, __partial_sort_impl_i32,
    __partial_sort_impl_instruction_statistics_entry, __sift_down_fn, __sift_down_i32,
    __sift_down_instruction_statistics_entry, __sift_up_fn, __sift_up_i32, __sift_up_instruction_statistics_entry,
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
    __find_if_contains_upper_case_closure, __find_if_expression_key_closure,
    __find_if_report_all_unused_macros_closure, __introsort_object_slot_kind, __sort_heap_object_slot_kind,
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
use crate::lib::map::MapConstIteratorI32MachineRepresentation;
#[cfg(feature = "unittests")]
use crate::lib::variant::VariantVariant;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::logging_unittest::TestClass1;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::algorithm::{
    GenerateClosure, __count_i32_deque_iterator, __count_i32_ptr, __count_i8, __count_instruction_operand,
    __count_void, __find_if_machine_representation, __introsort_state_transition, __mismatch_vectorized,
    __partial_sort_impl_state_transition, __sift_down_state_transition, equal_ptr_i32, iter_swap_state_transition,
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
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    NextStateClosure, RegexpDFAEdge, StateTransition,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImplInput;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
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
    __invoke_closure_2, __invoke_elements_kind, __invoke_ref_5, __invoke_tree, __invoke_tree_ref,
    __invoke_turbofan_compilation_job,
};
#[cfg(feature = "v8")]
use crate::lib::utility::{PairDefaultForegroundTaskRunnerNestability, PairString16, PairU8SpanDomainDispatcher};
#[cfg(feature = "v8")]
use crate::src::api::api::FastIterateArrayEntry;
#[cfg(feature = "v8")]
use crate::src::ast::variables;
#[cfg(feature = "v8")]
use crate::src::base::container_utils::{RemoveIf, Sort};
#[cfg(feature = "v8")]
use crate::src::base::hashmap_entry::TemplateHashMapEntryMap;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::TurbofanCompilationJob;
#[cfg(feature = "v8")]
use crate::src::codegen::handler_table::LookupReturnIterator;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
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
    UseInterval,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::LoopInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependency;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{MapRef, ObjectData, eq_object_ref};
#[cfg(feature = "v8")]
use crate::src::compiler::node::{Node, UsesConstIterator};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::ReduceInputGraphBranchClosure;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::KeyData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{PhiOp, SwitchOpCase, VariableData};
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
    MaxElementCallClosure, ProjectedPred, UpperBoundCallClosure, __any_of_with_last_sample_info,
    __any_of_with_last_value_node, __copy_backward_impl, __copy_if_heap_object_header, __copy_if_page_iterator,
    __copy_n_u8_wrap_iter, __count_bitset, __count_builtin, __count_u8, __equal_iter_impl_machine_type,
    __equal_iter_impl_node, __fill_n_u32_atomic, __fill_n_u32_ptr_u32, __fill_n_u8_u32, __fill_n_value_type,
    __find_if_const_iterator_find_generic_closure, __find_if_context_worklist_pair, __find_if_isolate,
    __find_if_map_ref, __find_if_pre_finalizer, __find_vectorized_u16, __find_vectorized_usize,
    __find_vectorized_usize_const, __floyd_sift_down_base_page, __floyd_sift_down_break_location,
    __floyd_sift_down_builtin_density_slot, __floyd_sift_down_cluster, __floyd_sift_down_control_node,
    __floyd_sift_down_deoptimization_exit, __floyd_sift_down_f32, __floyd_sift_down_f64,
    __floyd_sift_down_fast_iterate_array_entry, __floyd_sift_down_i16, __floyd_sift_down_i32_fn,
    __floyd_sift_down_i32_i32_ptr, __floyd_sift_down_i8, __floyd_sift_down_inlining_tree, __floyd_sift_down_isize,
    __floyd_sift_down_liftoff_stack_slots_slot, __floyd_sift_down_maglev_call_site_info, __floyd_sift_down_map,
    __floyd_sift_down_object_data, __floyd_sift_down_string, __floyd_sift_down_top_level_live_range,
    __floyd_sift_down_turbofan_compilation_job, __floyd_sift_down_u32_fn, __floyd_sift_down_u32_u32,
    __floyd_sift_down_u8, __floyd_sift_down_usize_pair_usize, __floyd_sift_down_usize_pair_usize_2,
    __floyd_sift_down_usize_pair_void, __floyd_sift_down_usize_ptr, __floyd_sift_down_variable, __floyd_sift_down_void,
    __for_each_segment_backward_default_foreground_task_runner_nestability,
    __for_each_segment_backward_turbofan_compilation_job,
    __for_each_segment_default_foreground_task_runner_nestability, __for_each_segment_turbofan_compilation_job,
    __half_inplace_merge_reduce_input_graph_branch_closure, __half_inplace_merge_u8, __insertion_sort_break_location,
    __insertion_sort_incomplete_break_location, __insertion_sort_incomplete_shared_function_info_and_count,
    __insertion_sort_incomplete_string_2, __insertion_sort_incomplete_usize_pair_void,
    __insertion_sort_shared_function_info_and_count, __insertion_sort_string_2,
    __insertion_sort_unguarded_break_location, __insertion_sort_unguarded_shared_function_info_and_count,
    __insertion_sort_unguarded_string_2, __insertion_sort_unguarded_usize_pair_void, __insertion_sort_usize_pair_void,
    __introsort_base_page, __introsort_builtin_density_slot, __introsort_cluster, __introsort_control_node,
    __introsort_deoptimization_exit, __introsort_f32, __introsort_f64, __introsort_fast_iterate_array_entry,
    __introsort_i16, __introsort_i32_fn, __introsort_i32_i32_greater, __introsort_i32_i32_ptr, __introsort_i8,
    __introsort_isize, __introsort_liftoff_stack_slots_slot, __introsort_loop_info, __introsort_map,
    __introsort_object_data, __introsort_string, __introsort_top_level_live_range,
    __introsort_turbofan_compilation_job, __introsort_u32_fn, __introsort_u32_u32, __introsort_u8,
    __introsort_usize_pair, __introsort_usize_pair_2, __introsort_usize_ptr, __introsort_variable, __introsort_void,
    __lower_bound_bisecting_flag, __lower_bound_bisecting_i32_ptr, __lower_bound_bisecting_live_range,
    __lower_bound_bisecting_lookup_return_iterator, __lower_bound_bisecting_loop_info_call_closure,
    __lower_bound_bisecting_loop_info_less, __lower_bound_bisecting_top_level_live_range,
    __lower_bound_bisecting_trapping_instruction_data, __lower_bound_debug_side_table_entry,
    __lower_bound_switch_op_case, __min_element_void, __mismatch_vectorized_str, __mismatch_vectorized_u16,
    __partial_sort_impl_base_page, __partial_sort_impl_builtin_density_slot, __partial_sort_impl_cluster,
    __partial_sort_impl_control_node, __partial_sort_impl_deoptimization_exit, __partial_sort_impl_f32,
    __partial_sort_impl_f64, __partial_sort_impl_fast_iterate_array_entry, __partial_sort_impl_i16,
    __partial_sort_impl_i32_fn, __partial_sort_impl_i32_i32_greater, __partial_sort_impl_i32_i32_ptr,
    __partial_sort_impl_i8, __partial_sort_impl_isize, __partial_sort_impl_liftoff_stack_slots_slot,
    __partial_sort_impl_loop_info, __partial_sort_impl_map, __partial_sort_impl_object_data,
    __partial_sort_impl_string, __partial_sort_impl_top_level_live_range, __partial_sort_impl_turbofan_compilation_job,
    __partial_sort_impl_u32_fn, __partial_sort_impl_u32_u32, __partial_sort_impl_u8, __partial_sort_impl_usize_pair,
    __partial_sort_impl_usize_pair_2, __partial_sort_impl_usize_ptr, __partial_sort_impl_variable,
    __partial_sort_impl_void, __partition_with_equals_on_left_break_location,
    __partition_with_equals_on_left_shared_function_info_and_count, __partition_with_equals_on_left_string_2,
    __partition_with_equals_on_left_usize_pair_void, __partition_with_equals_on_right_break_location,
    __partition_with_equals_on_right_shared_function_info_and_count, __partition_with_equals_on_right_string_2,
    __partition_with_equals_on_right_usize_pair_void, __pop_heap_delayed_entry_compare, __sift_down_base_page,
    __sift_down_break_location, __sift_down_builtin_density_slot, __sift_down_cluster, __sift_down_control_node,
    __sift_down_deoptimization_exit, __sift_down_f32_assume_both_children, __sift_down_f64_assume_both_children,
    __sift_down_fast_iterate_array_entry, __sift_down_i16_assume_both_children,
    __sift_down_i32_fn_assume_both_children, __sift_down_i32_i32_greater_assume_both_children,
    __sift_down_i32_i32_ptr_assume_both_children, __sift_down_i8_assume_both_children,
    __sift_down_isize_assume_both_children, __sift_down_liftoff_stack_slots_slot, __sift_down_loop_info,
    __sift_down_maglev_call_site_info, __sift_down_map, __sift_down_object_data,
    __sift_down_shared_function_info_and_count, __sift_down_string, __sift_down_string_2,
    __sift_down_top_level_live_range, __sift_down_turbofan_compilation_job, __sift_down_u32_assume_both_children_fn,
    __sift_down_u32_assume_both_children_u32, __sift_down_u8_assume_both_children, __sift_down_usize_pair_usize,
    __sift_down_usize_pair_usize_2, __sift_down_usize_pair_void, __sift_down_usize_ptr_assume_both_children,
    __sift_down_variable, __sift_down_void, __sift_up_base_page, __sift_up_break_location,
    __sift_up_builtin_density_slot, __sift_up_cluster, __sift_up_control_node, __sift_up_delayed_entry,
    __sift_up_deoptimization_exit, __sift_up_f32, __sift_up_f64, __sift_up_fast_iterate_array_entry, __sift_up_i16,
    __sift_up_i32_fn, __sift_up_i32_i32_greater, __sift_up_i32_i32_ptr, __sift_up_i8, __sift_up_inlining_tree,
    __sift_up_isize, __sift_up_liftoff_stack_slots_slot, __sift_up_maglev_call_site_info, __sift_up_map,
    __sift_up_object_data, __sift_up_shared_function_info_and_count, __sift_up_string, __sift_up_string_2,
    __sift_up_top_level_live_range, __sift_up_turbofan_compilation_job, __sift_up_u32_fn, __sift_up_u32_u32,
    __sift_up_u8, __sift_up_usize_pair_usize, __sift_up_usize_pair_usize_2, __sift_up_usize_pair_void,
    __sift_up_usize_ptr, __sift_up_variable, __sift_up_void, __sort_dispatch_ptr_f32, __sort_dispatch_ptr_f64,
    __sort_dispatch_ptr_i16, __sort_dispatch_ptr_i32, __sort_dispatch_ptr_isize, __sort_dispatch_ptr_u16,
    __sort_dispatch_ptr_u32, __sort_dispatch_ptr_u8, __sort_dispatch_ptr_usize,
    __stable_sort_decode_export_section_closure, __stable_sort_reduce_input_graph_branch_closure, __upper_bound_fn,
    __upper_bound_spill_slot_info, __upper_bound_try_find_node_closure, __upper_bound_use_interval, __upper_bound_void,
    binary_search_i32, binary_search_i32_wrap_iter, binary_search_i32_wrap_iter_2, iter_swap_atomic_slot,
    remove_if_large_page, remove_if_pooled_page, remove_if_pooled_virtual_memory, remove_if_weak_script_handle,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::bit::{__bit_log2_u32, __popcount_usize};
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::TupleValueNode;
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::{integer_sequence_16, integer_sequence_32};
#[cfg(feature = "v8")]
use crate::src::debug::debug::BreakLocation;
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::{CoverageBlock, SharedFunctionInfoAndCount};
#[cfg(feature = "v8")]
use crate::src::execution::isolate;
#[cfg(feature = "v8")]
use crate::src::execution::frames::FrameSummary;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl;
#[cfg(feature = "v8")]
use crate::src::flags::flags::FlagValue;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::{GetNodeBoundsClosure, TryFindNodeClosure};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
#[cfg(feature = "v8")]
use crate::src::heap::large_page::LargePage;
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::ContextWorklistPair;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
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
use crate::src::libplatform::default_foreground_task_runner::{DelayedEntry, DelayedEntryCompare};
#[cfg(feature = "v8")]
use crate::src::logging::metrics::DelayedEventBase;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevCallSiteInfo, MaglevGraphBuilder, MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_interpreter_frame_state::WritesContextSlotOffsetClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{ControlNode, Field, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_kna_map::{LeafNode, TreeNodeBase};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{AvailableExpression, NodeInfo};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{FlushNodesToBlockClosure, SubgraphBaseVariable};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::SpillSlotInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::slots_atomic;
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
use crate::src::objects::slots::{SLOT_DATA_SIZE_U32, SlotBase, UnalignedSlot, UnalignedSlotReference};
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
use crate::src::profiler::profile_generator::{CpuProfile, CpuProfileSampleInfo, SourcePositionTuple};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp::CaptureIndexLess;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, Tree};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_flags::Flag;
#[cfg(feature = "v8")]
use crate::src::snapshot::sort_builtins::{BuiltinDensitySlot, Cluster};
#[cfg(feature = "v8")]
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlotsSlot;
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEventCallback;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::{InliningTree, TreeNodeOrdering};
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder_impl::DecodeExportSectionClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::WasmCode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::EntryPositionLess;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::WeakScriptHandle;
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
    UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, __traits, variant_2,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::graph::{Graph, OperationIterator};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::operations::Operation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_kna_map::LeafNode_2;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::TaggedObject;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::sparse_bit_vector::SparseBitVectorIterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_debug::EntryValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_value::WasmValue;

#[inline]
pub unsafe fn __adjacent_find_ptr<T: Copy>(
    mut __first: *mut T,
    __last: *mut T,
    __pred: __equal_to,
    __proj: __identity,
) -> *mut T
where
    __equal_to: CallWithLhs<T, T, bool, T, T>,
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
        if __invoke_with_3_args::<_, T, T, bool, T, T>(
            __pred,
            *__invoke::<*mut T, _, _, _>(__proj, __first),
            *__invoke::<*mut T, _, _, _>(__proj, i),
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
    __equal_to: CallWithLhs<T, T, bool, T, T>,
{
    if eq_wrap_iter(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !eq_wrap_iter(*__wrap_iter::<*mut T>::inc(&raw mut i), __last) {
        if __invoke_with_3_args::<_, T, T, bool, T, T>(
            __pred,
            *__invoke::<*mut T, _, _, _>(__proj, __first.deref()),
            *__invoke::<*mut T, _, _, _>(__proj, i.deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __all_of_2<_Iter: Copy, _Pred: Copy, T: Copy, U: Copy>(
    __first: _Iter,
    __last: _Iter,
    __pred: *mut _Pred,
    __proj: T,
) -> bool
where
    _Pred: CallWithArgsAndArgs<U, bool, U, (), 0, 0, 0>,
    _Iter: AnyOf<U, T>,
{
    let __negated_pred = move |__arg: U| !__invoke_with_2_args_2::<_, _, bool, U, (), 0, 0, 0>(__pred, __arg);
    !<_Iter as AnyOf<U, T>>::__any_of(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of<_Iter: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __first: _Iter,
    __last: _Iter,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: U,
) -> bool
where
    V: Invoke<T, W>,
    _Iter: AnyOf<V, U>,
{
    let __negated_pred = move |__arg: V| !<V as Invoke<T, W>>::__invoke(__pred, __arg);
    !<_Iter as AnyOf<V, U>>::__any_of(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_u32(
    __first: *mut u32,
    __last: *mut u32,
    __pred: impl Fn(u32) -> bool + Copy,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: u32| !__invoke_closure_3(__pred, __arg);
    !__any_of_ptr_identity_2(__first, __last, __negated_pred, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __all_of_const_iterator(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: impl Fn(MapRef) -> bool + Copy,
    __proj: *mut __identity,
) -> bool {
    let __negated_pred = move |__arg: MapRef| !__invoke_closure_2(__pred, __arg);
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
    let __negated_pred = move |__arg: MapRef| !__invoke_ref_7::<_, _, bool, 0, 0>(__pred, __arg);
    !__any_of(__first, __last, __negated_pred, __proj)
}

pub trait AnyOf<T, U>: Sized {
    unsafe fn __any_of(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: U) -> bool;
}

pub trait Invoke<T, _Args1>: Sized {
    unsafe fn __invoke(__args: impl Fn(T) -> bool + Copy, __args_2: Self) -> bool;
}

impl<T: Copy, U: Copy, V: Copy> AllOf<T, U, ()> for *const V
where
    V: Invoke<T, Self>,
    Self: FindIf<V, U, *mut __identity, 0>,
{
    #[inline(always)]
    unsafe fn __all_of(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: U) -> bool {
        __all_of::<*const V, T, U, V, *const V>(__first, __last, __pred, __proj)
    }
}

impl<T: Copy, U: Copy, V: Copy> AllOf<T, __identity, V> for __wrap_iter<U>
where
    V: Invoke<T, U>,
    Self: EqString<U> + FindIf<V, __identity, *mut __identity, 0>,
{
    #[inline(always)]
    unsafe fn __all_of(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: __identity) -> bool {
        __all_of::<__wrap_iter<U>, T, __identity, V, U>(__first, __last, __pred, __proj)
    }
}

impl AllOf<u32, __identity, ()> for *mut u32 {
    #[inline(always)]
    unsafe fn __all_of(__first: Self, __last: Self, __pred: impl Fn(u32) -> bool + Copy, __proj: __identity) -> bool {
        __all_of_u32(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
impl AllOf<MapRef, *mut __identity, ()> for ZoneCompactSetConstIterator {
    #[inline(always)]
    unsafe fn __all_of(
        __first: Self,
        __last: Self,
        __pred: impl Fn(MapRef) -> bool + Copy,
        __proj: *mut __identity,
    ) -> bool {
        __all_of_const_iterator(__first, __last, __pred, __proj)
    }
}

pub trait AllOf<T, U, V>: Sized {
    unsafe fn __all_of(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: U) -> bool;
}

#[inline]
pub unsafe fn all_of_2<_InputIterator: Copy, _Predicate: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    mut __pred: _Predicate,
) -> bool
where
    _Predicate: CallWithArgsAndArgs<T, bool, T, (), 0, 0, 0>,
    _InputIterator: AnyOf<T, __identity>,
{
    let proj = rt::room!(__identity);
    __all_of_2::<_, _, _, T>(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of<_InputIterator: Copy, T: Copy, U: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> bool
where
    _InputIterator: AllOf<T, __identity, U>,
{
    let proj = rt::room!(__identity);
    <_InputIterator as AllOf<T, __identity, U>>::__all_of(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn all_of_3<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> bool
where
    _InputIterator: AllOf<T, *mut __identity, ()>,
{
    let mut proj = rt::room!(__identity);
    <_InputIterator as AllOf<T, *mut __identity, ()>>::__all_of(__first, __last, __pred, &raw mut proj)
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
    __all_of_all_of_instance_types_unsafe_closure(__first, __last, __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __any_of_3<T: Copy, U: Copy>(
    __first: *const T,
    __last: *const T,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: U,
) -> bool
where
    *const T: FindIf<T, U, *mut __identity, 0>,
{
    <*const T as FindIf<T, U, *mut __identity, 0>>::__find_if(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_ptr_identity<T: Copy, U: Copy, V: Copy>(
    __first: *mut T,
    __last: *mut T,
    __pred: impl Fn(U) -> bool + Copy,
    __proj: V,
) -> bool
where
    *mut T: FindIf<U, V, *mut __identity, 0>,
{
    <*mut T as FindIf<U, V, *mut __identity, 0>>::__find_if(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_4<_Iter: Copy, T: Copy, U: Copy>(
    __first: _Iter,
    __last: _Iter,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: __identity,
) -> bool
where
    _Iter: NeWithValue<U> + FindIfIsolate<T>,
{
    <_Iter as NeWithValue<U>>::ne(<_Iter as FindIfIsolate<T>>::__find_if(__first, __last, __pred, __proj), __last)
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
    ne_tree_const_iterator(__find_if_elements_kind(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_wrap_iter<T: Copy, U: Copy, V: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __pred: impl Fn(U) -> bool + Copy,
    __proj: V,
) -> bool
where
    __wrap_iter<T>: EqString<T> + FindIf<U, V, *mut __identity, 0>,
{
    !<__wrap_iter<T> as EqString<T>>::eq(
        <__wrap_iter<T> as FindIf<U, V, *mut __identity, 0>>::__find_if(__first, __last, __pred, __proj),
        __last,
    )
}

#[inline]
pub unsafe fn __any_of_ptr_wrap_iter<T: Copy, U: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __pred: impl Fn(*const U) -> bool + Copy,
    __proj: __identity,
) -> bool
where
    __wrap_iter<T>: EqString<T> + Inc,
    T: InvokeString<*const U>,
{
    !<__wrap_iter<T> as EqString<T>>::eq(__find_if_wrap_iter_wrap_iter(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_ptr_identity_2<_Proj: Copy, T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: _Proj,
) -> bool
where
    T: Invoke<T, *mut T>,
    _Proj: CallWithI8<*mut T, *mut T, *mut T>,
{
    __find_if_ptr(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of<_Iter: Copy, T: Copy, U: Copy>(
    __first: _Iter,
    __last: _Iter,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: U,
) -> bool
where
    _Iter: FindIfConstIterator<T, U> + Ne,
{
    <_Iter as Ne>::ne(<_Iter as FindIfConstIterator<T, U>>::__find_if(__first, __last, __pred, __proj), __last)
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
    __find_if_const_iterator_ref(__first, __last, __pred, __proj).ne(__last)
}

pub trait FindIf<T, U, _Proj, const N: isize>: Sized {
    unsafe fn __find_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: U) -> Self;
}

pub trait FindIfIsolate<T>: Sized {
    unsafe fn __find_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: __identity) -> Self;
}

pub trait FindIfUsize<T, U, _Pred, _Proj>: Sized {
    unsafe fn __find_if(__first: Self, __last: Self, __pred: _Pred, __proj: U) -> Self;
}

pub trait FindIfConstIterator<T, U>: Sized {
    unsafe fn __find_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: U) -> Self;
}

impl<T: Copy, U: Copy> AnyOf<T, U> for *const T
where
    Self: FindIf<T, U, *mut __identity, 0>,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: U) -> bool {
        __any_of_3::<T, U>(__first, __last, __pred, __proj)
    }
}

impl<U: Copy, V: Copy, T: Copy> AnyOf<U, V> for *mut T
where
    Self: FindIf<U, V, *mut __identity, 0>,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: impl Fn(U) -> bool + Copy, __proj: V) -> bool {
        __any_of_ptr_identity::<T, U, V>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<CpuProfileSampleInfo, *mut CpuProfileSampleInfo, *mut *mut CpuProfileSampleInfo> as AnyOf<*const CpuProfileSampleInfo, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(*const CpuProfileSampleInfo) -> bool + Copy, __proj: __identity) -> bool = __any_of_with_last_sample_info);

impl<T: Copy> AnyOfUsize<T, *mut __identity> for __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeU32Usize>>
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

impl<T: Copy, U: Copy, V: Copy> AnyOfUsize<T, U> for __wrap_iter<V>
where
    Self: EqString<V> + FindIfUsize<T, U, *mut T, *mut __identity>,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: *mut T, __proj: U) -> bool {
        __any_of_2::<__wrap_iter<V>, T, U, V>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__tree_const_iterator<TupleValueNode, *mut __tree_node<TupleValueNode, TupleValueNode>> as AnyOfUsize<WritesContextSlotOffsetClosure, __identity>: __any_of(__first: Self, __last: Self, __pred: *mut WritesContextSlotOffsetClosure, __proj: __identity) -> bool = __any_of_with_last_value_node);

#[cfg(feature = "v8")]
impl AnyOf<ElementsKind, __identity> for __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>> {
    #[inline(always)]
    unsafe fn __any_of(
        __first: Self,
        __last: Self,
        __pred: impl Fn(ElementsKind) -> bool + Copy,
        __proj: __identity,
    ) -> bool {
        __any_of_elements_kind(__first, __last, __pred, __proj)
    }
}

impl<U: Copy, V: Copy, T: Copy> AnyOf<U, V> for __wrap_iter<T>
where
    Self: EqString<T> + FindIf<U, V, *mut __identity, 0>,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: impl Fn(U) -> bool + Copy, __proj: V) -> bool {
        __any_of_wrap_iter::<T, U, V>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
impl<_Pred: Copy> AnyOfUsize<_Pred, *mut __identity> for ZoneCompactSetConstIterator
where
    _Pred: CallWithSeed<MapRef, bool, 0, 0>,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: *mut _Pred, __proj: *mut __identity) -> bool {
        __any_of_const_iterator::<_Pred>(__first, __last, __pred, __proj)
    }
}

pub trait AnyOfUsize<_Pred, T>: Sized {
    unsafe fn __any_of(__first: Self, __last: Self, __pred: *mut _Pred, __proj: T) -> bool;
}

#[inline]
pub unsafe fn any_of<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> bool
where
    _InputIterator: AnyOf<T, __identity>,
{
    let proj = rt::room!(__identity);
    <_InputIterator as AnyOf<T, __identity>>::__any_of(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn any_of_4<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> bool
where
    _InputIterator: AnyOf<T, *mut __identity>,
{
    let mut proj = rt::room!(__identity);
    <_InputIterator as AnyOf<T, *mut __identity>>::__any_of(__first, __last, __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_5<_InputIterator: Copy, T: Copy, U: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> bool
where
    _InputIterator: NeWithValue<U> + FindIfIsolate<T>,
{
    let proj = rt::room!(__identity);
    __any_of_4::<_, _, U>(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn any_of_2<_InputIterator: Copy, _Predicate: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    mut __pred: _Predicate,
) -> bool
where
    _InputIterator: AnyOfUsize<_Predicate, *mut __identity>,
{
    let mut proj = rt::room!(__identity);
    <_InputIterator as AnyOfUsize<_Predicate, *mut __identity>>::__any_of(
        __first,
        __last,
        &raw mut __pred,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn any_of_3<_InputIterator: Copy, _Predicate: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    mut __pred: _Predicate,
) -> bool
where
    _InputIterator: AnyOfUsize<_Predicate, __identity>,
{
    let proj = rt::room!(__identity);
    <_InputIterator as AnyOfUsize<_Predicate, __identity>>::__any_of(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn any_of_ptr<T: Copy, U: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __pred: impl Fn(*const U) -> bool + Copy,
) -> bool
where
    __wrap_iter<T>: EqString<T> + Inc,
    T: InvokeString<*const U>,
{
    let proj = rt::room!(__identity);
    __any_of_ptr_wrap_iter(__first, __last, __pred, proj)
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

#[inline]
pub unsafe fn binary_search_ptr<T: Copy>(
    mut __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *mut T,
    mut __comp: LessVoid,
) -> bool {
    __first = lower_bound_with_comp_ref(__first, __last, __value, &raw mut __comp);
    __first != __last && !__comp.call_ptr(*__value, *__first)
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

pub trait CallWithLhs<T, U, V, _Tp, _Up>: Sized {
    unsafe fn call(this: Self, __lhs: T, __rhs: U) -> V;
}

#[inline]
pub unsafe fn clamp_with_comp<_Tp: Copy>(
    __v: *const _Tp,
    __lo: *const _Tp,
    __hi: *const _Tp,
    __comp: LessVoid,
) -> *const _Tp
where
    LessVoid: CallWithLhs<_Tp, _Tp, bool, _Tp, _Tp>,
{
    rt::check!(
        !<LessVoid as CallWithLhs<_Tp, _Tp, bool, _Tp, _Tp>>::call(__comp, *__hi, *__lo),
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"clamp.h:30: libc++ Hardening assertion !__comp(__hi, __lo) failed: Bad bounds passed to std::clamp\n"
                .as_ptr()
        )
    );
    if <LessVoid as CallWithLhs<_Tp, _Tp, bool, _Tp, _Tp>>::call(__comp, *__v, *__lo) {
        __lo
    } else if <LessVoid as CallWithLhs<_Tp, _Tp, bool, _Tp, _Tp>>::call(__comp, *__hi, *__v) {
        __hi
    } else {
        __v
    }
}

#[inline]
pub unsafe fn clamp<_Tp: Copy>(__v: *const _Tp, __lo: *const _Tp, __hi: *const _Tp) -> *const _Tp
where
    LessVoid: CallWithLhs<_Tp, _Tp, bool, _Tp, _Tp>,
{
    clamp_with_comp(__v, __lo, __hi, rt::zeroed!(LessVoid))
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
        T: EqWithValue<U, V>,
    {
        <T as EqWithValue<U, V>>::eq(__x, __y)
    }

    #[inline]
    pub unsafe fn call<_T1: Copy>(self, __x: _T1, __y: _T1) -> bool
    where
        _T1: flags::Eq<_T1>,
    {
        <_T1 as flags::Eq<_T1>>::eq(__x, __y)
    }

    #[inline]
    pub unsafe fn call_ptr<T: Copy>(self, __x: *mut T, __y: *mut T) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_2<_T1: Copy>(self, __x: *const _T1, __y: *const _T1) -> bool
    where
        _T1: EqDebugSideTableEntry,
    {
        <_T1 as EqDebugSideTableEntry>::eq(__x, __y)
    }
}

pub trait EqDebugSideTableEntry: Sized {
    unsafe fn eq(this: *const Self, other: *const Self) -> bool;
}

pub trait EqWithValue<_T1, _T2>: Sized {
    unsafe fn eq(__x: Self, __y: Self) -> bool;
}

#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<i8, i8, bool, i8, i8>: call(this: Self, __x: i8, __y: i8) -> bool = Self::call_i8_i8);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<i8, u8, bool, i8, u8>: call(this: Self, __x: i8, __y: u8) -> bool = Self::call_i8_u8);
#[cfg(feature = "torque_base")]
rt::forward!(__equal_to as CallWithLhs<*const Type, *const Type, bool, *const Type, *const Type>: call(this: Self, __x: *const Type, __y: *const Type) -> bool = Self::call_type);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<f64, f64, bool, f64, f64>: call(this: Self, __x: f64, __y: f64) -> bool = Self::call_f64);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<f32, f32, bool, f32, f32>: call(this: Self, __x: f32, __y: f32) -> bool = Self::call_f32);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<i32, i32, bool, i32, i32>: call(this: Self, __x: i32, __y: i32) -> bool = Self::call_i32);

impl<T: Copy, U: Copy> CallWithLhs<pair<T, U>, pair<T, U>, bool, pair<T, U>, pair<T, U>> for __equal_to
where
    pair<T, U>: EqWithValue<T, U>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<T, U>, __y: pair<T, U>) -> bool {
        __equal_to::call_pair::<pair<T, U>, T, U>(this, __x, __y)
    }
}

impl<T: Copy, U: Copy> CallWithLhs<*const pair<T, U>, *const pair<T, U>, bool, pair<T, U>, pair<T, U>> for __equal_to
where
    *const pair<T, U>: EqWithValue<T, U>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<T, U>, __y: *const pair<T, U>) -> bool {
        __equal_to::call_pair::<*const pair<T, U>, T, U>(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<*const string, *const string, bool, string, string>: call(this: Self, __x: *const string, __y: *const string) -> bool = Self::call_string);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<u8, i8, bool, u8, i8>: call(this: Self, __x: u8, __y: i8) -> bool = Self::call_u8_i8);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as CallWithLhs<u8, u8, bool, u8, u8>: call(this: Self, __x: u8, __y: u8) -> bool = Self::call_u8_u8);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<u32, u32, bool, u32, u32>: call(this: Self, __x: u32, __y: u32) -> bool = Self::call_u32);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<usize, usize, bool, usize, usize>: call(this: Self, __x: usize, __y: usize) -> bool = Self::call_usize);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<u16, u16, bool, u16, u16>: call(this: Self, __x: u16, __y: u16) -> bool = Self::call_u16);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as CallWithLhs<TestClass1, TestClass1, bool, TestClass1, TestClass1>: call(this: Self, __x: TestClass1, __y: TestClass1) -> bool = Self::call::<TestClass1>);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<MachineType, MachineType, bool, MachineType, MachineType>: call(this: Self, __x: MachineType, __y: MachineType) -> bool = Self::call::<MachineType>);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<OpIndex, OpIndex, bool, OpIndex, OpIndex>: call(this: Self, __x: OpIndex, __y: OpIndex) -> bool = Self::call::<OpIndex>);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithLhs<ValueType, ValueType, bool, ValueType, ValueType>: call(this: Self, __x: ValueType, __y: ValueType) -> bool = Self::call::<ValueType>);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as CallWithLhs<*const NumberFormatSpan, *const NumberFormatSpan, bool, NumberFormatSpan, NumberFormatSpan>: call(this: Self, __x: *const NumberFormatSpan, __y: *const NumberFormatSpan) -> bool = Self::call_number_format_span);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as CallWithLhs<TaggedObject, TaggedObject, bool, TaggedObject, TaggedObject>: call(this: Self, __x: TaggedObject, __y: TaggedObject) -> bool = Self::call_object);

impl<T: Copy> CallWithLhs<*mut T, *mut T, bool, *mut T, *mut T> for __equal_to {
    #[inline(always)]
    unsafe fn call(this: Self, __x: *mut T, __y: *mut T) -> bool { __equal_to::call_ptr::<T>(this, __x, __y) }
}

#[cfg(feature = "unittests")]
rt::forward!(__equal_to as CallWithLhs<*const DebugSideTableEntry, *const DebugSideTableEntry, bool, DebugSideTableEntry, DebugSideTableEntry>: call(this: Self, __x: *const DebugSideTableEntry, __y: *const DebugSideTableEntry) -> bool = Self::call_2::<DebugSideTableEntry>);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as CallWithLhs<*const EntryValue, *const EntryValue, bool, EntryValue, EntryValue>: call(this: Self, __x: *const EntryValue, __y: *const EntryValue) -> bool = Self::call_2::<EntryValue>);

/// The definition is required because __less is part of the ABI, but it's empty
/// because all comparisons should be transparent.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less<_T1> {
    pub _empty: u8,
    pub _of: PhantomData<_T1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessVoid {
    pub _empty: u8,
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_2<T: Copy>(self, __lhs: *const T, __rhs: *const T) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_ptr_2<T: Copy>(self, __lhs: *mut T, __rhs: *const T) -> bool { (__lhs as *const T) < __rhs }

    #[inline]
    pub unsafe fn call_ptr<T: Copy>(self, __lhs: *mut T, __rhs: *mut T) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_pair<T: Copy, U: Copy, V: Copy>(self, __lhs: T, __rhs: T) -> bool
    where
        T: CmpWithValue<strong_ordering, U, V>,
    {
        lt_strong_ordering_2(
            <T as CmpWithValue<strong_ordering, U, V>>::cmp(__lhs, __rhs),
            CmpUnspecifiedParam { _empty: 0 },
        )
    }

    #[inline]
    pub unsafe fn call_3<_Tp: Copy>(self, __lhs: _Tp, __rhs: _Tp) -> bool
    where
        _Tp: Cmp,
    {
        lt_strong_ordering_2(<_Tp as Cmp>::cmp(__lhs, __rhs), CmpUnspecifiedParam { _empty: 0 })
    }

    #[inline]
    pub unsafe fn call<_Tp: Copy>(self, __lhs: _Tp, __rhs: _Tp) -> bool
    where
        _Tp: Lt,
    {
        <_Tp as Lt>::lt(__lhs, __rhs)
    }
}

pub trait Cmp: Sized {
    unsafe fn cmp(this: Self, other: Self) -> strong_ordering;
}

pub trait Lt: Sized {
    unsafe fn lt(this: Self, other: Self) -> bool;
}

pub trait CmpWithValue<T, _T1, _T2>: Sized {
    unsafe fn cmp(__x: Self, __y: Self) -> T;
}

#[cfg(feature = "unittests")]
rt::forward!(LessVoid as CallWithLhs<Time, Time, bool, Time, Time>: call(this: Self, __lhs: Time, __rhs: Time) -> bool = Self::call_time);

impl CallWithLhs<*const i8, *const i8, bool, *const i8, *const i8> for LessVoid {
    #[inline(always)]
    unsafe fn call(this: Self, __lhs: *const i8, __rhs: *const i8) -> bool {
        LessVoid::call_2::<i8>(this, __lhs, __rhs)
    }
}

rt::forward!(LessVoid as CallWithLhs<*const u16, *const u16, bool, *const u16, *const u16>: call(this: Self, __lhs: *const u16, __rhs: *const u16) -> bool = Self::call_2::<u16>);
rt::forward!(LessVoid as CallWithLhs<*const u8, *const u8, bool, *const u8, *const u8>: call(this: Self, __lhs: *const u8, __rhs: *const u8) -> bool = Self::call_2::<u8>);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<*const CompilationDependency, *const CompilationDependency, bool, *const CompilationDependency, *const CompilationDependency>: call(this: Self, __lhs: *const CompilationDependency, __rhs: *const CompilationDependency) -> bool = Self::call_2::<CompilationDependency>);
rt::forward!(LessVoid as CallWithLhs<*const i32, *const i32, bool, *const i32, *const i32>: call(this: Self, __lhs: *const i32, __rhs: *const i32) -> bool = Self::call_2::<i32>);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<HeapMarkingType, HeapMarkingType, bool, HeapMarkingType, HeapMarkingType>: call(this: Self, __lhs: HeapMarkingType, __rhs: HeapMarkingType) -> bool = Self::call_marking_type);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<HeapSweepingType, HeapSweepingType, bool, HeapSweepingType, HeapSweepingType>: call(this: Self, __lhs: HeapSweepingType, __rhs: HeapSweepingType) -> bool = Self::call_sweeping_type);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<f64, f64, bool, f64, f64>: call(this: Self, __lhs: f64, __rhs: f64) -> bool = Self::call_f64_f64);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<f64, UnalignedSlotReference<f64>>: call(this: Self, __lhs: f64, __rhs: UnalignedSlotReference<f64>) -> bool = Self::call_f64_unaligned_slot_reference);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<f32, UnalignedSlotReference<f32>>: call(this: Self, __lhs: f32, __rhs: UnalignedSlotReference<f32>) -> bool = Self::call_f32);

impl<T: Copy> CallWithLhs<*mut T, *const T, bool, *mut T, *const T> for LessVoid {
    #[inline(always)]
    unsafe fn call(this: Self, __lhs: *mut T, __rhs: *const T) -> bool { LessVoid::call_ptr_2::<T>(this, __lhs, __rhs) }
}

impl<T: Copy> CallWithLhs<*mut T, *mut T, bool, *mut T, *mut T> for LessVoid {
    #[inline(always)]
    unsafe fn call(this: Self, __lhs: *mut T, __rhs: *mut T) -> bool { LessVoid::call_ptr::<T>(this, __lhs, __rhs) }
}

#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<i32, i32, bool, i32, i32>: call(this: Self, __lhs: i32, __rhs: i32) -> bool = Self::call_i32_i32);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<i32, UnalignedSlotReference<i32>>: call(this: Self, __lhs: i32, __rhs: UnalignedSlotReference<i32>) -> bool = Self::call_i32_unaligned_slot_reference);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<isize, UnalignedSlotReference<isize>>: call(this: Self, __lhs: isize, __rhs: UnalignedSlotReference<isize>) -> bool = Self::call_isize);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<i16, UnalignedSlotReference<i16>>: call(this: Self, __lhs: i16, __rhs: UnalignedSlotReference<i16>) -> bool = Self::call_i16);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<i8, UnalignedSlotReference<i8>>: call(this: Self, __lhs: i8, __rhs: UnalignedSlotReference<i8>) -> bool = Self::call_i8);
#[cfg(feature = "shell")]
rt::forward!(LessVoid as CallWithLhs<*const pair<string, *mut Counter>, *const pair<string, *mut Counter>, bool, pair<string, *mut Counter>, pair<string, *mut Counter>>: call(this: Self, __lhs: *const pair<string, *mut Counter>, __rhs: *const pair<string, *mut Counter>) -> bool = Self::call_pair::<*const pair<string, *mut Counter>, string, *mut Counter>);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithLhs<pair<usize, T>, pair<usize, T>, bool, pair<usize, T>, pair<usize, T>> for LessVoid
where
    Closure: CallWithCounter<T>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __lhs: pair<usize, T>, __rhs: pair<usize, T>) -> bool {
        LessVoid::call_pair::<pair<usize, T>, usize, T>(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<*const string, *const string, bool, string, string>: call(this: Self, __lhs: *const string, __rhs: *const string) -> bool = Self::call_string_2);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<u8, u8, bool, u8, u8>: call(this: Self, __lhs: u8, __rhs: u8) -> bool = Self::call_u8_u8);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<u8, UnalignedSlotReference<u8>>: call(this: Self, __lhs: u8, __rhs: UnalignedSlotReference<u8>) -> bool = Self::call_u8_unaligned_slot_reference);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<u32, u32, bool, u32, u32>: call(this: Self, __lhs: u32, __rhs: u32) -> bool = Self::call_u32_u32);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<u32, UnalignedSlotReference<u32>>: call(this: Self, __lhs: u32, __rhs: UnalignedSlotReference<u32>) -> bool = Self::call_u32_unaligned_slot_reference);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<usize, usize, bool, usize, usize>: call(this: Self, __lhs: usize, __rhs: usize) -> bool = Self::call_usize_usize);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<usize, UnalignedSlotReference<usize>>: call(this: Self, __lhs: usize, __rhs: UnalignedSlotReference<usize>) -> bool = Self::call_usize_unaligned_slot_reference);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<u16, UnalignedSlotReference<u16>>: call(this: Self, __lhs: u16, __rhs: UnalignedSlotReference<u16>) -> bool = Self::call_u16);
rt::forward!(LessVoid as CallWithLhs<TimeDelta, TimeDelta, bool, TimeDelta, TimeDelta>: call(this: Self, __lhs: TimeDelta, __rhs: TimeDelta) -> bool = Self::call_3::<TimeDelta>);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<CanonicalTypeIndex, CanonicalTypeIndex, bool, CanonicalTypeIndex, CanonicalTypeIndex>: call(this: Self, __lhs: CanonicalTypeIndex, __rhs: CanonicalTypeIndex) -> bool = Self::call_3::<CanonicalTypeIndex>);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<*const SharedFunctionInfoAndCount, *const SharedFunctionInfoAndCount, bool, SharedFunctionInfoAndCount, SharedFunctionInfoAndCount>: call(this: Self, __lhs: *const SharedFunctionInfoAndCount, __rhs: *const SharedFunctionInfoAndCount) -> bool = Self::call_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(LessVoid as CallWithLhs<SnapshotScopeId, SnapshotScopeId, bool, SnapshotScopeId, SnapshotScopeId>: call(this: Self, __lhs: SnapshotScopeId, __rhs: SnapshotScopeId) -> bool = Self::call::<SnapshotScopeId>);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<SourcePositionTuple, SourcePositionTuple, bool, SourcePositionTuple, SourcePositionTuple>: call(this: Self, __lhs: SourcePositionTuple, __rhs: SourcePositionTuple) -> bool = Self::call::<SourcePositionTuple>);

#[cfg(feature = "v8")]
impl<T: Copy>
    CallWithLhs<
        UnalignedSlotReference<T>,
        UnalignedSlotReference<T>,
        bool,
        UnalignedSlotReference<T>,
        UnalignedSlotReference<T>,
    > for LessVoid
where
    UnalignedSlotReference<T>: Lt,
{
    #[inline(always)]
    unsafe fn call(this: Self, __lhs: UnalignedSlotReference<T>, __rhs: UnalignedSlotReference<T>) -> bool {
        LessVoid::call::<UnalignedSlotReference<T>>(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<LifetimePosition, LifetimePosition, bool, LifetimePosition, LifetimePosition>: call(this: Self, __lhs: LifetimePosition, __rhs: LifetimePosition) -> bool = Self::call::<LifetimePosition>);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<UseInterval, UseInterval, bool, UseInterval, UseInterval>: call(this: Self, __lhs: UseInterval, __rhs: UseInterval) -> bool = Self::call::<UseInterval>);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<ElementsKind, ElementsKind, bool, ElementsKind, ElementsKind>: call(this: Self, __lhs: ElementsKind, __rhs: ElementsKind) -> bool = Self::call_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<FlagValue<i32>, FlagValue<i32>, bool, FlagValue<i32>, FlagValue<i32>>: call(this: Self, __lhs: FlagValue<i32>, __rhs: FlagValue<i32>) -> bool = Self::call_i32_flag_value);
#[cfg(feature = "unittests")]
rt::forward!(LessVoid as CallWithLhs<TaggedObject, TaggedObject, bool, TaggedObject, TaggedObject>: call(this: Self, __lhs: TaggedObject, __rhs: TaggedObject) -> bool = Self::call_object);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<f64, UnalignedSlotReference<f64>>: call(this: Self, __lhs: UnalignedSlotReference<f64>, __rhs: f64) -> bool = Self::call_unaligned_slot_reference_f64);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<f32, UnalignedSlotReference<f32>>: call(this: Self, __lhs: UnalignedSlotReference<f32>, __rhs: f32) -> bool = Self::call_unaligned_slot_reference_f32);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<i32, UnalignedSlotReference<i32>>: call(this: Self, __lhs: UnalignedSlotReference<i32>, __rhs: i32) -> bool = Self::call_unaligned_slot_reference_i32);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<isize, UnalignedSlotReference<isize>>: call(this: Self, __lhs: UnalignedSlotReference<isize>, __rhs: isize) -> bool = Self::call_unaligned_slot_reference_isize);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<i16, UnalignedSlotReference<i16>>: call(this: Self, __lhs: UnalignedSlotReference<i16>, __rhs: i16) -> bool = Self::call_unaligned_slot_reference_i16);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<i8, UnalignedSlotReference<i8>>: call(this: Self, __lhs: UnalignedSlotReference<i8>, __rhs: i8) -> bool = Self::call_unaligned_slot_reference_i8);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<u8, UnalignedSlotReference<u8>>: call(this: Self, __lhs: UnalignedSlotReference<u8>, __rhs: u8) -> bool = Self::call_unaligned_slot_reference_u8);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<u32, UnalignedSlotReference<u32>>: call(this: Self, __lhs: UnalignedSlotReference<u32>, __rhs: u32) -> bool = Self::call_unaligned_slot_reference_u32);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<usize, UnalignedSlotReference<usize>>: call(this: Self, __lhs: UnalignedSlotReference<usize>, __rhs: usize) -> bool = Self::call_unaligned_slot_reference_usize);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<u16, UnalignedSlotReference<u16>>: call(this: Self, __lhs: UnalignedSlotReference<u16>, __rhs: u16) -> bool = Self::call_unaligned_slot_reference_u16);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<SlotUseKind, SlotUseKind, bool, SlotUseKind, SlotUseKind>: call(this: Self, __lhs: SlotUseKind, __rhs: SlotUseKind) -> bool = Self::call_slot_use_kind);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<StoreObservability, StoreObservability, bool, StoreObservability, StoreObservability>: call(this: Self, __lhs: StoreObservability, __rhs: StoreObservability) -> bool = Self::call_store_observability);
#[cfg(feature = "torque_base")]
rt::forward!(LessVoid as CallWithLhs<ObjectSlotKind, ObjectSlotKind, bool, ObjectSlotKind, ObjectSlotKind>: call(this: Self, __lhs: ObjectSlotKind, __rhs: ObjectSlotKind) -> bool = Self::call_object_slot_kind);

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
        T: OpAssign<*const T, (), (), ()>,
    {
        while __first != __last {
            <T as OpAssign<*const T, (), (), ()>>::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut T, *mut T> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy>(
        self,
        mut __first: *const T,
        __last: *const T,
        mut __result: back_insert_iterator<U>,
    ) -> __in_out_result<*const T, back_insert_iterator<U>>
    where
        back_insert_iterator<U>: Assign<T>,
    {
        while __first != __last {
            <back_insert_iterator<U> as Assign<T>>::assign(back_insert_iterator::deref(&raw mut __result), *__first);
            __first = __first.add(1);
        }
        __in_out_result::<*const T, back_insert_iterator<U>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call<T: Copy>(
        self,
        mut __first: *const T,
        __last: *const T,
        mut __result: *mut T,
    ) -> __in_out_result<*const T, *mut T>
    where
        T: OpAssign<*const T, (), (), ()>,
    {
        while __first != __last {
            <T as OpAssign<*const T, (), (), ()>>::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const T, *mut T> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_string_ptr<T: Copy>(
        self,
        mut __first: *const pair<string, T>,
        __last: *const pair<string, T>,
        mut __result: *mut pair<string, T>,
    ) -> __in_out_result<*const pair<string, T>, *mut pair<string, T>>
    where
        T: OpAssign<*const T, (), (), ()>,
    {
        while __first != __last {
            pair::<string, T>::assign_string(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const pair<string, T>, *mut pair<string, T>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_wrap_iter<T: Copy>(
        self,
        mut __first: move_iterator<__wrap_iter<*mut T>>,
        __last: move_iterator<__wrap_iter<*mut T>>,
        mut __result: *mut T,
    ) -> __in_out_result<move_iterator<__wrap_iter<*mut T>>, *mut T>
    where
        T: OpAssign<*mut T, (), (), ()>,
    {
        while !eq_ptr(&raw const __first, &raw const __last) {
            <T as OpAssign<*mut T, (), (), ()>>::op_assign(__result, move_iterator::deref::<T>(&raw const __first));
            move_iterator::<__wrap_iter<*mut T>>::inc(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result::<move_iterator<__wrap_iter<*mut T>>, *mut T> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_vector<T: Copy>(
        self,
        mut __first: *mut T,
        __last: *mut T,
        mut __result: back_insert_iterator<vector<T, allocator<T>>>,
    ) -> __in_out_result<*mut T, back_insert_iterator<vector<T, allocator<T>>>>
    where
        back_insert_iterator<vector<T, allocator<T>>>: Assign<T>,
    {
        while __first != __last {
            <back_insert_iterator<vector<T, allocator<T>>> as Assign<T>>::assign(
                back_insert_iterator::deref(&raw mut __result),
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
        T: CallWithFirstBitset<_InIter, _OutIter>,
    {
        <T as CallWithFirstBitset<_InIter, _OutIter>>::call(__first, __last, __result)
    }

    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_ptr_2<_In: Copy, T: Copy>(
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
    pub unsafe fn call_ptr_const<_In: Copy, const N: usize>(
        self,
        __first: *const _In,
        __last: *const _In,
        __result: *mut _In,
    ) -> __in_out_result<*const _In, *mut _In> {
        __copy_trivial_impl_const_ptr::<_, N>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ptr_ptr<_In: Copy, const N: usize>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_trivial_impl_2::<_, N>(__first, __last, __result)
    }
}

pub trait Assign<T>: Sized {
    unsafe fn assign(this: *mut Self, __value: T) -> *mut Self;
}

impl<T: Copy> CallWithFirstCopyableAny<*mut T, T, *mut T> for __copy_impl
where
    T: OpAssign<*const T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __first: *mut T, __last: *mut T, __result: *mut T) -> __in_out_result<*mut T, *mut T> {
        __copy_impl::call_ptr::<T>(this, __first, __last, __result)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__copy_impl as CallWithFirstStr<*const bool, __bit_iterator<VectorBool, false, *mut usize>>: call(this: Self, __first: *const bool, __last: *const bool, __result: __bit_iterator<VectorBool, false, *mut usize>) -> InOutResultBoolPtr = Self::call_bool);

impl<T: Copy, U: Copy> CallWithFirstStr<*const T, back_insert_iterator<U>> for __copy_impl
where
    back_insert_iterator<U>: Assign<T>,
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __first: *const T,
        __last: *const T,
        __result: back_insert_iterator<U>,
    ) -> __in_out_result<*const T, back_insert_iterator<U>> {
        __copy_impl::call_2::<T, U>(this, __first, __last, __result)
    }
}

impl<T: Copy> CallWithFirstCopyableAny<*const T, T, *mut T> for __copy_impl
where
    T: OpAssign<*const T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __first: *const T,
        __last: *const T,
        __result: *mut T,
    ) -> __in_out_result<*const T, *mut T> {
        __copy_impl::call::<T>(this, __first, __last, __result)
    }
}

impl<T: Copy> CallWithFirstCopyableAny<move_iterator<__wrap_iter<*mut T>>, T, *mut T> for __copy_impl
where
    T: OpAssign<*mut T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __first: move_iterator<__wrap_iter<*mut T>>,
        __last: move_iterator<__wrap_iter<*mut T>>,
        __result: *mut T,
    ) -> __in_out_result<move_iterator<__wrap_iter<*mut T>>, *mut T> {
        __copy_impl::call_wrap_iter::<T>(this, __first, __last, __result)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__copy_impl as CallWithFirstCopyableAny<reverse_iterator<__wrap_iter<*mut string>>, string, *mut string>: call(this: Self, __first: reverse_iterator<__wrap_iter<*mut string>>, __last: reverse_iterator<__wrap_iter<*mut string>>, __result: *mut string) -> __in_out_result<reverse_iterator<__wrap_iter<*mut string>>, *mut string> = Self::call_string_wrap_iter);
#[cfg(feature = "shell")]
rt::forward!(__copy_impl as CallWithFirstStr<*mut string, ostream_iterator>: call(this: Self, __first: *mut string, __last: *mut string, __result: ostream_iterator) -> __in_out_result<*mut string, ostream_iterator> = Self::call_string);

impl<T: Copy> CallWithFirstStr<*mut T, back_insert_iterator<vector<T, allocator<T>>>> for __copy_impl
where
    back_insert_iterator<vector<T, allocator<T>>>: Assign<T>,
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __first: *mut T,
        __last: *mut T,
        __result: back_insert_iterator<vector<T, allocator<T>>>,
    ) -> __in_out_result<*mut T, back_insert_iterator<vector<T, allocator<T>>>> {
        __copy_impl::call_vector::<T>(this, __first, __last, __result)
    }
}

pub trait CallWithFirstBitset<T, U>: Sized {
    unsafe fn call(__first: T, __last: T, __result: U) -> __in_out_result<T, U>;
}

pub trait CopyTrivialImpl<_In>: Sized {
    unsafe fn __copy_trivial_impl(__first: Self, __last: Self, __result: *mut _In) -> __in_out_result<Self, *mut _In>;
}

impl<T: Copy, _In: Copy> CallWithFirst<T, *mut _In, _In, _In> for __copy_impl
where
    T: CopyTrivialImpl<_In>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __first: T, __last: T, __result: *mut _In) -> __in_out_result<T, *mut _In> {
        __copy_impl::call_ptr_2::<_In, T>(this, __first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy<_InIter: Copy, _OutIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: CopyMoveUnwrapIters<_OutIter, __copy_impl, T>,
{
    <_InIter as CopyMoveUnwrapIters<_OutIter, __copy_impl, T>>::__copy_move_unwrap_iters(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_2<_InIter: Copy, _OutIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<T>,
    __copy_impl: CallWithFirstStr<T, _OutIter>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, T>,
{
    __copy_move_unwrap_iters_copy_impl::<_, _, T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_3<_InIter: Copy, _OutIter: Copy, T: Copy, U: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<_InIter>,
    T: CallWithFirstBitset<_InIter, _OutIter>,
    U: Rewrap<_InIter, _InIter>,
{
    __copy_move_unwrap_iters_copy_impl_2::<_, _, T, U>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4<_InIter: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<U>,
    __copy_impl: CallWithFirstCopyableAny<U, T, *mut T>,
    V: Rewrap<_InIter, U>,
{
    __copy_move_unwrap_iters_ptr_copy_impl::<_, _, U, V>(__first, __last, __result)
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
    __copy_move_unwrap_iters_ptr_copy_impl_2::<_, _, N>(__first, __last, __result)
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
    __copy_move_unwrap_iters::<__copy_impl, _, _, U>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_string<T: Copy>(
    __first: *const pair<string, T>,
    __last: *const pair<string, T>,
    __result: *mut pair<string, T>,
) -> __in_out_result<*const pair<string, T>, *mut pair<string, T>>
where
    T: OpAssign<*const T, (), (), ()>,
{
    __copy_move_unwrap_iters_string(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7<_InIter: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<U>,
    __copy_impl: CallWithFirstCopyableAny<U, T, *mut T>,
    V: Rewrap<_InIter, U>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_3::<_, _, U, V>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_wrap_iter<_InIter: Copy, T: Copy, U: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: __wrap_iter<*mut T>,
) -> __in_out_result<_InIter, __wrap_iter<*mut T>>
where
    _InIter: UnwrapRange<U>,
    U: CopyTrivialImpl<T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, U>,
{
    __copy_move_unwrap_iters_2::<
        __copy_impl,
        _InIter,
        __wrap_iter<*mut T>,
        U,
        *mut T,
        T,
        T,
        __unwrap_iter_impl<__wrap_iter<*mut T>>,
        __unwrap_iter_impl<_InIter>,
    >(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_8<_InIter: Copy, T: Copy, const N: usize>(
    __first: _InIter,
    __last: _InIter,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*mut T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut T>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_4::<_, _, N>(__first, __last, __result)
}

pub trait CopyMoveUnwrapIters<_OutIter, _Algorithm, T>: Sized {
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
    _InputIterator: CopyMoveUnwrapIters<_OutputIterator, __copy_impl, T>,
{
    __copy::<_, _, T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_2<_InputIterator: Copy, _OutputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: _OutputIterator,
) -> _OutputIterator
where
    _InputIterator: UnwrapRange<T>,
    __copy_impl: CallWithFirstStr<T, _OutputIterator>,
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, T>,
{
    __copy_2::<_, _, T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_3<_InputIterator: Copy, _OutputIterator: Copy, T: Copy, U: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: _OutputIterator,
) -> _OutputIterator
where
    _InputIterator: UnwrapRange<_InputIterator>,
    T: CallWithFirstBitset<_InputIterator, _OutputIterator>,
    U: Rewrap<_InputIterator, _InputIterator>,
{
    __copy_3::<_, _, T, U>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_6<T: Copy, const N: usize>(__first: *const T, __last: *const T, __result: *mut T) -> *mut T {
    __copy_6::<_, _, N>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_5<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: *mut T,
) -> *mut T
where
    _InputIterator: UnwrapRange<_InputIterator> + CopyTrivialImpl<T>,
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, _InputIterator>,
{
    __copy_5::<_, _, _InputIterator>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_wrap_iter<_InputIterator: Copy, T: Copy, U: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: __wrap_iter<*mut T>,
) -> __wrap_iter<*mut T>
where
    _InputIterator: UnwrapRange<U>,
    U: CopyTrivialImpl<T>,
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, U>,
{
    __copy_wrap_iter::<_, _, U>(__first, __last, __result).__out
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn copy_i32<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: *mut NonTrivial,
) -> *mut NonTrivial
where
    _InputIterator: UnwrapRange<T>,
    __copy_impl: CallWithFirstCopyableAny<T, NonTrivial, *mut NonTrivial>,
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, T>,
{
    __copy_4::<_, _, T, __unwrap_iter_impl<_InputIterator>>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_4<T: Copy, const N: usize>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __copy_8::<_, _, N>(__first, __last, __result).__out
}

#[cfg(feature = "v8")]
impl __copy_backward_impl {
    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call<_In: Copy, T: Copy>(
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
impl<T: Copy, _In: Copy> CallWithFirst<T, *mut _In, _In, _In> for __copy_backward_impl
where
    T: CopyBackwardTrivialImpl<_In>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __first: T, __last: T, __result: *mut _In) -> __in_out_result<T, *mut _In> {
        __copy_backward_impl::call::<_In, T>(this, __first, __last, __result)
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __copy_backward<_BidirectionalIterator1: Copy, T: Copy>(
    __first: _BidirectionalIterator1,
    __last: _BidirectionalIterator1,
    __result: *mut T,
) -> __in_out_result<_BidirectionalIterator1, *mut T>
where
    _BidirectionalIterator1: UnwrapRange<_BidirectionalIterator1> + CopyBackwardTrivialImpl<T>,
    __unwrap_iter_impl<_BidirectionalIterator1>: Rewrap<_BidirectionalIterator1, _BidirectionalIterator1>,
{
    __copy_move_unwrap_iters_ptr::<__copy_backward_impl, _, _, _BidirectionalIterator1>(__first, __last, __result)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn copy_backward<_BidirectionalIterator1: Copy, T: Copy>(
    __first: _BidirectionalIterator1,
    __last: _BidirectionalIterator1,
    __result: *mut T,
) -> *mut T
where
    _BidirectionalIterator1: UnwrapRange<_BidirectionalIterator1> + CopyBackwardTrivialImpl<T>,
    __unwrap_iter_impl<_BidirectionalIterator1>: Rewrap<_BidirectionalIterator1, _BidirectionalIterator1>,
{
    __copy_backward(__first, __last, __result).__out
}

#[inline]
pub unsafe fn __copy_if<T: Copy>(
    mut __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    mut __result: back_insert_iterator<vector<T, allocator<T>>>,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: *mut __identity,
) -> __in_out_result<__wrap_iter<*const T>, back_insert_iterator<vector<T, allocator<T>>>>
where
    T: Invoke<T, *const T>,
    back_insert_iterator<vector<T, allocator<T>>>: Assign<T>,
{
    while !eq_wrap_iter_wrap_iter(__first, __last) {
        if <T as Invoke<T, *const T>>::__invoke(__pred, *__invoke::<*const T, _, _, _>(*__proj, __first.deref())) {
            <back_insert_iterator<vector<T, allocator<T>>> as Assign<T>>::assign(
                back_insert_iterator::deref(&raw mut __result),
                *__first.deref(),
            );
        }
        __wrap_iter::<*const T>::inc(&raw mut __first);
    }
    __in_out_result::<__wrap_iter<*const T>, back_insert_iterator<vector<T, allocator<T>>>> {
        __in: __first,
        __out: __result,
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __copy_if_schedule_graph_node<const N: u8, const M: u8>(
    mut __first: *mut *mut ScheduleGraphNode,
    __last: *mut *mut ScheduleGraphNode,
    mut __result: back_insert_iterator<SmallVector<*mut ScheduleGraphNode, 8>>,
    __pred: *mut InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<N, M>,
    __proj: *mut __identity,
) -> InOutResultScheduleGraphNode {
    while __first != __last {
        if __invoke_with_2_args_2::<_, *mut ScheduleGraphNode, _, _, _, _, _, _>(
            __pred,
            *__invoke::<*mut *mut ScheduleGraphNode, _, _, _>(*__proj, __first),
        ) {
            back_insert_iterator::assign_copy(back_insert_iterator::deref(&raw mut __result), *__first);
        }
        __first = __first.add(1);
    }
    InOutResultScheduleGraphNode { __in: __first, __out: __result }
}

#[cfg(feature = "v8")]
rt::forward!(__tree_const_iterator<*mut HeapObjectHeader, *mut __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>> as CopyIf<InsertIteratorHeapObjectHeader, *const HeapObjectHeader>: __copy_if(__first: Self, __last: Self, __result: InsertIteratorHeapObjectHeader, __pred: impl Fn(*const HeapObjectHeader) -> bool + Copy, __proj: *mut __identity) -> InOutResultHeapObjectHeader = __copy_if_heap_object_header);

impl<T: Copy> CopyIf<back_insert_iterator<vector<T, allocator<T>>>, T> for __wrap_iter<*const T>
where
    T: Invoke<T, *const T>,
    back_insert_iterator<vector<T, allocator<T>>>: Assign<T>,
{
    #[inline(always)]
    unsafe fn __copy_if(
        __first: Self,
        __last: Self,
        __result: back_insert_iterator<vector<T, allocator<T>>>,
        __pred: impl Fn(T) -> bool + Copy,
        __proj: *mut __identity,
    ) -> __in_out_result<__wrap_iter<*const T>, back_insert_iterator<vector<T, allocator<T>>>> {
        __copy_if::<T>(__first, __last, __result, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(PageIterator as CopyIf<back_insert_iterator<vector<*mut NormalPage, allocator<*mut NormalPage>>>, *mut NormalPage>: __copy_if(__first: Self, __last: Self, __result: back_insert_iterator<vector<*mut NormalPage, allocator<*mut NormalPage>>>, __pred: impl Fn(*mut NormalPage) -> bool + Copy, __proj: *mut __identity) -> InOutResultPageIterator = __copy_if_page_iterator);

pub trait CopyIf<_OutIter, T>: Sized {
    unsafe fn __copy_if(
        __first: Self,
        __last: Self,
        __result: _OutIter,
        __pred: impl Fn(T) -> bool + Copy,
        __proj: *mut __identity,
    ) -> __in_out_result<Self, _OutIter>;
}

#[inline]
pub unsafe fn copy_if<_InputIterator: Copy, _OutputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: _OutputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> _OutputIterator
where
    _InputIterator: CopyIf<_OutputIterator, T>,
{
    let mut proj = rt::room!(__identity);
    <_InputIterator as CopyIf<_OutputIterator, T>>::__copy_if(__first, __last, __result, __pred, &raw mut proj).__out
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn copy_if_schedule_graph_node<const N: u8, const M: u8>(
    __first: *mut *mut ScheduleGraphNode,
    __last: *mut *mut ScheduleGraphNode,
    __result: back_insert_iterator<SmallVector<*mut ScheduleGraphNode, 8>>,
    mut __pred: InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<N, M>,
) -> back_insert_iterator<SmallVector<*mut ScheduleGraphNode, 8>> {
    let mut proj = rt::room!(__identity);
    __copy_if_schedule_graph_node(__first, __last, __result, &raw mut __pred, &raw mut proj).__out
}

// `memmove` algorithms implementation.

#[inline]
pub unsafe fn __copy_trivial_impl<_In: Copy>(
    __first: *mut _In,
    __last: *mut _In,
    __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in: __last, __out: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const<_In: Copy>(
    __first: *const _In,
    __last: *const _In,
    __result: *mut _In,
) -> __in_out_result<*const _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_const(__result, __first, n);
    __in_out_result::<*const _In, *mut _In> { __in: __last, __out: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_ptr<_In: Copy, const N: usize>(
    __first: *const _In,
    __last: *const _In,
    __result: *mut _In,
) -> __in_out_result<*const _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_const_ptr::<_, N>(__result, __first, n);
    __in_out_result::<*const _In, *mut _In> { __in: __last, __out: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2<_In: Copy, const N: usize>(
    __first: *mut _In,
    __last: *mut _In,
    __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_2::<_, N>(__result, __first, n);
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
        __copy_trivial_impl_const::<_In>(__first, __last, __result)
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
    __constexpr_memmove(__result, __first, n);
    __in_out_result::<*mut _In, *mut _In> { __in: __last, __out: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_2<_In: Copy, const N: usize>(
    __first: *mut _In,
    __last: *mut _In,
    mut __result: *mut _In,
) -> __in_out_result<*mut _In, *mut _In> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_2::<_, N>(__result, __first, n);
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

pub trait CallWithFirstCopyableAny<_InIter, T, _OutIter>: Sized {
    unsafe fn call(
        this: __copy_impl,
        __first: _InIter,
        __last: _InIter,
        __result: _OutIter,
    ) -> __in_out_result<_InIter, _OutIter>;
}

pub trait CallWithFirstStr<_InIter, _OutIter>: Sized {
    unsafe fn call(
        this: __copy_impl,
        __first: _InIter,
        __last: _InIter,
        __result: _OutIter,
    ) -> __in_out_result<_InIter, _OutIter>;
}

pub trait CallWithFirst<T, U, _In, _Out>: Sized {
    unsafe fn call(this: Self, __first: T, __last: T, __result: U) -> __in_out_result<T, U>;
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr<_Algorithm: Copy, _InIter: Copy, T: Copy, U: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<U>,
    _Algorithm: CallWithFirst<U, *mut T, T, T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, U>,
{
    let range = <_InIter as UnwrapRange<U>>::__unwrap_range(__first, __last);
    let result = <_Algorithm as CallWithFirst<U, *mut T, T, T>>::call(
        rt::zeroed::<_Algorithm>(),
        range.first,
        range.second,
        __unwrap_iter(__out_first),
    );
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, _, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_copy_impl<_InIter: Copy, _OutIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<T>,
    __copy_impl: CallWithFirstStr<T, _OutIter>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, T>,
{
    let range = <_InIter as UnwrapRange<T>>::__unwrap_range(__first, __last);
    let result = <__copy_impl as CallWithFirstStr<T, _OutIter>>::call(
        rt::zeroed!(__copy_impl),
        range.first,
        range.second,
        __unwrap_iter_2::<_, UnwrapIterImplFalse<_OutIter>, _>(__out_first),
    );
    __in_out_result::<_InIter, _OutIter> {
        __in: __rewrap_range::<_InIter, _, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<_OutIter, _OutIter, UnwrapIterImplFalse<_OutIter>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_i8(
    __first: *const i8,
    __last: *const i8,
    __out_first: ostreambuf_iterator,
) -> __in_out_result<*const i8, ostreambuf_iterator> {
    let range: pair<*const i8, *const i8> = __unwrap_range(__first, __last);
    let result: __in_out_result<*const i8, ostreambuf_iterator> =
        __copy_impl::call_mut::<_, ostreambuf_iterator, SpecializedAlgorithmStr>(
            range.first,
            range.second,
            __unwrap_iter_2::<_, UnwrapIterImplFalse<ostreambuf_iterator>, _>(__out_first),
        );
    __in_out_result::<*const i8, ostreambuf_iterator> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<*const i8>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, UnwrapIterImplFalse<ostreambuf_iterator>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_copy_impl_2<_InIter: Copy, _OutIter: Copy, T: Copy, U: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<_InIter>,
    T: CallWithFirstBitset<_InIter, _OutIter>,
    U: Rewrap<_InIter, _InIter>,
{
    let range = <_InIter as UnwrapRange<_InIter>>::__unwrap_range(__first, __last);
    let result = __copy_impl::call_mut::<_, _OutIter, T>(
        range.first,
        range.second,
        __unwrap_iter_2::<_, UnwrapIterImplFalse<_OutIter>, _>(__out_first),
    );
    __in_out_result::<_InIter, _OutIter> {
        __in: __rewrap_range::<_, _, U>(__first, result.__in),
        __out: __rewrap_iter::<_OutIter, _OutIter, UnwrapIterImplFalse<_OutIter>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl<_InIter: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<U>,
    __copy_impl: CallWithFirstCopyableAny<U, T, *mut T>,
    V: Rewrap<_InIter, U>,
{
    let range = <_InIter as UnwrapRange<U>>::__unwrap_range(__first, __last);
    let result = <__copy_impl as CallWithFirstCopyableAny<U, T, *mut T>>::call(
        rt::zeroed!(__copy_impl),
        range.first,
        range.second,
        __unwrap_iter(__out_first),
    );
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, _, V>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_2<_InIter: Copy, T: Copy, const N: usize>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*const T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *const T>,
{
    let range = <_InIter as UnwrapRange<*const T>>::__unwrap_range(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_ptr_const::<_, N>(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters<_Algorithm: Copy, _InIter: Copy, T: Copy, U: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<U>,
    _Algorithm: CallWithFirst<U, *mut T, T, T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, U>,
{
    let range: pair<U, U> = <_InIter as UnwrapRange<U>>::__unwrap_range(__first, __last);
    let result: __in_out_result<U, *mut T> = <_Algorithm as CallWithFirst<U, *mut T, T, T>>::call(
        rt::zeroed::<_Algorithm>(),
        range.first,
        range.second,
        __unwrap_iter(__out_first),
    );
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, _, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_string<T: Copy>(
    __first: *const pair<string, T>,
    __last: *const pair<string, T>,
    __out_first: *mut pair<string, T>,
) -> __in_out_result<*const pair<string, T>, *mut pair<string, T>>
where
    T: OpAssign<*const T, (), (), ()>,
{
    let range = __unwrap_range(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_string_ptr(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<*const pair<string, T>, *mut pair<string, T>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<*const pair<string, T>>>(__first, result.__in),
        __out: __rewrap_iter::<*mut pair<string, T>, _, __unwrap_iter_impl<*mut pair<string, T>>>(
            __out_first,
            result.__out,
        ),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_3<_InIter: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<U>,
    __copy_impl: CallWithFirstCopyableAny<U, T, *mut T>,
    V: Rewrap<_InIter, U>,
{
    let range: pair<U, U> = <_InIter as UnwrapRange<U>>::__unwrap_range(__first, __last);
    let result: __in_out_result<U, *mut T> = <__copy_impl as CallWithFirstCopyableAny<U, T, *mut T>>::call(
        rt::zeroed!(__copy_impl),
        range.first,
        range.second,
        __unwrap_iter(__out_first),
    );
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_, _, V>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2<
    _Algorithm: Copy,
    _InIter: Copy,
    _OutIter: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    __first: _InIter,
    __last: _InIter,
    __out_first: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<T>,
    _Algorithm: CallWithFirst<T, U, V, W>,
    X: Unwrap<_OutIter, U> + Rewrap<_OutIter, U>,
    Y: Rewrap<_InIter, T>,
{
    let range = <_InIter as UnwrapRange<T>>::__unwrap_range(__first, __last);
    let result = <_Algorithm as CallWithFirst<T, U, V, W>>::call(
        rt::zeroed::<_Algorithm>(),
        range.first,
        range.second,
        __unwrap_iter_2::<_, X, U>(__out_first),
    );
    __in_out_result::<_InIter, _OutIter> {
        __in: __rewrap_range::<_InIter, _, Y>(__first, result.__in),
        __out: __rewrap_iter::<_, _, X>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_4<_InIter: Copy, T: Copy, const N: usize>(
    __first: _InIter,
    __last: _InIter,
    __out_first: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<*mut T>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut T>,
{
    let range = <_InIter as UnwrapRange<*mut T>>::__unwrap_range(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_ptr_ptr::<_, N>(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<_InIter, *mut T> {
        __in: __rewrap_range::<_InIter, _, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, *mut T, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_ptr<_Algorithm: Copy, T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T>
where
    _Algorithm: CallWithFirstMicrotaskQueue<*mut T, *mut T>,
{
    let range = __unwrap_range(__first, __last);
    let result = <_Algorithm as CallWithFirstMicrotaskQueue<*mut T, *mut T>>::call(
        rt::zeroed::<_Algorithm>(),
        range.first,
        range.second,
        __unwrap_iter(__out_first),
    );
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, _, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, _, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_2<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __unwrap_range(__first, __last);
    let result =
        rt::zeroed!(__move_backward_impl).call_0_2::<_, N>(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, _, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, _, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __copy_move_unwrap_iters_extern_macro<_Algorithm: Copy, _InIter: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: __wrap_iter<*mut *const ExternMacro>,
) -> __in_out_result<_InIter, __wrap_iter<*mut *const ExternMacro>>
where
    _InIter: UnwrapRange<*mut *const ExternMacro>,
    _Algorithm: CallWithFirst<*mut *const ExternMacro, *mut *const ExternMacro, *const ExternMacro, *const ExternMacro>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, *mut *const ExternMacro>,
{
    let range: pair<*mut *const ExternMacro, *mut *const ExternMacro> =
        <_InIter as UnwrapRange<*mut *const ExternMacro>>::__unwrap_range(__first, __last);
    let result: __in_out_result<*mut *const ExternMacro, *mut *const ExternMacro> = <_Algorithm as CallWithFirst<
        *mut *const ExternMacro,
        *mut *const ExternMacro,
        *const ExternMacro,
        *const ExternMacro,
    >>::call(
        rt::zeroed::<_Algorithm>(),
        range.first,
        range.second,
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut *const ExternMacro>>, _>(__out_first),
    );
    __in_out_result::<_InIter, __wrap_iter<*mut *const ExternMacro>> {
        __in: __rewrap_range::<_InIter, _, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<
            __wrap_iter<*mut *const ExternMacro>,
            *mut *const ExternMacro,
            __unwrap_iter_impl<__wrap_iter<*mut *const ExternMacro>>,
        >(__out_first, result.__out),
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
    let range = __unwrap_range(__first, __last);
    let result = rt::zeroed!(__move_backward_impl).call_pair(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>> {
        __in: __rewrap_range::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            _,
            __unwrap_iter_impl<*mut pair<T, unique_ptr<U, default_delete<U>>>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            _,
            __unwrap_iter_impl<*mut pair<T, unique_ptr<U, default_delete<U>>>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T>
where
    T: OpAssign<*mut T, (), (), ()>,
{
    let range: pair<*mut T, *mut T> = __unwrap_range(__first, __last);
    let result: __in_out_result<*mut T, *mut T> =
        rt::zeroed!(__move_backward_impl).call_ptr(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, _, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, _, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __out_first: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    let range = __unwrap_range(__first, __last);
    let result = rt::zeroed!(__move_impl).call_ptr_ptr_2::<_, N>(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<*mut T, *mut T> {
        __in: __rewrap_range::<*mut T, _, __unwrap_iter_impl<*mut T>>(__first, result.__in),
        __out: __rewrap_iter::<*mut T, _, __unwrap_iter_impl<*mut T>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_classic_alg_policy<
    _InIter: Copy,
    _OutIter: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    __first: _InIter,
    __last: _InIter,
    __out_first: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<T>,
    __move_impl: CallWithFirstMicrotaskQueue<T, U>,
    V: Unwrap<_OutIter, U> + Rewrap<_OutIter, U>,
    W: Rewrap<_InIter, T>,
{
    let range = <_InIter as UnwrapRange<T>>::__unwrap_range(__first, __last);
    let result = <__move_impl as CallWithFirstMicrotaskQueue<T, U>>::call(
        rt::zeroed!(__move_impl),
        range.first,
        range.second,
        __unwrap_iter_2::<_, V, U>(__out_first),
    );
    __in_out_result::<_InIter, _OutIter> {
        __in: __rewrap_range::<_InIter, _, W>(__first, result.__in),
        __out: __rewrap_iter::<_, _, V>(__out_first, result.__out),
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
    let range = __unwrap_range(__first, __last);
    let result = rt::zeroed!(__move_impl).call_pair(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<*mut pair<T, unique_ptr<U, default_delete<U>>>, *mut pair<T, unique_ptr<U, default_delete<U>>>> {
        __in: __rewrap_range::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            _,
            __unwrap_iter_impl<*mut pair<T, unique_ptr<U, default_delete<U>>>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            *mut pair<T, unique_ptr<U, default_delete<U>>>,
            _,
            __unwrap_iter_impl<*mut pair<T, unique_ptr<U, default_delete<U>>>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_reverse_iterator<T: Copy, U: Copy, V: Copy>(
    __first: reverse_iterator<*mut pair<T, U>>,
    __last: reverse_iterator<*mut pair<T, U>>,
    __out_first: reverse_iterator<V>,
) -> __in_out_result<reverse_iterator<*mut pair<T, U>>, reverse_iterator<V>>
where
    reverse_iterator<V>: Deref<*mut pair<T, U>, 0> + Inc,
{
    let range = __unwrap_range_2::<
        _,
        reverse_iterator<*mut pair<T, U>>,
        UnwrapIterImplFalse<reverse_iterator<*mut pair<T, U>>>,
    >(__first, __last);
    let result = rt::zeroed!(__move_impl).call_pair_reverse_iterator::<_, _, V>(
        range.first,
        range.second,
        __unwrap_iter_2::<_, UnwrapIterImplFalse<reverse_iterator<V>>, _>(__out_first),
    );
    __in_out_result::<reverse_iterator<*mut pair<T, U>>, reverse_iterator<V>> {
        __in: __rewrap_range::<_, _, UnwrapIterImplFalse<reverse_iterator<*mut pair<T, U>>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, UnwrapIterImplFalse<reverse_iterator<V>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_unique_ptr<T: Copy>(
    __first: *mut unique_ptr<T, default_delete<T>>,
    __last: *mut unique_ptr<T, default_delete<T>>,
    __out_first: *mut unique_ptr<T, default_delete<T>>,
) -> __in_out_result<*mut unique_ptr<T, default_delete<T>>, *mut unique_ptr<T, default_delete<T>>>
where
    T: Dtor<(), (), (), 0, 0, 0>,
{
    let range = __unwrap_range(__first, __last);
    let result = rt::zeroed!(__move_impl).call_unique_ptr(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<*mut unique_ptr<T, default_delete<T>>, *mut unique_ptr<T, default_delete<T>>> {
        __in: __rewrap_range::<
            *mut unique_ptr<T, default_delete<T>>,
            _,
            __unwrap_iter_impl<*mut unique_ptr<T, default_delete<T>>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            *mut unique_ptr<T, default_delete<T>>,
            _,
            __unwrap_iter_impl<*mut unique_ptr<T, default_delete<T>>>,
        >(__out_first, result.__out),
    }
}

pub trait CallWithFirstMicrotaskQueue<_InIter, _OutIter>: Sized {
    unsafe fn call(
        this: Self,
        __first: _InIter,
        __last: _InIter,
        __result: _OutIter,
    ) -> __in_out_result<_InIter, _OutIter>;
}

pub trait UnwrapRange<T>: Sized {
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<T, T>;
}

impl<T: Copy, _Algorithm: Copy, _InIter: Copy, U: Copy> CopyMoveUnwrapIters<*mut T, _Algorithm, U> for _InIter
where
    Self: UnwrapRange<U>,
    _Algorithm: CallWithFirst<U, *mut T, T, T>,
    __unwrap_iter_impl<Self>: Rewrap<Self, U>,
{
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: *mut T,
    ) -> __in_out_result<_InIter, *mut T> {
        __copy_move_unwrap_iters_ptr::<_Algorithm, _InIter, T, U>(__first, __last, __out_first)
    }
}

rt::forward!(*const i8 as CopyMoveUnwrapIters<ostreambuf_iterator, __copy_impl, ()>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: ostreambuf_iterator) -> __in_out_result<*const i8, ostreambuf_iterator> = __copy_move_unwrap_iters_i8);

#[cfg(feature = "torque_base")]
impl<_Algorithm: Copy, _InIter: Copy> CopyMoveUnwrapIters<__wrap_iter<*mut *const ExternMacro>, _Algorithm, ()>
    for _InIter
where
    Self: UnwrapRange<*mut *const ExternMacro>,
    _Algorithm: CallWithFirst<*mut *const ExternMacro, *mut *const ExternMacro, *const ExternMacro, *const ExternMacro>,
    __unwrap_iter_impl<Self>: Rewrap<Self, *mut *const ExternMacro>,
{
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: __wrap_iter<*mut *const ExternMacro>,
    ) -> __in_out_result<_InIter, __wrap_iter<*mut *const ExternMacro>> {
        __copy_move_unwrap_iters_extern_macro::<_Algorithm, _InIter>(__first, __last, __out_first)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(reverse_iterator<*mut *const ExternMacro> as CopyMoveUnwrapIters<reverse_iterator<__wrap_iter<*mut *const ExternMacro>>, __move_impl, ()>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: reverse_iterator<__wrap_iter<*mut *const ExternMacro>>) -> InOutResultExternMacro = crate::src::torque::copies::lib::algorithm::__copy_move_unwrap_iters_extern_macro);

#[inline]
pub unsafe fn __copy_n_ptr<T: Copy>(__first: *mut T, __n: isize, __result: *mut T) -> __in_out_result<*mut T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*mut T, *mut T> { __in: __first, __out: __result };
    }
    __copy::<_, _, *mut T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_2<T: Copy>(
    __first: *const T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in: __first, __out: __result };
    }
    __copy::<_, _, *const T>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n<T: Copy>(__first: *const T, __n: isize, __result: *mut T) -> __in_out_result<*const T, *mut T>
where
    T: OpAssign<*const T, (), (), ()>,
{
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in: __first, __out: __result };
    }
    __copy_4::<_, _, _, __unwrap_iter_impl<*const T>>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ptr_3<T: Copy, const N: usize>(
    __first: *const T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in: __first, __out: __result };
    }
    __copy_6::<_, _, N>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_string<T: Copy>(
    __first: *const pair<string, T>,
    __n: isize,
    __result: *mut pair<string, T>,
) -> __in_out_result<*const pair<string, T>, *mut pair<string, T>>
where
    T: OpAssign<*const T, (), (), ()>,
{
    if __n <= 0 {
        return __in_out_result::<*const pair<string, T>, *mut pair<string, T>> { __in: __first, __out: __result };
    }
    __copy_string(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ptr_4<T: Copy>(
    __first: *const T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T>
where
    T: OpAssign<*const T, (), (), ()>,
{
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in: __first, __out: __result };
    }
    __copy_7::<_, _, _, __unwrap_iter_impl<*const T>>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ptr_2<T: Copy>(
    __first: *const T,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<*const T, *mut T> {
    if __n <= 0 {
        return __in_out_result::<*const T, *mut T> { __in: __first, __out: __result };
    }
    __copy_5(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_3<_InIter: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _InIter,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<U> + Add,
    __copy_impl: CallWithFirstCopyableAny<U, T, *mut T>,
    V: Rewrap<_InIter, U>,
{
    if __n <= 0 {
        return __in_out_result::<_InIter, *mut T> { __in: __first, __out: __result };
    }
    __copy_4::<_, _, U, V>(__first, <_InIter as Add>::add(__first, __n), __result)
}

#[inline]
pub unsafe fn __copy_n_wrap_iter_ptr<T: Copy, U: Copy>(
    __first: __wrap_iter<T>,
    __n: isize,
    __result: *mut U,
) -> __in_out_result<__wrap_iter<T>, *mut U>
where
    __wrap_iter<T>: AddAssign<0>,
    T: CopyTrivialImpl<U>,
    __unwrap_iter_impl<__wrap_iter<T>>: Rewrap<__wrap_iter<T>, T>,
{
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<T>, *mut U> { __in: __first, __out: __result };
    }
    __copy::<_, _, T>(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_wrap_iter_u8<T: Copy>(
    __first: __wrap_iter<T>,
    __n: isize,
    __result: __wrap_iter<*mut u8>,
) -> __in_out_result<__wrap_iter<T>, __wrap_iter<*mut u8>>
where
    T: CopyTrivialImpl<u8>,
    __unwrap_iter_impl<__wrap_iter<T>>: Rewrap<__wrap_iter<T>, T>,
    __wrap_iter<T>: AddAssign<0>,
{
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<T>, __wrap_iter<*mut u8>> { __in: __first, __out: __result };
    }
    __copy_wrap_iter(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_4<_InIter: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _InIter,
    __n: isize,
    __result: *mut T,
) -> __in_out_result<_InIter, *mut T>
where
    _InIter: UnwrapRange<U> + Add,
    __copy_impl: CallWithFirstCopyableAny<U, T, *mut T>,
    V: Rewrap<_InIter, U>,
{
    if __n <= 0 {
        return __in_out_result::<_InIter, *mut T> { __in: __first, __out: __result };
    }
    __copy_7::<_InIter, _, U, V>(__first, <_InIter as Add>::add(__first, __n), __result)
}

pub trait Add: Sized {
    unsafe fn add(this: Self, __n: isize) -> Self;
}

impl<T: Copy> CopyN<*mut T> for *mut T {
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<*mut T, *mut T> {
        __copy_n_ptr::<T>(__first, __n, __result)
    }
}

impl<T: Copy> CopyN<*mut T> for *const T {
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: *mut T) -> __in_out_result<*const T, *mut T> {
        __copy_n_2::<T>(__first, __n, __result)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const u8 as CopyN<__wrap_iter<*mut u8>>: __copy_n(__first: Self, __n: isize, __result: __wrap_iter<*mut u8>) -> __in_out_result<*const u8, __wrap_iter<*mut u8>> = __copy_n_u8_wrap_iter);

impl<U: Copy, T: Copy> CopyN<*mut U> for __wrap_iter<T>
where
    Self: AddAssign<0>,
    T: CopyTrivialImpl<U>,
    __unwrap_iter_impl<Self>: Rewrap<Self, T>,
{
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: *mut U) -> __in_out_result<__wrap_iter<T>, *mut U> {
        __copy_n_wrap_iter_ptr::<T, U>(__first, __n, __result)
    }
}

impl<T: Copy> CopyN<__wrap_iter<*mut u8>> for __wrap_iter<T>
where
    T: CopyTrivialImpl<u8>,
    __unwrap_iter_impl<Self>: Rewrap<Self, T>,
    Self: AddAssign<0>,
{
    #[inline(always)]
    unsafe fn __copy_n(
        __first: Self,
        __n: isize,
        __result: __wrap_iter<*mut u8>,
    ) -> __in_out_result<__wrap_iter<T>, __wrap_iter<*mut u8>> {
        __copy_n_wrap_iter_u8::<T>(__first, __n, __result)
    }
}

pub trait CopyN<_OutIter>: Sized {
    unsafe fn __copy_n(__first: Self, __n: isize, __result: _OutIter) -> __in_out_result<Self, _OutIter>;
}

#[inline]
pub unsafe fn copy_n_usize<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __n: usize,
    __result: *mut T,
) -> *mut T
where
    _InputIterator: CopyN<*mut T>,
{
    let converted = __n;
    <_InputIterator as CopyN<*mut T>>::__copy_n(__first, converted as isize, __result).__out
}

#[inline]
pub unsafe fn copy_n<_InputIterator: Copy, _OutputIterator: Copy>(
    __first: _InputIterator,
    __n: i32,
    __result: _OutputIterator,
) -> _OutputIterator
where
    _InputIterator: CopyN<_OutputIterator>,
{
    let converted = __n;
    <_InputIterator as CopyN<_OutputIterator>>::__copy_n(__first, converted as isize, __result).__out
}

#[inline]
pub unsafe fn copy_n_u8<_InputIterator: Copy>(
    __first: _InputIterator,
    __n: u8,
    __result: __wrap_iter<*mut u8>,
) -> __wrap_iter<*mut u8>
where
    _InputIterator: CopyN<__wrap_iter<*mut u8>>,
{
    let converted = __n as i32;
    <_InputIterator as CopyN<__wrap_iter<*mut u8>>>::__copy_n(__first, converted as isize, __result).__out
}

/// generic implementation
#[inline]
pub unsafe fn __count<_Tp: Copy>(
    mut __first: *const _Tp,
    __last: *const _Tp,
    __value: *const _Tp,
    __proj: __identity,
) -> isize
where
    _Tp: flags::Eq<_Tp>,
{
    let mut r: isize = 0;
    while __first != __last {
        if <_Tp as flags::Eq<_Tp>>::eq(*__invoke::<*const _Tp, _, _, _>(__proj, __first), *__value) {
            r = r.wrapping_add(1);
        }
        __first = __first.add(1);
    }
    r
}

#[cfg(feature = "v8")]
rt::forward!(*const Builtin as Count<*const Builtin>: __count(__first: Self, __last: Self, __value: Self, __proj: __identity) -> isize = __count_builtin);
#[cfg(feature = "unittests")]
rt::forward!(*const InstructionOperand as Count<*const InstructionOperand>: __count(__first: Self, __last: Self, __value: Self, __proj: __identity) -> isize = __count_instruction_operand);
#[cfg(feature = "v8")]
rt::forward!(*const OpIndex as Count<*const OpIndex>: __count(__first: Self, __last: Self, __value: Self, __proj: __identity) -> isize = __count::<OpIndex>);
#[cfg(feature = "v8")]
rt::forward!(*const ValueType as Count<*const ValueType>: __count(__first: Self, __last: Self, __value: Self, __proj: __identity) -> isize = __count::<ValueType>);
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

#[cfg(feature = "benchmarks")]
rt::forward!(__wrap_iter<*const BenchmarkReporterRun> as CountIf<*const BenchmarkReporterRun>: __count_if(__first: Self, __last: Self, __pred: impl Fn(*const BenchmarkReporterRun) -> bool + Copy, __proj: __identity) -> isize = __count_if);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*const u32> as CountIf<u32>: __count_if(__first: Self, __last: Self, __pred: impl Fn(u32) -> bool + Copy, __proj: __identity) -> isize = crate::experimental::redline::copies::lib::algorithm::__count_if);
#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<*mut *const ExternMacro> as CountIfExternMacro<NameOverloadsClosure_2>: __count_if(__first: Self, __last: Self, __pred: *mut NameOverloadsClosure_2, __proj: __identity) -> isize = crate::src::torque::copies::lib::algorithm::__count_if);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut MaybeLocal<Value>> as CountIfExternMacro<NewInstanceClosure>: __count_if(__first: Self, __last: Self, __pred: *mut NewInstanceClosure, __proj: __identity) -> isize = algorithm::__count_if);
#[cfg(feature = "unittests")]
rt::forward!(OperationIterator<*mut Graph> as CountIf<*const Operation>: __count_if(__first: Self, __last: Self, __pred: impl Fn(*const Operation) -> bool + Copy, __proj: __identity) -> isize = crate::test_::unittests::copies::lib::algorithm::__count_if);

pub trait CountIf<T>: Sized {
    unsafe fn __count_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: __identity) -> isize;
}

pub trait CountIfExternMacro<_Pred>: Sized {
    unsafe fn __count_if(__first: Self, __last: Self, __pred: *mut _Pred, __proj: __identity) -> isize;
}

#[inline]
pub unsafe fn count_if<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> isize
where
    _InputIterator: CountIf<T>,
{
    let proj = rt::room!(__identity);
    <_InputIterator as CountIf<T>>::__count_if(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn count_if_ptr___wrap_iter<_Predicate: Copy, T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    mut __pred: _Predicate,
) -> isize
where
    __wrap_iter<*mut T>: CountIfExternMacro<_Predicate>,
{
    let proj = rt::room!(__identity);
    <__wrap_iter<*mut T> as CountIfExternMacro<_Predicate>>::__count_if(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn __equal_iter_impl_2<_Tp: Copy>(
    __first1: *mut _Tp,
    __last1: *mut _Tp,
    __first2: *mut _Tp,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_const<_Tp: Copy>(
    __first1: *mut _Tp,
    __last1: *mut _Tp,
    __first2: *const _Tp,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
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
    __constexpr_memcmp_equal(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

impl<_Tp: Copy> EqualIterImplBool<*mut _Tp, __equal_to, __identity, _Tp> for *mut _Tp {
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        p4: __equal_to,
        p5: __identity,
        p6: __identity,
    ) -> bool {
        __equal_iter_impl_2::<_Tp>(__first1, __last1, __first2, p4, p5, p6)
    }
}

impl<_Tp: Copy> EqualIterImplBool<*const _Tp, __equal_to, __identity, _Tp> for *mut _Tp {
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: *const _Tp,
        p4: __equal_to,
        p5: __identity,
        p6: __identity,
    ) -> bool {
        __equal_iter_impl_const::<_Tp>(__first1, __last1, __first2, p4, p5, p6)
    }
}

impl<_Tp: Copy, _BinaryPredicate: Copy, _Proj1: Copy> EqualIterImplBool<*const _Tp, _BinaryPredicate, _Proj1, _Tp>
    for *const _Tp
{
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        p4: _BinaryPredicate,
        p5: _Proj1,
        p6: _Proj1,
    ) -> bool {
        __equal_iter_impl::<_Tp, _BinaryPredicate, _Proj1>(__first1, __last1, __first2, p4, p5, p6)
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
    __equal_to: CallWithLhs<T, U, bool, T, U>,
{
    while __first1 != __last1 {
        if !__invoke_with_3_args::<_, T, U, bool, T, U>(
            __pred,
            *__invoke::<*const T, _, _, _>(__proj1, __first1),
            *__invoke::<*const U, _, _, _>(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_identity_ptr_equal_to<T: Copy>(
    mut __first1: *const T,
    __last1: *const T,
    mut __first2: *const T,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool
where
    __equal_to: CallWithLhs<*const T, *const T, bool, T, T>,
{
    while __first1 != __last1 {
        if !__invoke_with_3_args::<_, *const T, *const T, bool, T, T>(
            *__pred,
            __invoke::<*const T, _, _, _>(*__proj1, __first1),
            __invoke::<*const T, _, _, _>(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_identity_ptr_fn<T: Copy>(
    mut __first1: *const T,
    __last1: *const T,
    mut __first2: *const T,
    __pred: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_with_3_args_3::<*const T, *const T, bool>(
            *__pred,
            __invoke::<*const T, _, _, _>(*__proj1, __first1),
            __invoke::<*const T, _, _, _>(*__proj2, __first2),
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
    V: GetValue<pair<T, U>>,
    pair<T, U>: EqWithValue<T, U>,
{
    while map::ne_tree_const_iterator(__first1, __last1) {
        if !__invoke_with_3_args::<_, pair<T, U>, pair<T, U>, _, _, _>(
            __pred,
            *__invoke::<*const pair<T, U>, _, _, _>(
                __proj1,
                __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::deref(&raw const __first1),
            ),
            *__invoke::<*const pair<T, U>, _, _, _>(
                __proj2,
                __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::deref(&raw const __first2),
            ),
        ) {
            return false;
        }
        __map_const_iterator::inc(&raw mut __first1);
        __map_const_iterator::inc(&raw mut __first2);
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
    __equal_to: CallWithLhs<T, T, bool, T, T>,
    U: GetValue<T>,
{
    while ne_tree_const_iterator(__first1, __last1) {
        if !__invoke_with_3_args::<_, T, T, bool, T, T>(
            __pred,
            *__invoke::<*const T, _, *const T, _>(
                __proj1,
                __tree_const_iterator::<T, *mut U>::deref::<T>(&raw const __first1),
            ),
            *__invoke::<*const T, _, *const T, _>(
                __proj2,
                __tree_const_iterator::<T, *mut U>::deref::<T>(&raw const __first2),
            ),
        ) {
            return false;
        }
        __tree_const_iterator::inc(&raw mut __first1);
        __tree_const_iterator::inc(&raw mut __first2);
    }
    true
}

impl<U: Copy, T: Copy> EqualIterImpl<*const U, __equal_to, __identity, __equal_to> for *const T
where
    __equal_to: CallWithLhs<T, U, bool, T, U>,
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

impl<T: Copy> EqualIterImpl<*const T, *mut __equal_to, *mut __identity, __equal_to> for *const T
where
    __equal_to: CallWithLhs<Self, Self, bool, T, T>,
{
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __pred: *mut __equal_to,
        __proj1: *mut __identity,
        __proj2: *mut __identity,
    ) -> bool {
        __equal_iter_impl_identity_ptr_equal_to::<T>(__first1, __last1, __first2, __pred, __proj1, __proj2)
    }
}

impl<T: Copy>
    EqualIterImpl<
        *const T,
        *mut Option<unsafe fn(*const T, *const T) -> bool>,
        *mut __identity,
        Option<unsafe fn(*const T, *const T) -> bool>,
    > for *const T
{
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __pred: *mut Option<unsafe fn(*const T, *const T) -> bool>,
        __proj1: *mut __identity,
        __proj2: *mut __identity,
    ) -> bool {
        __equal_iter_impl_identity_ptr_fn::<T>(__first1, __last1, __first2, __pred, __proj1, __proj2)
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
    V: GetValue<pair<T, U>>,
    pair<T, U>: EqWithValue<T, U>,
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
    __equal_to: CallWithLhs<T, T, bool, T, T>,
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
pub unsafe fn equal_with_pred_3<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl(__unwrap_iter(__first1), __unwrap_iter(__last1), __unwrap_iter(__first2), __pred, proj, proj)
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
        __unwrap_iter_2::<_, V, T>(__first1),
        __unwrap_iter_2::<_, V, T>(__last1),
        __unwrap_iter_2::<_, W, U>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_pred_2<_InputIterator1: Copy, T: Copy, U: Copy>(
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
        __unwrap_iter_2::<_, U, T>(__first1),
        __unwrap_iter_2::<_, U, T>(__last1),
        __unwrap_iter_2::<_, U, T>(__first2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_with_pred_wrap_iter<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: __wrap_iter<*const T>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl::<T, _, _>(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const T>>, _>(__first1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const T>>, _>(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const T>>, _>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_3<T: Copy>(__first1: *const T, __last1: *const T, __first2: *const T) -> bool {
    equal_with_pred_3(__first1, __last1, __first2, rt::zeroed!(__equal_to))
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
    equal_with_pred::<_, _, T, U, V, W>(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_2<_InputIterator1: Copy, T: Copy, U: Copy>(
    __first1: _InputIterator1,
    __last1: _InputIterator1,
    __first2: _InputIterator1,
) -> bool
where
    T: EqualIterImpl<T, *mut __equal_to, *mut __identity, __equal_to>,
    U: Unwrap<_InputIterator1, T>,
{
    equal_with_pred_2::<_, T, U>(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_wrap_iter<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: __wrap_iter<*const T>,
) -> bool {
    equal_with_pred_wrap_iter(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

pub trait EqualIterImplBool<T, _BinaryPredicate, _Proj1, _Tp>: Sized {
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: T,
        p4: _BinaryPredicate,
        p5: _Proj1,
        p6: _Proj1,
    ) -> bool;
}

#[inline]
pub unsafe fn __equal_impl<_Iter1: Copy, _Iter2: Copy, _Pred: Copy, _Proj1: Copy, T: Copy>(
    __first1: _Iter1,
    __last1: _Iter1,
    __first2: _Iter2,
    __last2: _Iter2,
    __comp: _Pred,
    __proj1: _Proj1,
    __proj2: _Proj1,
) -> bool
where
    _Iter1: EqualIterImplBool<_Iter2, _Pred, _Proj1, T>,
{
    <_Iter1 as EqualIterImplBool<_Iter2, _Pred, _Proj1, T>>::__equal_iter_impl(
        __first1, __last1, __first2, __comp, __proj1, __proj2,
    )
}

#[inline]
pub unsafe fn __equal_impl_ptr<_Iter1: Copy, _Iter2: Copy, _Pred: Copy, T: Copy, U: Copy>(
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
pub unsafe fn equal_with_last2_and_pred_ptr_2<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *mut T,
    __last2: *mut T,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl(
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter(__first2),
        __unwrap_iter(__last2),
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
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl(
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter(__first2),
        __unwrap_iter(__last2),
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
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl(
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter(__first2),
        __unwrap_iter(__last2),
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
) -> bool {
    if rt::ptr_diff(__last1, __first1) != sub_wrap_iter(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl::<_, *const T, _, _, _>(
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const T>>, _>(__first2),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const T>>, _>(__last2),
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
    __equal_to: CallWithLhs<T, T, bool, T, T>,
{
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_ptr(
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter(__first2),
        __unwrap_iter(__last2),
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
) -> bool {
    if sub_wrap_iter_ptr_ptr(__last1, __first1) != sub_wrap_iter(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl::<*mut T, *const T, _, _, _>(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut T>>, _>(__first1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut T>>, _>(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const T>>, _>(__first2),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const T>>, _>(__last2),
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
    if sub_wrap_iter(__last1, __first1) != sub_wrap_iter(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_ptr::<*const T, *const T, _, _, _>(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const T>>, _>(__first1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const T>>, _>(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const T>>, _>(__first2),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const T>>, _>(__last2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

impl<T: Copy> Equal<*mut T> for *mut T {
    #[inline(always)]
    unsafe fn equal(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __pred: __equal_to) -> bool {
        equal_with_last2_and_pred_ptr_2::<T>(__first1, __last1, __first2, __last2, __pred)
    }
}

impl<T: Copy> Equal<*const T> for *mut T {
    #[inline(always)]
    unsafe fn equal(__first1: Self, __last1: Self, __first2: *const T, __last2: *const T, __pred: __equal_to) -> bool {
        equal_with_last2_and_pred_ptr::<T>(__first1, __last1, __first2, __last2, __pred)
    }
}

impl<T: Copy> Equal<*const T> for *const T {
    #[inline(always)]
    unsafe fn equal(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __pred: __equal_to) -> bool {
        equal_with_last2_and_pred_2::<T>(__first1, __last1, __first2, __last2, __pred)
    }
}

impl<T: Copy> Equal<__wrap_iter<*const T>> for *const T {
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

impl<T: Copy> Equal<__wrap_iter<*const T>> for __wrap_iter<*mut T> {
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
    __equal_to: CallWithLhs<T, T, bool, T, T>,
{
    equal_with_last2_and_pred_ptr_3(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

pub trait Sub: Sized {
    unsafe fn sub(a: Self, b: Self) -> i32;
}

#[inline]
pub unsafe fn __fill<_Tp: Copy>(__first: *mut _Tp, __last: *mut _Tp, __value: *const _Tp) -> *mut _Tp {
    __fill_n_ptr_isize(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_ptr<_Tp: Copy>(
    __first: __wrap_iter<*mut _Tp>,
    __last: __wrap_iter<*mut _Tp>,
    __value: *const _Tp,
) -> __wrap_iter<*mut _Tp> {
    __fill_n_ptr_wrap_iter(__first, sub_wrap_iter_ptr_ptr(__last, __first), __value)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __fill_unaligned_slot<_Tp: Copy, const N: usize>(
    __first: UnalignedSlot<_Tp>,
    __last: UnalignedSlot<_Tp>,
    __value: *const _Tp,
) -> UnalignedSlot<_Tp>
where
    UnalignedSlot<_Tp>: Sub,
{
    __fill_n_unaligned_slot::<_, N>(__first, <UnalignedSlot<_Tp> as Sub>::sub(__last, __first), __value)
}

impl<_Tp: Copy> Fill<_Tp, 0> for *mut _Tp {
    #[inline(always)]
    unsafe fn __fill(__first: Self, __last: Self, __value: *const _Tp) -> Self {
        __fill::<_Tp>(__first, __last, __value)
    }
}

impl<_Tp: Copy> Fill<_Tp, 0> for __wrap_iter<*mut _Tp> {
    #[inline(always)]
    unsafe fn __fill(__first: Self, __last: Self, __value: *const _Tp) -> Self {
        __fill_ptr::<_Tp>(__first, __last, __value)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, const N: usize> Fill<_Tp, N> for UnalignedSlot<_Tp>
where
    Self: Sub,
{
    #[inline(always)]
    unsafe fn __fill(__first: Self, __last: Self, __value: *const _Tp) -> Self {
        __fill_unaligned_slot::<_Tp, N>(__first, __last, __value)
    }
}

pub trait Fill<_Tp, const N: usize>: Sized {
    unsafe fn __fill(__first: Self, __last: Self, __value: *const _Tp) -> Self;
}

#[inline]
pub unsafe fn fill<_ForwardIterator: Copy, _Tp: Copy, const N: usize>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: *const _Tp,
) where
    _ForwardIterator: Fill<_Tp, N>,
{
    <_ForwardIterator as Fill<_Tp, N>>::__fill(__first, __last, __value);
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
        *__first = ptr::null_mut();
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
    _Tp: OpAssign<*const _Tp, (), (), ()>,
{
    while __n > 0 {
        <_Tp as OpAssign<*const _Tp, (), (), ()>>::op_assign(__first, __value);
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __fill_n_unaligned_slot<_Tp: Copy, const N: usize>(
    mut __first: UnalignedSlot<_Tp>,
    mut __n: i32,
    __value: *const _Tp,
) -> UnalignedSlot<_Tp> {
    while __n > 0 {
        UnalignedSlotReference::assign_value(&mut __first.deref(), *__value);
        SlotBase::inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<_Tp>, _Tp, 1>);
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
pub unsafe fn __fill_n_bit_iterator<_Size: Copy, _Tp: Copy, T: Copy>(
    __first: __bit_iterator<T, false, *mut usize>,
    __n: _Size,
    __value: *const _Tp,
) -> __bit_iterator<T, false, *mut usize>
where
    SpecializedAlgorithmBitIteratorSingleIterator<__single_iterator<__bit_iterator<T, false, *mut usize>>>:
        CallWithFirstBitsetWithN<T, _Size, _Tp>,
{
    <SpecializedAlgorithmBitIteratorSingleIterator<__single_iterator<__bit_iterator<T, false, *mut usize>>> as CallWithFirstBitsetWithN<T, _Size, _Tp>>::call(__first, __n, __value)
}

#[cfg(feature = "v8")]
pub trait CallWithFirstBitsetWithN<T, _Size, _Tp>: Sized {
    unsafe fn call(
        __first: __bit_iterator<T, false, *mut usize>,
        __n: _Size,
        __value: *const _Tp,
    ) -> __bit_iterator<T, false, *mut usize>;
}

#[cfg(feature = "v8")]
impl<_Size: Copy, _Tp: Copy, T: Copy> FillN<_Size, _Tp> for __bit_iterator<T, false, *mut usize>
where
    SpecializedAlgorithmBitIteratorSingleIterator<__single_iterator<Self>>: CallWithFirstBitsetWithN<T, _Size, _Tp>,
{
    #[inline(always)]
    unsafe fn __fill_n(__first: Self, __n: _Size, __value: *const _Tp) -> Self {
        __fill_n_bit_iterator::<_Size, _Tp, T>(__first, __n, __value)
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
    __fill_n_hash_node(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_ptr<_Tp: Copy>(__first: *mut _Tp, __n: usize, __value: *const _Tp) -> *mut _Tp
where
    _Tp: OpAssign<*const _Tp, (), (), ()>,
{
    __fill_n_ptr_usize(__first, __n, __value)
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
    _Iter: FindIfType<_Tp, T, FindGenericClosure<_Iter, _Tp>>,
{
    <_Iter as FindIfType<_Tp, T, FindGenericClosure<_Iter, _Tp>>>::__find_if(
        __first,
        __last,
        &mut FindGenericClosure::<_Iter, _Tp> { __value, _of: PhantomData },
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
    __find_if_string(
        __first,
        __last,
        &mut FindGenericClosure::<*const string, _Tp> { __value, _of: PhantomData },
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
    __find_if_ptr_ptr(
        __first,
        __last,
        &mut FindGenericClosure::<*mut *mut T, *mut U> { __value, _of: PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_2<_Tp: Copy, T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __value: *const _Tp,
    __proj: __identity,
) -> *mut T
where
    FindGenericClosure<*mut T, _Tp>: CallWithArgsAndArgs<*mut T, bool, *mut T, (), 0, 0, 0>,
{
    __find_if_ptr_find_generic_closure_2(
        __first,
        __last,
        &mut FindGenericClosure::<*mut T, _Tp> { __value, _of: PhantomData },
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
    __find_if_ptr_find_generic_closure_3(
        __first,
        __last,
        &mut FindGenericClosure::<*mut _Tp, _Tp> { __value, _of: PhantomData },
        __proj,
    )
}

pub trait FindIfType<T, U, _Pred>: Sized {
    unsafe fn __find_if(__first: Self, __last: Self, __pred: *mut _Pred, __proj: U) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindGenericClosure<_Iter, _Tp> {
    pub __value: *const _Tp,
    pub _of: PhantomData<_Iter>,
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
        eq_fn(__val, *(*this).__value)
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
        PersistentBase::eq_local(__val as *const PersistentBase<T>, (*this).__value)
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
rt::forward!(FindGenericClosure<*const *const i8, string> as CallWithArgsAndArgs<*const i8, bool, *const *const i8, (), 0, 0, 0>: call(this: *const Self, __val: *const i8) -> bool = Self::call);
#[cfg(feature = "torque_base")]
rt::forward!(FindGenericClosure<*const *const i8, string_view> as CallWithArgsAndArgs<*const i8, bool, *const *const i8, (), 0, 0, 0>: call(this: *const Self, __val: *const i8) -> bool = Self::call_str);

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
rt::forward!(FindGenericClosure<*const string, [i8; 21]> as CallWithArgsAndArgs<*const string, bool, *const string, (), 0, 0, 0>: call(this: *const Self, __val: *const string) -> bool = Self::call);
#[cfg(feature = "testing")]
rt::forward!(FindGenericClosure<*const string, string> as CallWithArgsAndArgs<*const string, bool, *const string, (), 0, 0, 0>: call(this: *const Self, __val: *const string) -> bool = Self::call);
#[cfg(feature = "redline")]
rt::forward!(FindGenericClosure<*const string_view, string> as CallWithArgsAndArgs<string_view, bool, *const string_view, (), 0, 0, 0>: call(this: *const Self, __val: string_view) -> bool = Self::call);

impl<_Iter: Copy> CallWithArgsAndArgs<string_view, bool, _Iter, (), 0, 0, 0>
    for FindGenericClosure<_Iter, string_view>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: string_view) -> bool {
        FindGenericClosure::<_Iter, string_view>::call(this, __val)
    }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<*const u8, i8> as CallWithArgsAndArgs<u8, bool, *const u8, (), 0, 0, 0>: call(this: *const Self, __val: u8) -> bool = Self::call);

impl<_Iter: Copy> CallWithArgsAndArgs<usize, bool, _Iter, (), 0, 0, 0> for FindGenericClosure<_Iter, usize> {
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: usize) -> bool { FindGenericClosure::<_Iter, usize>::call(this, __val) }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<*const u16, i8> as CallWithArgsAndArgs<u16, bool, *const u16, (), 0, 0, 0>: call(this: *const Self, __val: u16) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy, _Iter: Copy> CallWithArgsAndArgs<MapRef, bool, T, (), 0, 0, 0> for FindGenericClosure<_Iter, MapRef> {
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: MapRef) -> bool { FindGenericClosure::<_Iter, MapRef>::call(this, __val) }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<*const OpIndex, OpIndex> as CallWithArgsAndArgs<OpIndex, bool, *const OpIndex, (), 0, 0, 0>: call(this: *const Self, __val: OpIndex) -> bool = Self::call);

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
rt::forward!(FindGenericClosure<*mut PairString16, PairString16> as CallWithArgsAndArgs<*mut PairString16, bool, *mut PairString16, (), 0, 0, 0>: call(this: *const Self, __val: *mut PairString16) -> bool = Self::call);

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
rt::forward!(FindGenericClosure<*mut shared_ptr<BackingStore>, shared_ptr<BackingStore>> as CallWithArgsAndArgs<shared_ptr<BackingStore>, bool, *mut shared_ptr<BackingStore>, (), 0, 0, 0>: call(this: *const Self, __val: shared_ptr<BackingStore>) -> bool = Self::call);

impl<const N: usize> CallWithArgsAndArgs<*mut string, bool, *mut string, (), 0, 0, 0>
    for FindGenericClosure<*mut string, [i8; N]>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __val: *mut string) -> bool {
        FindGenericClosure::<*mut string, [i8; N]>::call(this, __val)
    }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<*mut string, string> as CallWithArgsAndArgs<*mut string, bool, *mut string, (), 0, 0, 0>: call(this: *const Self, __val: *mut string) -> bool = Self::call);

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
rt::forward!(FindGenericClosure<*mut Option<unsafe fn(*mut Isolate)>, Option<unsafe fn(*mut Isolate)>> as CallWithArgsAndArgs<Option<unsafe fn(*mut Isolate)>, bool, *mut Option<unsafe fn(*mut Isolate)>, (), 0, 0, 0>: call(this: *const Self, __val: Option<unsafe fn(*mut Isolate)>) -> bool = Self::call);

#[inline]
pub unsafe fn __find<_Iter: Copy, _Tp: Copy, T: Copy>(
    __first: _Iter,
    __last: _Iter,
    __value: *const _Tp,
    __proj: T,
) -> _Iter
where
    _Iter: FindIfType<_Tp, T, FindGenericClosure<_Iter, _Tp>>,
{
    __find_generic::<_Iter, _, _>(__first, __last, __value, __proj)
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
    __find_generic_string(__first, __last, __value, __proj)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __find_base_page<T: Copy>(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __value: *const *mut T,
    __proj: __identity,
) -> *mut *mut BasePage {
    __find_generic_ptr(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_ptr_2<_Tp: Copy, T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __value: *const _Tp,
    __proj: __identity,
) -> *mut T
where
    FindGenericClosure<*mut T, _Tp>: CallWithArgsAndArgs<*mut T, bool, *mut T, (), 0, 0, 0>,
{
    __find_generic_2(__first, __last, __value, __proj)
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
    __find_generic_3(__first, __last, __value, __proj)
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
pub unsafe fn __find_ptr_4<_Tp: Copy, T: Copy>(__first: T, __last: T, __value: _Tp, p4: __identity) -> T
where
    T: FindVectorized<_Tp>,
{
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    <T as FindVectorized<_Tp>>::__find_vectorized(__first, __last, __value)
}

#[inline]
pub unsafe fn __find_ptr_3<_Up: Copy, T: Copy>(__first: T, __last: T, __value: *const _Up, p4: __identity) -> T
where
    T: FindIfType<_Up, __identity, FindGenericClosure<T, _Up>>,
{
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic::<T, _, _>(__first, __last, __value, proj)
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
    let ret_ = __constexpr_memchr_const(__first, __value, rt::ptr_diff(__last, __first) as usize);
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
    __find_generic_ptr(__first, __last, __value, proj)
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
    Self: FindIfType<_Up, __identity, FindGenericClosure<Self, _Up>>,
{
    #[inline(always)]
    unsafe fn __find(__first: Self, __last: Self, __value: *const _Up, p4: __identity) -> Self {
        __find_ptr_3::<_Up, T_2>(__first, __last, __value, p4)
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
            return __bit_iterator::new(__first.__seg, __countr_zero(b) as u32);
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
            return __bit_iterator::new(__first.__seg, __countr_zero(b) as u32);
        }
        __first.__seg = __first.__seg.add(1);
        __n = __n.wrapping_sub(bits_per_word as usize);
    }
    // do last partial word
    if __n > 0 {
        let m = __trailing_mask((bits_per_word as usize).wrapping_sub(__n) as u32);
        let b = <usize as InvertIf<N>>::__invert_if(*__first.__seg) & m;
        if b != 0 {
            return __bit_iterator::new(__first.__seg, __countr_zero(b) as u32);
        }
    }
    __bit_iterator::new(__first.__seg, __n as u32)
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
        return __find_bool::<_, false>(__first, sub(__last, __first) as usize);
    }
    __find_bool::<_, true>(__first, sub(__last, __first) as usize)
}

pub trait Find<T, _Tp, _Up>: Sized {
    unsafe fn __find(__first: Self, __last: Self, __value: T, p4: __identity) -> Self;
}

/// public API
#[inline]
pub unsafe fn find_ptr<_InputIterator: Copy, _Tp: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __value: T,
) -> _InputIterator
where
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, _InputIterator>,
    _InputIterator: Find<T, _Tp, _Tp>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_InputIterator, _, __unwrap_iter_impl<_InputIterator>>(
        __first,
        <_InputIterator as Find<T, _Tp, _Tp>>::__find(__unwrap_iter(__first), __unwrap_iter(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find<_Tp: Copy, T: Copy>(__first: *const T, __last: *const T, __value: *const _Tp) -> *const T
where
    FindGenericClosure<*const T, _Tp>: CallWithArgsAndArgs<T, bool, *const T, (), 0, 0, 0>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, *const T, __unwrap_iter_impl<*const T>>(
        __first,
        __find::<*const T, _, _>(__unwrap_iter(__first), __unwrap_iter(__last), __value, proj),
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
    __rewrap_iter::<_, __bit_iterator<T, true>, UnwrapIterImplFalse<__bit_iterator<T, true>>>(
        __first,
        __find_bit_iterator::<T>(
            __unwrap_iter_2::<_, UnwrapIterImplFalse<__bit_iterator<T, true>>, _>(__first),
            __unwrap_iter_2::<_, UnwrapIterImplFalse<__bit_iterator<T, true>>, _>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_wrap_iter<_Tp: Copy, T: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __value: *const _Tp,
) -> __wrap_iter<T>
where
    __unwrap_iter_impl<__wrap_iter<T>>: Rewrap<__wrap_iter<T>, T>,
    T: FindIfType<_Tp, __identity, FindGenericClosure<T, _Tp>>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, T, __unwrap_iter_impl<__wrap_iter<T>>>(
        __first,
        __find_ptr_3::<_, T>(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<T>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<T>>, _>(__last),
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
    __rewrap_iter::<_, *const _Tp, __unwrap_iter_impl<__wrap_iter<*const _Tp>>>(
        __first,
        __find_ptr_const(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const _Tp>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const _Tp>>, _>(__last),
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
    __rewrap_iter::<_, *const string, __unwrap_iter_impl<__wrap_iter<*const string>>>(
        __first,
        __find_string(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const string>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const string>>, _>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_wrap_iter_3<_Tp: Copy, T: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __value: *const _Tp,
) -> __wrap_iter<T>
where
    __unwrap_iter_impl<__wrap_iter<T>>: Rewrap<__wrap_iter<T>, T>,
    T: FindIfType<_Tp, __identity, FindGenericClosure<T, _Tp>>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, T, __unwrap_iter_impl<__wrap_iter<T>>>(
        __first,
        __find::<T, _, _>(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<T>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<T>>, _>(__last),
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
    __rewrap_iter::<_, T, __unwrap_iter_impl<__wrap_iter<T>>>(
        __first,
        __find_ptr_4::<_, T>(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<T>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<T>>, _>(__last),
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
    __rewrap_iter::<_, *const _Tp, __unwrap_iter_impl<__wrap_iter<*const _Tp>>>(
        __first,
        __find_ptr_const_2(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const _Tp>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*const _Tp>>, _>(__last),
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
    __rewrap_iter::<_, *mut *mut BasePage, __unwrap_iter_impl<__wrap_iter<*mut *mut BasePage>>>(
        __first,
        __find_base_page(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut *mut BasePage>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut *mut BasePage>>, _>(__last),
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
    __rewrap_iter::<_, *mut _Tp, __unwrap_iter_impl<__wrap_iter<*mut _Tp>>>(
        __first,
        __find_ptr_5(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut _Tp>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut _Tp>>, _>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_wrap_iter_2<_Tp: Copy, T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __value: *const _Tp,
) -> __wrap_iter<*mut T>
where
    FindGenericClosure<*mut T, _Tp>: CallWithArgsAndArgs<*mut T, bool, *mut T, (), 0, 0, 0>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, *mut T, __unwrap_iter_impl<__wrap_iter<*mut T>>>(
        __first,
        __find_ptr_2::<_, T>(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut T>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut T>>, _>(__last),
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
    __rewrap_iter::<_, *mut *mut rt::c_void, __unwrap_iter_impl<__wrap_iter<*mut *mut rt::c_void>>>(
        __first,
        __find_ptr_void(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut *mut rt::c_void>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut *mut rt::c_void>>, _>(__last),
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
    let last1: *const T = IterOpsClassicAlgPolicy::next(__first1, __sent1);
    let last2: *const T = IterOpsClassicAlgPolicy::next(__first2, __sent2);
    // Take advantage of knowing source and pattern lengths.  Stop short when source is smaller than pattern
    let len2: isize = rt::ptr_diff(last2, __first2);
    if len2 == 0 {
        return make_pair(last1, last1);
    }
    let len1: isize = rt::ptr_diff(last1, __first1);
    if len1 < len2 {
        return make_pair(last1, last1);
    }
    let s = __first1.offset(len2.wrapping_sub(1)); // End of pattern match can't go before here
    let mut l1 = last1;
    let mut l2 = last2;
    l2 = l2.sub(1);
    loop {
        loop {
            if s == l1 {
                return make_pair(last1, last1);
            }
            l1 = l1.sub(1);
            let p = __invoke::<*const T, _, _, _>(*__proj1, l1);
            let p_2 = __invoke::<*const T, _, _, _>(*__proj2, l2);
            if __invoke_with_3_args_3::<_, _, bool>(__pred, *p, *p_2) {
                break;
            }
        }
        let mut last_match = l1;
        let mut m1 = l1;
        let mut m2 = l2;
        loop {
            if m2 == __first2 {
                last_match = last_match.add(1);
                return make_pair(m1, last_match);
            }
            // no need to check range on __m1 because __s guarantees we have enough source
            m2 = m2.sub(1);
            m1 = m1.sub(1);
            let a = m1;
            let p = __invoke::<*const T, _, _, _>(*__proj1, a);
            let p_2 = __invoke::<*const T, _, _, _>(*__proj2, m2);
            if !__invoke_with_3_args_3::<_, _, bool>(__pred, *p, *p_2) {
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
    let last1 = IterOpsClassicAlgPolicy::next(__first1, __sent1);
    let last2 = IterOpsClassicAlgPolicy::next(__first2, __sent2);
    // Take advantage of knowing source and pattern lengths.  Stop short when source is smaller than pattern
    let len2: isize = rt::ptr_diff(last2, __first2);
    if len2 == 0 {
        return make_pair(last1, last1);
    }
    let len1: isize = rt::ptr_diff(last1, __first1);
    if len1 < len2 {
        return make_pair(last1, last1);
    }
    let s = __first1.offset(len2.wrapping_sub(1)); // End of pattern match can't go before here
    let mut l1 = last1;
    let mut l2 = last2;
    l2 = l2.sub(1);
    loop {
        loop {
            if s == l1 {
                return make_pair(last1, last1);
            }
            l1 = l1.sub(1);
            let p = __invoke::<*const T, _, _, _>(*__proj1, l1);
            let p_2 = __invoke::<*const T, _, _, _>(*__proj2, l2);
            if __invoke_with_3_args_3::<_, _, bool>(__pred, *p, *p_2) {
                break;
            }
        }
        let mut last_match = l1;
        let mut m1 = l1;
        let mut m2 = l2;
        loop {
            if m2 == __first2 {
                last_match = last_match.add(1);
                return make_pair(m1, last_match);
            }
            // no need to check range on __m1 because __s guarantees we have enough source
            m2 = m2.sub(1);
            m1 = m1.sub(1);
            let a = m1;
            let p = __invoke::<*const T, _, _, _>(*__proj1, a);
            let p_2 = __invoke::<*const T, _, _, _>(*__proj2, m2);
            if !__invoke_with_3_args_3::<_, _, bool>(__pred, *p, *p_2) {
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
    __find_end_impl(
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
    __find_end_impl_2(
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
    __pred: impl Fn(U) -> bool + Copy,
    __proj: __identity,
) -> *const T
where
    T: Invoke<U, *const T>,
{
    __assume_valid_range(&raw mut __first, &raw mut __last);
    while __first != __last {
        if <T as Invoke<U, *const T>>::__invoke(__pred, *__invoke::<*const T, _, _, _>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_find_generic_closure<T: Copy, U: Copy>(
    mut __first: *const T,
    mut __last: *const T,
    __pred: *mut FindGenericClosure<*const T, U>,
    __proj: __identity,
) -> *const T
where
    FindGenericClosure<*const T, U>: CallWithArgsAndArgs<T, bool, *const T, (), 0, 0, 0>,
{
    __assume_valid_range(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_with_2_args_2::<_, T, bool, *const T, (), 0, 0, 0>(
            __pred,
            *__invoke::<*const T, _, _, _>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if<T: Copy>(
    mut __first: *const T,
    mut __last: *const T,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: *mut __identity,
) -> *const T
where
    T: Invoke<T, *const T>,
{
    __assume_valid_range(&raw mut __first, &raw mut __last);
    while __first != __last {
        if <T as Invoke<T, *const T>>::__invoke(__pred, *__invoke::<*const T, _, _, _>(*__proj, __first)) {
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
    __assume_valid_range(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_with_2_args_2::<FindGenericClosure<*const string, T>, *const string, bool, *const string, (), 0, 0, 0>(
            __pred,
            __invoke::<*const string, _, _, _>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ptr_find_generic_closure<T: Copy, U: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __pred: *mut FindGenericClosure<*mut T, U>,
    __proj: __identity,
) -> *mut T
where
    FindGenericClosure<*mut T, U>: CallWithArgsAndArgs<T, bool, *mut T, (), 0, 0, 0>,
{
    __assume_valid_range(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_with_2_args_2::<_, T, bool, *mut T, (), 0, 0, 0>(
            __pred,
            *__invoke::<*mut T, _, _, _>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ptr_ptr<T: Copy, U: Copy>(
    mut __first: *mut *mut T,
    mut __last: *mut *mut T,
    __pred: *mut FindGenericClosure<*mut *mut T, *mut U>,
    __proj: __identity,
) -> *mut *mut T {
    __assume_valid_range(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_find_generic_closure_ptr(__pred, *__invoke::<*mut *mut T, _, _, _>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ptr<T: Copy, U: Copy, V: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __pred: impl Fn(U) -> bool + Copy,
    __proj: V,
) -> *mut T
where
    T: Invoke<U, *mut T>,
    V: CallWithI8<*mut T, *mut T, *mut T>,
{
    __assume_valid_range(&raw mut __first, &raw mut __last);
    while __first != __last {
        if <T as Invoke<U, *mut T>>::__invoke(__pred, *__invoke::<*mut T, _, _, *mut T>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ptr_3<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: *mut __identity,
) -> *mut T
where
    T: Invoke<T, *mut T>,
{
    __assume_valid_range(&raw mut __first, &raw mut __last);
    while __first != __last {
        if <T as Invoke<T, *mut T>>::__invoke(__pred, *__invoke::<*mut T, _, _, _>(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_deque_iterator<T: Copy, const N: isize>(
    mut __first: __deque_iterator<T, *mut T, *mut *mut T>,
    __last: __deque_iterator<T, *mut T, *mut *mut T>,
    __pred: impl Fn(*const T) -> bool + Copy,
    __proj: __identity,
) -> __deque_iterator<T, *mut T, *mut *mut T>
where
    *mut T: InvokeCachedScript<T>,
{
    while !deque::eq(__first, __last) {
        if <*mut T as InvokeCachedScript<T>>::__invoke(__pred, __invoke::<*mut T, _, _, _>(__proj, __first.deref())) {
            break;
        }
        __deque_iterator::<T, *mut T, *mut *mut T>::inc::<N>(&raw mut __first);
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
    while !deque::eq(__first, __last) {
        if __invoke_turbofan_compilation_job(
            __pred,
            *__invoke::<*mut *mut TurbofanCompilationJob, _, _, _>(__proj, __first.deref()),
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
    while !eq_hash_const_iterator(__first, __last) {
        if __invoke_with_2_args_2::<_, pair<usize, u32>, bool, pair<usize, u32>, (), 0, 0, 0>(
            __pred,
            *__invoke::<*const pair<usize, u32>, _, _, _>(*__proj, __first.deref()),
        ) {
            break;
        }
        __hash_map_const_iterator::inc(&raw mut __first);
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
    while ne_tree_const_iterator(__first, __last) {
        if __invoke_elements_kind(
            __pred,
            *__invoke::<*const ElementsKind, _, _, _>(
                __proj,
                __tree_const_iterator::deref::<ElementsKind>(&raw const __first),
            ),
        ) {
            break;
        }
        __tree_const_iterator::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_wrap_iter_2<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    __pred: impl Fn(U) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*mut T>
where
    T: Invoke<U, *mut T>,
{
    __assume_valid_range_wrap_iter_ref(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter(__first, __last) {
        if <T as Invoke<U, *mut T>>::__invoke(__pred, *__invoke::<*mut T, _, _, _>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut T>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_wrap_iter<T: Copy, U: Copy>(
    mut __first: __wrap_iter<T>,
    mut __last: __wrap_iter<T>,
    __pred: impl Fn(U) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<T>
where
    __wrap_iter<T>: EqString<T> + Inc,
    T: InvokeString<U>,
{
    __assume_valid_range_wrap_iter_ref(&raw mut __first, &raw mut __last);
    while !<__wrap_iter<T> as EqString<T>>::eq(__first, __last) {
        if <T as InvokeString<U>>::__invoke(__pred, __invoke::<T, _, _, _>(__proj, __first.deref())) {
            break;
        }
        <__wrap_iter<T> as Inc>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter<T: Copy>(
    mut __first: __wrap_iter<*const T>,
    mut __last: __wrap_iter<*const T>,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*const T>
where
    T: Invoke<T, *const T>,
{
    __assume_valid_range_wrap_iter_ref(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter_wrap_iter(__first, __last) {
        if <T as Invoke<T, *const T>>::__invoke(__pred, *__invoke::<*const T, _, _, _>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*const T>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_ptr_ref<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    __pred: *mut U,
    __proj: __identity,
) -> __wrap_iter<*mut T>
where
    U: CallWithSeed<T, bool, 0, 0>,
{
    __assume_valid_range_wrap_iter_ref(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter(__first, __last) {
        if __invoke_ref_7::<_, T, bool, 0, 0>(__pred, *__invoke::<*mut T, _, *mut T, _>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut T>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_wrap_iter_3<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    __pred: impl Fn(U) -> bool + Copy,
    __proj: *mut __identity,
) -> __wrap_iter<*mut T>
where
    *mut T: InvokeString<U>,
{
    __assume_valid_range_wrap_iter_ref(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter(__first, __last) {
        if <*mut T as InvokeString<U>>::__invoke(__pred, __invoke::<*mut T, _, _, _>(*__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut T>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_ptr_identity<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut *mut T>,
    mut __last: __wrap_iter<*mut *mut T>,
    __pred: impl Fn(U) -> bool + Copy,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *mut T>
where
    *mut T: InvokeBasePage<U, *mut *mut T>,
{
    __assume_valid_range_wrap_iter_ref(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter(__first, __last) {
        if <*mut T as InvokeBasePage<U, *mut *mut T>>::__invoke(
            __pred,
            *__invoke::<*mut *mut T, _, _, _>(*__proj, __first.deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut *mut T>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_wrap_iter_ref<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    __pred: *mut U,
    __proj: __identity,
) -> __wrap_iter<*mut T>
where
    U: CallWithPrefix<T>,
{
    __assume_valid_range_wrap_iter_ref(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter(__first, __last) {
        if __invoke_with_2_args_6::<_, T>(__pred, __invoke::<*mut T, _, _, _>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut T>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ptr_find_generic_closure_2<T: Copy, U: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __pred: *mut FindGenericClosure<*mut T, U>,
    __proj: __identity,
) -> *mut T
where
    FindGenericClosure<*mut T, U>: CallWithArgsAndArgs<*mut T, bool, *mut T, (), 0, 0, 0>,
{
    __assume_valid_range(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_with_2_args_2::<_, *mut T, bool, *mut T, (), 0, 0, 0>(
            __pred,
            __invoke::<*mut T, _, _, _>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_reverse_iterator<T: Copy, U: Copy>(
    mut __first: reverse_iterator<__wrap_iter<*mut T>>,
    __last: reverse_iterator<__wrap_iter<*mut T>>,
    __pred: impl Fn(U) -> bool + Copy,
    __proj: __identity,
) -> reverse_iterator<__wrap_iter<*mut T>>
where
    T: Invoke<U, *mut T>,
{
    while ne_wrap_iter(__first, __last) {
        if <T as Invoke<U, *mut T>>::__invoke(
            __pred,
            *__invoke::<*mut T, _, _, _>(__proj, __first.deref_2::<*mut T, 0>()),
        ) {
            break;
        }
        reverse_iterator::inc(&raw mut __first);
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
        if __invoke_closure_2(__pred, *__invoke::<MapRef, _, _, _>(*__proj, &raw mut t)) {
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
        if __invoke_ref_7::<_, MapRef, bool, 0, 0>(__pred, *__invoke::<MapRef, _, _, _>(*__proj, &raw mut t)) {
            break;
        }
        ZoneCompactSetConstIterator::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ptr_find_generic_closure_3<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __pred: *mut FindGenericClosure<*mut T, T>,
    __proj: __identity,
) -> *mut T
where
    T: Eq,
{
    __assume_valid_range(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_find_generic_closure_ref(__pred, __invoke::<*mut T, _, _, _>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ptr_2<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __pred: impl Fn(*const T) -> bool + Copy,
    __proj: __identity,
) -> *mut T
where
    *mut T: InvokeEffectHandler<T>,
{
    __assume_valid_range(&raw mut __first, &raw mut __last);
    while __first != __last {
        if <*mut T as InvokeEffectHandler<T>>::__invoke(__pred, __invoke::<*mut T, _, _, _>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

pub trait Inc: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

pub trait InvokeString<T>: Sized {
    unsafe fn __invoke(__args: impl Fn(T) -> bool + Copy, __args_2: Self) -> bool;
}

pub trait InvokeEffectHandler<T>: Sized {
    unsafe fn __invoke(__args: impl Fn(*const T) -> bool + Copy, __args_2: Self) -> bool;
}

pub trait InvokeBasePage<T, _Args1>: Sized {
    unsafe fn __invoke(__args: impl Fn(T) -> bool + Copy, __args_2: Self) -> bool;
}

pub trait InvokeCachedScript<T>: Sized {
    unsafe fn __invoke(__args: impl Fn(*const T) -> bool + Copy, __args_2: Self) -> bool;
}

impl<U: Copy, T: Copy, T_2: Copy> FindIf<U, __identity, T, 0> for *const T_2
where
    T_2: Invoke<U, Self>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: impl Fn(U) -> bool + Copy, __proj: __identity) -> Self {
        __find_if_2::<T_2, U>(__first, __last, __pred, __proj)
    }
}

impl<U: Copy, T: Copy> FindIfType<U, __identity, FindGenericClosure<*const T, U>> for *const T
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
        __find_if_find_generic_closure::<T, U>(__first, __last, __pred, __proj)
    }
}

impl<T: Copy, U: Copy> FindIf<T, *mut __identity, U, 0> for *const T
where
    T: Invoke<T, Self>,
{
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: impl Fn(T) -> bool + Copy,
        __proj: *mut __identity,
    ) -> Self {
        __find_if::<T>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const MapRef as FindIfType<MapRef, *mut __identity, FindGenericClosure<*const MapRef, MapRef>>: __find_if(__first: Self, __last: Self, __pred: *mut FindGenericClosure<*const MapRef, MapRef>, __proj: *mut __identity) -> Self = __find_if_map_ref);

impl<U: Copy, T: Copy> FindIfType<U, __identity, FindGenericClosure<*mut T, U>> for *mut T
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
        __find_if_ptr_find_generic_closure::<T, U>(__first, __last, __pred, __proj)
    }
}

impl<T: Copy, U: Copy> FindIf<T, *mut __identity, U, 0> for *mut T
where
    T: Invoke<T, Self>,
{
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: impl Fn(T) -> bool + Copy,
        __proj: *mut __identity,
    ) -> Self {
        __find_if_ptr_3::<T>(__first, __last, __pred, __proj)
    }
}

impl<T: Copy, U: Copy, const N: isize> FindIf<*const T, __identity, U, N> for __deque_iterator<T, *mut T, *mut *mut T>
where
    *mut T: InvokeCachedScript<T>,
{
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: impl Fn(*const T) -> bool + Copy,
        __proj: __identity,
    ) -> Self {
        __find_if_deque_iterator::<T, N>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
impl FindIf<*mut TurbofanCompilationJob, __identity, __identity, 0>
    for __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    >
{
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: impl Fn(*mut TurbofanCompilationJob) -> bool + Copy,
        __proj: __identity,
    ) -> Self {
        __find_if_turbofan_compilation_job(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob> as FindIf<*mut TurbofanCompilationJob, *mut __identity, __identity, 0>: __find_if(__first: Self, __last: Self, __pred: impl Fn(*mut TurbofanCompilationJob) -> bool + Copy, __proj: *mut __identity) -> Self = algorithm::__find_if_turbofan_compilation_job);
#[cfg(feature = "v8")]
rt::forward!(__hash_const_iterator<*mut __hash_node<*mut isolate::Isolate, *mut isolate::Isolate>> as FindIfIsolate<*mut isolate::Isolate>: __find_if(__first: Self, __last: Self, __pred: impl Fn(*mut isolate::Isolate) -> bool + Copy, __proj: __identity) -> Self = __find_if_isolate);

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

#[cfg(feature = "unittests")]
rt::forward!(MapConstIteratorI32MachineRepresentation as FindIfIsolate<pair<MachineRepresentation, i32>>: __find_if(__first: Self, __last: Self, __pred: impl Fn(pair<MachineRepresentation, i32>) -> bool + Copy, __proj: __identity) -> Self = __find_if_machine_representation);

impl<U: Copy, T: Copy, T_2: Copy> FindIf<U, __identity, T, 0> for __wrap_iter<*mut T_2>
where
    T_2: Invoke<U, *mut T_2>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: impl Fn(U) -> bool + Copy, __proj: __identity) -> Self {
        __find_if_wrap_iter_wrap_iter_2::<T_2, U>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<*const i8> as FindIfUsize<ExpressionKeyClosure, __identity, *mut ExpressionKeyClosure, *mut __identity>: __find_if(__first: Self, __last: Self, __pred: *mut ExpressionKeyClosure, __proj: __identity) -> Self = __find_if_expression_key_closure);
#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<*const i8> as FindIfUsize<ContainsUpperCaseClosure, __identity, *mut ContainsUpperCaseClosure, *mut __identity>: __find_if(__first: Self, __last: Self, __pred: *mut ContainsUpperCaseClosure, __proj: __identity) -> Self = __find_if_contains_upper_case_closure);

impl<T: Copy> FindIf<T, __identity, *mut __identity, 0> for __wrap_iter<*const T>
where
    T: Invoke<T, *const T>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: __identity) -> Self {
        __find_if_wrap_iter::<T>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const ContextWorklistPair> as FindIf<ContextWorklistPair, *mut __identity, *mut __identity, 0>: __find_if(__first: Self, __last: Self, __pred: impl Fn(ContextWorklistPair) -> bool + Copy, __proj: *mut __identity) -> Self = __find_if_context_worklist_pair);

impl<U: Copy, T: Copy, T_2: Copy> FindIfUsize<U, __identity, *mut U, T> for __wrap_iter<*mut T_2>
where
    U: CallWithSeed<T_2, bool, 0, 0>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: *mut U, __proj: __identity) -> Self {
        __find_if_wrap_iter_ptr_ref::<T_2, U>(__first, __last, __pred, __proj)
    }
}

impl<U: Copy, T: Copy, T_2: Copy> FindIf<U, *mut __identity, T, 0> for __wrap_iter<*mut T_2>
where
    *mut T_2: InvokeString<U>,
{
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: impl Fn(U) -> bool + Copy,
        __proj: *mut __identity,
    ) -> Self {
        __find_if_wrap_iter_wrap_iter_3::<T_2, U>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<*mut string> as FindIfUsize<ReportAllUnusedMacrosClosure, *mut __identity, *mut ReportAllUnusedMacrosClosure, *mut __identity>: __find_if(__first: Self, __last: Self, __pred: *mut ReportAllUnusedMacrosClosure, __proj: *mut __identity) -> Self = __find_if_report_all_unused_macros_closure);

impl<U: Copy, T: Copy> FindIf<U, __identity, __identity, 0> for reverse_iterator<__wrap_iter<*mut T>>
where
    T: Invoke<U, *mut T>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: impl Fn(U) -> bool + Copy, __proj: __identity) -> Self {
        __find_if_reverse_iterator::<T, U>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<__wrap_iter<*mut PreFinalizer>> as FindIf<PreFinalizer, *mut __identity, __identity, 0>: __find_if(__first: Self, __last: Self, __pred: impl Fn(PreFinalizer) -> bool + Copy, __proj: *mut __identity) -> Self = __find_if_pre_finalizer);

#[cfg(feature = "v8")]
impl FindIfConstIterator<MapRef, *mut __identity> for ZoneCompactSetConstIterator {
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: impl Fn(MapRef) -> bool + Copy,
        __proj: *mut __identity,
    ) -> Self {
        __find_if_const_iterator_identity(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(ZoneCompactSetConstIterator as FindIfType<MapRef, *mut __identity, FindGenericClosure<ZoneCompactSetConstIterator, MapRef>>: __find_if(__first: Self, __last: Self, __pred: *mut FindGenericClosure<ZoneCompactSetConstIterator, MapRef>, __proj: *mut __identity) -> Self = __find_if_const_iterator_find_generic_closure);
#[cfg(feature = "v8")]
rt::forward!(UsesConstIterator as FindIfConstIterator<*mut Node, __identity>: __find_if(__first: Self, __last: Self, __pred: impl Fn(*mut Node) -> bool + Copy, __proj: __identity) -> Self = algorithm::__find_if_const_iterator_identity);

impl<T: Copy, U: Copy> FindIf<*const T, __identity, U, 0> for *mut T
where
    Self: InvokeEffectHandler<T>,
{
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: impl Fn(*const T) -> bool + Copy,
        __proj: __identity,
    ) -> Self {
        __find_if_ptr_2::<T>(__first, __last, __pred, __proj)
    }
}

#[inline]
pub unsafe fn find_if_3<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> _InputIterator
where
    _InputIterator: FindIf<T, *mut __identity, __identity, 0>,
{
    <_InputIterator as FindIf<T, *mut __identity, __identity, 0>>::__find_if(
        __first,
        __last,
        __pred,
        &mut rt::zeroed!(__identity),
    )
}

#[inline]
pub unsafe fn find_if<_InputIterator: Copy, T: Copy, const N: isize>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> _InputIterator
where
    _InputIterator: FindIf<T, __identity, __identity, N>,
{
    <_InputIterator as FindIf<T, __identity, __identity, N>>::__find_if(
        __first,
        __last,
        __pred,
        rt::zeroed!(__identity),
    )
}

#[inline]
pub unsafe fn find_if_ptr<T: Copy, U: Copy>(
    __first: *mut T,
    __last: *mut T,
    __pred: impl Fn(U) -> bool + Copy,
) -> *mut T
where
    T: Invoke<U, *mut T>,
{
    __find_if_ptr::<_, _, __identity>(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_wrap_iter<T: Copy, U: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __pred: impl Fn(U) -> bool + Copy,
) -> __wrap_iter<T>
where
    __wrap_iter<T>: EqString<T> + Inc,
    T: InvokeString<U>,
{
    __find_if_wrap_iter_wrap_iter(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_ptr_2<T: Copy, U: Copy>(
    __first: __wrap_iter<*mut *mut T>,
    __last: __wrap_iter<*mut *mut T>,
    __pred: impl Fn(U) -> bool + Copy,
) -> __wrap_iter<*mut *mut T>
where
    *mut T: InvokeBasePage<U, *mut *mut T>,
{
    __find_if_wrap_iter_ptr_identity(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_2<_Predicate: Copy, T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __pred: *mut _Predicate,
) -> __wrap_iter<*mut T>
where
    _Predicate: CallWithPrefix<T>,
{
    __find_if_wrap_iter_wrap_iter_ref(__first, __last, __pred, rt::zeroed!(__identity))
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
    while !eq_wrap_iter_wrap_iter(__first, __last) {
        __invoke_with_2_args_3::<_, T, ()>(__func, *__invoke::<*const T, _, _, _>(*__proj, __first.deref()));
        __wrap_iter::<*const T>::inc(&raw mut __first);
    }
    __first
}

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
    while !eq_wrap_iter(__first, __last) {
        __invoke_with_2_args::<_, *mut T, T, 0, (), 0, 0, 0>(
            __func,
            __invoke::<*mut T, _, _, _>(*__proj, __first.deref()),
        );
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
    while !eq_wrap_iter(__first, __last) {
        __invoke_with_2_args_3::<_, *mut T, ()>(__func, __invoke::<*mut T, _, _, _>(*__proj, __first.deref()));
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
    while !eq_wrap_iter_wrap_iter(__first, __last) {
        __invoke_fn_ref::<T>(*__func, *__invoke::<*const *mut T, _, _, _>(*__proj, __first.deref()));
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
        __invoke_with_2_args_3::<_, *mut Instruction, ()>(
            __func,
            *__invoke::<*mut *mut Instruction, _, _, _>(*__proj, __first),
        );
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
pub unsafe fn for_each_ptr___wrap_iter<_Func: Copy, T: Copy>(
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
    mut __f: _Func,
) -> _Func
where
    _Func: CallWithArgs<T, ()>,
{
    let mut proj = rt::room!(__identity);
    __for_each_ptr___wrap_iter_2(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each_ptr___wrap_iter_2<_Func: Copy, T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    mut __f: _Func,
) -> _Func
where
    _Func: CallWithAlt<*mut T, T, 0, (), 0, 0>,
{
    let mut proj = rt::room!(__identity);
    __for_each_ptr___wrap_iter_3(__first, __last, &raw mut __f, &raw mut proj);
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

#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability> as ForEachSegment<PairDefaultForegroundTaskRunnerNestability>: __for_each_segment(__first: Self, __last: Self, __func: impl Fn(*mut PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability) + Copy) = __for_each_segment_default_foreground_task_runner_nestability);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob> as ForEachSegment<*mut TurbofanCompilationJob>: __for_each_segment(__first: Self, __last: Self, __func: impl Fn(*mut *mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob) + Copy) = __for_each_segment_turbofan_compilation_job);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability> as ForEachSegmentBackward<PairDefaultForegroundTaskRunnerNestability>: __for_each_segment_backward(__first: Self, __last: Self, __func: impl Fn(*mut PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability) + Copy) = __for_each_segment_backward_default_foreground_task_runner_nestability);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob> as ForEachSegmentBackward<*mut TurbofanCompilationJob>: __for_each_segment_backward(__first: Self, __last: Self, __func: impl Fn(*mut *mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob) + Copy) = __for_each_segment_backward_turbofan_compilation_job);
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
    *const variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>,
    *mut variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultElementOfImplCorpusType = __in_out_result<
    *const variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    *mut variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultElementOfImplCorpusType_2 = __in_out_result<
    *const variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    *mut variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultFlag =
    __in_out_result<*const variant_2<__traits<Flag, Flag>, UnionFlag>, *mut variant_2<__traits<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "testing")]
pub type InOutResultWasmValue = __in_out_result<
    *const variant_2<__traits<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
    *mut variant_2<__traits<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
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
pub type InOutResultI32Pair_3 =
    __in_out_result<*mut pair<i32, *mut maglev_ir::Node>, *mut pair<i32, *mut maglev_ir::Node>>;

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
pub type InOutResultI32PairReverseIterator = __in_out_result<
    reverse_iterator<*mut pair<i32, *mut maglev_ir::Node>>,
    reverse_iterator<*mut pair<i32, *mut maglev_ir::Node>>,
>;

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

#[cfg(feature = "unittests")]
pub type InOutResultLeafNode = __in_out_result<*mut *mut LeafNode_2<i32, i32, 4>, *mut *mut LeafNode_2<i32, i32, 4>>;

#[cfg(feature = "unittests")]
pub type InOutResultTreeNodeBase =
    __in_out_result<*mut *mut TreeNodeBase<i32, i32, 4>, *mut *mut TreeNodeBase<i32, i32, 4>>;

#[cfg(feature = "unittests")]
pub type InOutResultLeafNode_2 = __in_out_result<*mut *mut LeafNode_2<i32, i32>, *mut *mut LeafNode_2<i32, i32>>;

#[cfg(feature = "unittests")]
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
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    while ne_tree_const_iterator(__first2, __last2) {
        if eq_tree_const_iterator(__first1, __last1)
            || __invoke_with_3_args::<_, T, T, bool, T, T>(
                __comp,
                *__invoke::<*const T, _, _, _>(__proj2, __tree_const_iterator::deref::<T>(&raw const __first2)),
                *__invoke::<*const T, _, _, _>(__proj1, __tree_const_iterator::deref::<T>(&raw const __first1)),
            )
        {
            return false;
        }
        if !__invoke_with_3_args::<_, T, T, bool, T, T>(
            __comp,
            *__invoke::<*const T, _, _, _>(__proj1, __tree_const_iterator::deref::<T>(&raw const __first1)),
            *__invoke::<*const T, _, _, _>(__proj2, __tree_const_iterator::deref::<T>(&raw const __first2)),
        ) {
            __tree_const_iterator::inc(&raw mut __first2);
        }
        __tree_const_iterator::inc(&raw mut __first1);
    }
    true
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
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    __includes(__first1, __last1, __first2, __last2, __comp, rt::zeroed!(__identity), rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn includes<T: Copy>(
    __first1: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __last1: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __first2: __tree_const_iterator<T, *mut __tree_node<T, T>>,
    __last2: __tree_const_iterator<T, *mut __tree_node<T, T>>,
) -> bool
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    includes_with_comp(__first1, __last1, __first2, __last2, rt::zeroed!(LessVoid))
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
        FirstLessThan::call((*this).__p, __y, __x)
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
rt::forward!(__invert<*mut OnAddedClosure> as CallWithValueAndValueU32<u32, u32>: call(this: *mut Self, __x: u32, __y: u32) -> bool = Self::call::<u32>);
#[cfg(feature = "v8")]
rt::forward!(__invert<*mut CasesSortedByValueClosure> as CallWithValueAndValueU32<CaseInfo, CaseInfo>: call(this: *mut Self, __x: CaseInfo, __y: CaseInfo) -> bool = Self::call::<CaseInfo>);
#[cfg(feature = "v8")]
rt::forward!(__invert<*mut ReduceInputGraphBranchClosure> as CallWithValueAndValueU32<SwitchOpCase, SwitchOpCase>: call(this: *mut Self, __x: SwitchOpCase, __y: SwitchOpCase) -> bool = Self::call::<SwitchOpCase>);

impl<T: Copy, U: Copy, V: Copy> CallWithValueAndValueU32<*const T, U> for __invert<*mut V>
where
    V: CallWithContext<*const T, *const T, bool>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, __x: *const T, __y: *const T) -> bool {
        __invert::<*mut V>::call::<*const T>(this, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__invert<*mut DecodeExportSectionClosure> as CallWithValueAndValueU32<WasmExport, WasmExport>: call(this: *mut Self, __x: WasmExport, __y: WasmExport) -> bool = Self::call::<WasmExport>);

#[cfg(feature = "redline")]
impl<T: Copy> CallWithValueAndValue<*const pair<BuilderSlot, *mut Statement>, pair<BuilderSlot, *mut Statement>>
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
impl<T: Copy> CallWithValueAndValue<pair<i32, *mut maglev_ir::Node>, pair<i32, *mut maglev_ir::Node>>
    for __invert<*mut FlushNodesToBlockClosure<T>>
{
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        __x: pair<i32, *mut maglev_ir::Node>,
        __y: pair<i32, *mut maglev_ir::Node>,
    ) -> bool {
        __invert::<*mut FlushNodesToBlockClosure<T>>::call_pair::<pair<i32, *mut maglev_ir::Node>, i32, maglev_ir::Node>(
            this, __x, __y,
        )
    }
}

#[cfg(feature = "testing")]
rt::forward!(__invert<*mut TestSuiteRunClosure> as CallWithValueAndValueU32<*mut TestInfo, *mut TestInfo>: call(this: *mut Self, __x: *mut TestInfo, __y: *mut TestInfo) -> bool = Self::call_test_info);
#[cfg(feature = "unittests")]
rt::forward!(__invert<*mut LessVoid> as CallWithValueAndValue<pair<usize, i32>, pair<usize, i32>>: call(this: *mut Self, __x: pair<usize, i32>, __y: pair<usize, i32>) -> bool = Self::call_usize);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithValueAndValue<*const pair<span<u8, *const u8>, T>, pair<span<u8, *const u8>, T>>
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

pub trait CallWithValueAndValueU32<T, _T1>: Sized {
    unsafe fn call(this: *mut Self, __x: T, __y: T) -> bool;
}

pub trait CallWithValueAndValue<T, _T1>: Sized {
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
        if eq_wrap_iter(__first2, __last2) {
            __move_3::<_, _, _, _, _, _, __unwrap_iter_impl<__wrap_iter<*mut T>>, __unwrap_iter_impl<*mut T>>(
                __first1, __last1, __result,
            );
            return;
        }
        if <U as CallWithContext<T, T, bool>>::call(__comp, *__first2.deref(), *__first1) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_2(__first2);
            __wrap_iter::<*mut T>::inc(&raw mut __first2);
        } else {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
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
        if eq_wrap_iter(__first2, __last2) {
            __move_2::<
                _,
                _,
                _,
                _,
                __unwrap_iter_impl<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>,
                __unwrap_iter_impl<*mut pair<BuilderSlot, *mut Statement>>,
            >(__first1, __last1, __result);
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
            pair::assign_move(__result.deref(), IterOpsClassicAlgPolicy::__iter_move_2(__first2));
            __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first2);
        } else {
            pair::assign_move(__result.deref(), IterOpsClassicAlgPolicy::__iter_move(__first1));
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

#[cfg(feature = "v8")]
pub unsafe fn __half_inplace_merge_i32<T: Copy>(
    mut __first1: *mut pair<i32, *mut maglev_ir::Node>,
    __last1: *mut pair<i32, *mut maglev_ir::Node>,
    mut __first2: *mut pair<i32, *mut maglev_ir::Node>,
    __last2: *mut pair<i32, *mut maglev_ir::Node>,
    mut __result: *mut pair<i32, *mut maglev_ir::Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __move_4(__first1, __last1, __result);
            return;
        }
        if FlushNodesToBlockClosure::call(__comp, *__first2, *__first1) {
            pair::assign_move(__result, IterOpsClassicAlgPolicy::__iter_move(__first2));
            __first2 = __first2.add(1);
        } else {
            pair::assign_move(__result, IterOpsClassicAlgPolicy::__iter_move(__first1));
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
            __move::<_, _, *mut *mut Tree>(__first1, __last1, __result);
            return;
        }
        if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
            __comp, __first2, __first1,
        ) {
            *__result = *IterOpsClassicAlgPolicy::__iter_move(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge<T: Copy, U: Copy, V: Copy>(
    mut __first1: reverse_iterator<*mut T>,
    __last1: reverse_iterator<*mut T>,
    mut __first2: reverse_iterator<U>,
    __last2: reverse_iterator<U>,
    mut __result: reverse_iterator<U>,
    __comp: *mut __invert<*mut V>,
) where
    reverse_iterator<U>: EqWithValueI8 + Deref<*mut T, 0> + Inc,
    __invert<*mut V>: CallWithValueAndValueU32<T, T>,
{
    while ne_2(__first1, __last1) {
        if <reverse_iterator<U> as EqWithValueI8>::eq(__first2, __last2) {
            __move_2::<
                _,
                _,
                _,
                reverse_iterator<U>,
                UnwrapIterImplFalse<reverse_iterator<U>>,
                UnwrapIterImplFalse<reverse_iterator<*mut T>>,
            >(__first1, __last1, __result);
            return;
        }
        if <__invert<*mut V> as CallWithValueAndValueU32<T, T>>::call(
            __comp,
            *<reverse_iterator<U> as Deref<*mut T, 0>>::deref(__first2),
            *__first1.deref(),
        ) {
            *<reverse_iterator<U> as Deref<*mut T, 0>>::deref(__result) =
                *IterOpsClassicAlgPolicy::__iter_move_2::<_, T>(__first2);
            <reverse_iterator<U> as Inc>::inc(&raw mut __first2);
        } else {
            *<reverse_iterator<U> as Deref<*mut T, 0>>::deref(__result) =
                *IterOpsClassicAlgPolicy::__iter_move_2::<reverse_iterator<*mut T>, T>(__first1);
            reverse_iterator::<*mut T>::inc_2(&raw mut __first1);
        }
        <reverse_iterator<U> as Inc>::inc(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_pair_pair<T: Copy, U: Copy, V: Copy>(
    mut __first1: reverse_iterator<*mut pair<T, U>>,
    __last1: reverse_iterator<*mut pair<T, U>>,
    mut __first2: reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
    __last2: reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
    mut __result: reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
    __comp: *mut __invert<*mut V>,
) where
    __invert<*mut V>: CallWithValueAndValue<*const pair<T, U>, pair<T, U>>,
{
    while ne_2(__first1, __last1) {
        if eq_reverse_iterator(__first2, __last2) {
            __move_ptr_pair(__first1, __last1, __result);
            return;
        }
        if <__invert<*mut V> as CallWithValueAndValue<*const pair<T, U>, pair<T, U>>>::call(
            __comp,
            __first2.deref_2::<*mut pair<T, U>, 0>(),
            __first1.deref(),
        ) {
            pair::assign_move(
                __result.deref_2::<*mut pair<T, U>, 0>(),
                IterOpsClassicAlgPolicy::__iter_move_2(__first2),
            );
            reverse_iterator::inc(&raw mut __first2);
        } else {
            pair::assign_move(
                __result.deref_2::<*mut pair<T, U>, 0>(),
                IterOpsClassicAlgPolicy::__iter_move_2(__first1),
            );
            reverse_iterator::<*mut pair<T, U>>::inc_2(&raw mut __first1);
        }
        reverse_iterator::inc(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_pair_reverse_iterator<T: Copy, U: Copy, V: Copy, W: Copy>(
    mut __first1: reverse_iterator<*mut pair<T, U>>,
    __last1: reverse_iterator<*mut pair<T, U>>,
    mut __first2: reverse_iterator<V>,
    __last2: reverse_iterator<V>,
    mut __result: reverse_iterator<V>,
    __comp: *mut __invert<*mut W>,
) where
    reverse_iterator<V>: EqWithValueI8 + Deref<*mut pair<T, U>, 0> + Inc,
    __invert<*mut W>: CallWithValueAndValue<pair<T, U>, pair<T, U>>,
{
    while ne_2(__first1, __last1) {
        if <reverse_iterator<V> as EqWithValueI8>::eq(__first2, __last2) {
            __move_ptr_pair(__first1, __last1, __result);
            return;
        }
        if <__invert<*mut W> as CallWithValueAndValue<pair<T, U>, pair<T, U>>>::call(
            __comp,
            *<reverse_iterator<V> as Deref<*mut pair<T, U>, 0>>::deref(__first2),
            *__first1.deref(),
        ) {
            pair::assign_move(
                <reverse_iterator<V> as Deref<*mut pair<T, U>, 0>>::deref(__result),
                IterOpsClassicAlgPolicy::__iter_move_2::<_, pair<T, U>>(__first2),
            );
            <reverse_iterator<V> as Inc>::inc(&raw mut __first2);
        } else {
            pair::assign_move(
                <reverse_iterator<V> as Deref<*mut pair<T, U>, 0>>::deref(__result),
                IterOpsClassicAlgPolicy::__iter_move_2::<reverse_iterator<*mut pair<T, U>>, pair<T, U>>(__first1),
            );
            reverse_iterator::<*mut pair<T, U>>::inc_2(&raw mut __first1);
        }
        <reverse_iterator<V> as Inc>::inc(&raw mut __result);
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
    while ne_2(__first1, __last1) {
        if eq_reverse_iterator_ptr(__first2, __last2) {
            __move_2::<
                _,
                _,
                _,
                reverse_iterator<*mut *mut Tree>,
                UnwrapIterImplFalse<reverse_iterator<*mut *mut Tree>>,
                UnwrapIterImplFalse<reverse_iterator<*mut *mut Tree>>,
            >(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut StableSortClosure<T>>::call::<*const *mut Tree>(__comp, __first2.deref(), __first1.deref()) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_2(__first2);
            reverse_iterator::<*mut *mut Tree>::inc_2(&raw mut __first2);
        } else {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_2(__first1);
            reverse_iterator::<*mut *mut Tree>::inc_2(&raw mut __first1);
        }
        reverse_iterator::<*mut *mut Tree>::inc_2(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub trait EqWithValueI8: Sized {
    unsafe fn eq(__x: Self, __y: Self) -> bool;
}

#[cfg(feature = "redline")]
rt::forward!(*mut u32 as HalfInplaceMergeU32<OnAddedClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<*mut u32>, __last2: __wrap_iter<*mut u32>, __result: __wrap_iter<*mut u32>, __comp: *mut OnAddedClosure) = __half_inplace_merge_ptr::<u32, OnAddedClosure>);
#[cfg(feature = "v8")]
rt::forward!(*mut CaseInfo as HalfInplaceMergeU32<CasesSortedByValueClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<*mut CaseInfo>, __last2: __wrap_iter<*mut CaseInfo>, __result: __wrap_iter<*mut CaseInfo>, __comp: *mut CasesSortedByValueClosure) = __half_inplace_merge_ptr::<CaseInfo, CasesSortedByValueClosure>);
#[cfg(feature = "v8")]
rt::forward!(*mut WasmExport as HalfInplaceMergeU32<DecodeExportSectionClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<*mut WasmExport>, __last2: __wrap_iter<*mut WasmExport>, __result: __wrap_iter<*mut WasmExport>, __comp: *mut DecodeExportSectionClosure) = __half_inplace_merge_ptr::<WasmExport, DecodeExportSectionClosure>);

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
impl<T: Copy> HalfInplaceMergeI32<FlushNodesToBlockClosure<T>> for *mut pair<i32, *mut maglev_ir::Node> {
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
rt::forward!(*mut *mut TestInfo as HalfInplaceMergeU32<TestSuiteRunClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<*mut *mut TestInfo>, __last2: __wrap_iter<*mut *mut TestInfo>, __result: __wrap_iter<*mut *mut TestInfo>, __comp: *mut TestSuiteRunClosure) = crate::test_::common::copies::lib::algorithm::__half_inplace_merge);
#[cfg(feature = "redline")]
rt::forward!(reverse_iterator<*mut u32> as HalfInplaceMerge<__wrap_iter<*mut u32>, OnAddedClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<*mut u32>>, __last2: reverse_iterator<__wrap_iter<*mut u32>>, __result: reverse_iterator<__wrap_iter<*mut u32>>, __comp: *mut __invert<*mut OnAddedClosure>) = __half_inplace_merge::<u32, __wrap_iter<*mut u32>, OnAddedClosure>);
#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<*mut CaseInfo> as HalfInplaceMerge<__wrap_iter<*mut CaseInfo>, CasesSortedByValueClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<*mut CaseInfo>>, __last2: reverse_iterator<__wrap_iter<*mut CaseInfo>>, __result: reverse_iterator<__wrap_iter<*mut CaseInfo>>, __comp: *mut __invert<*mut CasesSortedByValueClosure>) = __half_inplace_merge::<CaseInfo, __wrap_iter<*mut CaseInfo>, CasesSortedByValueClosure>);
#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<*mut SwitchOpCase> as HalfInplaceMerge<*mut SwitchOpCase, ReduceInputGraphBranchClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __result: Self, __comp: *mut __invert<*mut ReduceInputGraphBranchClosure>) = __half_inplace_merge::<SwitchOpCase, *mut SwitchOpCase, ReduceInputGraphBranchClosure>);
#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<*mut WasmExport> as HalfInplaceMerge<__wrap_iter<*mut WasmExport>, DecodeExportSectionClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<*mut WasmExport>>, __last2: reverse_iterator<__wrap_iter<*mut WasmExport>>, __result: reverse_iterator<__wrap_iter<*mut WasmExport>>, __comp: *mut __invert<*mut DecodeExportSectionClosure>) = __half_inplace_merge::<WasmExport, __wrap_iter<*mut WasmExport>, DecodeExportSectionClosure>);
#[cfg(feature = "testing")]
rt::forward!(reverse_iterator<*mut *mut TestInfo> as HalfInplaceMerge<__wrap_iter<*mut *mut TestInfo>, TestSuiteRunClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<*mut *mut TestInfo>>, __last2: reverse_iterator<__wrap_iter<*mut *mut TestInfo>>, __result: reverse_iterator<__wrap_iter<*mut *mut TestInfo>>, __comp: *mut __invert<*mut TestSuiteRunClosure>) = __half_inplace_merge::<*mut TestInfo, __wrap_iter<*mut *mut TestInfo>, TestSuiteRunClosure>);

impl<V: Copy, W: Copy, T: Copy, U: Copy> HalfInplaceMerge<V, W> for reverse_iterator<*mut pair<T, U>>
where
    reverse_iterator<V>: EqWithValueI8 + Deref<*mut pair<T, U>, 0> + Inc,
    __invert<*mut W>: CallWithValueAndValue<pair<T, U>, pair<T, U>>,
{
    #[inline(always)]
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: reverse_iterator<V>,
        __last2: reverse_iterator<V>,
        __result: reverse_iterator<V>,
        __comp: *mut __invert<*mut W>,
    ) {
        __half_inplace_merge_pair_reverse_iterator::<T, U, V, W>(__first1, __last1, __first2, __last2, __result, __comp)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HalfInplaceMerge<*mut *mut Tree, StableSortClosure<T>> for reverse_iterator<*mut *mut Tree>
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
rt::forward!(*mut pair<usize, i32> as HalfInplaceMergeU32<LessVoid>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<*mut pair<usize, i32>>, __last2: __wrap_iter<*mut pair<usize, i32>>, __result: __wrap_iter<*mut pair<usize, i32>>, __comp: *mut LessVoid) = crate::test_::unittests::copies::lib::algorithm::__half_inplace_merge);
#[cfg(feature = "v8")]
rt::forward!(*mut PairU8SpanU8 as HalfInplaceMergeBuilderSlot<FirstLessThan<span<u8, *const u8>>>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<*mut PairU8SpanU8>, __last2: __wrap_iter<*mut PairU8SpanU8>, __result: __wrap_iter<*mut PairU8SpanU8>, __comp: *mut FirstLessThan<span<u8, *const u8>>) = __half_inplace_merge_u8);

pub trait HalfInplaceMergeU32<T>: Sized {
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

pub trait HalfInplaceMerge<T, U>: Sized {
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: reverse_iterator<T>,
        __last2: reverse_iterator<T>,
        __result: reverse_iterator<T>,
        __comp: *mut __invert<*mut U>,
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
    *mut T: HalfInplaceMergeU32<U>,
    reverse_iterator<*mut T>: HalfInplaceMerge<__wrap_iter<*mut T>, U>,
{
    let mut d = __destruct_n::new_2(0);
    let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !eq_wrap_iter(i, __middle) {
            __construct_at_with_arg::<T>(p, *IterOpsClassicAlgPolicy::__iter_move_2(i));
            __wrap_iter::<*mut T>::inc(&raw mut i);
            p = p.add(1);
        }
        <*mut T as HalfInplaceMergeU32<U>>::__half_inplace_merge(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p = __buff;
        let mut i = __middle;
        while !eq_wrap_iter(i, __last) {
            __construct_at_with_arg::<T>(p, *IterOpsClassicAlgPolicy::__iter_move_2(i));
            __wrap_iter::<*mut T>::inc(&raw mut i);
            p = p.add(1);
        }
        <reverse_iterator<*mut T> as HalfInplaceMerge<__wrap_iter<*mut T>, U>>::__half_inplace_merge(
            reverse_iterator::new(p),
            reverse_iterator::new(__buff),
            reverse_iterator::new(__middle),
            reverse_iterator::new(__first),
            reverse_iterator::new(__last),
            &mut __invert::new(__comp),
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
    __invert<*mut V>: CallWithValueAndValue<*const pair<T, U>, pair<T, U>>,
{
    let mut d = __destruct_n::new_2(0);
    let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !eq_wrap_iter(i, __middle) {
            __construct_at_with_arg_2(p, IterOpsClassicAlgPolicy::__iter_move_2(i));
            __wrap_iter::<*mut pair<T, U>>::inc(&raw mut i);
            p = p.add(1);
        }
        <*mut pair<T, U> as HalfInplaceMergeBuilderSlot<V>>::__half_inplace_merge(
            __buff, p, __middle, __last, __first, __comp,
        );
    } else {
        let mut p = __buff;
        let mut i = __middle;
        while !eq_wrap_iter(i, __last) {
            __construct_at_with_arg_2(p, IterOpsClassicAlgPolicy::__iter_move_2(i));
            __wrap_iter::<*mut pair<T, U>>::inc(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_pair_pair(
            reverse_iterator::new(p),
            reverse_iterator::new(__buff),
            reverse_iterator::new(__middle),
            reverse_iterator::new(__first),
            reverse_iterator::new(__last),
            &mut __invert::new(__comp),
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
    reverse_iterator<*mut T>: HalfInplaceMerge<*mut T, U>,
{
    let mut d = __destruct_n::new_2(0);
    let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __construct_at_with_arg(p, *IterOpsClassicAlgPolicy::__iter_move(i));
            i = i.add(1);
            p = p.add(1);
        }
        <*mut T as HalfInplaceMergeI32<U>>::__half_inplace_merge(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p = __buff;
        let mut i = __middle;
        while i != __last {
            __construct_at_with_arg(p, *IterOpsClassicAlgPolicy::__iter_move(i));
            i = i.add(1);
            p = p.add(1);
        }
        <reverse_iterator<*mut T> as HalfInplaceMerge<*mut T, U>>::__half_inplace_merge(
            reverse_iterator::new(p),
            reverse_iterator::new(__buff),
            reverse_iterator::new(__middle),
            reverse_iterator::new(__first),
            reverse_iterator::new(__last),
            &mut __invert::new(__comp),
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
            IterOpsClassicAlgPolicy::advance(&raw mut m2, len21);
            m1 = <__wrap_iter<*mut T> as UpperBound<T, U>>::__upper_bound(
                __first,
                __middle,
                m2.deref(),
                __comp,
                &mut rt::zeroed!(__identity),
            );
            len11 = IterOpsClassicAlgPolicy::distance(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap_ref(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance(&raw mut m1, len11);
            m2 = <__wrap_iter<*mut T> as LowerBound<T, U>>::lower_bound(__middle, __last, m1.deref(), *__comp);
            len21 = IterOpsClassicAlgPolicy::distance(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = <__wrap_iter<*mut T> as Rotate>::__rotate(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_first(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_first(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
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
            __buffered_inplace_merge_pair(__first, __middle, __last, __comp, __len1, __len2, __buff);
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
            IterOpsClassicAlgPolicy::advance(&raw mut m2, len21);
            m1 = __upper_bound_pair(__first, __middle, m2.deref(), __comp, &mut rt::zeroed!(__identity));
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
            IterOpsClassicAlgPolicy::advance(&raw mut m1, len11);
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
            __inplace_merge_first_mutate_closure(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_first_mutate_closure(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __inplace_merge_first_flush_nodes_to_block_closure<T: Copy>(
    mut __first: *mut pair<i32, *mut maglev_ir::Node>,
    mut __middle: *mut pair<i32, *mut maglev_ir::Node>,
    mut __last: *mut pair<i32, *mut maglev_ir::Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair<i32, *mut maglev_ir::Node>,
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
            if FlushNodesToBlockClosure::call(__comp, *__middle, *__first) {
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
        let mut m1: *mut pair<i32, *mut maglev_ir::Node>; // "median" of [__first, __middle)
        let mut m2: *mut pair<i32, *mut maglev_ir::Node>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance(&raw mut m2, len21);
            m1 = __upper_bound_i32(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = IterOpsClassicAlgPolicy::distance(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap_ptr(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance(&raw mut m1, len11);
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
            __inplace_merge_first_flush_nodes_to_block_closure(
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
            __inplace_merge_first_flush_nodes_to_block_closure(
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
            __buffered_inplace_merge_ptr(__first, __middle, __last, __comp, __len1, __len2, __buff);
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
            IterOpsClassicAlgPolicy::advance(&raw mut m2, len21);
            m1 = __upper_bound_tree(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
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
            IterOpsClassicAlgPolicy::advance(&raw mut m1, len11);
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
            __inplace_merge_first_stable_sort_closure(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_first_stable_sort_closure(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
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
    IterOpsClassicAlgPolicy: IterSwapMut<
            __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
            *mut __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
            *mut __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
        >,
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
            if FirstLessThan::call(__comp, __middle.deref(), __first.deref()) {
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
            IterOpsClassicAlgPolicy::advance(&raw mut m2, len21);
            m1 = __upper_bound_pair(__first, __middle, m2.deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = IterOpsClassicAlgPolicy::distance(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                <IterOpsClassicAlgPolicy as IterSwapMut<
                    __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
                    *mut __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
                    *mut __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
                >>::iter_swap(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance(&raw mut m1, len11);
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
            __inplace_merge_first_first_less_than_ref(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_first_first_less_than_ref(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub trait IterSwapMut<T, _Iter1, _Iter2>: Sized {
    unsafe fn iter_swap(__a: T, __b: T);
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
    IterOpsClassicAlgPolicy: IterSwapMut<
            __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
            *mut __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
            *mut __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
        >,
{
    let len1 = IterOpsClassicAlgPolicy::distance(__first, __middle);
    let len2 = IterOpsClassicAlgPolicy::distance(__middle, __last);
    let buf_size = len1.min(len2);
    rt::scoped!(
        unique_ptr_2<pair<span<u8, *const u8>, T>, __temporary_buffer_deleter<pair<span<u8, *const u8>, T>>>,
        unique_buf = __allocate_unique_temporary_buffer::<pair<span<u8, *const u8>, T>>(buf_size)
    );
    __inplace_merge_first_first_less_than_ref(
        __first,
        __middle,
        __last,
        __comp,
        len1,
        len2,
        unique_buf.get_2(),
        (*unique_ptr_2::get_deleter(&raw mut unique_buf)).__count,
    );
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
    IterOpsClassicAlgPolicy: IterSwapMut<
            __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
            *mut __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
            *mut __wrap_iter<*mut pair<span<u8, *const u8>, T>>,
        >,
{
    __inplace_merge(__first, __middle, __last, &raw mut __comp);
}

pub trait Swap<_Tp>: Sized {
    unsafe fn swap(__x: Self, __y: Self);
}

#[inline]
pub unsafe fn iter_swap_ptr<T: Copy>(__a: *mut T, __b: *mut T) { swap_mut(__a, __b); }

#[inline]
pub unsafe fn iter_swap<_ForwardIterator1: Copy, T: Copy, U: Copy>(__a: _ForwardIterator1, __b: _ForwardIterator1)
where
    T: Swap<U>,
    _ForwardIterator1: Deref<T, 0>,
{
    <T as Swap<U>>::swap(
        <_ForwardIterator1 as Deref<T, 0>>::deref(__a),
        <_ForwardIterator1 as Deref<T, 0>>::deref(__b),
    );
}

#[inline]
pub unsafe fn iter_swap_pair<T: Copy, U: Copy>(__a: __wrap_iter<*mut pair<T, U>>, __b: __wrap_iter<*mut pair<T, U>>) {
    swap(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_string_wrap_iter(__a: __wrap_iter<*mut string>, __b: __wrap_iter<*mut string>) {
    crate::lib::string::swap(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_ptr_2<T: Copy, U: Copy, V: Copy>(__a: *mut T, __b: *mut T)
where
    *mut T: SwapVoid<U, V>,
{
    <*mut T as SwapVoid<U, V>>::swap(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_string_ptr<T: Copy>(__a: *mut pair<string, *mut T>, __b: *mut pair<string, *mut T>) {
    swap_string(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_string(__a: *mut string, __b: *mut string) { crate::lib::string::swap(__a, __b); }

#[inline]
pub unsafe fn iter_swap_ptr_3<T: Copy>(__a: *mut T, __b: *mut T)
where
    T: OpAssign<*mut T, (), (), ()>,
{
    swap_mut_3(__a, __b);
}

pub trait SwapVoid<_T1, _T2>: Sized {
    unsafe fn swap(__x: Self, __y: Self);
}

impl<T: Copy> IterSwap for *mut T {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_ptr::<T>(__a, __b) }
}

impl<T: Copy, U: Copy> IterSwap for __wrap_iter<*mut pair<T, U>> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_pair::<T, U>(__a, __b) }
}

impl IterSwap for __wrap_iter<*mut string> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_string_wrap_iter(__a, __b) }
}

#[cfg(feature = "v8")]
rt::forward!(AtomicSlot as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_atomic_slot);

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
    pub unsafe fn __iter_move_2<T: Copy, U: Copy>(__i: T) -> *mut U
    where
        T: Deref<*mut U, 0>,
    {
        <T as Deref<*mut U, 0>>::deref(__i)
    }

    #[inline]
    pub unsafe fn __iter_move_3<T: Copy, U: Copy>(__i: T) -> U
    where
        T: Deref<U, 0>,
    {
        <T as Deref<U, 0>>::deref(__i)
    }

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
    pub unsafe fn iter_swap_ref<T: Copy, U: Copy, V: Copy>(__a: T, __b: T)
    where
        U: Swap<V>,
        T: Deref<U, 0>,
    {
        iter_swap::<_, U, V>(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_ptr<T: Copy, U: Copy, V: Copy>(__a: *mut T, __b: *mut T)
    where
        *mut T: SwapVoid<U, V>,
    {
        iter_swap_ptr_2::<_, U, V>(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_string_pair<T: Copy>(__a: *mut pair<string, *mut T>, __b: *mut pair<string, *mut T>) {
        iter_swap_string_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_string_ptr(__a: *mut string, __b: *mut string) { iter_swap_string(__a, __b); }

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
        T: OpAssign<*mut T, (), (), ()>,
    {
        iter_swap_ptr_3(__a, __b);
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

#[cfg(feature = "redline")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>, *mut __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>, *mut __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>: iter_swap(__a: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>, __b: __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>) = Self::iter_swap::<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>);
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut PairU8SpanU8>, *mut __wrap_iter<*mut PairU8SpanU8>, *mut __wrap_iter<*mut PairU8SpanU8>>: iter_swap(__a: __wrap_iter<*mut PairU8SpanU8>, __b: __wrap_iter<*mut PairU8SpanU8>) = Self::iter_swap::<__wrap_iter<*mut PairU8SpanU8>>);
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut pair<usize, i32>>, *mut __wrap_iter<*mut pair<usize, i32>>, *mut __wrap_iter<*mut pair<usize, i32>>>: iter_swap(__a: __wrap_iter<*mut pair<usize, i32>>, __b: __wrap_iter<*mut pair<usize, i32>>) = Self::iter_swap::<__wrap_iter<*mut pair<usize, i32>>>);

impl<T: Copy> IterSwapMut<__wrap_iter<*mut string>, *mut __wrap_iter<*mut string>, T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: __wrap_iter<*mut string>, __b: __wrap_iter<*mut string>) {
        IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut string>>(__a, __b)
    }
}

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
        IterOpsClassicAlgPolicy::iter_swap_ref::<
            __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
            *mut *mut T,
            *mut T,
        >(__a, __b)
    }
}

impl<T: Copy> IterSwapMut<__wrap_iter<*mut *const T>, *mut __wrap_iter<*mut *const T>, *mut __wrap_iter<*mut *const T>>
    for IterOpsClassicAlgPolicy
{
    #[inline(always)]
    unsafe fn iter_swap(__a: __wrap_iter<*mut *const T>, __b: __wrap_iter<*mut *const T>) {
        IterOpsClassicAlgPolicy::iter_swap_ref::<__wrap_iter<*mut *const T>, *mut *const T, *const T>(__a, __b)
    }
}

rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut f64>, *mut __wrap_iter<*mut f64>, *mut __wrap_iter<*mut f64>>: iter_swap(__a: __wrap_iter<*mut f64>, __b: __wrap_iter<*mut f64>) = Self::iter_swap_ref::<__wrap_iter<*mut f64>, *mut f64, f64>);
#[cfg(feature = "unittests")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut RegexpDFAEdge>, *mut __wrap_iter<*mut RegexpDFAEdge>, *mut __wrap_iter<*mut RegexpDFAEdge>>: iter_swap(__a: __wrap_iter<*mut RegexpDFAEdge>, __b: __wrap_iter<*mut RegexpDFAEdge>) = Self::iter_swap_ref::<__wrap_iter<*mut RegexpDFAEdge>, *mut RegexpDFAEdge, RegexpDFAEdge>);

impl<T: Copy> IterSwapMut<__wrap_iter<*mut i32>, *mut __wrap_iter<*mut i32>, T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: __wrap_iter<*mut i32>, __b: __wrap_iter<*mut i32>) {
        IterOpsClassicAlgPolicy::iter_swap_ref::<__wrap_iter<*mut i32>, *mut i32, i32>(__a, __b)
    }
}

rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut isize>, *mut __wrap_iter<*mut isize>, *mut __wrap_iter<*mut isize>>: iter_swap(__a: __wrap_iter<*mut isize>, __b: __wrap_iter<*mut isize>) = Self::iter_swap_ref::<__wrap_iter<*mut isize>, *mut isize, isize>);
#[cfg(feature = "testing")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut *mut TestInfo>, *mut __wrap_iter<*mut *mut TestInfo>, *mut __wrap_iter<*mut *mut TestInfo>>: iter_swap(__a: __wrap_iter<*mut *mut TestInfo>, __b: __wrap_iter<*mut *mut TestInfo>) = Self::iter_swap_ref::<__wrap_iter<*mut *mut TestInfo>, *mut *mut TestInfo, *mut TestInfo>);
#[cfg(feature = "testing")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut EditType>, *mut __wrap_iter<*mut EditType>, *mut __wrap_iter<*mut EditType>>: iter_swap(__a: __wrap_iter<*mut EditType>, __b: __wrap_iter<*mut EditType>) = Self::iter_swap_ref::<__wrap_iter<*mut EditType>, *mut EditType, EditType>);
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut u8>, *mut __wrap_iter<*mut u8>, *mut __wrap_iter<*mut u8>>: iter_swap(__a: __wrap_iter<*mut u8>, __b: __wrap_iter<*mut u8>) = Self::iter_swap_ref::<__wrap_iter<*mut u8>, *mut u8, u8>);
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut u32>, *mut __wrap_iter<*mut u32>, *mut __wrap_iter<*mut u32>>: iter_swap(__a: __wrap_iter<*mut u32>, __b: __wrap_iter<*mut u32>) = Self::iter_swap_ref::<__wrap_iter<*mut u32>, *mut u32, u32>);
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut usize>, *mut __wrap_iter<*mut usize>, __wrap_iter<*mut usize>>: iter_swap(__a: __wrap_iter<*mut usize>, __b: __wrap_iter<*mut usize>) = Self::iter_swap_ref::<__wrap_iter<*mut usize>, *mut usize, usize>);
#[cfg(feature = "unittests")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut AllocatedOperand>, *mut __wrap_iter<*mut AllocatedOperand>, __wrap_iter<*mut AllocatedOperand>>: iter_swap(__a: __wrap_iter<*mut AllocatedOperand>, __b: __wrap_iter<*mut AllocatedOperand>) = Self::iter_swap_ref::<__wrap_iter<*mut AllocatedOperand>, *mut AllocatedOperand, AllocatedOperand>);
#[cfg(feature = "v8")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut CaseInfo>, *mut __wrap_iter<*mut CaseInfo>, *mut __wrap_iter<*mut CaseInfo>>: iter_swap(__a: __wrap_iter<*mut CaseInfo>, __b: __wrap_iter<*mut CaseInfo>) = Self::iter_swap_ref::<__wrap_iter<*mut CaseInfo>, *mut CaseInfo, CaseInfo>);
#[cfg(feature = "v8")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut WasmExport>, *mut __wrap_iter<*mut WasmExport>, *mut __wrap_iter<*mut WasmExport>>: iter_swap(__a: __wrap_iter<*mut WasmExport>, __b: __wrap_iter<*mut WasmExport>) = Self::iter_swap_ref::<__wrap_iter<*mut WasmExport>, *mut WasmExport, WasmExport>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> IterSwapMut<UnalignedSlot<T>, *mut UnalignedSlot<T>, U> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: UnalignedSlot<T>, __b: UnalignedSlot<T>) {
        IterOpsClassicAlgPolicy::iter_swap_ref::<UnalignedSlot<T>, UnalignedSlotReference<T>, T>(__a, __b)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut FuzzTestFuzzerImplInput>, *mut __wrap_iter<*mut FuzzTestFuzzerImplInput>, __wrap_iter<*mut FuzzTestFuzzerImplInput>>: iter_swap(__a: __wrap_iter<*mut FuzzTestFuzzerImplInput>, __b: __wrap_iter<*mut FuzzTestFuzzerImplInput>) = Self::iter_swap_fuzz_test_fuzzer_impl_input);
#[cfg(feature = "redline")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut Variable>, *mut __wrap_iter<*mut Variable>, *mut __wrap_iter<*mut Variable>>: iter_swap(__a: __wrap_iter<*mut Variable>, __b: __wrap_iter<*mut Variable>) = Self::iter_swap_variable);
#[cfg(feature = "v8")]
rt::forward!(IterOpsClassicAlgPolicy as IterSwapMut<__wrap_iter<*mut PairU8SpanDomainDispatcher>, *mut __wrap_iter<*mut PairU8SpanDomainDispatcher>, *mut __wrap_iter<*mut PairU8SpanDomainDispatcher>>: iter_swap(__a: __wrap_iter<*mut PairU8SpanDomainDispatcher>, __b: __wrap_iter<*mut PairU8SpanDomainDispatcher>) = Self::iter_swap_u8);

impl<T: Copy>
    IterSwapMut<
        *mut pair<*const rt::c_void, *const rt::c_void>,
        *mut *mut pair<*const rt::c_void, *const rt::c_void>,
        *mut T,
    > for IterOpsClassicAlgPolicy
{
    #[inline(always)]
    unsafe fn iter_swap(
        __a: *mut pair<*const rt::c_void, *const rt::c_void>,
        __b: *mut pair<*const rt::c_void, *const rt::c_void>,
    ) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<
            pair<*const rt::c_void, *const rt::c_void>,
            *const rt::c_void,
            *const rt::c_void,
        >(__a, __b)
    }
}

impl<T: Copy, U: Copy> IterSwapMut<*mut pair<i32, T>, *mut *mut pair<i32, T>, *mut U> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut pair<i32, T>, __b: *mut pair<i32, T>) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<i32, T>, i32, T>(__a, __b)
    }
}

impl<T: Copy> IterSwapMut<*mut pair<u32, u32>, *mut *mut pair<u32, u32>, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut pair<u32, u32>, __b: *mut pair<u32, u32>) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<u32, u32>, u32, u32>(__a, __b)
    }
}

impl<T: Copy, U: Copy> IterSwapMut<*mut pair<usize, T>, *mut *mut pair<usize, T>, *mut U> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut pair<usize, T>, __b: *mut pair<usize, T>) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<pair<usize, T>, usize, T>(__a, __b)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    IterSwapMut<
        *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
        *mut *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
        *mut T,
    > for IterOpsClassicAlgPolicy
{
    #[inline(always)]
    unsafe fn iter_swap(
        __a: *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
        __b: *mut unique_ptr<WasmCode, default_delete<WasmCode>>,
    ) {
        IterOpsClassicAlgPolicy::iter_swap_ptr::<
            unique_ptr<WasmCode, default_delete<WasmCode>>,
            WasmCode,
            default_delete<WasmCode>,
        >(__a, __b)
    }
}

impl<T: Copy, U: Copy> IterSwapMut<*mut pair<string, *mut T>, *mut *mut pair<string, *mut T>, *mut U>
    for IterOpsClassicAlgPolicy
{
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut pair<string, *mut T>, __b: *mut pair<string, *mut T>) {
        IterOpsClassicAlgPolicy::iter_swap_string_pair::<T>(__a, __b)
    }
}

impl<T: Copy> IterSwapMut<*mut string, *mut *mut string, *mut T> for IterOpsClassicAlgPolicy {
    #[inline(always)]
    unsafe fn iter_swap(__a: *mut string, __b: *mut string) { IterOpsClassicAlgPolicy::iter_swap_string_ptr(__a, __b) }
}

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
pub unsafe fn __lower_bound_bisecting_4<_Type: Copy, T: Copy>(
    mut __first: *const T,
    __value: *const _Type,
    mut __len: isize,
    __comp: impl Fn(T, _Type) -> bool + Copy,
    __proj: *mut __identity,
) -> *const T
where
    T: InvokeUseInterval<T, _Type, *const T, *const _Type>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(&raw mut m, l2);
        if <T as InvokeUseInterval<T, _Type, *const T, *const _Type>>::__invoke(
            __comp,
            *__invoke::<*const T, _, _, _>(*__proj, m),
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
pub unsafe fn __lower_bound_bisecting_void<_Type: Copy, T: Copy>(
    mut __first: *mut T,
    __value: *const _Type,
    mut __len: isize,
    __comp: *mut LessVoid,
    __proj: *mut __identity,
) -> *mut T
where
    LessVoid: CallWithLhs<T, _Type, bool, T, _Type>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(&raw mut m, l2);
        if __invoke_with_3_args::<_, T, _, bool, T, _Type>(*__comp, *__invoke::<*mut T, _, _, _>(*__proj, m), *__value)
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

#[inline]
pub unsafe fn __lower_bound_bisecting_2<_Type: Copy, _Comp: Copy, T: Copy, U: Copy>(
    mut __first: __wrap_iter<T>,
    __value: *const _Type,
    mut __len: isize,
    __comp: *mut _Comp,
    __proj: *mut __identity,
) -> __wrap_iter<T>
where
    __wrap_iter<T>: AddAssign<0> + Inc,
    *mut _Comp: InvokeMutateClosureMut<T, *const _Type, T, *const _Type, U>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(&raw mut m, l2);
        if <*mut _Comp as InvokeMutateClosureMut<T, *const _Type, T, *const _Type, U>>::__invoke(
            __comp,
            __invoke::<T, _, _, _>(*__proj, m.deref()),
            __value,
        ) {
            __first = *<__wrap_iter<T> as Inc>::inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_void_wrap_iter<_Type: Copy>(
    mut __first: __wrap_iter<*const _Type>,
    __value: *const _Type,
    mut __len: isize,
    __comp: *mut LessVoid,
    __proj: *mut __identity,
) -> __wrap_iter<*const _Type>
where
    LessVoid: CallWithLhs<_Type, _Type, bool, _Type, _Type>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(&raw mut m, l2);
        if __invoke_with_3_args::<_, _Type, _, bool, _Type, _Type>(
            *__comp,
            *__invoke::<*const _Type, _, _, _>(*__proj, m.deref()),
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
pub unsafe fn __lower_bound_bisecting_wrap_iter<_Type: Copy, T: Copy>(
    mut __first: __wrap_iter<*const T>,
    __value: *const _Type,
    mut __len: isize,
    __comp: impl Fn(*const T, _Type) -> bool + Copy,
    __proj: *mut __identity,
) -> __wrap_iter<*const T>
where
    *const T: InvokeEntryValue<_Type, *const _Type>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(&raw mut m, l2);
        if <*const T as InvokeEntryValue<_Type, *const _Type>>::__invoke(
            __comp,
            __invoke::<*const T, _, _, _>(*__proj, m.deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*const T>::inc(&raw mut m);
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
        IterOpsClassicAlgPolicy::advance(&raw mut m, l2);
        if __invoke_closure_u32(__comp, *__invoke::<*const pair<u32, u32>, _, _, _>(*__proj, m.deref()), *__value) {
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
    LessVoid: CallWithLhs<_Type, _Type, bool, _Type, _Type>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(&raw mut m, l2);
        if __invoke_with_3_args::<_, _Type, _, bool, _Type, _Type>(
            *__comp,
            *__invoke::<*mut _Type, _, _, _>(*__proj, m.deref()),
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
pub unsafe fn __lower_bound_bisecting_3<_Type: Copy, _Comp: Copy>(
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
        IterOpsClassicAlgPolicy::advance(&raw mut m, l2);
        if __invoke_ref_2::<_, _Type, _, bool>(__comp, *__invoke::<*mut _Type, _, _, _>(*__proj, m.deref()), *__value) {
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
pub unsafe fn __lower_bound_bisecting_flush_nodes_to_block_closure<T: Copy>(
    mut __first: *mut pair<i32, *mut maglev_ir::Node>,
    __value: *const pair<i32, *mut maglev_ir::Node>,
    mut __len: isize,
    __comp: *mut FlushNodesToBlockClosure<T>,
    __proj: *mut __identity,
) -> *mut pair<i32, *mut maglev_ir::Node> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(&raw mut m, l2);
        if __invoke_with_3_args_2::<_, pair<i32, *mut maglev_ir::Node>, _, _, _, _, _, _, _, _, _, _, _, _>(
            __comp,
            *__invoke::<*mut pair<i32, *mut maglev_ir::Node>, _, _, _>(*__proj, m),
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

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __lower_bound_bisecting_lifetime_position<T: Copy, U: Copy>(
    mut __first: *mut T,
    __value: *const LifetimePosition,
    mut __len: isize,
    __comp: impl Fn(U, LifetimePosition) -> bool + Copy,
    __proj: *mut __identity,
) -> *mut T
where
    T: InvokeUseInterval<U, LifetimePosition, *mut T, *const LifetimePosition>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(&raw mut m, l2);
        if <T as InvokeUseInterval<U, LifetimePosition, *mut T, *const LifetimePosition>>::__invoke(
            __comp,
            *__invoke::<*mut T, _, _, _>(*__proj, m),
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

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __lower_bound_bisecting_stable_sort_closure<T: Copy>(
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
        IterOpsClassicAlgPolicy::advance(&raw mut m, l2);
        if __invoke_tree(__comp, __invoke::<*mut *mut Tree, _, _, _>(*__proj, m), __value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

pub trait InvokeMutateClosureMut<T, U, _Args1, _Args2, V>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> bool;
}

pub trait InvokeUseInterval<T, U, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: impl Fn(T, U) -> bool + Copy, __args_2: Self, __args_3: U) -> bool;
}

pub trait InvokeEntryValue<T, _Args2>: Sized {
    unsafe fn __invoke(__args: impl Fn(Self, T) -> bool + Copy, __args_2: Self, __args_3: T) -> bool;
}

#[cfg(feature = "v8")]
rt::forward!(LookupReturnIterator as LowerBoundBisecting<i32, LessVoid, ()>: __lower_bound_bisecting(__first: Self, __value: *const i32, __len: isize, __comp: *mut LessVoid, __proj: *mut __identity) -> Self = __lower_bound_bisecting_lookup_return_iterator);
#[cfg(feature = "v8")]
rt::forward!(*const i32 as LowerBoundBisecting<i32, LessVoid, ()>: __lower_bound_bisecting(__first: Self, __value: Self, __len: isize, __comp: *mut LessVoid, __proj: *mut __identity) -> Self = __lower_bound_bisecting_i32_ptr);

impl<_Type: Copy, T: Copy> LowerBoundBisectingU8<_Type, T, _Type> for *const T
where
    T: InvokeUseInterval<T, _Type, Self, *const _Type>,
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: *const _Type,
        __len: isize,
        __comp: impl Fn(T, _Type) -> bool + Copy,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound_bisecting_4::<_Type, T>(__first, __value, __len, __comp, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const TrappingInstructionData as LowerBoundBisecting<TrappingInstructionData, Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>, ()>: __lower_bound_bisecting(__first: Self, __value: Self, __len: isize, __comp: *mut Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>, __proj: *mut __identity) -> Self = __lower_bound_bisecting_trapping_instruction_data);

impl<_Type: Copy, T: Copy> LowerBoundBisecting<_Type, LessVoid, ()> for *mut T
where
    LessVoid: CallWithLhs<T, _Type, bool, T, _Type>,
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: *const _Type,
        __len: isize,
        __comp: *mut LessVoid,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound_bisecting_void::<_Type, T>(__first, __value, __len, __comp, __proj)
    }
}

impl<_Type: Copy, _Comp: Copy, T: Copy, U: Copy> LowerBoundBisecting<_Type, _Comp, U> for __wrap_iter<T>
where
    Self: AddAssign<0> + Inc,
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
        __lower_bound_bisecting_2::<_Type, _Comp, T, U>(__first, __value, __len, __comp, __proj)
    }
}

impl<_Type: Copy, T: Copy> LowerBoundBisectingU8<_Type, *const T, _Type> for __wrap_iter<*const T>
where
    *const T: InvokeEntryValue<_Type, *const _Type>,
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: *const _Type,
        __len: isize,
        __comp: impl Fn(*const T, _Type) -> bool + Copy,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound_bisecting_wrap_iter::<_Type, T>(__first, __value, __len, __comp, __proj)
    }
}

impl LowerBoundBisectingU8<pair<u32, i32>, pair<u32, u32>, pair<u32, u32>> for __wrap_iter<*const pair<u32, u32>> {
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: *const pair<u32, i32>,
        __len: isize,
        __comp: impl Fn(pair<u32, u32>, pair<u32, u32>) -> bool + Copy,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound_bisecting_u32(__first, __value, __len, __comp, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut flags_impl::Flag as LowerBoundBisectingU8<*const rt::c_void, *const flags_impl::Flag, *const rt::c_void>: __lower_bound_bisecting(__first: Self, __value: *const *const rt::c_void, __len: isize, __comp: impl Fn(*const flags_impl::Flag, *const rt::c_void) -> bool + Copy, __proj: *mut __identity) -> Self = __lower_bound_bisecting_flag);

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy> LowerBoundBisectingU8<LifetimePosition, U, LifetimePosition> for *mut T
where
    T: InvokeUseInterval<U, LifetimePosition, Self, *const LifetimePosition>,
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: *const LifetimePosition,
        __len: isize,
        __comp: impl Fn(U, LifetimePosition) -> bool + Copy,
        __proj: *mut __identity,
    ) -> Self {
        __lower_bound_bisecting_lifetime_position::<T, U>(__first, __value, __len, __comp, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut *mut LiveRange as LowerBoundBisecting<*mut LiveRange, LiveRangeOrdering, ()>: __lower_bound_bisecting(__first: Self, __value: *const *mut LiveRange, __len: isize, __comp: *mut LiveRangeOrdering, __proj: *mut __identity) -> Self = __lower_bound_bisecting_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut TopLevelLiveRange as LowerBoundBisecting<*mut TopLevelLiveRange, LiveRangeOrdering, ()>: __lower_bound_bisecting(__first: Self, __value: *const *mut TopLevelLiveRange, __len: isize, __comp: *mut LiveRangeOrdering, __proj: *mut __identity) -> Self = __lower_bound_bisecting_top_level_live_range);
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

pub trait LowerBoundBisectingU8<_Type, T, U>: Sized {
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: *const _Type,
        __len: isize,
        __comp: impl Fn(T, U) -> bool + Copy,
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
    let dist = IterOpsClassicAlgPolicy::distance(__first, __last);
    <_ForwardIterator as LowerBoundBisecting<_Type, _Comp, T>>::__lower_bound_bisecting(
        __first, __value, dist, __comp, __proj,
    )
}

#[inline]
pub unsafe fn __lower_bound_2<_ForwardIterator: Copy, _Type: Copy, T: Copy, U: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: *const _Type,
    __comp: impl Fn(T, U) -> bool + Copy,
    __proj: *mut __identity,
) -> _ForwardIterator
where
    _ForwardIterator: Distance + LowerBoundBisectingU8<_Type, T, U>,
{
    let dist = IterOpsClassicAlgPolicy::distance(__first, __last);
    <_ForwardIterator as LowerBoundBisectingU8<_Type, T, U>>::__lower_bound_bisecting(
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
    LessVoid: CallWithLhs<_Type, _Type, bool, _Type, _Type>,
{
    let dist = IterOpsClassicAlgPolicy::distance(__first, __last);
    __lower_bound_bisecting_void_wrap_iter(__first, __value, dist, __comp, __proj)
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
    LessVoid: CallWithLhs<_Type, _Type, bool, _Type, _Type>,
{
    let dist = IterOpsClassicAlgPolicy::distance(__first, __last);
    __lower_bound_bisecting(__first, __value, dist, __comp, __proj)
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
    let dist = IterOpsClassicAlgPolicy::distance(__first, __last);
    __lower_bound_bisecting_3(__first, __value, dist, __comp, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __lower_bound_i32<T: Copy>(
    __first: *mut pair<i32, *mut maglev_ir::Node>,
    __last: *mut pair<i32, *mut maglev_ir::Node>,
    __value: *const pair<i32, *mut maglev_ir::Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
    __proj: *mut __identity,
) -> *mut pair<i32, *mut maglev_ir::Node> {
    let dist = IterOpsClassicAlgPolicy::distance(__first, __last);
    __lower_bound_bisecting_flush_nodes_to_block_closure(__first, __value, dist, __comp, __proj)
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
    let dist = IterOpsClassicAlgPolicy::distance(__first, __last);
    __lower_bound_bisecting_stable_sort_closure(__first, __value, dist, __comp, __proj)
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
    LessVoid: CallWithLhs<U, T, bool, U, T>,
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
    Self: LowerBoundBisecting<*mut T, LiveRangeOrdering, ()>,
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
    LessVoid: CallWithLhs<_Type, _Type, bool, _Type, _Type>,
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

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const pair<i32, i32>> as LowerBoundMut<pair<i32, i32>, Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>>: __lower_bound(__first: Self, __last: Self, __value: *const pair<i32, i32>, __comp: *mut Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>, __proj: *mut __identity) -> Self = algorithm::__lower_bound_i32);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const wasm_debug::DebugSideTableEntry> as LowerBoundMut<wasm_debug::DebugSideTableEntry, EntryPositionLess>: __lower_bound(__first: Self, __last: Self, __value: *const wasm_debug::DebugSideTableEntry, __comp: *mut EntryPositionLess, __proj: *mut __identity) -> Self = __lower_bound_debug_side_table_entry);

impl<_Type: Copy> LowerBoundMut<_Type, LessVoid> for __wrap_iter<*mut _Type>
where
    LessVoid: CallWithLhs<_Type, _Type, bool, _Type, _Type>,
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
impl<T: Copy> LowerBoundMut<pair<i32, *mut maglev_ir::Node>, FlushNodesToBlockClosure<T>>
    for *mut pair<i32, *mut maglev_ir::Node>
{
    #[inline(always)]
    unsafe fn __lower_bound(
        __first: Self,
        __last: Self,
        __value: *const pair<i32, *mut maglev_ir::Node>,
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
pub unsafe fn lower_bound_with_comp_2<_ForwardIterator: Copy, _Tp: Copy, T: Copy, U: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: *const _Tp,
    __comp: impl Fn(T, U) -> bool + Copy,
) -> _ForwardIterator
where
    _ForwardIterator: Distance + LowerBoundBisectingU8<_Tp, T, U>,
{
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_2::<_ForwardIterator, _, _, _>(__first, __last, __value, __comp, &raw mut proj)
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
rt::forward!(__wrap_iter<*const wasm_debug::DebugSideTableEntry> as LowerBound<wasm_debug::DebugSideTableEntry, EntryPositionLess>: lower_bound(__first: Self, __last: Self, __value: *const wasm_debug::DebugSideTableEntry, __comp: EntryPositionLess) -> Self = lower_bound_with_comp::<__wrap_iter<*const wasm_debug::DebugSideTableEntry>, wasm_debug::DebugSideTableEntry, EntryPositionLess>);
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
    lower_bound_with_comp::<_ForwardIterator, _, LessVoid>(__first, __last, __value, rt::zeroed!(LessVoid))
}

#[inline]
pub unsafe fn __make_heap<T: Copy, U: Copy>(__first: *mut T, __last: *mut T, __comp: impl Fn(U, U) -> bool + Copy)
where
    *mut T: SiftDownWasmCode<U>,
{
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
            <*mut T as SiftDownWasmCode<U>>::__sift_down(__first, __comp_ref, sift_down_n, start);
            start -= 1;
        }
    }
}

#[inline]
pub unsafe fn __make_heap_ref<T: Copy, U: Copy>(__first: *mut T, __last: *mut T, __comp: *mut U)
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

#[inline]
pub unsafe fn __make_heap_ptr_deque_iterator<T: Copy>(
    __first: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __last: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __comp: impl Fn(*const T, *const T) -> bool + Copy,
) where
    __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>: SiftDownTurbofanCompilationJob<T>,
{
    let __comp_ref = __comp;
    let n = deque::sub::<_, 64>(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            <__deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T> as SiftDownTurbofanCompilationJob<T>>::__sift_down(
                __first,
                __comp_ref,
                sift_down_n,
                start,
            );
            start -= 1;
        }
    }
}

#[inline]
pub unsafe fn __make_heap_ptr<T: Copy, U: Copy>(__first: *mut T, __last: *mut T, __comp: impl Fn(U, U) -> bool + Copy)
where
    *mut T: SiftDownI32<U> + SiftUpWasmCode<U>,
{
    let __comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            <*mut T as SiftDownI32<U>>::__sift_down(__first, __comp_ref, sift_down_n, start);
            start -= 1;
        }
        <*mut T as SiftUpWasmCode<U>>::__sift_up(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_ref_2<T: Copy, U: Copy>(__first: *mut T, __last: *mut T, __comp: *mut U)
where
    *mut T: SiftDownF64<U> + SiftUp<U>,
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
        <*mut T as SiftUp<U>>::__sift_up(__first, __last, __comp, n);
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __make_heap_ref_classic_alg_policy<T: Copy, U: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: *mut U,
) where
    UnalignedSlot<T>: Sub + SiftDownF64UnalignedSlot<U, N> + SiftUpUnalignedSlot<U, N>,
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
            <UnalignedSlot<T> as SiftDownF64UnalignedSlot<U, N>>::__sift_down(__first, comp_ref, sift_down_n, start);
            start -= 1;
        }
        <UnalignedSlot<T> as SiftUpUnalignedSlot<U, N>>::__sift_up(__first, __last, __comp, n);
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __make_heap_enum_index_comparator<T: Copy, U: Copy>(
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
            __sift_down_enum_index_comparator_assume_both_children::<_, U>(__first, comp_ref, sift_down_n, start);
            start -= 1;
        }
        __sift_up_enum_index_comparator::<_, U>(__first, __last, __comp, n);
    }
}

pub trait SiftUpWasmCode<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: impl Fn(T, T) -> bool + Copy, __len: isize);
}

pub trait SiftUp<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut T, __len: isize);
}

pub trait SiftUpUnalignedSlot<T, const N: usize>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut T, __len: i32);
}

pub trait SiftDownWasmCode<T>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: impl Fn(T, T) -> bool + Copy, __len: isize, __start: isize);
}

pub trait SiftDown<T>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: *mut T, __len: isize, __start: isize);
}

pub trait SiftDownTurbofanCompilationJob<T>: Sized {
    unsafe fn __sift_down(
        __first: Self,
        __comp: impl Fn(*const T, *const T) -> bool + Copy,
        __len: isize,
        __start: isize,
    );
}

pub trait SiftDownI32<T>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: impl Fn(T, T) -> bool + Copy, __len: isize, __start: isize);
}

pub trait SiftDownF64<T>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: *mut T, __len: isize, __start: isize);
}

pub trait SiftDownF64UnalignedSlot<T, const N: usize>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: *mut T, __len: i32, __start: i32);
}

#[inline]
pub unsafe fn max_with_comp<_Tp: Copy>(__a: *const _Tp, __b: *const _Tp, __comp: LessVoid) -> *const _Tp
where
    LessVoid: CallWithLhs<_Tp, _Tp, bool, _Tp, _Tp>,
{
    if <LessVoid as CallWithLhs<_Tp, _Tp, bool, _Tp, _Tp>>::call(__comp, *__a, *__b) { __b } else { __a }
}

#[inline]
pub unsafe fn max<_Tp: Copy>(__a: *const _Tp, __b: *const _Tp) -> *const _Tp
where
    LessVoid: CallWithLhs<_Tp, _Tp, bool, _Tp, _Tp>,
{
    max_with_comp(__a, __b, rt::zeroed!(LessVoid))
}

#[cfg(feature = "v8")]
pub trait CallWithValueAndValueAndValue: Sized {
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
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>: CallWithValueAndValueAndValue,
{
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if <InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M> as CallWithValueAndValueAndValue>::call(
                __comp, *__first, *i,
            ) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __max_element_void<T: Copy>(mut __first: *const T, __last: *const T, __comp: LessVoid) -> *const T
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(__comp, *__first, *i) {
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
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>: CallWithValueAndValueAndValue,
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

impl<T: Copy> MaxElement for *const T
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    #[inline(always)]
    unsafe fn __max_element(__first: Self, __last: Self, __comp: LessVoid) -> Self {
        __max_element_void::<T>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const CanonicalTypeIndex> as MaxElement: __max_element(__first: Self, __last: Self, __comp: LessVoid) -> Self = algorithm::__max_element);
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
    max_element_with_comp_void(__first, __last, rt::zeroed!(LessVoid))
}

#[inline]
pub unsafe fn min_with_comp<_Tp: Copy>(__a: *const _Tp, __b: *const _Tp, __comp: LessVoid) -> *const _Tp
where
    LessVoid: CallWithLhs<_Tp, _Tp, bool, _Tp, _Tp>,
{
    if <LessVoid as CallWithLhs<_Tp, _Tp, bool, _Tp, _Tp>>::call(__comp, *__b, *__a) { __b } else { __a }
}

#[inline]
pub unsafe fn min<_Tp: Copy>(__a: *const _Tp, __b: *const _Tp) -> *const _Tp
where
    LessVoid: CallWithLhs<_Tp, _Tp, bool, _Tp, _Tp>,
{
    min_with_comp(__a, __b, rt::zeroed!(LessVoid))
}

#[inline]
pub unsafe fn __min_element_usize<T: Copy>(
    mut __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    __comp: *mut T,
    __proj: *mut __identity,
) -> __wrap_iter<*mut usize>
where
    T: CallWithUsize,
{
    if eq_wrap_iter(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p = __wrap_iter::<*mut usize>::inc(&raw mut i) as *const __wrap_iter<*mut usize>;
        eq_wrap_iter(*p, __last)
    } {
        if rt::ok!(__invoke_usize_ref(
            __comp,
            *__invoke::<*mut usize, _, *mut usize, _>(*__proj, i.deref()),
            *__invoke::<*mut usize, _, *mut usize, _>(*__proj, __first.deref())
        )) {
            __first = i;
        }
    }
    __first
}

#[cfg(feature = "v8")]
rt::forward!(*const u8 as MinElement: __min_element(__first: Self, __last: Self, __comp: LessVoid, __proj: __identity) -> Self = __min_element_void);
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
    T: CallWithUsize,
{
    let mut proj: __identity = rt::zeroed!(__identity);
    rt::ok!(__min_element_usize(__first, __last, __comp, &raw mut proj))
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
    _Compare: CallWithUsize,
{
    rt::ok!(__min_element_lookup_callable_closure(__first, __last, &raw mut __comp))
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
    __equal_to: CallWithLhs<T, T, bool, T, T>,
{
    while __first1 != __last1 {
        if !__invoke_with_3_args::<_, T, T, bool, T, T>(
            __pred,
            *__invoke::<*const T, _, _, _>(__proj1, __first1),
            *__invoke::<*const T, _, _, _>(__proj2, __first2),
        ) {
            break;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    make_pair(__first1, __first2)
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
    __mismatch(__first1, __first1.offset(len), __first2, __pred, __proj1, __proj2)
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
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter(__first2),
        __unwrap_iter(__last2),
        __pred,
        proj,
        proj,
    );
    pair::with_u1(
        __rewrap_iter::<_, _, __unwrap_iter_impl<_InputIterator1>>(__first1, res.first),
        __rewrap_iter::<_, _, __unwrap_iter_impl<_InputIterator1>>(__first2, res.second),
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
    mismatch_with_pred::<_, T>(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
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
        T: OpAssign<*mut T, (), (), ()>,
    {
        while __first != __last {
            <T as OpAssign<*mut T, (), (), ()>>::op_assign(__result, IterOpsClassicAlgPolicy::__iter_move(__first));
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
            pair::assign_move_pair_move_2(__result, IterOpsClassicAlgPolicy::__iter_move(__first));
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
    pub unsafe fn call_ptr<T: Copy, U: Copy>(
        self,
        mut __first: reverse_iterator<*mut T>,
        __last: reverse_iterator<*mut T>,
        mut __result: reverse_iterator<U>,
    ) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<U>>
    where
        reverse_iterator<U>: Deref<*mut T, 0> + Inc,
    {
        while ne_2(__first, __last) {
            *<reverse_iterator<U> as Deref<*mut T, 0>>::deref(__result) =
                *IterOpsClassicAlgPolicy::__iter_move_2::<reverse_iterator<*mut T>, T>(__first);
            reverse_iterator::<*mut T>::inc_2(&raw mut __first);
            <reverse_iterator<U> as Inc>::inc(&raw mut __result);
        }
        __in_out_result::<reverse_iterator<*mut T>, reverse_iterator<U>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_pair_reverse_iterator<T: Copy, U: Copy, V: Copy>(
        self,
        mut __first: reverse_iterator<*mut pair<T, U>>,
        __last: reverse_iterator<*mut pair<T, U>>,
        mut __result: reverse_iterator<V>,
    ) -> __in_out_result<reverse_iterator<*mut pair<T, U>>, reverse_iterator<V>>
    where
        reverse_iterator<V>: Deref<*mut pair<T, U>, 0> + Inc,
    {
        while ne_2(__first, __last) {
            pair::assign_move(
                <reverse_iterator<V> as Deref<*mut pair<T, U>, 0>>::deref(__result),
                IterOpsClassicAlgPolicy::__iter_move_2::<reverse_iterator<*mut pair<T, U>>, pair<T, U>>(__first),
            );
            reverse_iterator::<*mut pair<T, U>>::inc_2(&raw mut __first);
            <reverse_iterator<V> as Inc>::inc(&raw mut __result);
        }
        __in_out_result::<reverse_iterator<*mut pair<T, U>>, reverse_iterator<V>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_string<T: Copy, U: Copy>(
        self,
        mut __first: *mut string,
        __last: *mut string,
        mut __result: insert_iterator<T, U>,
    ) -> __in_out_result<*mut string, insert_iterator<T, U>>
    where
        insert_iterator<T, U>: AssignString,
    {
        while __first != __last {
            <insert_iterator<T, U> as AssignString>::assign(
                insert_iterator::deref(&raw mut __result),
                IterOpsClassicAlgPolicy::__iter_move(__first),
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
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        while __first != __last {
            unique_ptr::<T, default_delete<T>>::assign_move_unique_ptr(
                __result,
                IterOpsClassicAlgPolicy::__iter_move(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut unique_ptr<T, default_delete<T>>, *mut unique_ptr<T, default_delete<T>>> {
            __in: __first,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_deque_iterator<T: Copy>(
        self,
        __first: __deque_iterator<T, *mut T, *mut *mut T>,
        __last: __deque_iterator<T, *mut T, *mut *mut T>,
        mut __result: __deque_iterator<T, *mut T, *mut *mut T>,
    ) -> __in_out_result<__deque_iterator<T, *mut T, *mut *mut T>, __deque_iterator<T, *mut T, *mut *mut T>>
    where
        __deque_iterator<T, *mut T, *mut *mut T>: ForEachSegment<T>,
        Self: CallWithFirst<
                *mut T,
                __deque_iterator<T, *mut T, *mut *mut T>,
                *mut T,
                __deque_iterator<T, *mut T, *mut *mut T>,
            >,
    {
        <__deque_iterator<T, *mut T, *mut *mut T> as ForEachSegment<T>>::__for_each_segment(__first, __last, {
            let __result = &raw mut __result;
            move |__lfirst: *mut T, __llast: *mut T| {
                *__result = __move_3::<
                    *mut T,
                    __deque_iterator<T, *mut T, *mut *mut T>,
                    *mut T,
                    __deque_iterator<T, *mut T, *mut *mut T>,
                    *mut T,
                    __deque_iterator<T, *mut T, *mut *mut T>,
                    UnwrapIterImplFalse<__deque_iterator<T, *mut T, *mut *mut T>>,
                    __unwrap_iter_impl<*mut T>,
                >(__lfirst, __llast, *__result)
                .__out;
            }
        });
        __in_out_result::<__deque_iterator<T, *mut T, *mut *mut T>, __deque_iterator<T, *mut T, *mut *mut T>> {
            __in: __last,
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
        __copy_trivial_impl(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ptr_ptr_2<_In: Copy, const N: usize>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_trivial_impl_2::<_, N>(__first, __last, __result)
    }
}

pub trait AssignString: Sized {
    unsafe fn assign(this: *mut Self, __value: *mut string) -> *mut Self;
}

impl<T: Copy> CallWithFirstMicrotaskQueue<*mut T, *mut T> for __move_impl
where
    T: OpAssign<*mut T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __first: *mut T, __last: *mut T, __result: *mut T) -> __in_out_result<*mut T, *mut T> {
        __move_impl::call::<T>(this, __first, __last, __result)
    }
}

impl<T: Copy, U: Copy> CallWithFirstMicrotaskQueue<reverse_iterator<*mut T>, reverse_iterator<U>> for __move_impl
where
    reverse_iterator<U>: Deref<*mut T, 0> + Inc,
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __first: reverse_iterator<*mut T>,
        __last: reverse_iterator<*mut T>,
        __result: reverse_iterator<U>,
    ) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<U>> {
        __move_impl::call_ptr::<T, U>(this, __first, __last, __result)
    }
}

impl<T: Copy, U: Copy> CallWithFirstMicrotaskQueue<*mut string, insert_iterator<T, U>> for __move_impl
where
    insert_iterator<T, U>: AssignString,
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __first: *mut string,
        __last: *mut string,
        __result: insert_iterator<T, U>,
    ) -> __in_out_result<*mut string, insert_iterator<T, U>> {
        __move_impl::call_string::<T, U>(this, __first, __last, __result)
    }
}

pub trait ForEachSegment<T>: Sized {
    unsafe fn __for_each_segment(__first: Self, __last: Self, __func: impl Fn(*mut T, *mut T) + Copy);
}

impl<T: Copy>
    CallWithFirst<
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
    > for __move_impl
where
    __deque_iterator<T, *mut T, *mut *mut T>: ForEachSegment<T>,
    Self: CallWithFirst<
            *mut T,
            __deque_iterator<T, *mut T, *mut *mut T>,
            *mut T,
            __deque_iterator<T, *mut T, *mut *mut T>,
        >,
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __first: __deque_iterator<T, *mut T, *mut *mut T>,
        __last: __deque_iterator<T, *mut T, *mut *mut T>,
        __result: __deque_iterator<T, *mut T, *mut *mut T>,
    ) -> __in_out_result<__deque_iterator<T, *mut T, *mut *mut T>, __deque_iterator<T, *mut T, *mut *mut T>> {
        __move_impl::call_deque_iterator::<T>(this, __first, __last, __result)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirst<*mut PairDefaultForegroundTaskRunnerNestability, __deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>, *mut PairDefaultForegroundTaskRunnerNestability, __deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>>: call(this: Self, __first: *mut PairDefaultForegroundTaskRunnerNestability, __last: *mut PairDefaultForegroundTaskRunnerNestability, __result: __deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>) -> InOutResultDefaultForegroundTaskRunnerNestabilityPtr = Self::call_ptr_default_foreground_task_runner_nestability);
#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirst<*mut *mut TurbofanCompilationJob, __deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob>, *mut *mut TurbofanCompilationJob, __deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob>>: call(this: Self, __first: *mut *mut TurbofanCompilationJob, __last: *mut *mut TurbofanCompilationJob, __result: __deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob>) -> InOutResultTurbofanCompilationJobPtrPtr = Self::call_ptr_turbofan_compilation_job);

impl<_In: Copy> CallWithFirst<*mut _In, *mut _In, _In, _In> for __move_impl {
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __move_impl::call_ptr_ptr::<_In>(this, __first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move<_InIter: Copy, _OutIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: CopyMoveUnwrapIters<_OutIter, __move_impl, T>,
{
    <_InIter as CopyMoveUnwrapIters<_OutIter, __move_impl, T>>::__copy_move_unwrap_iters(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ptr_ptr<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __copy_move_unwrap_iters::<__move_impl, _, _, _>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> __in_out_result<*mut T, *mut T>
where
    T: OpAssign<*mut T, (), (), ()>,
{
    __copy_move_unwrap_iters_ptr_ptr::<__move_impl, _>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_5<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl::<_, N>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_3<_InIter: Copy, _OutIter: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<T>,
    __move_impl: CallWithFirst<T, U, V, W>,
    X: Unwrap<_OutIter, U> + Rewrap<_OutIter, U>,
    Y: Rewrap<_InIter, T>,
{
    __copy_move_unwrap_iters_2::<__move_impl, _, _, T, U, V, W, X, Y>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2<_InIter: Copy, _OutIter: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<T>,
    __move_impl: CallWithFirstMicrotaskQueue<T, U>,
    V: Unwrap<_OutIter, U> + Rewrap<_OutIter, U>,
    W: Rewrap<_InIter, T>,
{
    __copy_move_unwrap_iters_classic_alg_policy::<_, _, T, U, V, W>(__first, __last, __result)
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
    __copy_move_unwrap_iters_pair_move_impl(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ptr_pair<T: Copy, U: Copy, V: Copy>(
    __first: reverse_iterator<*mut pair<T, U>>,
    __last: reverse_iterator<*mut pair<T, U>>,
    __result: reverse_iterator<V>,
) -> __in_out_result<reverse_iterator<*mut pair<T, U>>, reverse_iterator<V>>
where
    reverse_iterator<V>: Deref<*mut pair<T, U>, 0> + Inc,
{
    __copy_move_unwrap_iters_reverse_iterator(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_unique_ptr<T: Copy>(
    __first: *mut unique_ptr<T, default_delete<T>>,
    __last: *mut unique_ptr<T, default_delete<T>>,
    __result: *mut unique_ptr<T, default_delete<T>>,
) -> __in_out_result<*mut unique_ptr<T, default_delete<T>>, *mut unique_ptr<T, default_delete<T>>>
where
    T: Dtor<(), (), (), 0, 0, 0>,
{
    __copy_move_unwrap_iters_unique_ptr(__first, __last, __result)
}

#[inline]
pub unsafe fn move_<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __move::<_, _, *mut T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_ptr_ptr<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __move_ptr_ptr(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_ptr<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T
where
    T: OpAssign<*mut T, (), (), ()>,
{
    __move_4(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_ptr_2<T: Copy, const N: usize>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __move_5::<_, N>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_deque_iterator<T: Copy>(
    __first: __deque_iterator<T, *mut T, *mut *mut T>,
    __last: __deque_iterator<T, *mut T, *mut *mut T>,
    __result: __deque_iterator<T, *mut T, *mut *mut T>,
) -> __deque_iterator<T, *mut T, *mut *mut T>
where
    __deque_iterator<T, *mut T, *mut *mut T>: ForEachSegment<T>,
    __move_impl: CallWithFirst<
            *mut T,
            __deque_iterator<T, *mut T, *mut *mut T>,
            *mut T,
            __deque_iterator<T, *mut T, *mut *mut T>,
        >,
{
    __move_3::<
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        UnwrapIterImplFalse<__deque_iterator<T, *mut T, *mut *mut T>>,
        UnwrapIterImplFalse<__deque_iterator<T, *mut T, *mut *mut T>>,
    >(__first, __last, __result)
    .__out
}

#[inline]
pub unsafe fn move_string<T: Copy, U: Copy>(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __result: insert_iterator<T, U>,
) -> insert_iterator<T, U>
where
    insert_iterator<T, U>: AssignString,
{
    __move_2::<
        _,
        _,
        _,
        insert_iterator<T, U>,
        UnwrapIterImplFalse<insert_iterator<T, U>>,
        __unwrap_iter_impl<__wrap_iter<*mut string>>,
    >(__first, __last, __result)
    .__out
}

#[inline]
pub unsafe fn move_unique_ptr<T: Copy>(
    __first: *mut unique_ptr<T, default_delete<T>>,
    __last: *mut unique_ptr<T, default_delete<T>>,
    __result: *mut unique_ptr<T, default_delete<T>>,
) -> *mut unique_ptr<T, default_delete<T>>
where
    T: Dtor<(), (), (), 0, 0, 0>,
{
    __move_unique_ptr(__first, __last, __result).__out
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
        T: OpAssign<*mut T, (), (), ()>,
    {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            <T as OpAssign<*mut T, (), (), ()>>::op_assign(__result, a);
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
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            pair::assign_move_pair_move_2(__result, a);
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
        T: OpAssign<*mut T, (), (), ()>,
    {
        let mut last_iter: *mut T = IterOpsClassicAlgPolicy::next::<*mut T>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a = IterOpsClassicAlgPolicy::__iter_move::<T>({
                last_iter = last_iter.sub(1);
                last_iter
            });
            <T as OpAssign<*mut T, (), (), ()>>::op_assign(
                {
                    __result = __result.sub(1);
                    __result
                },
                a,
            );
        }
        __in_out_result::<*mut T, *mut T> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_deque_iterator<T: Copy>(
        self,
        __first: __deque_iterator<T, *mut T, *mut *mut T>,
        __last: __deque_iterator<T, *mut T, *mut *mut T>,
        mut __result: __deque_iterator<T, *mut T, *mut *mut T>,
    ) -> __in_out_result<__deque_iterator<T, *mut T, *mut *mut T>, __deque_iterator<T, *mut T, *mut *mut T>>
    where
        __deque_iterator<T, *mut T, *mut *mut T>: ForEachSegmentBackward<T>,
        Self: CallWithFirst<
                *mut T,
                __deque_iterator<T, *mut T, *mut *mut T>,
                *mut T,
                __deque_iterator<T, *mut T, *mut *mut T>,
            >,
    {
        <__deque_iterator<T, *mut T, *mut *mut T> as ForEachSegmentBackward<T>>::__for_each_segment_backward(
            __first,
            __last,
            {
                let __result = &raw mut __result;
                move |__lfirst: *mut T, __llast: *mut T| {
                    *__result = __move_backward_2::<
                        *mut T,
                        __deque_iterator<T, *mut T, *mut *mut T>,
                        *mut T,
                        __deque_iterator<T, *mut T, *mut *mut T>,
                        *mut T,
                        __deque_iterator<T, *mut T, *mut *mut T>,
                        UnwrapIterImplFalse<__deque_iterator<T, *mut T, *mut *mut T>>,
                        __unwrap_iter_impl<*mut T>,
                    >(__lfirst, __llast, *__result)
                    .__out;
                }
            },
        );
        __in_out_result::<__deque_iterator<T, *mut T, *mut *mut T>, __deque_iterator<T, *mut T, *mut *mut T>> {
            __in: __last,
            __out: __result,
        }
    }

    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_0<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_backward_trivial_impl(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_0_2<_In: Copy, const N: usize>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __copy_backward_trivial_impl_2::<_, N>(__first, __last, __result)
    }
}

impl<T: Copy> CallWithFirstMicrotaskQueue<*mut T, *mut T> for __move_backward_impl
where
    T: OpAssign<*mut T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(this: Self, __first: *mut T, __last: *mut T, __result: *mut T) -> __in_out_result<*mut T, *mut T> {
        __move_backward_impl::call::<T>(this, __first, __last, __result)
    }
}

pub trait ForEachSegmentBackward<T>: Sized {
    unsafe fn __for_each_segment_backward(__first: Self, __last: Self, __func: impl Fn(*mut T, *mut T) + Copy);
}

impl<T: Copy>
    CallWithFirst<
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
    > for __move_backward_impl
where
    __deque_iterator<T, *mut T, *mut *mut T>: ForEachSegmentBackward<T>,
    Self: CallWithFirst<
            *mut T,
            __deque_iterator<T, *mut T, *mut *mut T>,
            *mut T,
            __deque_iterator<T, *mut T, *mut *mut T>,
        >,
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __first: __deque_iterator<T, *mut T, *mut *mut T>,
        __last: __deque_iterator<T, *mut T, *mut *mut T>,
        __result: __deque_iterator<T, *mut T, *mut *mut T>,
    ) -> __in_out_result<__deque_iterator<T, *mut T, *mut *mut T>, __deque_iterator<T, *mut T, *mut *mut T>> {
        __move_backward_impl::call_deque_iterator::<T>(this, __first, __last, __result)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__move_backward_impl as CallWithFirst<*mut PairDefaultForegroundTaskRunnerNestability, __deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>, *mut PairDefaultForegroundTaskRunnerNestability, __deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>>: call(this: Self, __first: *mut PairDefaultForegroundTaskRunnerNestability, __last: *mut PairDefaultForegroundTaskRunnerNestability, __result: __deque_iterator<PairDefaultForegroundTaskRunnerNestability, *mut PairDefaultForegroundTaskRunnerNestability, *mut *mut PairDefaultForegroundTaskRunnerNestability>) -> InOutResultDefaultForegroundTaskRunnerNestabilityPtr = Self::call_deque_iterator_ptr_default_foreground_task_runner_nestability);
#[cfg(feature = "v8")]
rt::forward!(__move_backward_impl as CallWithFirst<*mut *mut TurbofanCompilationJob, __deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob>, *mut *mut TurbofanCompilationJob, __deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob>>: call(this: Self, __first: *mut *mut TurbofanCompilationJob, __last: *mut *mut TurbofanCompilationJob, __result: __deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob>) -> InOutResultTurbofanCompilationJobPtrPtr = Self::call_deque_iterator_ptr_turbofan_compilation_job);

impl<_In: Copy> CallWithFirst<*mut _In, *mut _In, _In, _In> for __move_backward_impl {
    #[inline(always)]
    unsafe fn call(
        this: Self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __move_backward_impl::call_0::<_In>(this, __first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_backward<_BidirectionalIterator1: Copy, T: Copy>(
    __first: _BidirectionalIterator1,
    __last: _BidirectionalIterator1,
    __result: _BidirectionalIterator1,
) -> __in_out_result<_BidirectionalIterator1, _BidirectionalIterator1>
where
    _BidirectionalIterator1: CopyMoveUnwrapIters<_BidirectionalIterator1, __move_backward_impl, T>,
{
    <_BidirectionalIterator1 as CopyMoveUnwrapIters<_BidirectionalIterator1, __move_backward_impl, T>>::__copy_move_unwrap_iters(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_3<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T>
where
    T: OpAssign<*mut T, (), (), ()>,
{
    __copy_move_unwrap_iters_ptr_ptr::<__move_backward_impl, _>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_ptr<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __copy_move_unwrap_iters::<__move_backward_impl, _, _, _>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_5<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_2::<_, N>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_2<
    _BidirectionalIterator1: Copy,
    _BidirectionalIterator2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    __first: _BidirectionalIterator1,
    __last: _BidirectionalIterator1,
    __result: _BidirectionalIterator2,
) -> __in_out_result<_BidirectionalIterator1, _BidirectionalIterator2>
where
    _BidirectionalIterator1: UnwrapRange<T>,
    __move_backward_impl: CallWithFirst<T, U, V, W>,
    X: Unwrap<_BidirectionalIterator2, U> + Rewrap<_BidirectionalIterator2, U>,
    Y: Rewrap<_BidirectionalIterator1, T>,
{
    __copy_move_unwrap_iters_2::<__move_backward_impl, _, _, T, U, V, W, X, Y>(__first, __last, __result)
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
    __copy_move_unwrap_iters_pair_move_backward_impl(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_4<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T>
where
    T: OpAssign<*mut T, (), (), ()>,
{
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __move_backward::<_, *mut T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward_ptr<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T
where
    T: OpAssign<*mut T, (), (), ()>,
{
    __move_backward_3(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward_ptr_ptr<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __move_backward_ptr(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward_ptr_3<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> *mut T {
    __move_backward_5::<_, N>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward_deque_iterator<T: Copy>(
    __first: __deque_iterator<T, *mut T, *mut *mut T>,
    __last: __deque_iterator<T, *mut T, *mut *mut T>,
    __result: __deque_iterator<T, *mut T, *mut *mut T>,
) -> __deque_iterator<T, *mut T, *mut *mut T>
where
    __deque_iterator<T, *mut T, *mut *mut T>: ForEachSegmentBackward<T>,
    __move_backward_impl: CallWithFirst<
            *mut T,
            __deque_iterator<T, *mut T, *mut *mut T>,
            *mut T,
            __deque_iterator<T, *mut T, *mut *mut T>,
        >,
{
    __move_backward_2::<
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        __deque_iterator<T, *mut T, *mut *mut T>,
        UnwrapIterImplFalse<__deque_iterator<T, *mut T, *mut *mut T>>,
        UnwrapIterImplFalse<__deque_iterator<T, *mut T, *mut *mut T>>,
    >(__first, __last, __result)
    .__out
}

#[inline]
pub unsafe fn move_backward_ptr_2<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T
where
    T: OpAssign<*mut T, (), (), ()>,
{
    __move_backward_4(__first, __last, __result).__out
}

#[inline]
pub unsafe fn none_of_wrap_iter<_Predicate: Copy, T: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    mut __pred: _Predicate,
) -> bool
where
    __wrap_iter<T>: EqString<T> + FindIfUsize<_Predicate, __identity, *mut _Predicate, *mut __identity>,
{
    let proj = rt::room!(__identity);
    !__any_of_2::<_, _, _, T>(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn none_of<T: Copy, U: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __pred: impl Fn(*const U) -> bool + Copy,
) -> bool
where
    __wrap_iter<T>: EqString<T> + Inc,
    T: InvokeString<*const U>,
{
    let proj = rt::room!(__identity);
    !__any_of_ptr_wrap_iter(__first, __last, __pred, proj)
}

pub trait CallWithValue<T>: Sized {
    unsafe fn call(this: Self, a: *const T, b: *const T) -> bool;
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
    __make_heap(__first, __middle, __comp);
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
pub unsafe fn __partial_sort_impl_fn_ptr<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> *mut T
where
    *mut T: SiftDown<Option<unsafe fn(*const T, *const T) -> bool>>
        + SortHeap<Option<unsafe fn(*const T, *const T) -> bool>>,
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(i, __first) {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(i, __first);
            <*mut T as SiftDown<Option<unsafe fn(*const T, *const T) -> bool>>>::__sift_down(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    <*mut T as SortHeap<Option<unsafe fn(*const T, *const T) -> bool>>>::__sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_fn_ptr_ptr<T: Copy>(
    __first: *mut *mut T,
    __middle: *mut *mut T,
    __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> *mut *mut T {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut *mut T>(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_fn_ptr_ptr(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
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
        + SiftUp<Option<unsafe fn(T, T) -> bool>>
        + FloydSiftDown<Option<unsafe fn(T, T) -> bool>>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    __make_heap_ref_2(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_fn_ptr_2(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_impl_fn_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __middle: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) -> UnalignedSlot<T>
where
    UnalignedSlot<T>: Sub,
{
    if __first.base.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref_classic_alg_policy::<_, _, N>(__first, __middle, __comp);
    let len = <UnalignedSlot<T> as Sub>::sub(__middle, __first);
    let mut i = __middle;
    while i.base.ne(__last.base) {
        if rt::known(*__comp)(i.deref().to_value(), __first.deref().to_value()) {
            IterOpsClassicAlgPolicy::iter_swap_ref(i, __first);
            __sift_down_fn_unaligned_slot_no_assume_both_children::<_, N>(__first, __comp, len, 0);
        }
        SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
    }
    __sort_heap_ref_unaligned_slot::<_, _, N>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_void_ptr<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut LessVoid,
) -> *mut T
where
    *mut T: SiftDown<LessVoid> + SortHeap<LessVoid>,
    LessVoid: CallWithLhs<T, T, bool, T, T>,
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *i, *__first) {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(i, __first);
            <*mut T as SiftDown<LessVoid>>::__sift_down(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    <*mut T as SortHeap<LessVoid>>::__sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_void_ptr_2<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut LessVoid,
) -> *mut T
where
    *mut T: SiftDown<LessVoid> + SortHeap<LessVoid>,
    LessVoid: CallWithLhs<*const T, *const T, bool, T, T>,
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__comp, i, __first) {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(i, __first);
            <*mut T as SiftDown<LessVoid>>::__sift_down(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    <*mut T as SortHeap<LessVoid>>::__sort_heap(__first, __middle, __comp);
    i
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_impl_void_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __middle: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: *mut LessVoid,
) -> UnalignedSlot<T>
where
    UnalignedSlot<T>: Sub,
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    if __first.base.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref_classic_alg_policy::<_, _, N>(__first, __middle, __comp);
    let len = <UnalignedSlot<T> as Sub>::sub(__middle, __first);
    let mut i = __middle;
    while i.base.ne(__last.base) {
        if (*__comp).call(i.deref(), __first.deref()) {
            IterOpsClassicAlgPolicy::iter_swap_ref(i, __first);
            __sift_down_void_no_assume_both_children_unaligned_slot::<_, N>(__first, __comp, len, 0);
        }
        SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
    }
    __sort_heap_ref_unaligned_slot::<_, _, N>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_ref<T: Copy, U: Copy>(
    __first: *mut *mut T,
    __middle: *mut *mut T,
    __last: *mut *mut T,
    __comp: *mut U,
) -> *mut *mut T
where
    *mut *mut T: SiftDown<U> + FloydSiftDown<U> + SiftUp<U>,
    U: CallWithValue<T>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut *mut T>(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if <U as CallWithValue<T>>::call(*__comp, *i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_ref(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_impl_enum_index_comparator<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) -> AtomicSlot
where
    Dictionary<T, U>: DetailsAt,
{
    if __first.base.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_enum_index_comparator::<_, U>(__first, __middle, __comp);
    let len = slots_atomic::sub(__middle, __first);
    let mut i = __middle;
    while i.base.ne(__last.base) {
        if EnumIndexComparator::<T>::call::<U>(__comp, i.deref().to_u32(), __first.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_enum_index_comparator_no_assume_both_children::<_, U>(__first, __comp, len, 0);
        }
        SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
    }
    __sort_heap_enum_index_comparator::<_, U>(__first, __middle, __comp);
    i
}

pub trait SortHeap<T>: Sized {
    unsafe fn __sort_heap(__first: Self, __last: Self, __comp: *mut T);
}

#[cfg(feature = "redline")]
rt::forward!(*mut *const Tunable as PartialSortImplWasmCode<*const Tunable>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(*const Tunable, *const Tunable) -> bool + Copy) -> Self = __partial_sort_impl_tunable);
#[cfg(feature = "redline")]
rt::forward!(*mut vector<usize, allocator<usize>> as PartialSortImpl<DataflowReducerReduceClosure>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut DataflowReducerReduceClosure) -> Self = __partial_sort_impl_reduce_closure);
#[cfg(feature = "v8")]
rt::forward!(*mut FastIterateArrayEntry as PartialSortImplWasmCode<FastIterateArrayEntry>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy) -> Self = __partial_sort_impl_fast_iterate_array_entry);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob> as PartialSortImplTurbofanCompilationJob<TurbofanCompilationJob>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(*const TurbofanCompilationJob, *const TurbofanCompilationJob) -> bool + Copy) -> Self = __partial_sort_impl_turbofan_compilation_job);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut DeoptimizationExit, *mut *mut DeoptimizationExit, *mut *mut *mut DeoptimizationExit> as PartialSortImplTurbofanCompilationJob<DeoptimizationExit>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(*const DeoptimizationExit, *const DeoptimizationExit) -> bool + Copy) -> Self = __partial_sort_impl_deoptimization_exit);
#[cfg(feature = "v8")]
rt::forward!(*mut *const TemplateHashMapEntryMap as PartialSortImplWasmCode<*const TemplateHashMapEntryMap>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(*const TemplateHashMapEntryMap, *const TemplateHashMapEntryMap) -> bool + Copy) -> Self = __partial_sort_impl_map);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as PartialSortImplWasmCode<usize>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(usize, usize) -> bool + Copy) -> Self = __partial_sort_impl_i32_i32_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, u32> as PartialSortImplWasmCode<pair<usize, u32>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy) -> Self = __partial_sort_impl_usize_pair);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<*const rt::c_void, *const rt::c_void> as PartialSortImpl<GetNodeBoundsClosure>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut GetNodeBoundsClosure) -> Self = __partial_sort_impl_void);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut BasePage as PartialSortImplWasmCode<*const BasePage>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(*const BasePage, *const BasePage) -> bool + Copy) -> Self = __partial_sort_impl_base_page);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, *mut NormalPage> as PartialSortImplWasmCode<pair<usize, *mut NormalPage>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(pair<usize, *mut NormalPage>, pair<usize, *mut NormalPage>) -> bool + Copy) -> Self = __partial_sort_impl_usize_pair_2);
#[cfg(feature = "v8")]
rt::forward!(*mut ObjectStatsObjectData as PartialSortImplWasmCode<*const ObjectStatsObjectData>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(*const ObjectStatsObjectData, *const ObjectStatsObjectData) -> bool + Copy) -> Self = __partial_sort_impl_object_data);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ControlNode as PartialSortImplWasmCode<*mut ControlNode>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(*mut ControlNode, *mut ControlNode) -> bool + Copy) -> Self = __partial_sort_impl_control_node);
#[cfg(feature = "v8")]
rt::forward!(*mut Handle<String> as PartialSortImplWasmCode<Handle<String>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(Handle<String>, Handle<String>) -> bool + Copy) -> Self = __partial_sort_impl_string);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut variables::Variable as PartialSortImplWasmCode<*mut variables::Variable>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(*mut variables::Variable, *mut variables::Variable) -> bool + Copy) -> Self = __partial_sort_impl_variable);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut Cluster as PartialSortImplWasmCode<*const Cluster>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(*const Cluster, *const Cluster) -> bool + Copy) -> Self = __partial_sort_impl_cluster);
#[cfg(feature = "v8")]
rt::forward!(*mut BuiltinDensitySlot as PartialSortImplWasmCode<BuiltinDensitySlot>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy) -> Self = __partial_sort_impl_builtin_density_slot);
#[cfg(feature = "v8")]
rt::forward!(*mut LiftoffStackSlotsSlot as PartialSortImplWasmCode<*const LiftoffStackSlotsSlot>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(*const LiftoffStackSlotsSlot, *const LiftoffStackSlotsSlot) -> bool + Copy) -> Self = __partial_sort_impl_liftoff_stack_slots_slot);
#[cfg(feature = "v8")]
rt::forward!(*mut unique_ptr<WasmCode, default_delete<WasmCode>> as PartialSortImplWasmCode<unique_ptr<WasmCode, default_delete<WasmCode>>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool + Copy) -> Self = algorithm::__partial_sort_impl_wasm_code);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as PartialSortImplWasmCode<u32>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(u32, u32) -> bool + Copy) -> Self = __partial_sort_impl_u32_u32);

#[cfg(feature = "v8")]
impl PartialSortImplWasmCode<*mut WasmCode> for *mut *mut WasmCode {
    #[inline(always)]
    unsafe fn __partial_sort_impl(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
    ) -> Self {
        __partial_sort_impl_wasm_code(__first, __middle, __last, __comp)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut StateTransition as PartialSortImplWasmCode<*const StateTransition>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy) -> Self = __partial_sort_impl_state_transition);
#[cfg(feature = "unittests")]
rt::forward!(*mut pair<string, *mut Regexp> as PartialSortImplWasmCode<*const pair<string, *mut Regexp>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy) -> Self = crate::test_::unittests::copies::lib::algorithm::__partial_sort_impl_string);
#[cfg(feature = "testing")]
rt::forward!(*mut InstructionStatisticsEntry as PartialSortImplWasmCode<InstructionStatisticsEntry>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy) -> Self = __partial_sort_impl_instruction_statistics_entry);
#[cfg(feature = "testing")]
rt::forward!(*mut pair<i32, i32> as PartialSortImplWasmCode<pair<i32, u32>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy) -> Self = __partial_sort_impl_i32);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as PartialSortImpl<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) -> Self = __partial_sort_impl_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as PartialSortImpl<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) -> Self = __partial_sort_impl_fn_ptr::<BreakLocation>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as PartialSortImpl<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) -> Self = __partial_sort_impl_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as PartialSortImpl<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) -> Self = __partial_sort_impl_fn_ptr::<NumberFormatSpan>);

impl<T: Copy> PartialSortImpl<Option<unsafe fn(*const T, *const T) -> bool>> for *mut *mut T {
    #[inline(always)]
    unsafe fn __partial_sort_impl(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    ) -> Self {
        __partial_sort_impl_fn_ptr_ptr::<T>(__first, __middle, __last, __comp)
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
impl<T: Copy, const N: usize> PartialSortImplUnalignedSlot<Option<unsafe fn(T, T) -> bool>, N> for UnalignedSlot<T>
where
    Self: Sub,
{
    #[inline(always)]
    unsafe fn __partial_sort_impl(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(T, T) -> bool>,
    ) -> Self {
        __partial_sort_impl_fn_unaligned_slot::<T, N>(__first, __middle, __last, __comp)
    }
}

#[cfg(feature = "testing")]
rt::forward!(*mut pair<u32, u32> as PartialSortImpl<Option<unsafe fn(usize, usize) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>) -> Self = __partial_sort_impl_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut f64 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_f64);
#[cfg(feature = "v8")]
rt::forward!(*mut f32 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_f32);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_i32_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut isize as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_isize);
#[cfg(feature = "v8")]
rt::forward!(*mut i16 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_i16);
#[cfg(feature = "v8")]
rt::forward!(*mut i8 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_i8);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_u8);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_u32_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) -> Self = __partial_sort_impl_usize_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_void_ptr::<*const CompilationDependency>);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_void_ptr::<pair<usize, usize>>);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_void_ptr::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_void_ptr::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_void_ptr::<*mut ObjectData>);
#[cfg(feature = "torque_base")]
rt::forward!(*mut ObjectSlotKind as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_void_ptr::<ObjectSlotKind>);
#[cfg(feature = "shell")]
rt::forward!(*mut pair<string, *mut Counter> as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_void_ptr_2::<pair<string, *mut Counter>>);
#[cfg(feature = "v8")]
rt::forward!(*mut string as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_void_ptr_2::<string>);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partial_sort_impl_void_ptr_2::<SharedFunctionInfoAndCount>);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> PartialSortImplUnalignedSlot<LessVoid, N> for UnalignedSlot<T>
where
    Self: Sub,
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    #[inline(always)]
    unsafe fn __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LessVoid) -> Self {
        __partial_sort_impl_void_unaligned_slot::<T, N>(__first, __middle, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut *mut Capture as PartialSortImpl<CaptureIndexLess>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut CaptureIndexLess) -> Self = __partial_sort_impl_ref::<Capture, CaptureIndexLess>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut LiveRange as PartialSortImpl<InactiveLiveRangeOrdering>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut InactiveLiveRangeOrdering) -> Self = __partial_sort_impl_ref::<LiveRange, InactiveLiveRangeOrdering>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut TopLevelLiveRange as PartialSortImpl<LiveRangeOrdering>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut LiveRangeOrdering) -> Self = __partial_sort_impl_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut LoopInfo as PartialSortImplLoopInfo<ProjectedPred>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut ProjectedPred) -> Self = __partial_sort_impl_loop_info);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as PartialSortImplLoopInfo<greater<i32>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut greater<i32>) -> Self = __partial_sort_impl_i32_i32_greater);

pub trait PartialSortImplWasmCode<T>: Sized {
    unsafe fn __partial_sort_impl(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: impl Fn(T, T) -> bool + Copy,
    ) -> Self;
}

pub trait PartialSortImpl<T>: Sized {
    unsafe fn __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut T) -> Self;
}

pub trait PartialSortImplTurbofanCompilationJob<T>: Sized {
    unsafe fn __partial_sort_impl(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: impl Fn(*const T, *const T) -> bool + Copy,
    ) -> Self;
}

pub trait PartialSortImplUnalignedSlot<T, const N: usize>: Sized {
    unsafe fn __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut T) -> Self;
}

pub trait PartialSortImplLoopInfo<T>: Sized {
    unsafe fn __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: *mut T) -> Self;
}

#[inline]
pub unsafe fn __partial_sort<T: Copy, U: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: impl Fn(U, U) -> bool + Copy,
) -> *mut T
where
    *mut T: PartialSortImplWasmCode<U>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    let last_iter = <*mut T as PartialSortImplWasmCode<U>>::__partial_sort_impl(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ref_classic_alg_policy_ptr<T: Copy, U: Copy>(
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

#[inline]
pub unsafe fn __partial_sort_ptr<T: Copy>(
    __first: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __middle: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __last: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __comp: impl Fn(*const T, *const T) -> bool + Copy,
) -> __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>
where
    __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>: PartialSortImplTurbofanCompilationJob<T>,
{
    if deque::eq(__first, __middle) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter = <__deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T> as PartialSortImplTurbofanCompilationJob<T>>::__partial_sort_impl(__first, __middle, __last, __comp);
    last_iter
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_ref_classic_alg_policy_unaligned_slot<T: Copy, U: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __middle: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: *mut U,
) -> UnalignedSlot<T>
where
    UnalignedSlot<T>: PartialSortImplUnalignedSlot<U, N>,
{
    if __first.base.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter = <UnalignedSlot<T> as PartialSortImplUnalignedSlot<U, N>>::__partial_sort_impl(
        __first, __middle, __last, __comp,
    );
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
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter = __partial_sort_impl_enum_index_comparator::<_, U>(__first, __middle, __last, __comp);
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
        return IterOpsRangeAlgPolicy::NEXT.call(__middle, __last);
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
    let original_last = IterOpsClassicAlgPolicy::next(__first, __sentinel);
    let mut last = original_last;
    loop {
        loop {
            if __first == last {
                return make_pair(__first, original_last);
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
                return make_pair(__first, original_last);
            }
            if __pred(*last) {
                break;
            }
        }
        IterOpsClassicAlgPolicy::iter_swap(__first, last);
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
pub unsafe fn __pop_heap_ptr_ptr<T: Copy, U: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: impl Fn(U, U) -> bool + Copy,
    __len: isize,
) where
    *mut T: FloydSiftDownWasmCode<U> + SiftUpWasmCode<U>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let __comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move(__first); // create a hole at __first
        let mut hole = <*mut T as FloydSiftDownWasmCode<U>>::__floyd_sift_down(__first, __comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *IterOpsClassicAlgPolicy::__iter_move(__last);
            hole = hole.add(1);
            *__last = top;
            <*mut T as SiftUpWasmCode<U>>::__sift_up(__first, hole, __comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_ptr_3<_Compare: Copy, T: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut _Compare,
    __len: isize,
) where
    T: rt::Destroy + NewWithZone<*mut T, (), false, (), (), false> + OpAssign<*mut T, (), (), ()>,
    *mut T: FloydSiftDownString<_Compare> + SiftUpUsizeVector<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(
            T,
            top = <T as NewWithZone<*mut T, (), false, (), (), false>>::new(IterOpsClassicAlgPolicy::__iter_move(
                __first
            ))
        ); // create a hole at __first
        let mut hole = <*mut T as FloydSiftDownString<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            <T as OpAssign<*mut T, (), (), ()>>::op_assign(hole, &raw mut top);
        } else {
            <T as OpAssign<*mut T, (), (), ()>>::op_assign(hole, IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            <T as OpAssign<*mut T, (), (), ()>>::op_assign(__last, &raw mut top);
            <*mut T as SiftUpUsizeVector<_Compare>>::__sift_up(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_deque_iterator<T: Copy>(
    __first: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    mut __last: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __comp: impl Fn(*const T, *const T) -> bool + Copy,
    __len: isize,
) where
    __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>:
        FloydSiftDownTurbofanCompilationJob<T> + SiftUpTurbofanCompilationJob<T>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let __comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move_2(__first); // create a hole at __first
        let mut hole = <__deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T> as FloydSiftDownTurbofanCompilationJob<T>>::__floyd_sift_down(__first, __comp_ref, __len);
        __deque_iterator::dec::<64>(&raw mut __last);
        if deque::eq(hole, __last) {
            *hole.deref() = top;
        } else {
            *hole.deref() = *IterOpsClassicAlgPolicy::__iter_move_2(__last);
            __deque_iterator::<*mut T, *mut *mut T, *mut *mut *mut T>::inc::<64>(&raw mut hole);
            *__last.deref() = top;
            <__deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T> as SiftUpTurbofanCompilationJob<T>>::__sift_up(
                __first,
                hole,
                __comp_ref,
                deque::sub::<_, 64>(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_ptr<T: Copy, U: Copy, V: Copy>(
    __first: *mut pair<T, U>,
    mut __last: *mut pair<T, U>,
    __comp: impl Fn(pair<T, V>, pair<T, V>) -> bool + Copy,
    __len: isize,
) where
    *mut pair<T, U>: FloydSiftDownUsize<T, V> + SiftUpUsize<T, V>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let __comp_ref = __comp;
    if __len > 1 {
        let mut top = *IterOpsClassicAlgPolicy::__iter_move(__first); // create a hole at __first
        let mut hole = <*mut pair<T, U> as FloydSiftDownUsize<T, V>>::__floyd_sift_down(__first, __comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair::assign_move(hole, &raw mut top);
        } else {
            pair::assign_move(hole, IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            pair::assign_move(__last, &raw mut top);
            <*mut pair<T, U> as SiftUpUsize<T, V>>::__sift_up(__first, hole, __comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_ptr_2<_Compare: Copy, T: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut _Compare,
    __len: isize,
) where
    *mut T: FloydSiftDownString<_Compare> + SiftUpVoid<_Compare>,
    T: OpAssign<*mut T, (), (), ()>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = *IterOpsClassicAlgPolicy::__iter_move(__first); // create a hole at __first
        let mut hole = <*mut T as FloydSiftDownString<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            <T as OpAssign<*mut T, (), (), ()>>::op_assign(hole, &raw mut top);
        } else {
            <T as OpAssign<*mut T, (), (), ()>>::op_assign(hole, IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            <T as OpAssign<*mut T, (), (), ()>>::op_assign(__last, &raw mut top);
            <*mut T as SiftUpVoid<_Compare>>::__sift_up(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap<_Compare: Copy, T: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut _Compare,
    __len: isize,
) where
    *mut T: FloydSiftDown<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move(__first); // create a hole at __first
        let mut hole = <*mut T as FloydSiftDown<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *IterOpsClassicAlgPolicy::__iter_move(__last);
            hole = hole.add(1);
            *__last = top;
            <*mut T as SiftUp<_Compare>>::__sift_up(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_unaligned_slot<_Compare: Copy, T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut _Compare,
    __len: i32,
) where
    UnalignedSlot<T>: FloydSiftDownUnalignedSlot<_Compare, N> + SiftUpUnalignedSlot<_Compare, N> + Sub,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_3(__first).to_value(); // create a hole at __first
        let mut hole =
            <UnalignedSlot<T> as FloydSiftDownUnalignedSlot<_Compare, N>>::__floyd_sift_down(__first, comp_ref, __len);
        SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>);
        if hole.base.eq(__last.base) {
            UnalignedSlotReference::assign_value(&mut hole.deref(), top);
        } else {
            UnalignedSlotReference::assign(&mut hole.deref(), IterOpsClassicAlgPolicy::__iter_move_3(__last));
            SlotBase::inc::<N>(&raw mut hole as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            UnalignedSlotReference::assign_value(&mut __last.deref(), top);
            <UnalignedSlot<T> as SiftUpUnalignedSlot<_Compare, N>>::__sift_up(
                __first,
                hole,
                comp_ref,
                <UnalignedSlot<T> as Sub>::sub(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_wrap_iter<_Compare: Copy, T: Copy>(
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
        let top = *IterOpsClassicAlgPolicy::__iter_move_2(__first); // create a hole at __first
        let mut hole = <__wrap_iter<*mut T> as FloydSiftDownRarityStateEntry<_Compare>>::__floyd_sift_down(
            __first, comp_ref, __len,
        );
        __wrap_iter::<*mut T>::dec(&raw mut __last);
        if eq_wrap_iter(hole, __last) {
            *hole.deref() = top;
        } else {
            *hole.deref() = *IterOpsClassicAlgPolicy::__iter_move_2(__last);
            __wrap_iter::<*mut T>::inc(&raw mut hole);
            *__last.deref() = top;
            <__wrap_iter<*mut T> as SiftUpRarityStateEntry<_Compare>>::__sift_up(
                __first,
                hole,
                comp_ref,
                sub_wrap_iter_ptr_ptr(hole, __first),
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
        let top = IterOpsClassicAlgPolicy::__iter_move_3(__first).to_u32(); // create a hole at __first
        let mut hole = __floyd_sift_down_enum_index_comparator::<_, U>(__first, comp_ref, __len);
        SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>);
        if hole.base.eq(__last.base) {
            AtomicSlotReference::assign_u32(&mut hole.deref(), top);
        } else {
            AtomicSlotReference::assign(&mut hole.deref(), IterOpsClassicAlgPolicy::__iter_move_3(__last));
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut hole as *mut SlotBase<AtomicSlot, u32, 4>);
            AtomicSlotReference::assign_u32(&mut __last.deref(), top);
            __sift_up_enum_index_comparator::<_, U>(__first, hole, comp_ref, slots_atomic::sub(hole, __first));
        }
    }
}

pub trait SiftUpUsizeVector<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut T, __len: isize);
}

pub trait SiftUpTurbofanCompilationJob<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: impl Fn(*const T, *const T) -> bool + Copy, __len: isize);
}

pub trait SiftUpUsize<T, U>: Sized {
    unsafe fn __sift_up(
        __first: Self,
        __last: Self,
        __comp: impl Fn(pair<T, U>, pair<T, U>) -> bool + Copy,
        __len: isize,
    );
}

pub trait SiftUpVoid<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut T, __len: isize);
}

pub trait SiftUpRarityStateEntry<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut T, __len: isize);
}

pub trait FloydSiftDownWasmCode<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: impl Fn(T, T) -> bool + Copy, __len: isize) -> Self;
}

pub trait FloydSiftDownString<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: *mut T, __len: isize) -> Self;
}

pub trait FloydSiftDownTurbofanCompilationJob<T>: Sized {
    unsafe fn __floyd_sift_down(
        __first: Self,
        __comp: impl Fn(*const T, *const T) -> bool + Copy,
        __len: isize,
    ) -> Self;
}

pub trait FloydSiftDownUsize<T, U>: Sized {
    unsafe fn __floyd_sift_down(
        __first: Self,
        __comp: impl Fn(pair<T, U>, pair<T, U>) -> bool + Copy,
        __len: isize,
    ) -> Self;
}

pub trait FloydSiftDown<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: *mut T, __len: isize) -> Self;
}

pub trait FloydSiftDownUnalignedSlot<T, const N: usize>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: *mut T, __len: i32) -> Self;
}

pub trait FloydSiftDownRarityStateEntry<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: *mut T, __len: isize) -> Self;
}

impl<T: Copy> PopHeap<less<T>> for __wrap_iter<*mut T>
where
    T: compare::Lt,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut less<T>, __len: isize) {
        __pop_heap_wrap_iter::<less<T>, T>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut *mut InliningTree> as PopHeap<TreeNodeOrdering>: __pop_heap(__first: Self, __last: Self, __comp: *mut TreeNodeOrdering, __len: isize) = __pop_heap_wrap_iter::<TreeNodeOrdering, *mut InliningTree>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut DelayedEntry> as PopHeap<DelayedEntryCompare>: __pop_heap(__first: Self, __last: Self, __comp: *mut DelayedEntryCompare, __len: isize) = __pop_heap_delayed_entry_compare);

pub trait PopHeap<_Compare>: Sized {
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: *mut _Compare, __len: isize);
}

#[inline]
pub unsafe fn pop_heap<_Compare: Copy, T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    mut __comp: _Compare,
) where
    __wrap_iter<*mut T>: PopHeap<_Compare>,
{
    let len = sub_wrap_iter_ptr_ptr(__last, __first);
    <__wrap_iter<*mut T> as PopHeap<_Compare>>::__pop_heap(__first, __last, &raw mut __comp, len);
}

impl<_Compare: Copy, T: Copy> queue::PopHeap<_Compare> for __wrap_iter<*mut T>
where
    Self: PopHeap<_Compare>,
{
    #[inline(always)]
    unsafe fn pop_heap(__first: Self, __last: Self, __comp: _Compare) {
        pop_heap::<_Compare, T>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut *mut MaglevCallSiteInfo as queue::PopHeap<MaglevCallSiteInfoCompare>: pop_heap(__first: Self, __last: Self, __comp: MaglevCallSiteInfoCompare) = algorithm::pop_heap);

pub trait CallWithLhsUnalignedSlotReference<_Up, _Tp>: Sized {
    unsafe fn call(this: LessVoid, __lhs: _Tp, __rhs: _Up) -> bool;
}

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
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move(ptr);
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
pub unsafe fn __sift_up_fn_ptr<T: Copy>(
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move(ptr);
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
pub unsafe fn __sift_up_fn_ptr_ptr<T: Copy>(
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move(ptr);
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move(ptr);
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
pub unsafe fn __sift_up_fn_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.base.add::<N>(__len as u32);
        if rt::known(*__comp)(
            ptr.deref().to_value(),
            (*SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref().to_value(),
        ) {
            let t = IterOpsClassicAlgPolicy::__iter_move_3(__last).to_value();
            loop {
                UnalignedSlotReference::assign(&mut __last.deref(), IterOpsClassicAlgPolicy::__iter_move_3(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.add::<N>(__len as u32);
                if !rt::known(*__comp)(ptr.deref().to_value(), t) {
                    break;
                }
            }
            UnalignedSlotReference::assign_value(&mut __last.deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_void_ptr<T: Copy>(__first: *mut T, mut __last: *mut T, __comp: *mut LessVoid, mut __len: isize)
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr as *const T;
        __last = __last.sub(1);
        let p_2 = __last as *const T;
        if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *p, *p_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !<LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_up_void_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut LessVoid,
    mut __len: i32,
) where
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.base.add::<N>(__len as u32);
        let a = ptr.deref();
        let a_2 = (*SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref();
        if (*__comp).call(a, a_2) {
            let t = IterOpsClassicAlgPolicy::__iter_move_3(__last).to_value();
            loop {
                UnalignedSlotReference::assign(&mut __last.deref(), IterOpsClassicAlgPolicy::__iter_move_3(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.add::<N>(__len as u32);
                if !<LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
                    *__comp,
                    ptr.deref(),
                    t,
                ) {
                    break;
                }
            }
            UnalignedSlotReference::assign_value(&mut __last.deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_less<T: Copy>(
    __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    __comp: *mut less<T>,
    mut __len: isize,
) where
    T: compare::Lt,
{
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.add(__len);
        let p = ptr.deref() as *const T;
        let p_2 = (*__wrap_iter::<*mut T>::dec(&raw mut __last)).deref() as *const T;
        if (*__comp).call(*p, *p_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_2(__last);
            loop {
                *__last.deref() = *IterOpsClassicAlgPolicy::__iter_move_2(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.add(__len);
                if !(*__comp).call(*ptr.deref(), t) {
                    break;
                }
            }
            *__last.deref() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_ref<T: Copy, U: Copy>(
    __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut U,
    mut __len: isize,
) where
    U: CallWithValue<T>,
{
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let a = *ptr as *const T;
        __last = __last.sub(1);
        let a_2 = *__last as *const T;
        if <U as CallWithValue<T>>::call(*__comp, a, a_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !<U as CallWithValue<T>>::call(*__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_up_enum_index_comparator<T: Copy, U: Copy>(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
    mut __len: i32,
) where
    Dictionary<T, U>: DetailsAt,
{
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(__len as u32);
        if EnumIndexComparator::<T>::call::<U>(
            __comp,
            ptr.deref().to_u32(),
            (*SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>))
                .deref()
                .to_u32(),
        ) {
            let t = IterOpsClassicAlgPolicy::__iter_move_3(__last).to_u32();
            loop {
                AtomicSlotReference::assign(&mut __last.deref(), IterOpsClassicAlgPolicy::__iter_move_3(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(__len as u32);
                if !EnumIndexComparator::<T>::call::<U>(__comp, ptr.deref().to_u32(), t) {
                    break;
                }
            }
            AtomicSlotReference::assign_u32(&mut __last.deref(), t);
        }
    }
}

#[cfg(feature = "redline")]
rt::forward!(*mut *const Tunable as SiftUpWasmCode<*const Tunable>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(*const Tunable, *const Tunable) -> bool + Copy, __len: isize) = __sift_up_tunable);
#[cfg(feature = "redline")]
rt::forward!(*mut vector<usize, allocator<usize>> as SiftUpUsizeVector<DataflowReducerReduceClosure>: __sift_up(__first: Self, __last: Self, __comp: *mut DataflowReducerReduceClosure, __len: isize) = __sift_up_reduce_closure);
#[cfg(feature = "v8")]
rt::forward!(*mut FastIterateArrayEntry as SiftUpWasmCode<FastIterateArrayEntry>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy, __len: isize) = __sift_up_fast_iterate_array_entry);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob> as SiftUpTurbofanCompilationJob<TurbofanCompilationJob>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(*const TurbofanCompilationJob, *const TurbofanCompilationJob) -> bool + Copy, __len: isize) = __sift_up_turbofan_compilation_job);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut DeoptimizationExit, *mut *mut DeoptimizationExit, *mut *mut *mut DeoptimizationExit> as SiftUpTurbofanCompilationJob<DeoptimizationExit>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(*const DeoptimizationExit, *const DeoptimizationExit) -> bool + Copy, __len: isize) = __sift_up_deoptimization_exit);
#[cfg(feature = "v8")]
rt::forward!(*mut *const TemplateHashMapEntryMap as SiftUpWasmCode<*const TemplateHashMapEntryMap>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(*const TemplateHashMapEntryMap, *const TemplateHashMapEntryMap) -> bool + Copy, __len: isize) = __sift_up_map);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as SiftUpWasmCode<usize>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(usize, usize) -> bool + Copy, __len: isize) = __sift_up_i32_i32_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, u32> as SiftUpUsize<usize, u32>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy, __len: isize) = __sift_up_usize_pair_usize);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<*const rt::c_void, *const rt::c_void> as SiftUpVoid<GetNodeBoundsClosure>: __sift_up(__first: Self, __last: Self, __comp: *mut GetNodeBoundsClosure, __len: isize) = __sift_up_void);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut BasePage as SiftUpWasmCode<*const BasePage>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(*const BasePage, *const BasePage) -> bool + Copy, __len: isize) = __sift_up_base_page);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, *mut NormalPage> as SiftUpUsize<usize, *mut NormalPage>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(pair<usize, *mut NormalPage>, pair<usize, *mut NormalPage>) -> bool + Copy, __len: isize) = __sift_up_usize_pair_usize_2);
#[cfg(feature = "v8")]
rt::forward!(*mut ObjectStatsObjectData as SiftUpWasmCode<*const ObjectStatsObjectData>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(*const ObjectStatsObjectData, *const ObjectStatsObjectData) -> bool + Copy, __len: isize) = __sift_up_object_data);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ControlNode as SiftUpWasmCode<*mut ControlNode>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(*mut ControlNode, *mut ControlNode) -> bool + Copy, __len: isize) = __sift_up_control_node);
#[cfg(feature = "v8")]
rt::forward!(*mut Handle<String> as SiftUpWasmCode<Handle<String>>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(Handle<String>, Handle<String>) -> bool + Copy, __len: isize) = __sift_up_string);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut variables::Variable as SiftUpWasmCode<*mut variables::Variable>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(*mut variables::Variable, *mut variables::Variable) -> bool + Copy, __len: isize) = __sift_up_variable);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut Cluster as SiftUpWasmCode<*const Cluster>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(*const Cluster, *const Cluster) -> bool + Copy, __len: isize) = __sift_up_cluster);
#[cfg(feature = "v8")]
rt::forward!(*mut BuiltinDensitySlot as SiftUpWasmCode<BuiltinDensitySlot>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy, __len: isize) = __sift_up_builtin_density_slot);
#[cfg(feature = "v8")]
rt::forward!(*mut LiftoffStackSlotsSlot as SiftUpWasmCode<*const LiftoffStackSlotsSlot>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(*const LiftoffStackSlotsSlot, *const LiftoffStackSlotsSlot) -> bool + Copy, __len: isize) = __sift_up_liftoff_stack_slots_slot);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as SiftUpWasmCode<u32>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(u32, u32) -> bool + Copy, __len: isize) = __sift_up_u32_u32);

#[cfg(feature = "v8")]
impl SiftUpWasmCode<*mut WasmCode> for *mut *mut WasmCode {
    #[inline(always)]
    unsafe fn __sift_up(
        __first: Self,
        __last: Self,
        __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
        __len: isize,
    ) {
        __sift_up_wasm_code(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "testing")]
rt::forward!(*mut InstructionStatisticsEntry as SiftUpWasmCode<InstructionStatisticsEntry>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy, __len: isize) = __sift_up_instruction_statistics_entry);
#[cfg(feature = "testing")]
rt::forward!(*mut pair<i32, i32> as SiftUpUsize<i32, u32>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy, __len: isize) = __sift_up_i32);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as SiftUp<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>, __len: isize) = __sift_up_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as SiftUp<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>, __len: isize) = __sift_up_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as SiftUp<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>, __len: isize) = __sift_up_fn_ptr::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as SiftUpVoid<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>, __len: isize) = __sift_up_break_location);

impl<T: Copy> SiftUp<Option<unsafe fn(*const T, *const T) -> bool>> for *mut *mut T {
    #[inline(always)]
    unsafe fn __sift_up(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
        __len: isize,
    ) {
        __sift_up_fn_ptr_ptr::<T>(__first, __last, __comp, __len)
    }
}

rt::forward!(*mut f64 as SiftUp<Option<unsafe fn(f64, f64) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(f64, f64) -> bool>, __len: isize) = __sift_up::<f64>);
rt::forward!(*mut f32 as SiftUp<Option<unsafe fn(f32, f32) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(f32, f32) -> bool>, __len: isize) = __sift_up::<f32>);
rt::forward!(*mut i32 as SiftUp<Option<unsafe fn(i32, i32) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i32, i32) -> bool>, __len: isize) = __sift_up::<i32>);
rt::forward!(*mut isize as SiftUp<Option<unsafe fn(isize, isize) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(isize, isize) -> bool>, __len: isize) = __sift_up::<isize>);
rt::forward!(*mut i16 as SiftUp<Option<unsafe fn(i16, i16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i16, i16) -> bool>, __len: isize) = __sift_up::<i16>);
rt::forward!(*mut i8 as SiftUp<Option<unsafe fn(i8, i8) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(i8, i8) -> bool>, __len: isize) = __sift_up::<i8>);
rt::forward!(*mut u8 as SiftUp<Option<unsafe fn(u8, u8) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u8, u8) -> bool>, __len: isize) = __sift_up::<u8>);
rt::forward!(*mut u32 as SiftUp<Option<unsafe fn(u32, u32) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u32, u32) -> bool>, __len: isize) = __sift_up::<u32>);
rt::forward!(*mut usize as SiftUp<Option<unsafe fn(usize, usize) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: isize) = __sift_up::<usize>);
rt::forward!(*mut u16 as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up::<u16>);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> SiftUpUnalignedSlot<Option<unsafe fn(T, T) -> bool>, N> for UnalignedSlot<T> {
    #[inline(always)]
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(T, T) -> bool>, __len: i32) {
        __sift_up_fn_unaligned_slot::<T, N>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "testing")]
rt::forward!(*mut pair<u32, u32> as SiftUpVoid<Option<unsafe fn(usize, usize) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: isize) = __sift_up_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut f64 as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_f64);
#[cfg(feature = "v8")]
rt::forward!(*mut f32 as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_f32);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_i32_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut isize as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_isize);
#[cfg(feature = "v8")]
rt::forward!(*mut i16 as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_i16);
#[cfg(feature = "v8")]
rt::forward!(*mut i8 as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_i8);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_u8);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_u32_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) = __sift_up_usize_ptr);

impl<T: Copy> SiftUp<LessVoid> for *mut T
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    #[inline(always)]
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: isize) {
        __sift_up_void_ptr::<T>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as SiftUpVoid<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: isize) = __sift_up_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(*mut string as SiftUpUsizeVector<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: isize) = __sift_up_string_2);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as SiftUpVoid<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: isize) = __sift_up_shared_function_info_and_count);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> SiftUpUnalignedSlot<LessVoid, N> for UnalignedSlot<T>
where
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    #[inline(always)]
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut LessVoid, __len: i32) {
        __sift_up_void_unaligned_slot::<T, N>(__first, __last, __comp, __len)
    }
}

impl<T: Copy> SiftUpRarityStateEntry<less<T>> for __wrap_iter<*mut T>
where
    T: compare::Lt,
{
    #[inline(always)]
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: *mut less<T>, __len: isize) {
        __sift_up_less::<T>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut *mut Capture as SiftUp<CaptureIndexLess>: __sift_up(__first: Self, __last: Self, __comp: *mut CaptureIndexLess, __len: isize) = __sift_up_ref::<Capture, CaptureIndexLess>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut LiveRange as SiftUp<InactiveLiveRangeOrdering>: __sift_up(__first: Self, __last: Self, __comp: *mut InactiveLiveRangeOrdering, __len: isize) = __sift_up_ref::<LiveRange, InactiveLiveRangeOrdering>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut TopLevelLiveRange as SiftUp<LiveRangeOrdering>: __sift_up(__first: Self, __last: Self, __comp: *mut LiveRangeOrdering, __len: isize) = __sift_up_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut MaglevCallSiteInfo as SiftUp<MaglevCallSiteInfoCompare>: __sift_up(__first: Self, __last: Self, __comp: *mut MaglevCallSiteInfoCompare, __len: isize) = __sift_up_maglev_call_site_info);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut *mut InliningTree> as SiftUpRarityStateEntry<TreeNodeOrdering>: __sift_up(__first: Self, __last: Self, __comp: *mut TreeNodeOrdering, __len: isize) = __sift_up_inlining_tree);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut DelayedEntry> as SiftUpRarityStateEntry<DelayedEntryCompare>: __sift_up(__first: Self, __last: Self, __comp: *mut DelayedEntryCompare, __len: isize) = __sift_up_delayed_entry);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as SiftUp<greater<i32>>: __sift_up(__first: Self, __last: Self, __comp: *mut greater<i32>, __len: isize) = __sift_up_i32_i32_greater);

#[inline]
pub unsafe fn __push_heap<_Compare: Copy, T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __comp: *mut _Compare,
) where
    __wrap_iter<*mut T>: SiftUpRarityStateEntry<_Compare>,
{
    let len = sub_wrap_iter_ptr_ptr(__last, __first);
    <__wrap_iter<*mut T> as SiftUpRarityStateEntry<_Compare>>::__sift_up(__first, __last, __comp, len);
}

impl<_Compare: Copy, T: Copy> PushHeap<_Compare> for __wrap_iter<*mut T>
where
    Self: SiftUpRarityStateEntry<_Compare>,
{
    #[inline(always)]
    unsafe fn __push_heap(__first: Self, __last: Self, __comp: *mut _Compare) {
        __push_heap::<_Compare, T>(__first, __last, __comp)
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
        self.call_ptr(BEGIN.call(__range), END.call(__range), __value)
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
    pub unsafe fn call<_Comp: Copy, _Proj: Copy, T: Copy>(
        self,
        __r: *mut ZoneVector<T>,
        mut __comp: _Comp,
        mut __proj: _Proj,
    ) -> *mut T
    where
        Self: SortFnImpl<T, _Comp, _Proj, *mut T>,
    {
        <Self as SortFnImpl<T, _Comp, _Proj, *mut T>>::__sort_fn_impl(
            BEGIN.call_3::<_, *mut T, T>(__r),
            END.call_3::<_, *mut T, T>(__r),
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
    __first = find_wrap_iter(__first, __last, __value);
    if !eq_wrap_iter(__first, __last) {
        let mut i = __first;
        while !eq_wrap_iter(*__wrap_iter::<*mut *mut T>::inc(&raw mut i), __last) {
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
    __first = find_if(__first, __last, __pred);
    if !eq_wrap_iter(__first, __last) {
        let mut i = __first;
        while !eq_wrap_iter(*__wrap_iter::<*mut f64>::inc(&raw mut i), __last) {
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
    __first = find_if(__first, __last, __pred);
    if !eq_wrap_iter(__first, __last) {
        let mut i = __first;
        while !eq_wrap_iter(*__wrap_iter::<*mut f32>::inc(&raw mut i), __last) {
            if !__pred(*i.deref()) {
                *__first.deref() = *i.deref();
                __wrap_iter::<*mut f32>::inc(&raw mut __first);
            }
        }
    }
    __first
}

#[cfg(feature = "v8")]
impl RemoveIf<f64> for __wrap_iter<*mut f64> {
    #[inline(always)]
    unsafe fn remove_if(__first: Self, __last: Self, __pred: impl Fn(f64) -> bool + Copy) -> Self {
        remove_if(__first, __last, __pred)
    }
}

#[cfg(feature = "v8")]
impl RemoveIf<f32> for __wrap_iter<*mut f32> {
    #[inline(always)]
    unsafe fn remove_if(__first: Self, __last: Self, __pred: impl Fn(f32) -> bool + Copy) -> Self {
        remove_if_f32(__first, __last, __pred)
    }
}

#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut BuiltinFunction> as RemoveIfBuiltinFunction<*const BuiltinFunction>: remove_if(__first: Self, __last: Self, __pred: impl Fn(*const BuiltinFunction) -> bool + Copy) -> Self = remove_if_builtin_function);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut *mut LargePage> as RemoveIfBuiltinFunction<*mut LargePage>: remove_if(__first: Self, __last: Self, __pred: impl Fn(*mut LargePage) -> bool + Copy) -> Self = remove_if_large_page);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut PooledVirtualMemory> as crate::lib::vector::RemoveIf<*mut PooledVirtualMemory>: remove_if(__first: Self, __last: Self, __pred: impl Fn(*mut PooledVirtualMemory) -> bool + Copy) -> Self = remove_if_pooled_virtual_memory);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut PooledPage> as crate::lib::vector::RemoveIf<*mut PooledPage>: remove_if(__first: Self, __last: Self, __pred: impl Fn(*mut PooledPage) -> bool + Copy) -> Self = remove_if_pooled_page);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut WeakScriptHandle> as crate::lib::vector::RemoveIf<*const WeakScriptHandle>: remove_if(__first: Self, __last: Self, __pred: impl Fn(*const WeakScriptHandle) -> bool + Copy) -> Self = remove_if_weak_script_handle);

#[inline]
pub unsafe fn replace(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __old_value: *const i8,
    __new_value: *const i8,
) {
    while !eq_wrap_iter(__first, __last) {
        if *__first.deref() == *__old_value {
            *__first.deref() = *__new_value;
        }
        __wrap_iter::<*mut i8>::inc(&raw mut __first);
    }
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
pub unsafe fn __reverse_impl_ptr_2<T: Copy>(
    mut __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    p3: random_access_iterator_tag,
) where
    IterOpsClassicAlgPolicy: IterSwapMut<__wrap_iter<*mut T>, *mut __wrap_iter<*mut T>, *mut __wrap_iter<*mut T>>,
{
    if !eq_wrap_iter(__first, __last) {
        while lt_strong_ordering(
            {
                let p = __wrap_iter::<*mut T>::dec(&raw mut __last) as *const __wrap_iter<*mut T>;
                cmp_ptr(__first, *p)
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

#[inline]
pub unsafe fn __reverse_impl_ptr<T: Copy>(
    mut __first: __wrap_iter<*mut T>,
    mut __last: __wrap_iter<*mut T>,
    p3: random_access_iterator_tag,
) where
    IterOpsClassicAlgPolicy: IterSwapMut<__wrap_iter<*mut T>, *mut __wrap_iter<*mut T>, *mut __wrap_iter<*mut T>>,
{
    if !eq_wrap_iter(__first, __last) {
        while lt_strong_ordering_2(
            {
                let p = __wrap_iter::<*mut T>::dec(&raw mut __last) as *const __wrap_iter<*mut T>;
                cmp_ptr(__first, *p)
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
pub unsafe fn __reverse_impl_unaligned_slot<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    p3: random_access_iterator_tag,
) {
    if __first.base.ne(__last.base) {
        while {
            let a = (*SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>)).base;
            __first.base.lt(a)
        } {
            IterOpsClassicAlgPolicy::iter_swap_ref(__first, __last);
            SlotBase::inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>);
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
        __reverse_impl_ptr::<T>(__first, __last, p3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> ReverseImpl<N> for UnalignedSlot<T> {
    #[inline(always)]
    unsafe fn __reverse_impl(__first: Self, __last: Self, p3: random_access_iterator_tag) {
        __reverse_impl_unaligned_slot::<T, N>(__first, __last, p3)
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
pub unsafe fn __reverse_ptr___wrap_iter<T: Copy>(__first: __wrap_iter<*mut T>, __last: __wrap_iter<*mut T>)
where
    IterOpsClassicAlgPolicy: IterSwapMut<__wrap_iter<*mut T>, *mut __wrap_iter<*mut T>, *mut __wrap_iter<*mut T>>,
{
    __reverse_impl_ptr_2(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn reverse<_BidirectionalIterator: Copy, const N: usize>(
    __first: _BidirectionalIterator,
    __last: _BidirectionalIterator,
) where
    _BidirectionalIterator: ReverseImpl<N>,
{
    __reverse::<_, N>(__first, __last);
}

#[inline]
pub unsafe fn reverse_ptr___wrap_iter<T: Copy>(__first: __wrap_iter<*mut T>, __last: __wrap_iter<*mut T>)
where
    IterOpsClassicAlgPolicy: IterSwapMut<__wrap_iter<*mut T>, *mut __wrap_iter<*mut T>, *mut __wrap_iter<*mut T>>,
{
    __reverse_ptr___wrap_iter(__first, __last);
}

#[inline]
pub unsafe fn __rotate_left<T: Copy>(__first: *mut T, __last: *mut T) -> *mut T {
    let tmp = *IterOpsClassicAlgPolicy::__iter_move(__first);
    let lm1 = __move::<_, _, *mut T>(IterOpsClassicAlgPolicy::next_mut(__first, 1), __last, __first).__out;
    *lm1 = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_left_ptr___wrap_iter<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
) -> __wrap_iter<*mut T> {
    let tmp = *IterOpsClassicAlgPolicy::__iter_move_2(__first);
    let lm1 =
        __move_3::<_, _, _, _, _, _, __unwrap_iter_impl<__wrap_iter<*mut T>>, __unwrap_iter_impl<__wrap_iter<*mut T>>>(
            IterOpsClassicAlgPolicy::next_mut(__first, 1),
            __last,
            __first,
        )
        .__out;
    *lm1.deref() = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_right<T: Copy>(__first: *mut T, __last: *mut T) -> *mut T {
    let lm1 = IterOpsClassicAlgPolicy::prev(__last, 1);
    let tmp = *IterOpsClassicAlgPolicy::__iter_move(lm1);
    let fp1 = __move_backward::<_, *mut T>(__first, lm1, __last).__out;
    *__first = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_right_ptr___wrap_iter<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
) -> __wrap_iter<*mut T> {
    let lm1 = IterOpsClassicAlgPolicy::prev(__last, 1);
    let tmp = *IterOpsClassicAlgPolicy::__iter_move_2(lm1);
    let fp1 = __move_backward_2::<
        _,
        _,
        _,
        _,
        _,
        _,
        __unwrap_iter_impl<__wrap_iter<*mut T>>,
        __unwrap_iter_impl<__wrap_iter<*mut T>>,
    >(__first, lm1, __last)
    .__out;
    *__first.deref() = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_forward<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut pair<T, U>>,
    mut __middle: __wrap_iter<*mut pair<T, U>>,
    __last: __wrap_iter<*mut pair<T, U>>,
) -> __wrap_iter<*mut pair<T, U>>
where
    IterOpsClassicAlgPolicy:
        IterSwapMut<__wrap_iter<*mut pair<T, U>>, *mut __wrap_iter<*mut pair<T, U>>, *mut __wrap_iter<*mut pair<T, U>>>,
{
    let mut i = __middle;
    loop {
        <IterOpsClassicAlgPolicy as IterSwapMut<
            __wrap_iter<*mut pair<T, U>>,
            *mut __wrap_iter<*mut pair<T, U>>,
            *mut __wrap_iter<*mut pair<T, U>>,
        >>::iter_swap(__first, i);
        __wrap_iter::<*mut pair<T, U>>::inc(&raw mut __first);
        if eq_wrap_iter(*__wrap_iter::<*mut pair<T, U>>::inc(&raw mut i), __last) {
            break;
        }
        if eq_wrap_iter(__first, __middle) {
            __middle = i;
        }
    }
    let r = __first;
    if !eq_wrap_iter(__first, __middle) {
        i = __middle;
        loop {
            <IterOpsClassicAlgPolicy as IterSwapMut<
                __wrap_iter<*mut pair<T, U>>,
                *mut __wrap_iter<*mut pair<T, U>>,
                *mut __wrap_iter<*mut pair<T, U>>,
            >>::iter_swap(__first, i);
            __wrap_iter::<*mut pair<T, U>>::inc(&raw mut __first);
            if eq_wrap_iter(*__wrap_iter::<*mut pair<T, U>>::inc(&raw mut i), __last) {
                if eq_wrap_iter(__first, __middle) {
                    break;
                }
                i = __middle;
            } else if eq_wrap_iter(__first, __middle) {
                __middle = i;
            }
        }
    }
    r
}

impl<T: Copy, U: Copy> RotateForward for __wrap_iter<*mut pair<T, U>>
where
    IterOpsClassicAlgPolicy: IterSwapMut<Self, *mut Self, *mut Self>,
{
    #[inline(always)]
    unsafe fn __rotate_forward(__first: Self, __middle: Self, __last: Self) -> Self {
        __rotate_forward::<T, U>(__first, __middle, __last)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut pair<i32, *mut maglev_ir::Node> as RotateForward: __rotate_forward(__first: Self, __middle: Self, __last: Self) -> Self = algorithm::__rotate_forward);

#[inline]
pub unsafe fn __rotate_random_access<T: Copy>(mut __first: *mut T, __middle: *mut T, __sent: *mut T) -> *mut T {
    let mut left = IterOpsClassicAlgPolicy::distance(__first, __middle);
    let mut right = IterOpsClassicAlgPolicy::distance(__middle, __sent);
    let last = __first.offset(right);
    let mut min_len = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges_ptr(__first, __first.offset(left), __first.offset(left));
                __first = __first.offset(left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges_ptr(__first.offset(left.wrapping_sub(right)), __first.offset(left), __first.offset(left));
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
    let mut left = IterOpsClassicAlgPolicy::distance(__first, __middle);
    let mut right = IterOpsClassicAlgPolicy::distance(__middle, __sent);
    let last = __first.add(right);
    let mut min_len = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges(__first, __first.add(left), __first.add(left));
                __wrap_iter::<*mut T>::add_assign(&raw mut __first, left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges(__first.add(left.wrapping_sub(right)), __first.add(left), __first.add(left));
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

pub trait RotateForward: Sized {
    unsafe fn __rotate_forward(__first: Self, __middle: Self, __last: Self) -> Self;
}

#[inline]
pub unsafe fn __rotate_impl_ptr<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    p4: random_access_iterator_tag,
) -> *mut T {
    if IterOpsClassicAlgPolicy::next_mut(__first, 1) == __middle {
        return __rotate_left(__first, __last);
    }
    if IterOpsClassicAlgPolicy::next_mut(__middle, 1) == __last {
        return __rotate_right(__first, __last);
    }
    __rotate_random_access(__first, __middle, __last)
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
    if eq_wrap_iter(IterOpsClassicAlgPolicy::next_mut(__first, 1), __middle) {
        return __rotate_left_ptr___wrap_iter(__first, __last);
    }
    if eq_wrap_iter(IterOpsClassicAlgPolicy::next_mut(__middle, 1), __last) {
        return __rotate_right_ptr___wrap_iter(__first, __last);
    }
    __rotate_random_access_ptr___wrap_iter(__first, __middle, __last)
}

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
    IterOpsClassicAlgPolicy: IterSwapMut<Self, *mut Self, *mut Self>,
{
    #[inline(always)]
    unsafe fn __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self {
        __rotate_impl_2::<__wrap_iter<*mut pair<T, U>>>(__first, __middle, __last, p4)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut pair<i32, *mut maglev_ir::Node> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl_2::<*mut pair<i32, *mut maglev_ir::Node>>);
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
    let last_iter = IterOpsClassicAlgPolicy::next(__middle, __last);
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
    let last_iter = IterOpsClassicAlgPolicy::next(__middle, __last);
    if eq_wrap_iter(__first, __middle) {
        return pair::with_u1(last_iter, last_iter);
    }
    if eq_wrap_iter(__middle, __last) {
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
    IterOpsClassicAlgPolicy: IterSwapMut<Self, *mut Self, *mut Self>,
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
    __rotate_ptr(__first, __middle, __last).first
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
    __equal_to: CallWithLhs<T, T, bool, T, T>,
{
    let s = __first1.add(__size1).sub(__size2.wrapping_sub(1)); // Start of pattern match can't go beyond here
    loop {
        loop {
            if eq_wrap_iter_wrap_iter(__first1, s) {
                IterOpsClassicAlgPolicy::__advance_to(&raw mut __first1, __last1);
                return make_pair(__first1, __first1);
            }
            if __invoke_with_3_args::<_, T, T, bool, T, T>(
                *__pred,
                *__invoke::<*const T, _, _, _>(*__proj1, __first1.deref()),
                *__invoke::<*const T, _, _, _>(*__proj2, __first2),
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
                return make_pair(__first1, __first1.add(__size2));
            }
            __wrap_iter::<*const T>::inc(&raw mut m1); // no need to check range on __m1 because __s guarantees we have enough source
            if !__invoke_with_3_args::<_, T, T, bool, T, T>(
                *__pred,
                *__invoke::<*const T, _, _, _>(*__proj1, m1.deref()),
                *__invoke::<*const T, _, _, _>(*__proj2, m2),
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
    __equal_to: CallWithLhs<T, T, bool, T, T>,
{
    let size2: isize = rt::ptr_diff(__last2, __first2);
    if size2 == 0 {
        return make_pair(__first1, __first1);
    }
    let size1 = sub_wrap_iter(__last1, __first1);
    if size1 < size2 {
        return make_pair(__last1, __last1);
    }
    __search_random_access_impl(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[cfg(feature = "v8")]
rt::forward!(*const i8 as SearchImpl<*mut i8>: __search_impl(__first1: Self, __last1: Self, __first2: *mut i8, __last2: *mut i8, __pred: *mut __equal_to, __proj1: *mut __identity, __proj2: *mut __identity) -> pair<*const i8, *const i8> = algorithm::__search_impl);
#[cfg(feature = "testing")]
rt::forward!(__wrap_iter<*const i8> as SearchImpl<*mut i8>: __search_impl(__first1: Self, __last1: Self, __first2: *mut i8, __last2: *mut i8, __pred: *mut __equal_to, __proj1: *mut __identity, __proj2: *mut __identity) -> pair<__wrap_iter<*const i8>, __wrap_iter<*const i8>> = crate::test_::common::copies::lib::algorithm::__search_impl);

impl<T: Copy> SearchImpl<*const T> for __wrap_iter<*const T>
where
    __equal_to: CallWithLhs<T, T, bool, T, T>,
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
    search_with_pred(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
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
    __set_intersection(__first1, __last1, __first2, __last2, __result, &mut rt::zeroed!(LessVoid)).__out
}

#[cfg(feature = "v8")]
pub unsafe fn __shuffle<T: Copy, U: Copy, V: Copy>(
    mut __first: __wrap_iter<*mut T>,
    __last_sentinel: __wrap_iter<*mut T>,
    __g: *mut U,
) -> __wrap_iter<*mut T>
where
    __independent_bits_engine<U, usize, V>: Construct<U> + random::Call<usize>,
    IterOpsClassicAlgPolicy: IterSwapMut<__wrap_iter<*mut T>, *mut __wrap_iter<*mut T>, __wrap_iter<*mut T>>,
{
    let original_last = IterOpsClassicAlgPolicy::next(__first, __last_sentinel);
    let mut last = original_last;
    let mut d = sub_wrap_iter_ptr_ptr(last, __first);
    if d > 1 {
        let mut uid = uniform_int_distribution::<isize>::new();
        __wrap_iter::<*mut T>::dec(&raw mut last);
        d = d.wrapping_sub(1);
        while lt_strong_ordering_2(cmp_ptr(__first, last), CmpUnspecifiedParam { _empty: 0 }) {
            let i = uniform_int_distribution::<isize>::call_value::<_, V>(
                &raw mut uid,
                __g,
                &uniform_int_distribution_param_type::new(0, d),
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
pub unsafe fn shuffle<T: Copy, U: Copy, V: Copy>(__first: __wrap_iter<*mut T>, __last: __wrap_iter<*mut T>, __g: *mut U)
where
    __independent_bits_engine<U, usize, V>: Construct<U> + random::Call<usize>,
    IterOpsClassicAlgPolicy: IterSwapMut<__wrap_iter<*mut T>, *mut __wrap_iter<*mut T>, __wrap_iter<*mut T>>,
{
    __shuffle::<_, _, V>(__first, __last, __g);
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
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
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
pub unsafe fn __sift_down_fn_ptr<T: Copy>(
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
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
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
pub unsafe fn __sift_down_fn_ptr_ptr<T: Copy>(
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
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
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
pub unsafe fn __sift_down_fn_ptr_2<T: Copy>(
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
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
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
pub unsafe fn __sift_down_fn_unaligned_slot_no_assume_both_children<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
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
        && rt::known(*__comp)(__first.index(child).to_value(), __first.index(child.wrapping_add(1)).to_value())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.index(child).to_value(), __first.index(__start).to_value()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = IterOpsClassicAlgPolicy::__iter_move_3(__first.base.add::<N>(__start as u32)).to_value();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlotReference::assign(
            &mut __first.index(__start),
            IterOpsClassicAlgPolicy::__iter_move_3(__first.base.add::<N>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.index(child).to_value(), __first.index(child.wrapping_add(1)).to_value())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.index(child).to_value(), top) {
            break;
        }
    }
    UnalignedSlotReference::assign_value(&mut __first.index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_void_no___assume_both_children_ptr<T: Copy>(
    __first: *mut T,
    __comp: *mut LessVoid,
    __len: isize,
    mut __start: isize,
) where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(
            *__comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(
                *__comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_void_no_assume_both_children_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __comp: *mut LessVoid,
    __len: i32,
    mut __start: i32,
) where
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && (*__comp).call(__first.index(child), __first.index(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call(__first.index(child), __first.index(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = IterOpsClassicAlgPolicy::__iter_move_3(__first.base.add::<N>(__start as u32)).to_value();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlotReference::assign(
            &mut __first.index(__start),
            IterOpsClassicAlgPolicy::__iter_move_3(__first.base.add::<N>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call(__first.index(child), __first.index(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if <LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
            *__comp,
            __first.index(child),
            top,
        ) {
            break;
        }
    }
    UnalignedSlotReference::assign_value(&mut __first.index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_ref<T: Copy, U: Copy>(__first: *mut *mut T, __comp: *mut U, __len: isize, mut __start: isize)
where
    U: CallWithValue<T>,
{
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && <U as CallWithValue<T>>::call(*__comp, *__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if <U as CallWithValue<T>>::call(*__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && <U as CallWithValue<T>>::call(*__comp, *__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if <U as CallWithValue<T>>::call(*__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_enum_index_comparator_no_assume_both_children<T: Copy, U: Copy>(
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
    let top =
        IterOpsClassicAlgPolicy::__iter_move_3(__first.base.add::<{ SLOT_DATA_SIZE_U32 }>(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlotReference::assign(
            &mut __first.index(__start),
            IterOpsClassicAlgPolicy::__iter_move_3(__first.base.add::<{ SLOT_DATA_SIZE_U32 }>(child as u32)),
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
    let top = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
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
pub unsafe fn __sift_down_fn_unaligned_slot_assume_both_children<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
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
    child = child.wrapping_add(rt::known(*__comp)(
        __first.index(child).to_value(),
        __first.index(child.wrapping_add(1)).to_value(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(__first.index(child).to_value(), __first.index(__start).to_value()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = IterOpsClassicAlgPolicy::__iter_move_3(__first.base.add::<N>(__start as u32)).to_value();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlotReference::assign(
            &mut __first.index(__start),
            IterOpsClassicAlgPolicy::__iter_move_3(__first.base.add::<N>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.index(child).to_value(),
            __first.index(child.wrapping_add(1)).to_value(),
        ) as i32);
        // check if we are in heap-order
        if rt::known(*__comp)(__first.index(child).to_value(), top) {
            break;
        }
    }
    UnalignedSlotReference::assign_value(&mut __first.index(__start), top);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_void_assume_both_children<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __comp: *mut LessVoid,
    __len: i32,
    mut __start: i32,
) where
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).call(__first.index(child), __first.index(child.wrapping_add(1))) as i32);
    // check if we are in heap-order
    if (*__comp).call(__first.index(child), __first.index(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = IterOpsClassicAlgPolicy::__iter_move_3(__first.base.add::<N>(__start as u32)).to_value();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlotReference::assign(
            &mut __first.index(__start),
            IterOpsClassicAlgPolicy::__iter_move_3(__first.base.add::<N>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).call(__first.index(child), __first.index(child.wrapping_add(1))) as i32);
        // check if we are in heap-order
        if <LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
            *__comp,
            __first.index(child),
            top,
        ) {
            break;
        }
    }
    UnalignedSlotReference::assign_value(&mut __first.index(__start), top);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_enum_index_comparator_assume_both_children<T: Copy, U: Copy>(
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
    let top =
        IterOpsClassicAlgPolicy::__iter_move_3(__first.base.add::<{ SLOT_DATA_SIZE_U32 }>(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlotReference::assign(
            &mut __first.index(__start),
            IterOpsClassicAlgPolicy::__iter_move_3(__first.base.add::<{ SLOT_DATA_SIZE_U32 }>(child as u32)),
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
rt::forward!(*mut *const Tunable as SiftDownWasmCode<*const Tunable>: __sift_down(__first: Self, __comp: impl Fn(*const Tunable, *const Tunable) -> bool + Copy, __len: isize, __start: isize) = __sift_down_tunable);
#[cfg(feature = "redline")]
rt::forward!(*mut vector<usize, allocator<usize>> as SiftDown<DataflowReducerReduceClosure>: __sift_down(__first: Self, __comp: *mut DataflowReducerReduceClosure, __len: isize, __start: isize) = __sift_down_reduce_closure);
#[cfg(feature = "v8")]
rt::forward!(*mut FastIterateArrayEntry as SiftDownWasmCode<FastIterateArrayEntry>: __sift_down(__first: Self, __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy, __len: isize, __start: isize) = __sift_down_fast_iterate_array_entry);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob> as SiftDownTurbofanCompilationJob<TurbofanCompilationJob>: __sift_down(__first: Self, __comp: impl Fn(*const TurbofanCompilationJob, *const TurbofanCompilationJob) -> bool + Copy, __len: isize, __start: isize) = __sift_down_turbofan_compilation_job);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut DeoptimizationExit, *mut *mut DeoptimizationExit, *mut *mut *mut DeoptimizationExit> as SiftDownTurbofanCompilationJob<DeoptimizationExit>: __sift_down(__first: Self, __comp: impl Fn(*const DeoptimizationExit, *const DeoptimizationExit) -> bool + Copy, __len: isize, __start: isize) = __sift_down_deoptimization_exit);
#[cfg(feature = "v8")]
rt::forward!(*mut *const TemplateHashMapEntryMap as SiftDownWasmCode<*const TemplateHashMapEntryMap>: __sift_down(__first: Self, __comp: impl Fn(*const TemplateHashMapEntryMap, *const TemplateHashMapEntryMap) -> bool + Copy, __len: isize, __start: isize) = __sift_down_map);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, u32> as SiftDownWasmCode<pair<usize, u32>>: __sift_down(__first: Self, __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy, __len: isize, __start: isize) = __sift_down_usize_pair_usize);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<*const rt::c_void, *const rt::c_void> as SiftDown<GetNodeBoundsClosure>: __sift_down(__first: Self, __comp: *mut GetNodeBoundsClosure, __len: isize, __start: isize) = __sift_down_void);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut BasePage as SiftDownWasmCode<*const BasePage>: __sift_down(__first: Self, __comp: impl Fn(*const BasePage, *const BasePage) -> bool + Copy, __len: isize, __start: isize) = __sift_down_base_page);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, *mut NormalPage> as SiftDownWasmCode<pair<usize, *mut NormalPage>>: __sift_down(__first: Self, __comp: impl Fn(pair<usize, *mut NormalPage>, pair<usize, *mut NormalPage>) -> bool + Copy, __len: isize, __start: isize) = __sift_down_usize_pair_usize_2);
#[cfg(feature = "v8")]
rt::forward!(*mut ObjectStatsObjectData as SiftDownWasmCode<*const ObjectStatsObjectData>: __sift_down(__first: Self, __comp: impl Fn(*const ObjectStatsObjectData, *const ObjectStatsObjectData) -> bool + Copy, __len: isize, __start: isize) = __sift_down_object_data);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ControlNode as SiftDownWasmCode<*mut ControlNode>: __sift_down(__first: Self, __comp: impl Fn(*mut ControlNode, *mut ControlNode) -> bool + Copy, __len: isize, __start: isize) = __sift_down_control_node);
#[cfg(feature = "v8")]
rt::forward!(*mut Handle<String> as SiftDownWasmCode<Handle<String>>: __sift_down(__first: Self, __comp: impl Fn(Handle<String>, Handle<String>) -> bool + Copy, __len: isize, __start: isize) = __sift_down_string);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut variables::Variable as SiftDownWasmCode<*mut variables::Variable>: __sift_down(__first: Self, __comp: impl Fn(*mut variables::Variable, *mut variables::Variable) -> bool + Copy, __len: isize, __start: isize) = __sift_down_variable);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut Cluster as SiftDownWasmCode<*const Cluster>: __sift_down(__first: Self, __comp: impl Fn(*const Cluster, *const Cluster) -> bool + Copy, __len: isize, __start: isize) = __sift_down_cluster);
#[cfg(feature = "v8")]
rt::forward!(*mut BuiltinDensitySlot as SiftDownWasmCode<BuiltinDensitySlot>: __sift_down(__first: Self, __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy, __len: isize, __start: isize) = __sift_down_builtin_density_slot);
#[cfg(feature = "v8")]
rt::forward!(*mut LiftoffStackSlotsSlot as SiftDownWasmCode<*const LiftoffStackSlotsSlot>: __sift_down(__first: Self, __comp: impl Fn(*const LiftoffStackSlotsSlot, *const LiftoffStackSlotsSlot) -> bool + Copy, __len: isize, __start: isize) = __sift_down_liftoff_stack_slots_slot);
#[cfg(feature = "v8")]
rt::forward!(*mut unique_ptr<WasmCode, default_delete<WasmCode>> as SiftDownWasmCode<unique_ptr<WasmCode, default_delete<WasmCode>>>: __sift_down(__first: Self, __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool + Copy, __len: isize, __start: isize) = algorithm::__sift_down_wasm_code);

#[cfg(feature = "v8")]
impl SiftDownWasmCode<*mut WasmCode> for *mut *mut WasmCode {
    #[inline(always)]
    unsafe fn __sift_down(
        __first: Self,
        __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
        __len: isize,
        __start: isize,
    ) {
        __sift_down_wasm_code(__first, __comp, __len, __start)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut StateTransition as SiftDownWasmCode<*const StateTransition>: __sift_down(__first: Self, __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy, __len: isize, __start: isize) = __sift_down_state_transition);
#[cfg(feature = "unittests")]
rt::forward!(*mut pair<string, *mut Regexp> as SiftDownWasmCode<*const pair<string, *mut Regexp>>: __sift_down(__first: Self, __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy, __len: isize, __start: isize) = crate::test_::unittests::copies::lib::algorithm::__sift_down_string);
#[cfg(feature = "testing")]
rt::forward!(*mut InstructionStatisticsEntry as SiftDownWasmCode<InstructionStatisticsEntry>: __sift_down(__first: Self, __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy, __len: isize, __start: isize) = __sift_down_instruction_statistics_entry);
#[cfg(feature = "testing")]
rt::forward!(*mut pair<i32, i32> as SiftDownWasmCode<pair<i32, u32>>: __sift_down(__first: Self, __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy, __len: isize, __start: isize) = __sift_down_i32);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as SiftDown<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>, __len: isize, __start: isize) = __sift_down_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as SiftDown<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>, __len: isize, __start: isize) = __sift_down_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as SiftDown<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>, __len: isize, __start: isize) = __sift_down_fn_ptr::<NumberFormatSpan>);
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
        __sift_down_fn_ptr_ptr::<T>(__first, __comp, __len, __start)
    }
}

#[cfg(feature = "testing")]
rt::forward!(*mut pair<u32, u32> as SiftDown<Option<unsafe fn(usize, usize) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: isize, __start: isize) = __sift_down_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_void_no___assume_both_children_ptr::<*const CompilationDependency>);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_void_no___assume_both_children_ptr::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_void_no___assume_both_children_ptr::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_void_no___assume_both_children_ptr::<*mut ObjectData>);
#[cfg(feature = "torque_base")]
rt::forward!(*mut ObjectSlotKind as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_void_no___assume_both_children_ptr::<ObjectSlotKind>);
#[cfg(feature = "shell")]
rt::forward!(*mut pair<string, *mut Counter> as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = crate::src::d8::copies::lib::algorithm::__sift_down);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(*mut string as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_string_2);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: *mut LessVoid, __len: isize, __start: isize) = __sift_down_shared_function_info_and_count);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut Capture as SiftDown<CaptureIndexLess>: __sift_down(__first: Self, __comp: *mut CaptureIndexLess, __len: isize, __start: isize) = __sift_down_ref::<Capture, CaptureIndexLess>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut LiveRange as SiftDown<InactiveLiveRangeOrdering>: __sift_down(__first: Self, __comp: *mut InactiveLiveRangeOrdering, __len: isize, __start: isize) = __sift_down_ref::<LiveRange, InactiveLiveRangeOrdering>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut TopLevelLiveRange as SiftDown<LiveRangeOrdering>: __sift_down(__first: Self, __comp: *mut LiveRangeOrdering, __len: isize, __start: isize) = __sift_down_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut MaglevCallSiteInfo as SiftDown<MaglevCallSiteInfoCompare>: __sift_down(__first: Self, __comp: *mut MaglevCallSiteInfoCompare, __len: isize, __start: isize) = __sift_down_maglev_call_site_info);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as SiftDownI32<usize>: __sift_down(__first: Self, __comp: impl Fn(usize, usize) -> bool + Copy, __len: isize, __start: isize) = __sift_down_i32_i32_ptr_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as SiftDownI32<u32>: __sift_down(__first: Self, __comp: impl Fn(u32, u32) -> bool + Copy, __len: isize, __start: isize) = __sift_down_u32_assume_both_children_u32);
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
impl<T: Copy, const N: usize> SiftDownF64UnalignedSlot<Option<unsafe fn(T, T) -> bool>, N> for UnalignedSlot<T> {
    #[inline(always)]
    unsafe fn __sift_down(__first: Self, __comp: *mut Option<unsafe fn(T, T) -> bool>, __len: i32, __start: i32) {
        __sift_down_fn_unaligned_slot_assume_both_children::<T, N>(__first, __comp, __len, __start)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut f64 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_f64_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut f32 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_f32_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_i32_fn_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut isize as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_isize_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut i16 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_i16_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut i8 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_i8_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_u8_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_u32_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize, __start: isize) = __sift_down_usize_ptr_assume_both_children);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> SiftDownF64UnalignedSlot<LessVoid, N> for UnalignedSlot<T>
where
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    #[inline(always)]
    unsafe fn __sift_down(__first: Self, __comp: *mut LessVoid, __len: i32, __start: i32) {
        __sift_down_void_assume_both_children::<T, N>(__first, __comp, __len, __start)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut LoopInfo as SiftDown<ProjectedPred>: __sift_down(__first: Self, __comp: *mut ProjectedPred, __len: isize, __start: isize) = __sift_down_loop_info);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as SiftDownF64<greater<i32>>: __sift_down(__first: Self, __comp: *mut greater<i32>, __len: isize, __start: isize) = __sift_down_i32_i32_greater_assume_both_children);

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
        *hole = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_fn_ptr<T: Copy>(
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
        *hole = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_fn_ptr_ptr<T: Copy>(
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
        *hole = *IterOpsClassicAlgPolicy::__iter_move(child_i);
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
        *hole = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __floyd_sift_down_fn_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
    __len: i32,
) -> UnalignedSlot<T> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase::add_assign::<N>(
            &raw mut child_i as *mut SlotBase<UnalignedSlot<T>, T, 1>,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(child_i.deref().to_value(), child_i.base.add::<N>(1).deref().to_value())
        {
            // right-child exists and is greater than left-child
            SlotBase::inc::<N>(&raw mut child_i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlotReference::assign(&mut hole.deref(), IterOpsClassicAlgPolicy::__iter_move_3(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_void_ptr<T: Copy>(__first: *mut T, __comp: *mut LessVoid, __len: isize) -> *mut T
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_void_ptr_2<T: Copy>(__first: *mut T, __comp: *mut LessVoid, __len: isize) -> *mut T
where
    LessVoid: CallWithLhs<*const T, *const T, bool, T, T>,
    T: OpAssign<*mut T, (), (), ()>,
{
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__comp, child_i, child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        <T as OpAssign<*mut T, (), (), ()>>::op_assign(hole, IterOpsClassicAlgPolicy::__iter_move(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __floyd_sift_down_void_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __comp: *mut LessVoid,
    __len: i32,
) -> UnalignedSlot<T>
where
    UnalignedSlotReference<T>: Lt,
{
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase::add_assign::<N>(
            &raw mut child_i as *mut SlotBase<UnalignedSlot<T>, T, 1>,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call(child_i.deref(), child_i.base.add::<N>(1).deref()) {
            // right-child exists and is greater than left-child
            SlotBase::inc::<N>(&raw mut child_i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlotReference::assign(&mut hole.deref(), IterOpsClassicAlgPolicy::__iter_move_3(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_less<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __comp: *mut less<T>,
    __len: isize,
) -> __wrap_iter<*mut T>
where
    T: compare::Lt,
{
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter::<*mut T>::add_assign(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call(*child_i.deref(), *child_i.add(1).deref()) {
            // right-child exists and is greater than left-child
            __wrap_iter::<*mut T>::inc(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.deref() = *IterOpsClassicAlgPolicy::__iter_move_2(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_ref<T: Copy, U: Copy>(__first: *mut *mut T, __comp: *mut U, __len: isize) -> *mut *mut T
where
    U: CallWithValue<T>,
{
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && <U as CallWithValue<T>>::call(*__comp, *child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __floyd_sift_down_enum_index_comparator<T: Copy, U: Copy>(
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
        SlotBase::add_assign::<{ SLOT_DATA_SIZE_U32 }>(
            &raw mut child_i as *mut SlotBase<AtomicSlot, u32, 4>,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && EnumIndexComparator::<T>::call::<U>(
                __comp,
                child_i.deref().to_u32(),
                child_i.base.add::<{ SLOT_DATA_SIZE_U32 }>(1).deref().to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut child_i as *mut SlotBase<AtomicSlot, u32, 4>);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        AtomicSlotReference::assign(&mut hole.deref(), IterOpsClassicAlgPolicy::__iter_move_3(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[cfg(feature = "redline")]
rt::forward!(*mut *const Tunable as FloydSiftDownWasmCode<*const Tunable>: __floyd_sift_down(__first: Self, __comp: impl Fn(*const Tunable, *const Tunable) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_tunable);
#[cfg(feature = "redline")]
rt::forward!(*mut vector<usize, allocator<usize>> as FloydSiftDownString<DataflowReducerReduceClosure>: __floyd_sift_down(__first: Self, __comp: *mut DataflowReducerReduceClosure, __len: isize) -> Self = __floyd_sift_down_reduce_closure);
#[cfg(feature = "v8")]
rt::forward!(*mut FastIterateArrayEntry as FloydSiftDownWasmCode<FastIterateArrayEntry>: __floyd_sift_down(__first: Self, __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_fast_iterate_array_entry);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob> as FloydSiftDownTurbofanCompilationJob<TurbofanCompilationJob>: __floyd_sift_down(__first: Self, __comp: impl Fn(*const TurbofanCompilationJob, *const TurbofanCompilationJob) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_turbofan_compilation_job);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut DeoptimizationExit, *mut *mut DeoptimizationExit, *mut *mut *mut DeoptimizationExit> as FloydSiftDownTurbofanCompilationJob<DeoptimizationExit>: __floyd_sift_down(__first: Self, __comp: impl Fn(*const DeoptimizationExit, *const DeoptimizationExit) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_deoptimization_exit);
#[cfg(feature = "v8")]
rt::forward!(*mut *const TemplateHashMapEntryMap as FloydSiftDownWasmCode<*const TemplateHashMapEntryMap>: __floyd_sift_down(__first: Self, __comp: impl Fn(*const TemplateHashMapEntryMap, *const TemplateHashMapEntryMap) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_map);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as FloydSiftDownWasmCode<usize>: __floyd_sift_down(__first: Self, __comp: impl Fn(usize, usize) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_i32_i32_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, u32> as FloydSiftDownUsize<usize, u32>: __floyd_sift_down(__first: Self, __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_usize_pair_usize);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<*const rt::c_void, *const rt::c_void> as FloydSiftDownString<GetNodeBoundsClosure>: __floyd_sift_down(__first: Self, __comp: *mut GetNodeBoundsClosure, __len: isize) -> Self = __floyd_sift_down_void);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut BasePage as FloydSiftDownWasmCode<*const BasePage>: __floyd_sift_down(__first: Self, __comp: impl Fn(*const BasePage, *const BasePage) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_base_page);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, *mut NormalPage> as FloydSiftDownUsize<usize, *mut NormalPage>: __floyd_sift_down(__first: Self, __comp: impl Fn(pair<usize, *mut NormalPage>, pair<usize, *mut NormalPage>) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_usize_pair_usize_2);
#[cfg(feature = "v8")]
rt::forward!(*mut ObjectStatsObjectData as FloydSiftDownWasmCode<*const ObjectStatsObjectData>: __floyd_sift_down(__first: Self, __comp: impl Fn(*const ObjectStatsObjectData, *const ObjectStatsObjectData) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_object_data);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ControlNode as FloydSiftDownWasmCode<*mut ControlNode>: __floyd_sift_down(__first: Self, __comp: impl Fn(*mut ControlNode, *mut ControlNode) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_control_node);
#[cfg(feature = "v8")]
rt::forward!(*mut Handle<String> as FloydSiftDownWasmCode<Handle<String>>: __floyd_sift_down(__first: Self, __comp: impl Fn(Handle<String>, Handle<String>) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_string);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut variables::Variable as FloydSiftDownWasmCode<*mut variables::Variable>: __floyd_sift_down(__first: Self, __comp: impl Fn(*mut variables::Variable, *mut variables::Variable) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_variable);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut Cluster as FloydSiftDownWasmCode<*const Cluster>: __floyd_sift_down(__first: Self, __comp: impl Fn(*const Cluster, *const Cluster) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_cluster);
#[cfg(feature = "v8")]
rt::forward!(*mut BuiltinDensitySlot as FloydSiftDownWasmCode<BuiltinDensitySlot>: __floyd_sift_down(__first: Self, __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_builtin_density_slot);
#[cfg(feature = "v8")]
rt::forward!(*mut LiftoffStackSlotsSlot as FloydSiftDownWasmCode<*const LiftoffStackSlotsSlot>: __floyd_sift_down(__first: Self, __comp: impl Fn(*const LiftoffStackSlotsSlot, *const LiftoffStackSlotsSlot) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_liftoff_stack_slots_slot);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as FloydSiftDownWasmCode<u32>: __floyd_sift_down(__first: Self, __comp: impl Fn(u32, u32) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_u32_u32);

#[cfg(feature = "v8")]
impl FloydSiftDownWasmCode<*mut WasmCode> for *mut *mut WasmCode {
    #[inline(always)]
    unsafe fn __floyd_sift_down(
        __first: Self,
        __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
        __len: isize,
    ) -> Self {
        __floyd_sift_down_wasm_code(__first, __comp, __len)
    }
}

#[cfg(feature = "testing")]
rt::forward!(*mut InstructionStatisticsEntry as FloydSiftDownWasmCode<InstructionStatisticsEntry>: __floyd_sift_down(__first: Self, __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_instruction_statistics_entry);
#[cfg(feature = "testing")]
rt::forward!(*mut pair<i32, i32> as FloydSiftDownUsize<i32, u32>: __floyd_sift_down(__first: Self, __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_i32);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as FloydSiftDown<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>, __len: isize) -> Self = __floyd_sift_down_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as FloydSiftDown<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>, __len: isize) -> Self = __floyd_sift_down_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as FloydSiftDown<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>, __len: isize) -> Self = __floyd_sift_down_fn_ptr::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as FloydSiftDownString<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>, __len: isize) -> Self = __floyd_sift_down_break_location);

impl<T: Copy> FloydSiftDown<Option<unsafe fn(*const T, *const T) -> bool>> for *mut *mut T {
    #[inline(always)]
    unsafe fn __floyd_sift_down(
        __first: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
        __len: isize,
    ) -> Self {
        __floyd_sift_down_fn_ptr_ptr::<T>(__first, __comp, __len)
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
impl<T: Copy, const N: usize> FloydSiftDownUnalignedSlot<Option<unsafe fn(T, T) -> bool>, N> for UnalignedSlot<T> {
    #[inline(always)]
    unsafe fn __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(T, T) -> bool>, __len: i32) -> Self {
        __floyd_sift_down_fn_unaligned_slot::<T, N>(__first, __comp, __len)
    }
}

#[cfg(feature = "testing")]
rt::forward!(*mut pair<u32, u32> as FloydSiftDownString<Option<unsafe fn(usize, usize) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __len: isize) -> Self = __floyd_sift_down_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut f64 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_f64);
#[cfg(feature = "v8")]
rt::forward!(*mut f32 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_f32);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_i32_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut isize as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_isize);
#[cfg(feature = "v8")]
rt::forward!(*mut i16 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_i16);
#[cfg(feature = "v8")]
rt::forward!(*mut i8 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_i8);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_u8);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_u32_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __len: isize) -> Self = __floyd_sift_down_usize_ptr);

impl<T: Copy> FloydSiftDown<LessVoid> for *mut T
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    #[inline(always)]
    unsafe fn __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: isize) -> Self {
        __floyd_sift_down_void_ptr::<T>(__first, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as FloydSiftDownString<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: isize) -> Self = __floyd_sift_down_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(*mut string as FloydSiftDownString<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: isize) -> Self = __floyd_sift_down_void_ptr_2::<string>);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as FloydSiftDownString<LessVoid>: __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: isize) -> Self = __floyd_sift_down_void_ptr_2::<SharedFunctionInfoAndCount>);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> FloydSiftDownUnalignedSlot<LessVoid, N> for UnalignedSlot<T>
where
    UnalignedSlotReference<T>: Lt,
{
    #[inline(always)]
    unsafe fn __floyd_sift_down(__first: Self, __comp: *mut LessVoid, __len: i32) -> Self {
        __floyd_sift_down_void_unaligned_slot::<T, N>(__first, __comp, __len)
    }
}

impl<T: Copy> FloydSiftDownRarityStateEntry<less<T>> for __wrap_iter<*mut T>
where
    T: compare::Lt,
{
    #[inline(always)]
    unsafe fn __floyd_sift_down(__first: Self, __comp: *mut less<T>, __len: isize) -> Self {
        __floyd_sift_down_less::<T>(__first, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut *mut Capture as FloydSiftDown<CaptureIndexLess>: __floyd_sift_down(__first: Self, __comp: *mut CaptureIndexLess, __len: isize) -> Self = __floyd_sift_down_ref::<Capture, CaptureIndexLess>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut LiveRange as FloydSiftDown<InactiveLiveRangeOrdering>: __floyd_sift_down(__first: Self, __comp: *mut InactiveLiveRangeOrdering, __len: isize) -> Self = __floyd_sift_down_ref::<LiveRange, InactiveLiveRangeOrdering>);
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
        &LoadVectorClosure::<rt::Vector<i8, 32>, _Iter> { __iter, _of: PhantomData },
        integer_sequence_32 { _empty: 0 },
    )
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn __load_vector_u16x16(__iter: *const u16) -> rt::Vector<u16, 16> {
    LoadVectorClosure::<rt::Vector<u16, 16>, *const u16>::call(
        &LoadVectorClosure::<rt::Vector<u16, 16>, *const u16> { __iter, _of: PhantomData },
        integer_sequence_16 { _empty: 0 },
    )
}

#[inline(always)]
pub unsafe fn __load_vector_usizex4<_Iter: Copy>(__iter: _Iter) -> rt::Vector<u64, 4>
where
    LoadVectorClosure<rt::Vector<u64, 4>, _Iter>: Call_2,
{
    <LoadVectorClosure<rt::Vector<u64, 4>, _Iter> as Call_2>::call(
        &LoadVectorClosure::<rt::Vector<u64, 4>, _Iter> { __iter, _of: PhantomData },
        integer_sequence_4::<usize> { _empty: 0, _of: PhantomData },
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
    pub _of: PhantomData<_VecT>,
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
rt::forward!(LoadVectorClosure<rt::Vector<i8, 32>, *mut i8> as Call: call(this: *const Self, p1: integer_sequence_32) -> rt::Vector<i8, 32> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(LoadVectorClosure<rt::Vector<i8, 32>, *const i8> as Call: call(this: *const Self, p1: integer_sequence_32) -> rt::Vector<i8, 32> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(LoadVectorClosure<rt::Vector<u64, 4>, *const usize> as Call_2: call(this: *const Self, p1: integer_sequence_4<usize>) -> rt::Vector<u64, 4> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(LoadVectorClosure<rt::Vector<u64, 4>, *mut usize> as Call_2: call(this: *const Self, p1: integer_sequence_4<usize>) -> rt::Vector<u64, 4> = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindFirstSetClosure<_Tp, const NP: usize, T = rt::Vector<i16, 16>> {
    pub __vec: *mut T,
    pub _of: PhantomData<_Tp>,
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
pub unsafe fn __sort3_classic_alg_policy_wasm_code(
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
pub unsafe fn __sort3_classic_alg_policy_fn_ptr<T: Copy>(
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
pub unsafe fn __sort3_classic_alg_policy_fn_ptr_ptr<T: Copy>(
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
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_classic_alg_policy_fn_ptr_2<T: Copy>(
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
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort3_classic_alg_policy_fn_unaligned_slot<T: Copy>(
    __x: UnalignedSlot<T>,
    __y: UnalignedSlot<T>,
    __z: UnalignedSlot<T>,
    __c: *mut Option<unsafe fn(T, T) -> bool>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(__y.deref().to_value(), __x.deref().to_value()) {
        // if y <= z
        if !rt::known(*__c)(__z.deref().to_value(), __y.deref().to_value()) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap_ref(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(__y.deref().to_value(), __x.deref().to_value()) {
            IterOpsClassicAlgPolicy::iter_swap_ref(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(__z.deref().to_value(), __y.deref().to_value()) {
        IterOpsClassicAlgPolicy::iter_swap_ref(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap_ref(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(__z.deref().to_value(), __y.deref().to_value()) {
        IterOpsClassicAlgPolicy::iter_swap_ref(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_classic_alg_policy<T: Copy>(__x: *mut T, __y: *mut T, __z: *mut T, __c: *mut LessVoid) -> bool
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    // if x <= y
    if !<LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__c, *__y, *__x) {
        // if y <= z
        if !<LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__c, *__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__c, *__y, *__x) {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__c, *__z, *__y) {
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__c, *__z, *__y) {
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_classic_alg_policy_void_ptr<T: Copy>(
    __x: *mut T,
    __y: *mut T,
    __z: *mut T,
    __c: *mut LessVoid,
) -> bool
where
    LessVoid: CallWithLhs<*const T, *const T, bool, T, T>,
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    // if x <= y
    if !<LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__c, __y, __x) {
        // if y <= z
        if !<LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__c, __z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__c, __y, __x) {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__c, __z, __y) {
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__c, __z, __y) {
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort3_classic_alg_policy_void_unaligned_slot<T: Copy>(
    __x: UnalignedSlot<T>,
    __y: UnalignedSlot<T>,
    __z: UnalignedSlot<T>,
    __c: *mut LessVoid,
) -> bool
where
    UnalignedSlotReference<T>: Lt,
{
    // if x <= y
    if !(*__c).call(__y.deref(), __x.deref()) {
        // if y <= z
        if !(*__c).call(__z.deref(), __y.deref()) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap_ref(__y, __z); // x <= z && y < z
        // if x > y
        if (*__c).call(__y.deref(), __x.deref()) {
            IterOpsClassicAlgPolicy::iter_swap_ref(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if (*__c).call(__z.deref(), __y.deref()) {
        IterOpsClassicAlgPolicy::iter_swap_ref(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap_ref(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if (*__c).call(__z.deref(), __y.deref()) {
        IterOpsClassicAlgPolicy::iter_swap_ref(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_classic_alg_policy_ref<T: Copy, U: Copy>(
    __x: *mut *mut T,
    __y: *mut *mut T,
    __z: *mut *mut T,
    __c: *mut U,
) -> bool
where
    U: CallWithValue<T>,
{
    // if x <= y
    if !<U as CallWithValue<T>>::call(*__c, *__y, *__x) {
        // if y <= z
        if !<U as CallWithValue<T>>::call(*__c, *__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if <U as CallWithValue<T>>::call(*__c, *__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if <U as CallWithValue<T>>::call(*__c, *__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if <U as CallWithValue<T>>::call(*__c, *__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort3_classic_alg_policy_enum_index_comparator<T: Copy, U: Copy>(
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
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if EnumIndexComparator::<T>::call::<U>(__c, __y.deref().to_u32(), __x.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if EnumIndexComparator::<T>::call::<U>(__c, __z.deref().to_u32(), __y.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if EnumIndexComparator::<T>::call::<U>(__c, __z.deref().to_u32(), __y.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort4_wasm_code(
    __x1: *mut *mut WasmCode,
    __x2: *mut *mut WasmCode,
    __x3: *mut *mut WasmCode,
    __x4: *mut *mut WasmCode,
    __c: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) {
    __sort3_classic_alg_policy_wasm_code(__x1, __x2, __x3, __c);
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
pub unsafe fn __sort4_fn_ptr<T: Copy>(
    __x1: *mut T,
    __x2: *mut T,
    __x3: *mut T,
    __x4: *mut T,
    __c: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) where
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    __sort3_classic_alg_policy_fn_ptr(__x1, __x2, __x3, __c);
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
pub unsafe fn __sort4_fn_ptr_ptr<T: Copy>(
    __x1: *mut *mut T,
    __x2: *mut *mut T,
    __x3: *mut *mut T,
    __x4: *mut *mut T,
    __c: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) {
    __sort3_classic_alg_policy_fn_ptr_ptr(__x1, __x2, __x3, __c);
    if rt::known(*__c)(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_fn_ptr_2<T: Copy>(
    __x1: *mut T,
    __x2: *mut T,
    __x3: *mut T,
    __x4: *mut T,
    __c: *mut Option<unsafe fn(T, T) -> bool>,
) {
    __sort3_classic_alg_policy_fn_ptr_2(__x1, __x2, __x3, __c);
    if rt::known(*__c)(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort4_fn_unaligned_slot<T: Copy>(
    __x1: UnalignedSlot<T>,
    __x2: UnalignedSlot<T>,
    __x3: UnalignedSlot<T>,
    __x4: UnalignedSlot<T>,
    __c: *mut Option<unsafe fn(T, T) -> bool>,
) {
    __sort3_classic_alg_policy_fn_unaligned_slot(__x1, __x2, __x3, __c);
    if rt::known(*__c)(__x4.deref().to_value(), __x3.deref().to_value()) {
        IterOpsClassicAlgPolicy::iter_swap_ref(__x3, __x4);
        if rt::known(*__c)(__x3.deref().to_value(), __x2.deref().to_value()) {
            IterOpsClassicAlgPolicy::iter_swap_ref(__x2, __x3);
            if rt::known(*__c)(__x2.deref().to_value(), __x1.deref().to_value()) {
                IterOpsClassicAlgPolicy::iter_swap_ref(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4<T: Copy>(__x1: *mut T, __x2: *mut T, __x3: *mut T, __x4: *mut T, __c: *mut LessVoid)
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    __sort3_classic_alg_policy(__x1, __x2, __x3, __c);
    if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__c, *__x4, *__x3) {
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x3, __x4);
        if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__c, *__x3, *__x2) {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x2, __x3);
            if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__c, *__x2, *__x1) {
                <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_void_ptr<T: Copy>(__x1: *mut T, __x2: *mut T, __x3: *mut T, __x4: *mut T, __c: *mut LessVoid)
where
    LessVoid: CallWithLhs<*const T, *const T, bool, T, T>,
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    __sort3_classic_alg_policy_void_ptr(__x1, __x2, __x3, __c);
    if <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__c, __x4, __x3) {
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x3, __x4);
        if <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__c, __x3, __x2) {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x2, __x3);
            if <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__c, __x2, __x1) {
                <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x1, __x2);
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort4_void_unaligned_slot<T: Copy>(
    __x1: UnalignedSlot<T>,
    __x2: UnalignedSlot<T>,
    __x3: UnalignedSlot<T>,
    __x4: UnalignedSlot<T>,
    __c: *mut LessVoid,
) where
    UnalignedSlotReference<T>: Lt,
{
    __sort3_classic_alg_policy_void_unaligned_slot(__x1, __x2, __x3, __c);
    if (*__c).call(__x4.deref(), __x3.deref()) {
        IterOpsClassicAlgPolicy::iter_swap_ref(__x3, __x4);
        if (*__c).call(__x3.deref(), __x2.deref()) {
            IterOpsClassicAlgPolicy::iter_swap_ref(__x2, __x3);
            if (*__c).call(__x2.deref(), __x1.deref()) {
                IterOpsClassicAlgPolicy::iter_swap_ref(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_ref<T: Copy, U: Copy>(
    __x1: *mut *mut T,
    __x2: *mut *mut T,
    __x3: *mut *mut T,
    __x4: *mut *mut T,
    __c: *mut U,
) where
    U: CallWithValue<T>,
{
    __sort3_classic_alg_policy_ref(__x1, __x2, __x3, __c);
    if <U as CallWithValue<T>>::call(*__c, *__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if <U as CallWithValue<T>>::call(*__c, *__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if <U as CallWithValue<T>>::call(*__c, *__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort4_enum_index_comparator<T: Copy, U: Copy>(
    __x1: AtomicSlot,
    __x2: AtomicSlot,
    __x3: AtomicSlot,
    __x4: AtomicSlot,
    __c: *mut EnumIndexComparator<T>,
) where
    Dictionary<T, U>: DetailsAt,
{
    __sort3_classic_alg_policy_enum_index_comparator::<_, U>(__x1, __x2, __x3, __c);
    if EnumIndexComparator::<T>::call::<U>(__c, __x4.deref().to_u32(), __x3.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if EnumIndexComparator::<T>::call::<U>(__c, __x3.deref().to_u32(), __x2.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if EnumIndexComparator::<T>::call::<U>(__c, __x2.deref().to_u32(), __x1.deref().to_u32()) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort5_wasm_code(
    __x1: *mut *mut WasmCode,
    __x2: *mut *mut WasmCode,
    __x3: *mut *mut WasmCode,
    __x4: *mut *mut WasmCode,
    __x5: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) {
    __sort4_wasm_code(__x1, __x2, __x3, __x4, __comp);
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
pub unsafe fn __sort5_fn_ptr<T: Copy>(
    __x1: *mut T,
    __x2: *mut T,
    __x3: *mut T,
    __x4: *mut T,
    __x5: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) where
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    __sort4_fn_ptr(__x1, __x2, __x3, __x4, __comp);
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
pub unsafe fn __sort5_fn_ptr_ptr<T: Copy>(
    __x1: *mut *mut T,
    __x2: *mut *mut T,
    __x3: *mut *mut T,
    __x4: *mut *mut T,
    __x5: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) {
    __sort4_fn_ptr_ptr(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_fn_ptr_2<T: Copy>(
    __x1: *mut T,
    __x2: *mut T,
    __x3: *mut T,
    __x4: *mut T,
    __x5: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) {
    __sort4_fn_ptr_2(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort5_fn_unaligned_slot<T: Copy>(
    __x1: UnalignedSlot<T>,
    __x2: UnalignedSlot<T>,
    __x3: UnalignedSlot<T>,
    __x4: UnalignedSlot<T>,
    __x5: UnalignedSlot<T>,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) {
    __sort4_fn_unaligned_slot(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(__x5.deref().to_value(), __x4.deref().to_value()) {
        IterOpsClassicAlgPolicy::iter_swap_ref(__x4, __x5);
        if rt::known(*__comp)(__x4.deref().to_value(), __x3.deref().to_value()) {
            IterOpsClassicAlgPolicy::iter_swap_ref(__x3, __x4);
            if rt::known(*__comp)(__x3.deref().to_value(), __x2.deref().to_value()) {
                IterOpsClassicAlgPolicy::iter_swap_ref(__x2, __x3);
                if rt::known(*__comp)(__x2.deref().to_value(), __x1.deref().to_value()) {
                    IterOpsClassicAlgPolicy::iter_swap_ref(__x1, __x2);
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
    __comp: *mut LessVoid,
) where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    __sort4(__x1, __x2, __x3, __x4, __comp);
    if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *__x5, *__x4) {
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x4, __x5);
        if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *__x4, *__x3) {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x3, __x4);
            if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *__x3, *__x2) {
                <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x2, __x3);
                if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *__x2, *__x1) {
                    <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_void_ptr<T: Copy>(
    __x1: *mut T,
    __x2: *mut T,
    __x3: *mut T,
    __x4: *mut T,
    __x5: *mut T,
    __comp: *mut LessVoid,
) where
    LessVoid: CallWithLhs<*const T, *const T, bool, T, T>,
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    __sort4_void_ptr(__x1, __x2, __x3, __x4, __comp);
    if <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__comp, __x5, __x4) {
        <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x4, __x5);
        if <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__comp, __x4, __x3) {
            <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x3, __x4);
            if <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__comp, __x3, __x2) {
                <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x2, __x3);
                if <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__comp, __x2, __x1) {
                    <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort5_void_unaligned_slot<T: Copy>(
    __x1: UnalignedSlot<T>,
    __x2: UnalignedSlot<T>,
    __x3: UnalignedSlot<T>,
    __x4: UnalignedSlot<T>,
    __x5: UnalignedSlot<T>,
    __comp: *mut LessVoid,
) where
    UnalignedSlotReference<T>: Lt,
{
    __sort4_void_unaligned_slot(__x1, __x2, __x3, __x4, __comp);
    if (*__comp).call(__x5.deref(), __x4.deref()) {
        IterOpsClassicAlgPolicy::iter_swap_ref(__x4, __x5);
        if (*__comp).call(__x4.deref(), __x3.deref()) {
            IterOpsClassicAlgPolicy::iter_swap_ref(__x3, __x4);
            if (*__comp).call(__x3.deref(), __x2.deref()) {
                IterOpsClassicAlgPolicy::iter_swap_ref(__x2, __x3);
                if (*__comp).call(__x2.deref(), __x1.deref()) {
                    IterOpsClassicAlgPolicy::iter_swap_ref(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_ref<T: Copy, U: Copy>(
    __x1: *mut *mut T,
    __x2: *mut *mut T,
    __x3: *mut *mut T,
    __x4: *mut *mut T,
    __x5: *mut *mut T,
    __comp: *mut U,
) where
    U: CallWithValue<T>,
{
    __sort4_ref(__x1, __x2, __x3, __x4, __comp);
    if <U as CallWithValue<T>>::call(*__comp, *__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if <U as CallWithValue<T>>::call(*__comp, *__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if <U as CallWithValue<T>>::call(*__comp, *__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if <U as CallWithValue<T>>::call(*__comp, *__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort5_enum_index_comparator<T: Copy, U: Copy>(
    __x1: AtomicSlot,
    __x2: AtomicSlot,
    __x3: AtomicSlot,
    __x4: AtomicSlot,
    __x5: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) where
    Dictionary<T, U>: DetailsAt,
{
    __sort4_enum_index_comparator::<_, U>(__x1, __x2, __x3, __x4, __comp);
    if EnumIndexComparator::<T>::call::<U>(__comp, __x5.deref().to_u32(), __x4.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if EnumIndexComparator::<T>::call::<U>(__comp, __x4.deref().to_u32(), __x3.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if EnumIndexComparator::<T>::call::<U>(__comp, __x3.deref().to_u32(), __x2.deref().to_u32()) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if EnumIndexComparator::<T>::call::<U>(__comp, __x2.deref().to_u32(), __x1.deref().to_u32()) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

pub trait CallWithLhsF64<_Tp, _Up>: Sized {
    unsafe fn call(this: LessVoid, __lhs: _Tp, __rhs: _Up) -> bool;
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_ptr_wrap_iter<T: Copy, U: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __comp: *mut U,
) where
    U: CallWithContext<T, T, bool>,
{
    if eq_wrap_iter(__first, __last) {
        return;
    }
    let mut i = __first;
    __wrap_iter::<*mut T>::inc(&raw mut i);
    while !eq_wrap_iter(i, __last) {
        let mut j = i;
        __wrap_iter::<*mut T>::dec(&raw mut j);
        if <U as CallWithContext<T, T, bool>>::call(__comp, *i.deref(), *j.deref()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_2(i);
            let mut k = j;
            j = i;
            loop {
                *j.deref() = *IterOpsClassicAlgPolicy::__iter_move_2(k);
                j = k;
                if !(!eq_wrap_iter(j, __first)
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
    if eq_wrap_iter(__first, __last) {
        return;
    }
    let mut i = __first;
    __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut i);
    while !eq_wrap_iter(i, __last) {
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
            let mut t = *IterOpsClassicAlgPolicy::__iter_move_2(i);
            let mut k = j;
            j = i;
            loop {
                pair::assign_move(j.deref(), IterOpsClassicAlgPolicy::__iter_move_2(k));
                j = k;
                if !(!eq_wrap_iter(j, __first)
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
            pair::assign_move(j.deref(), &raw mut t);
        }
        __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut i);
    }
}

pub unsafe fn __insertion_sort_pair<T: Copy, U: Copy, V: Copy>(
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
            let mut t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                pair::assign_move(j, IterOpsClassicAlgPolicy::__iter_move(k));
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
            pair::assign_move(j, &raw mut t);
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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

pub unsafe fn __insertion_sort_ptr<T: Copy>(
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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

pub unsafe fn __insertion_sort_ptr_ptr_fn<T: Copy>(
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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

pub unsafe fn __insertion_sort_ptr_2<T: Copy>(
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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
pub unsafe fn __insertion_sort_unaligned_slot_fn<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) {
    if __first.base.eq(__last.base) {
        return;
    }
    let mut i = __first;
    SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
    while i.base.ne(__last.base) {
        let mut j = i;
        SlotBase::dec::<N>(&raw mut j as *mut SlotBase<UnalignedSlot<T>, T, 1>);
        if rt::known(*__comp)(i.deref().to_value(), j.deref().to_value()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_3(i).to_value();
            let mut k = j;
            j = i;
            loop {
                UnalignedSlotReference::assign(&mut j.deref(), IterOpsClassicAlgPolicy::__iter_move_3(k));
                j = k;
                if !(j.base.ne(__first.base)
                    && rt::known(*__comp)(
                        t,
                        (*SlotBase::dec::<N>(&raw mut k as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref().to_value(),
                    ))
                {
                    break;
                }
            }
            UnalignedSlotReference::assign_value(&mut j.deref(), t);
        }
        SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
    }
}

pub unsafe fn __insertion_sort<T: Copy>(__first: *mut T, __last: *mut T, __comp: *mut LessVoid)
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k as *const T;
                    <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, t, *p)
                }) {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_unaligned_slot_void<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: *mut LessVoid,
) where
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsF64<T, UnalignedSlotReference<T>>,
{
    if __first.base.eq(__last.base) {
        return;
    }
    let mut i = __first;
    SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
    while i.base.ne(__last.base) {
        let mut j = i;
        SlotBase::dec::<N>(&raw mut j as *mut SlotBase<UnalignedSlot<T>, T, 1>);
        if (*__comp).call(i.deref(), j.deref()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_3(i).to_value();
            let mut k = j;
            j = i;
            loop {
                UnalignedSlotReference::assign(&mut j.deref(), IterOpsClassicAlgPolicy::__iter_move_3(k));
                j = k;
                if !(j.base.ne(__first.base) && {
                    let a = (*SlotBase::dec::<N>(&raw mut k as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref();
                    <LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(*__comp, t, a)
                }) {
                    break;
                }
            }
            UnalignedSlotReference::assign_value(&mut j.deref(), t);
        }
        SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
    }
}

pub unsafe fn __insertion_sort_ptr_ptr_ref<T: Copy, U: Copy>(__first: *mut *mut T, __last: *mut *mut T, __comp: *mut U)
where
    U: CallWithValue<T>,
{
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if <U as CallWithValue<T>>::call(*__comp, *i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    let a = t as *const T;
                    k = k.sub(1);
                    let a_2 = *k as *const T;
                    <U as CallWithValue<T>>::call(*__comp, a, a_2)
                }) {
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
    SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
    while i.base.ne(__last.base) {
        let mut j = i;
        SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut j as *mut SlotBase<AtomicSlot, u32, 4>);
        if EnumIndexComparator::<T>::call::<U>(__comp, i.deref().to_u32(), j.deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_3(i).to_u32();
            let mut k = j;
            j = i;
            loop {
                AtomicSlotReference::assign(&mut j.deref(), IterOpsClassicAlgPolicy::__iter_move_3(k));
                j = k;
                if !(j.base.ne(__first.base)
                    && EnumIndexComparator::<T>::call::<U>(
                        __comp,
                        t,
                        (*SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut k as *mut SlotBase<AtomicSlot, u32, 4>))
                            .deref()
                            .to_u32(),
                    ))
                {
                    break;
                }
            }
            AtomicSlotReference::assign_u32(&mut j.deref(), t);
        }
        SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as InsertionSortIndexValue<IndexValue<i32>>: __insertion_sort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) = __insertion_sort_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as InsertionSortIndexValue<CoverageBlock>: __insertion_sort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) = __insertion_sort_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as InsertionSortIndexValue<NumberFormatSpan>: __insertion_sort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) = __insertion_sort_ptr::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as InsertionSortIndexValue<BreakLocation>: __insertion_sort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) = __insertion_sort_break_location);
#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as InsertionSort: __insertion_sort(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort::<*const CompilationDependency>);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as InsertionSort: __insertion_sort(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as InsertionSort: __insertion_sort(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as InsertionSort: __insertion_sort(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort::<*mut ObjectData>);
#[cfg(feature = "torque_base")]
rt::forward!(*mut ObjectSlotKind as InsertionSort: __insertion_sort(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort::<ObjectSlotKind>);
#[cfg(feature = "shell")]
rt::forward!(*mut pair<string, *mut Counter> as InsertionSortString: __insertion_sort(__first: Self, __last: Self, __comp: *mut LessVoid) = crate::src::d8::copies::lib::algorithm::__insertion_sort);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as InsertionSort: __insertion_sort(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(*mut string as InsertionSortString: __insertion_sort(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort_string_2);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as InsertionSortString: __insertion_sort(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort_shared_function_info_and_count);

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
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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

pub unsafe fn __insertion_sort_unguarded_fn_ptr<T: Copy>(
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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

pub unsafe fn __insertion_sort_unguarded_fn_ptr_ptr<T: Copy>(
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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

pub unsafe fn __insertion_sort_unguarded_fn_ptr_2<T: Copy>(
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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
pub unsafe fn __insertion_sort_unguarded_fn_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) {
    if __first.base.eq(__last.base) {
        return;
    }
    let leftmost = __first.base.sub_u32::<N>(1);
    let mut i = __first.base.add::<N>(1);
    while i.base.ne(__last.base) {
        let mut j = SlotBase::sub_u32_mut::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1);
        if rt::known(*__comp)(i.deref().to_value(), j.deref().to_value()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_3(i).to_value();
            let mut k = j;
            j = i;
            loop {
                UnalignedSlotReference::assign(&mut j.deref(), IterOpsClassicAlgPolicy::__iter_move_3(k));
                j = k;
                rt::check!(k.base.ne(leftmost.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                if !rt::known(*__comp)(
                    t,
                    (*SlotBase::dec::<N>(&raw mut k as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref().to_value(),
                ) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            UnalignedSlotReference::assign_value(&mut j.deref(), t);
        }
        SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
    }
}

pub unsafe fn __insertion_sort_unguarded<T: Copy>(__first: *mut T, __last: *mut T, __comp: *mut LessVoid)
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                let p = k as *const T;
                if !<LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_unguarded_void<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: *mut LessVoid,
) where
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsF64<T, UnalignedSlotReference<T>>,
{
    if __first.base.eq(__last.base) {
        return;
    }
    let leftmost = __first.base.sub_u32::<N>(1);
    let mut i = __first.base.add::<N>(1);
    while i.base.ne(__last.base) {
        let mut j = SlotBase::sub_u32_mut::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1);
        if (*__comp).call(i.deref(), j.deref()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_3(i).to_value();
            let mut k = j;
            j = i;
            loop {
                UnalignedSlotReference::assign(&mut j.deref(), IterOpsClassicAlgPolicy::__iter_move_3(k));
                j = k;
                rt::check!(k.base.ne(leftmost.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                let a = (*SlotBase::dec::<N>(&raw mut k as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref();
                if !<LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(*__comp, t, a) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            UnalignedSlotReference::assign_value(&mut j.deref(), t);
        }
        SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
    }
}

pub unsafe fn __insertion_sort_unguarded_ref<T: Copy, U: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __comp: *mut U,
) where
    U: CallWithValue<T>,
{
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if <U as CallWithValue<T>>::call(*__comp, *i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                let a = t as *const T;
                k = k.sub(1);
                let a_2 = *k as *const T;
                if !<U as CallWithValue<T>>::call(*__comp, a, a_2) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_unguarded_enum_index_comparator<T: Copy, U: Copy>(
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
    let mut i = __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(1);
    while i.base.ne(__last.base) {
        let mut j = SlotBase::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>, 1);
        if EnumIndexComparator::<T>::call::<U>(__comp, i.deref().to_u32(), j.deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_3(i).to_u32();
            let mut k = j;
            j = i;
            loop {
                AtomicSlotReference::assign(&mut j.deref(), IterOpsClassicAlgPolicy::__iter_move_3(k));
                j = k;
                rt::check!(k.base.ne(leftmost.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                if !EnumIndexComparator::<T>::call::<U>(
                    __comp,
                    t,
                    (*SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut k as *mut SlotBase<AtomicSlot, u32, 4>))
                        .deref()
                        .to_u32(),
                ) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            AtomicSlotReference::assign_u32(&mut j.deref(), t);
        }
        SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as InsertionSortUnguardedIndexValue<IndexValue<i32>>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) = __insertion_sort_unguarded_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as InsertionSortUnguardedIndexValue<CoverageBlock>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) = __insertion_sort_unguarded_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as InsertionSortUnguardedIndexValue<NumberFormatSpan>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) = __insertion_sort_unguarded_fn_ptr::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as InsertionSortUnguardedIndexValue<BreakLocation>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) = __insertion_sort_unguarded_break_location);
#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as InsertionSortUnguarded: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort_unguarded::<*const CompilationDependency>);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as InsertionSortUnguarded: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort_unguarded::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as InsertionSortUnguarded: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort_unguarded::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as InsertionSortUnguarded: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort_unguarded::<*mut ObjectData>);
#[cfg(feature = "torque_base")]
rt::forward!(*mut ObjectSlotKind as InsertionSortUnguarded: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort_unguarded::<ObjectSlotKind>);
#[cfg(feature = "shell")]
rt::forward!(*mut pair<string, *mut Counter> as InsertionSortUnguardedString: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut LessVoid) = crate::src::d8::copies::lib::algorithm::__insertion_sort_unguarded);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as InsertionSortUnguarded: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort_unguarded_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(*mut string as InsertionSortUnguardedString: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort_unguarded_string_2);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as InsertionSortUnguardedString: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut LessVoid) = __insertion_sort_unguarded_shared_function_info_and_count);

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
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy_wasm_code(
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
            __sort4_wasm_code(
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
            __sort5_wasm_code(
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
    __sort3_classic_alg_policy_wasm_code(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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

pub unsafe fn __insertion_sort_incomplete_fn_ptr<T: Copy>(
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
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy_fn_ptr(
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
    __sort3_classic_alg_policy_fn_ptr(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(i, j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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

pub unsafe fn __insertion_sort_incomplete_fn_ptr_ptr<T: Copy>(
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
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy_fn_ptr_ptr(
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
            __sort4_fn_ptr_ptr(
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
            __sort5_fn_ptr_ptr(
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
    __sort3_classic_alg_policy_fn_ptr_ptr(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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

pub unsafe fn __insertion_sort_incomplete_fn_ptr_2<T: Copy>(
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
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy_fn_ptr_2(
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
            __sort4_fn_ptr_2(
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
            __sort5_fn_ptr_2(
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
    __sort3_classic_alg_policy_fn_ptr_2(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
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
pub unsafe fn __insertion_sort_incomplete_fn_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) -> bool
where
    UnalignedSlot<T>: Sub,
{
    match <UnalignedSlot<T> as Sub>::sub(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                (*SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref().to_value(),
                __first.deref().to_value(),
            ) {
                IterOpsClassicAlgPolicy::iter_swap_ref(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy_fn_unaligned_slot(
                __first,
                __first.base.add::<N>(1),
                *SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>),
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_fn_unaligned_slot(
                __first,
                __first.base.add::<N>(1),
                __first.base.add::<N>(2),
                *SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>),
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_fn_unaligned_slot(
                __first,
                __first.base.add::<N>(1),
                __first.base.add::<N>(2),
                __first.base.add::<N>(3),
                *SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>),
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.base.add::<N>(2);
    __sort3_classic_alg_policy_fn_unaligned_slot(__first, __first.base.add::<N>(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.base.add::<N>(1);
    while i.base.ne(__last.base) {
        if rt::known(*__comp)(i.deref().to_value(), j.deref().to_value()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_3(i).to_value();
            let mut k = j;
            j = i;
            loop {
                UnalignedSlotReference::assign(&mut j.deref(), IterOpsClassicAlgPolicy::__iter_move_3(k));
                j = k;
                if !(j.base.ne(__first.base)
                    && rt::known(*__comp)(
                        t,
                        (*SlotBase::dec::<N>(&raw mut k as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref().to_value(),
                    ))
                {
                    break;
                }
            }
            UnalignedSlotReference::assign_value(&mut j.deref(), t);
            count = count.wrapping_add(1);
            if count == limit {
                return (*SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>)).base.eq(__last.base);
            }
        }
        j = i;
        SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete<T: Copy>(__first: *mut T, mut __last: *mut T, __comp: *mut LessVoid) -> bool
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T>,
{
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p = __last as *const T;
            let p_2 = __first as *const T;
            if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *p, *p_2) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy(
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
    __sort3_classic_alg_policy(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k as *const T;
                    <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, t, *p)
                }) {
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
pub unsafe fn __insertion_sort_incomplete_void<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut LessVoid,
) -> bool
where
    UnalignedSlot<T>: Sub,
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsF64<T, UnalignedSlotReference<T>>,
{
    match <UnalignedSlot<T> as Sub>::sub(__last, __first) {
        0 | 1 => return true,
        2 => {
            let a = (*SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref();
            if (*__comp).call(a, __first.deref()) {
                IterOpsClassicAlgPolicy::iter_swap_ref(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy_void_unaligned_slot(
                __first,
                __first.base.add::<N>(1),
                *SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>),
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_void_unaligned_slot(
                __first,
                __first.base.add::<N>(1),
                __first.base.add::<N>(2),
                *SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>),
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_void_unaligned_slot(
                __first,
                __first.base.add::<N>(1),
                __first.base.add::<N>(2),
                __first.base.add::<N>(3),
                *SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>),
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.base.add::<N>(2);
    __sort3_classic_alg_policy_void_unaligned_slot(__first, __first.base.add::<N>(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.base.add::<N>(1);
    while i.base.ne(__last.base) {
        if (*__comp).call(i.deref(), j.deref()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_3(i).to_value();
            let mut k = j;
            j = i;
            loop {
                UnalignedSlotReference::assign(&mut j.deref(), IterOpsClassicAlgPolicy::__iter_move_3(k));
                j = k;
                if !(j.base.ne(__first.base) && {
                    let a = (*SlotBase::dec::<N>(&raw mut k as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref();
                    <LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(*__comp, t, a)
                }) {
                    break;
                }
            }
            UnalignedSlotReference::assign_value(&mut j.deref(), t);
            count = count.wrapping_add(1);
            if count == limit {
                return (*SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>)).base.eq(__last.base);
            }
        }
        j = i;
        SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_ref<T: Copy, U: Copy>(
    __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut U,
) -> bool
where
    U: CallWithValue<T>,
{
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let a = *__last as *const T;
            if <U as CallWithValue<T>>::call(*__comp, a, *__first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy_ref(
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
            __sort4_ref(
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
            __sort5_ref(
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
    __sort3_classic_alg_policy_ref(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if <U as CallWithValue<T>>::call(*__comp, *i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    let a = t as *const T;
                    k = k.sub(1);
                    let a_2 = *k as *const T;
                    <U as CallWithValue<T>>::call(*__comp, a, a_2)
                }) {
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
pub unsafe fn __insertion_sort_incomplete_enum_index_comparator<T: Copy, U: Copy>(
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
                (*SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>))
                    .deref()
                    .to_u32(),
                __first.deref().to_u32(),
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_classic_alg_policy_enum_index_comparator::<_, U>(
                __first,
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(1),
                *SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>),
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_enum_index_comparator::<_, U>(
                __first,
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(1),
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(2),
                *SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>),
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_enum_index_comparator::<_, U>(
                __first,
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(1),
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(2),
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(3),
                *SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>),
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(2);
    __sort3_classic_alg_policy_enum_index_comparator::<_, U>(
        __first,
        __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(1),
        j,
        __comp,
    );
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.base.add::<{ SLOT_DATA_SIZE_U32 }>(1);
    while i.base.ne(__last.base) {
        if EnumIndexComparator::<T>::call::<U>(__comp, i.deref().to_u32(), j.deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_3(i).to_u32();
            let mut k = j;
            j = i;
            loop {
                AtomicSlotReference::assign(&mut j.deref(), IterOpsClassicAlgPolicy::__iter_move_3(k));
                j = k;
                if !(j.base.ne(__first.base)
                    && EnumIndexComparator::<T>::call::<U>(
                        __comp,
                        t,
                        (*SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut k as *mut SlotBase<AtomicSlot, u32, 4>))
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
                return (*SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>))
                    .base
                    .eq(__last.base);
            }
        }
        j = i;
        SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
    }
    true
}

#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as InsertionSortIncompleteIndexValue<IndexValue<i32>>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) -> bool = __insertion_sort_incomplete_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as InsertionSortIncompleteIndexValue<CoverageBlock>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) -> bool = __insertion_sort_incomplete_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as InsertionSortIncompleteIndexValue<NumberFormatSpan>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) -> bool = __insertion_sort_incomplete_fn_ptr::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as InsertionSortIncompleteIndexValue<BreakLocation>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) -> bool = __insertion_sort_incomplete_break_location);
#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as InsertionSortIncomplete: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut LessVoid) -> bool = __insertion_sort_incomplete::<*const CompilationDependency>);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as InsertionSortIncomplete: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut LessVoid) -> bool = __insertion_sort_incomplete::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as InsertionSortIncomplete: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut LessVoid) -> bool = __insertion_sort_incomplete::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as InsertionSortIncomplete: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut LessVoid) -> bool = __insertion_sort_incomplete::<*mut ObjectData>);
#[cfg(feature = "torque_base")]
rt::forward!(*mut ObjectSlotKind as InsertionSortIncomplete: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut LessVoid) -> bool = __insertion_sort_incomplete::<ObjectSlotKind>);
#[cfg(feature = "shell")]
rt::forward!(*mut pair<string, *mut Counter> as InsertionSortIncompleteString: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut LessVoid) -> bool = crate::src::d8::copies::lib::algorithm::__insertion_sort_incomplete);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as InsertionSortIncomplete: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut LessVoid) -> bool = __insertion_sort_incomplete_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(*mut string as InsertionSortIncompleteString: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut LessVoid) -> bool = __insertion_sort_incomplete_string_2);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as InsertionSortIncompleteString: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut LessVoid) -> bool = __insertion_sort_incomplete_shared_function_info_and_count);

/// Partition [__first, __last) using the comparator __comp.  *__first has the
/// chosen pivot.  Elements that are equivalent are kept to the right of the
/// pivot.  Returns the iterator for the pivot and a bool value which is true if
/// the provided range is already sorted, false otherwise.  We assume that the
/// length of the range is at least three elements.
pub unsafe fn __partition_with_equals_on_right<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut LessVoid,
) -> pair<*mut T, bool>
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !<LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let p = __last as *const T;
                <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *p, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *__last, pivot) {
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
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !<LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_ptr_2<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) -> pair<*mut T, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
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
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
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
        *begin = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_ptr<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> pair<*mut T, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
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
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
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
        *begin = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair(pivot_pos, already_partitioned)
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
    let pivot = IterOpsClassicAlgPolicy::__iter_move_3(__first).to_u32();
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>);
        rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !EnumIndexComparator::<T>::call::<U>(__comp, __first.deref().to_u32(), pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin.base.eq(SlotBase::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
        &raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>,
        1,
    )
    .base)
    {
        while __first.base.lt(__last.base)
            && !EnumIndexComparator::<T>::call::<U>(
                __comp,
                (*SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>))
                    .deref()
                    .to_u32(),
                pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>);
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
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>);
            rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !EnumIndexComparator::<T>::call::<U>(__comp, __first.deref().to_u32(), pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>);
            if EnumIndexComparator::<T>::call::<U>(__comp, __last.deref().to_u32(), pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos =
        SlotBase::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>, 1);
    if begin.base.ne(pivot_pos.base) {
        AtomicSlotReference::assign(&mut begin.deref(), IterOpsClassicAlgPolicy::__iter_move_3(pivot_pos));
    }
    AtomicSlotReference::assign_u32(&mut pivot_pos.deref(), pivot);
    make_pair(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_ptr_ptr_fn<T: Copy>(
    mut __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> pair<*mut *mut T, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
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
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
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
        *begin = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair(pivot_pos, already_partitioned)
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_right_unaligned_slot_fn<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) -> pair<UnalignedSlot<T>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_3(__first).to_value();
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        SlotBase::inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>);
        rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !rt::known(*__comp)(__first.deref().to_value(), pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin.base.eq(SlotBase::sub_u32_mut::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1).base) {
        while __first.base.lt(__last.base)
            && !rt::known(*__comp)(
                (*SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref().to_value(),
                pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            if rt::known(*__comp)(__last.deref().to_value(), pivot) {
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
        IterOpsClassicAlgPolicy::iter_swap_ref(__first, __last);
        loop {
            SlotBase::inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !rt::known(*__comp)(__first.deref().to_value(), pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            if rt::known(*__comp)(__last.deref().to_value(), pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = SlotBase::sub_u32_mut::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1);
    if begin.base.ne(pivot_pos.base) {
        UnalignedSlotReference::assign(&mut begin.deref(), IterOpsClassicAlgPolicy::__iter_move_3(pivot_pos));
    }
    UnalignedSlotReference::assign_value(&mut pivot_pos.deref(), pivot);
    make_pair(pivot_pos, already_partitioned)
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_right_unaligned_slot_void<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut LessVoid,
) -> pair<UnalignedSlot<T>, bool>
where
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_3(__first).to_value();
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        SlotBase::inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>);
        rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !<LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
            *__comp,
            __first.deref(),
            pivot,
        ) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin.base.eq(SlotBase::sub_u32_mut::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1).base) {
        while __first.base.lt(__last.base)
            && !{
                let a = (*SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref();
                <LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(*__comp, a, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            if <LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
                *__comp,
                __last.deref(),
                pivot,
            ) {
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
        IterOpsClassicAlgPolicy::iter_swap_ref(__first, __last);
        loop {
            SlotBase::inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !<LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
                *__comp,
                __first.deref(),
                pivot,
            ) {
                break;
            }
        }
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            if <LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
                *__comp,
                __last.deref(),
                pivot,
            ) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = SlotBase::sub_u32_mut::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1);
    if begin.base.ne(pivot_pos.base) {
        UnalignedSlotReference::assign(&mut begin.deref(), IterOpsClassicAlgPolicy::__iter_move_3(pivot_pos));
    }
    UnalignedSlotReference::assign_value(&mut pivot_pos.deref(), pivot);
    make_pair(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_ptr_ptr_ref<T: Copy, U: Copy>(
    mut __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut U,
) -> pair<*mut *mut T, bool>
where
    U: CallWithValue<T>,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !<U as CallWithValue<T>>::call(*__comp, *__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let a = *__last as *const T;
                <U as CallWithValue<T>>::call(*__comp, a, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if <U as CallWithValue<T>>::call(*__comp, *__last, pivot) {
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
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !<U as CallWithValue<T>>::call(*__comp, *__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if <U as CallWithValue<T>>::call(*__comp, *__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair(pivot_pos, already_partitioned)
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_right_wasm_code(
    mut __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
) -> pair<*mut *mut WasmCode, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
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
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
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
        *begin = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair(pivot_pos, already_partitioned)
}

#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as PartitionWithEqualsOnRight: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut LessVoid) -> pair<*mut *const CompilationDependency, bool> = __partition_with_equals_on_right::<*const CompilationDependency>);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as PartitionWithEqualsOnRight: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut LessVoid) -> pair<*mut SnapshotScopeId, bool> = __partition_with_equals_on_right::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as PartitionWithEqualsOnRight: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut LessVoid) -> pair<*mut TaggedObject, bool> = __partition_with_equals_on_right::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as PartitionWithEqualsOnRight: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut LessVoid) -> pair<*mut *mut ObjectData, bool> = __partition_with_equals_on_right::<*mut ObjectData>);
#[cfg(feature = "torque_base")]
rt::forward!(*mut ObjectSlotKind as PartitionWithEqualsOnRight: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut LessVoid) -> pair<*mut ObjectSlotKind, bool> = __partition_with_equals_on_right::<ObjectSlotKind>);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as PartitionWithEqualsOnRightIndexValue<IndexValue<i32>>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) -> pair<*mut IndexValue<i32>, bool> = __partition_with_equals_on_right_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as PartitionWithEqualsOnRightIndexValue<CoverageBlock>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) -> pair<*mut CoverageBlock, bool> = __partition_with_equals_on_right_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as PartitionWithEqualsOnRightIndexValue<NumberFormatSpan>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) -> pair<*mut NumberFormatSpan, bool> = __partition_with_equals_on_right_ptr::<NumberFormatSpan>);
#[cfg(feature = "shell")]
rt::forward!(*mut pair<string, *mut Counter> as PartitionWithEqualsOnRightString: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut LessVoid) -> pair<*mut pair<string, *mut Counter>, bool> = crate::src::d8::copies::lib::algorithm::__partition_with_equals_on_right);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as PartitionWithEqualsOnRight: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut LessVoid) -> pair<*mut pair<usize, usize>, bool> = __partition_with_equals_on_right_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(*mut string as PartitionWithEqualsOnRightString: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut LessVoid) -> pair<*mut string, bool> = __partition_with_equals_on_right_string_2);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as PartitionWithEqualsOnRightString: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut LessVoid) -> pair<*mut SharedFunctionInfoAndCount, bool> = __partition_with_equals_on_right_shared_function_info_and_count);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as PartitionWithEqualsOnRightIndexValue<BreakLocation>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) -> pair<*mut BreakLocation, bool> = __partition_with_equals_on_right_break_location);

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut LessVoid,
) -> *mut T
where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !<LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !<LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !<LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_ptr_2<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) -> *mut T {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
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
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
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
        *begin = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_ptr<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> *mut T {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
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
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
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
        *begin = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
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
    let pivot = IterOpsClassicAlgPolicy::__iter_move_3(__first).to_u32();
    if EnumIndexComparator::<T>::call::<U>(
        __comp,
        pivot,
        SlotBase::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>, 1)
            .deref()
            .to_u32(),
    ) {
        // Guarded.
        loop {
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>);
            rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if EnumIndexComparator::<T>::call::<U>(__comp, pivot, __first.deref().to_u32()) {
                break;
            }
        }
    } else {
        while (*SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>))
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
            SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>);
            if !EnumIndexComparator::<T>::call::<U>(__comp, pivot, __last.deref().to_u32()) {
                break;
            }
        }
    }
    while __first.base.lt(__last.base) {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>);
            rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if EnumIndexComparator::<T>::call::<U>(__comp, pivot, __first.deref().to_u32()) {
                break;
            }
        }
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>);
            if !EnumIndexComparator::<T>::call::<U>(__comp, pivot, __last.deref().to_u32()) {
                break;
            }
        }
    }
    let pivot_pos =
        SlotBase::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>, 1);
    if begin.base.ne(pivot_pos.base) {
        AtomicSlotReference::assign(&mut begin.deref(), IterOpsClassicAlgPolicy::__iter_move_3(pivot_pos));
    }
    AtomicSlotReference::assign_u32(&mut pivot_pos.deref(), pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_ptr_ptr_fn<T: Copy>(
    mut __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> *mut *mut T {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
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
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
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
        *begin = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_left_unaligned_slot_fn<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) -> UnalignedSlot<T> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_3(__first).to_value();
    if rt::known(*__comp)(
        pivot,
        SlotBase::sub_u32_mut::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1).deref().to_value(),
    ) {
        // Guarded.
        loop {
            SlotBase::inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if rt::known(*__comp)(pivot, __first.deref().to_value()) {
                break;
            }
        }
    } else {
        while (*SlotBase::inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>)).base.lt(__last.base)
            && !rt::known(*__comp)(pivot, __first.deref().to_value())
        {}
    }
    if __first.base.lt(__last.base) {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            if !rt::known(*__comp)(pivot, __last.deref().to_value()) {
                break;
            }
        }
    }
    while __first.base.lt(__last.base) {
        IterOpsClassicAlgPolicy::iter_swap_ref(__first, __last);
        loop {
            SlotBase::inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if rt::known(*__comp)(pivot, __first.deref().to_value()) {
                break;
            }
        }
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            if !rt::known(*__comp)(pivot, __last.deref().to_value()) {
                break;
            }
        }
    }
    let pivot_pos = SlotBase::sub_u32_mut::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1);
    if begin.base.ne(pivot_pos.base) {
        UnalignedSlotReference::assign(&mut begin.deref(), IterOpsClassicAlgPolicy::__iter_move_3(pivot_pos));
    }
    UnalignedSlotReference::assign_value(&mut pivot_pos.deref(), pivot);
    __first
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_left_unaligned_slot_void<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut LessVoid,
) -> UnalignedSlot<T>
where
    LessVoid: CallWithLhsF64<T, UnalignedSlotReference<T>>,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_3(__first).to_value();
    if <LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(
        *__comp,
        pivot,
        SlotBase::sub_u32_mut::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1).deref(),
    ) {
        // Guarded.
        loop {
            SlotBase::inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if <LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(*__comp, pivot, __first.deref()) {
                break;
            }
        }
    } else {
        while (*SlotBase::inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>)).base.lt(__last.base)
            && !<LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(*__comp, pivot, __first.deref())
        {
        }
    }
    if __first.base.lt(__last.base) {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            if !<LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(*__comp, pivot, __last.deref()) {
                break;
            }
        }
    }
    while __first.base.lt(__last.base) {
        IterOpsClassicAlgPolicy::iter_swap_ref(__first, __last);
        loop {
            SlotBase::inc::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            rt::check!(__first.base.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if <LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(*__comp, pivot, __first.deref()) {
                break;
            }
        }
        loop {
            rt::check!(__last.base.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>);
            if !<LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(*__comp, pivot, __last.deref()) {
                break;
            }
        }
    }
    let pivot_pos = SlotBase::sub_u32_mut::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1);
    if begin.base.ne(pivot_pos.base) {
        UnalignedSlotReference::assign(&mut begin.deref(), IterOpsClassicAlgPolicy::__iter_move_3(pivot_pos));
    }
    UnalignedSlotReference::assign_value(&mut pivot_pos.deref(), pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_ptr_ptr_ref<T: Copy, U: Copy>(
    mut __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut U,
) -> *mut *mut T
where
    U: CallWithValue<T>,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if <U as CallWithValue<T>>::call(*__comp, pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if <U as CallWithValue<T>>::call(*__comp, pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !<U as CallWithValue<T>>::call(*__comp, pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !<U as CallWithValue<T>>::call(*__comp, pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if <U as CallWithValue<T>>::call(*__comp, pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !<U as CallWithValue<T>>::call(*__comp, pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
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
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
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
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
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
        *begin = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as PartitionWithEqualsOnLeft: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partition_with_equals_on_left::<*const CompilationDependency>);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as PartitionWithEqualsOnLeft: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partition_with_equals_on_left::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as PartitionWithEqualsOnLeft: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partition_with_equals_on_left::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as PartitionWithEqualsOnLeft: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partition_with_equals_on_left::<*mut ObjectData>);
#[cfg(feature = "torque_base")]
rt::forward!(*mut ObjectSlotKind as PartitionWithEqualsOnLeft: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partition_with_equals_on_left::<ObjectSlotKind>);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as PartitionWithEqualsOnLeftIndexValue<IndexValue<i32>>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) -> Self = __partition_with_equals_on_left_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as PartitionWithEqualsOnLeftIndexValue<CoverageBlock>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) -> Self = __partition_with_equals_on_left_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as PartitionWithEqualsOnLeftIndexValue<NumberFormatSpan>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) -> Self = __partition_with_equals_on_left_ptr::<NumberFormatSpan>);
#[cfg(feature = "shell")]
rt::forward!(*mut pair<string, *mut Counter> as PartitionWithEqualsOnLeftString: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut LessVoid) -> Self = crate::src::d8::copies::lib::algorithm::__partition_with_equals_on_left);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as PartitionWithEqualsOnLeft: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partition_with_equals_on_left_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(*mut string as PartitionWithEqualsOnLeftString: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partition_with_equals_on_left_string_2);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as PartitionWithEqualsOnLeftString: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut LessVoid) -> Self = __partition_with_equals_on_left_shared_function_info_and_count);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as PartitionWithEqualsOnLeftIndexValue<BreakLocation>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) -> Self = __partition_with_equals_on_left_break_location);

pub trait InsertionSortIndexValue<T>: Sized {
    unsafe fn __insertion_sort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>);
}

pub trait InsertionSort: Sized {
    unsafe fn __insertion_sort(__first: Self, __last: Self, __comp: *mut LessVoid);
}

pub trait InsertionSortString: Sized {
    unsafe fn __insertion_sort(__first: Self, __last: Self, __comp: *mut LessVoid);
}

pub trait InsertionSortUnguardedIndexValue<T>: Sized {
    unsafe fn __insertion_sort_unguarded(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    );
}

pub trait InsertionSortUnguarded: Sized {
    unsafe fn __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut LessVoid);
}

pub trait InsertionSortUnguardedString: Sized {
    unsafe fn __insertion_sort_unguarded(__first: Self, __last: Self, __comp: *mut LessVoid);
}

pub trait InsertionSortIncompleteIndexValue<T>: Sized {
    unsafe fn __insertion_sort_incomplete(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    ) -> bool;
}

pub trait InsertionSortIncomplete: Sized {
    unsafe fn __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut LessVoid) -> bool;
}

pub trait InsertionSortIncompleteString: Sized {
    unsafe fn __insertion_sort_incomplete(__first: Self, __last: Self, __comp: *mut LessVoid) -> bool;
}

pub trait PartitionWithEqualsOnRight: Sized {
    unsafe fn __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut LessVoid) -> pair<Self, bool>;
}

pub trait PartitionWithEqualsOnRightIndexValue<T>: Sized {
    unsafe fn __partition_with_equals_on_right(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    ) -> pair<Self, bool>;
}

pub trait PartitionWithEqualsOnRightString: Sized {
    unsafe fn __partition_with_equals_on_right(__first: Self, __last: Self, __comp: *mut LessVoid) -> pair<Self, bool>;
}

pub trait PartitionWithEqualsOnLeft: Sized {
    unsafe fn __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut LessVoid) -> Self;
}

pub trait PartitionWithEqualsOnLeftIndexValue<T>: Sized {
    unsafe fn __partition_with_equals_on_left(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    ) -> Self;
}

pub trait PartitionWithEqualsOnLeftString: Sized {
    unsafe fn __partition_with_equals_on_left(__first: Self, __last: Self, __comp: *mut LessVoid) -> Self;
}

/// The main sorting function.  Implements introsort combined with other ideas:
///  - option of using block quick sort for partitioning,
///  - guarded and unguarded insertion sort for small lengths,
///  - Tuckey's ninther technique for computing the pivot,
///  - check on whether partition was not required.
/// The implementation is partly based on Orson Peters' pattern-defeating
/// quicksort, published at: <https://github.com/orlp/pdqsort>.
#[cfg(feature = "v8")]
pub unsafe fn __introsort_wasm_code(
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
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy_wasm_code(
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
                __sort4_wasm_code(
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
                __sort5_wasm_code(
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
            __partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_wasm_code(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_classic_alg_policy_wasm_code(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_classic_alg_policy_wasm_code(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_classic_alg_policy_wasm_code(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_classic_alg_policy_wasm_code(__first.offset(half_len), __first, __last.sub(1), __comp);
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

pub unsafe fn __introsort_fn_ptr<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    mut __depth: isize,
    mut __leftmost: bool,
) where
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T> + IterSwapMut<*mut T, *mut *mut T, *mut T>,
    *mut T: InsertionSortIndexValue<T>
        + InsertionSortUnguardedIndexValue<T>
        + PartialSortImpl<Option<unsafe fn(*const T, *const T) -> bool>>
        + PartitionWithEqualsOnLeftIndexValue<T>
        + PartitionWithEqualsOnRightIndexValue<T>
        + InsertionSortIncompleteIndexValue<T>,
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
                __sort3_classic_alg_policy_fn_ptr(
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
                return;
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
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                <*mut T as InsertionSortIndexValue<T>>::__insertion_sort(__first, __last, __comp);
            } else {
                <*mut T as InsertionSortUnguardedIndexValue<T>>::__insertion_sort_unguarded(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ref_classic_alg_policy_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_fn_ptr(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_classic_alg_policy_fn_ptr(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_classic_alg_policy_fn_ptr(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_classic_alg_policy_fn_ptr(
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
            __sort3_classic_alg_policy_fn_ptr(__first.offset(half_len), __first, __last.sub(1), __comp);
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
            __first = <*mut T as PartitionWithEqualsOnLeftIndexValue<T>>::__partition_with_equals_on_left(
                __first, __last, __comp,
            );
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = <*mut T as PartitionWithEqualsOnRightIndexValue<T>>::__partition_with_equals_on_right(
            __first, __last, __comp,
        );
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = <*mut T as InsertionSortIncompleteIndexValue<T>>::__insertion_sort_incomplete(__first, i, __comp);
            if <*mut T as InsertionSortIncompleteIndexValue<T>>::__insertion_sort_incomplete(i.add(1), __last, __comp) {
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
        __introsort_fn_ptr(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_fn_ptr_ptr<T: Copy>(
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
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy_fn_ptr_ptr(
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
                __sort4_fn_ptr_ptr(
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
                __sort5_fn_ptr_ptr(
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
                __insertion_sort_ptr_ptr_fn(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_fn_ptr_ptr(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ref_classic_alg_policy_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_fn_ptr_ptr(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_classic_alg_policy_fn_ptr_ptr(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_classic_alg_policy_fn_ptr_ptr(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_classic_alg_policy_fn_ptr_ptr(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_classic_alg_policy_fn_ptr_ptr(__first.offset(half_len), __first, __last.sub(1), __comp);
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
            __first = __partition_with_equals_on_left_ptr_ptr_fn(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_ptr_ptr_fn(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_fn_ptr_ptr(__first, i, __comp);
            if __insertion_sort_incomplete_fn_ptr_ptr(i.add(1), __last, __comp) {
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
        __introsort_fn_ptr_ptr(__first, i, __comp, __depth, __leftmost);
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
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy_fn_ptr_2(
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
                __sort4_fn_ptr_2(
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
                __sort5_fn_ptr_2(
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
                __insertion_sort_ptr_2(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_fn_ptr_2(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ref_classic_alg_policy_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_fn_ptr_2(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_classic_alg_policy_fn_ptr_2(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_classic_alg_policy_fn_ptr_2(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_classic_alg_policy_fn_ptr_2(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_classic_alg_policy_fn_ptr_2(__first.offset(half_len), __first, __last.sub(1), __comp);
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
            __first = __partition_with_equals_on_left_ptr_2(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_ptr_2(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_fn_ptr_2(__first, i, __comp);
            if __insertion_sort_incomplete_fn_ptr_2(i.add(1), __last, __comp) {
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
        __introsort(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __introsort_fn_unaligned_slot<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
    mut __depth: i32,
    mut __leftmost: bool,
) where
    UnalignedSlot<T>: Sub,
{
    // Upper bound for using insertion sort for sorting.
    let limit: i32 = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: i32 = 128;
    loop {
        let len = <UnalignedSlot<T> as Sub>::sub(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if rt::known(*__comp)(
                    (*SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref().to_value(),
                    __first.deref().to_value(),
                ) {
                    IterOpsClassicAlgPolicy::iter_swap_ref(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy_fn_unaligned_slot(
                    __first,
                    __first.base.add::<N>(1),
                    *SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>),
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_fn_unaligned_slot(
                    __first,
                    __first.base.add::<N>(1),
                    __first.base.add::<N>(2),
                    *SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>),
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_fn_unaligned_slot(
                    __first,
                    __first.base.add::<N>(1),
                    __first.base.add::<N>(2),
                    __first.base.add::<N>(3),
                    *SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>),
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_unaligned_slot_fn::<_, N>(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_fn_unaligned_slot::<_, N>(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ref_classic_alg_policy_unaligned_slot::<_, _, N>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_fn_unaligned_slot(
                __first,
                __first.base.add::<N>(half_len as u32),
                SlotBase::sub_u32_mut::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1),
                __comp,
            );
            __sort3_classic_alg_policy_fn_unaligned_slot(
                __first.base.add::<N>(1),
                __first.base.add::<N>((half_len - 1) as u32),
                SlotBase::sub_u32_mut::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>, 2),
                __comp,
            );
            __sort3_classic_alg_policy_fn_unaligned_slot(
                __first.base.add::<N>(2),
                __first.base.add::<N>((half_len + 1) as u32),
                SlotBase::sub_u32_mut::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>, 3),
                __comp,
            );
            __sort3_classic_alg_policy_fn_unaligned_slot(
                __first.base.add::<N>((half_len - 1) as u32),
                __first.base.add::<N>(half_len as u32),
                __first.base.add::<N>((half_len + 1) as u32),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap_ref(__first, __first.base.add::<N>(half_len as u32));
        } else {
            __sort3_classic_alg_policy_fn_unaligned_slot(
                __first.base.add::<N>(half_len as u32),
                __first,
                SlotBase::sub_u32_mut::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1),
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
            && !rt::known(*__comp)(
                SlotBase::sub_u32_mut::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1)
                    .deref()
                    .to_value(),
                __first.deref().to_value(),
            )
        {
            __first = __partition_with_equals_on_left_unaligned_slot_fn::<_, N>(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_unaligned_slot_fn::<_, N>(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_fn_unaligned_slot::<_, N>(__first, i, __comp);
            if __insertion_sort_incomplete_fn_unaligned_slot::<_, N>(i.base.add::<N>(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                __first = *SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_fn_unaligned_slot::<_, N>(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        __first = *SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
    }
}

pub unsafe fn __introsort_void_ptr<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut LessVoid,
    mut __depth: isize,
    mut __leftmost: bool,
) where
    LessVoid: CallWithLhs<T, T, bool, T, T>,
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T> + IterSwapMut<*mut T, *mut *mut T, *mut T>,
    *mut T: InsertionSort
        + InsertionSortUnguarded
        + PartialSortImpl<LessVoid>
        + PartitionWithEqualsOnLeft
        + PartitionWithEqualsOnRight
        + InsertionSortIncomplete,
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
                __last = __last.sub(1);
                let p = __last as *const T;
                let p_2 = __first as *const T;
                if <LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *p, *p_2) {
                    <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(
                        __first, __last,
                    );
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy(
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
                <*mut T as InsertionSort>::__insertion_sort(__first, __last, __comp);
            } else {
                <*mut T as InsertionSortUnguarded>::__insertion_sort_unguarded(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ref_classic_alg_policy_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_classic_alg_policy(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_classic_alg_policy(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_classic_alg_policy(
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
            __sort3_classic_alg_policy(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !<LessVoid as CallWithLhs<T, T, bool, T, T>>::call(*__comp, *__first.sub(1), *__first) {
            __first = <*mut T as PartitionWithEqualsOnLeft>::__partition_with_equals_on_left(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = <*mut T as PartitionWithEqualsOnRight>::__partition_with_equals_on_right(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = <*mut T as InsertionSortIncomplete>::__insertion_sort_incomplete(__first, i, __comp);
            if <*mut T as InsertionSortIncomplete>::__insertion_sort_incomplete(i.add(1), __last, __comp) {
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
        __introsort_void_ptr(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_void_ptr_2<T: Copy>(
    mut __first: *mut T,
    mut __last: *mut T,
    __comp: *mut LessVoid,
    mut __depth: isize,
    mut __leftmost: bool,
) where
    LessVoid: CallWithLhs<*const T, *const T, bool, T, T>,
    IterOpsClassicAlgPolicy: IterSwapMut<*mut T, *mut *mut T, *mut *mut T> + IterSwapMut<*mut T, *mut *mut T, *mut T>,
    *mut T: InsertionSortString
        + InsertionSortUnguardedString
        + PartialSortImpl<LessVoid>
        + PartitionWithEqualsOnLeftString
        + PartitionWithEqualsOnRightString
        + InsertionSortIncompleteString,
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
                __last = __last.sub(1);
                let a = __last as *const T;
                if <LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__comp, a, __first) {
                    <IterOpsClassicAlgPolicy as IterSwapMut<*mut T, *mut *mut T, *mut *mut T>>::iter_swap(
                        __first, __last,
                    );
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy_void_ptr(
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
                return;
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
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                <*mut T as InsertionSortString>::__insertion_sort(__first, __last, __comp);
            } else {
                <*mut T as InsertionSortUnguardedString>::__insertion_sort_unguarded(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ref_classic_alg_policy_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_void_ptr(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_classic_alg_policy_void_ptr(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_classic_alg_policy_void_ptr(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_classic_alg_policy_void_ptr(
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
            __sort3_classic_alg_policy_void_ptr(__first.offset(half_len), __first, __last.sub(1), __comp);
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
            && !<LessVoid as CallWithLhs<*const T, *const T, bool, T, T>>::call(*__comp, __first.sub(1), __first)
        {
            __first =
                <*mut T as PartitionWithEqualsOnLeftString>::__partition_with_equals_on_left(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ =
            <*mut T as PartitionWithEqualsOnRightString>::__partition_with_equals_on_right(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = <*mut T as InsertionSortIncompleteString>::__insertion_sort_incomplete(__first, i, __comp);
            if <*mut T as InsertionSortIncompleteString>::__insertion_sort_incomplete(i.add(1), __last, __comp) {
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
        __introsort_void_ptr_2(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __introsort_void_unaligned_slot<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut LessVoid,
    mut __depth: i32,
    mut __leftmost: bool,
) where
    UnalignedSlot<T>: Sub,
    UnalignedSlotReference<T>: Lt,
    LessVoid:
        CallWithLhsF64<T, UnalignedSlotReference<T>> + CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    // Upper bound for using insertion sort for sorting.
    let limit: i32 = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: i32 = 128;
    loop {
        let len = <UnalignedSlot<T> as Sub>::sub(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                let a = (*SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>)).deref();
                if (*__comp).call(a, __first.deref()) {
                    IterOpsClassicAlgPolicy::iter_swap_ref(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy_void_unaligned_slot(
                    __first,
                    __first.base.add::<N>(1),
                    *SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>),
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_void_unaligned_slot(
                    __first,
                    __first.base.add::<N>(1),
                    __first.base.add::<N>(2),
                    *SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>),
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_void_unaligned_slot(
                    __first,
                    __first.base.add::<N>(1),
                    __first.base.add::<N>(2),
                    __first.base.add::<N>(3),
                    *SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>),
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_unaligned_slot_void::<_, N>(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_void::<_, N>(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ref_classic_alg_policy_unaligned_slot::<_, _, N>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_void_unaligned_slot(
                __first,
                __first.base.add::<N>(half_len as u32),
                SlotBase::sub_u32_mut::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1),
                __comp,
            );
            __sort3_classic_alg_policy_void_unaligned_slot(
                __first.base.add::<N>(1),
                __first.base.add::<N>((half_len - 1) as u32),
                SlotBase::sub_u32_mut::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>, 2),
                __comp,
            );
            __sort3_classic_alg_policy_void_unaligned_slot(
                __first.base.add::<N>(2),
                __first.base.add::<N>((half_len + 1) as u32),
                SlotBase::sub_u32_mut::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>, 3),
                __comp,
            );
            __sort3_classic_alg_policy_void_unaligned_slot(
                __first.base.add::<N>((half_len - 1) as u32),
                __first.base.add::<N>(half_len as u32),
                __first.base.add::<N>((half_len + 1) as u32),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap_ref(__first, __first.base.add::<N>(half_len as u32));
        } else {
            __sort3_classic_alg_policy_void_unaligned_slot(
                __first.base.add::<N>(half_len as u32),
                __first,
                SlotBase::sub_u32_mut::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1),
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
            && !(*__comp).call(
                SlotBase::sub_u32_mut::<N>(&raw mut __first as *mut SlotBase<UnalignedSlot<T>, T, 1>, 1).deref(),
                __first.deref(),
            )
        {
            __first = __partition_with_equals_on_left_unaligned_slot_void::<_, N>(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_unaligned_slot_void::<_, N>(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_void::<_, N>(__first, i, __comp);
            if __insertion_sort_incomplete_void::<_, N>(i.base.add::<N>(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                __first = *SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_void_unaligned_slot::<_, N>(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        __first = *SlotBase::inc::<N>(&raw mut i as *mut SlotBase<UnalignedSlot<T>, T, 1>);
    }
}

pub unsafe fn __introsort_ref<T: Copy, U: Copy>(
    mut __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut U,
    mut __depth: isize,
    mut __leftmost: bool,
) where
    U: CallWithValue<T>,
    *mut *mut T: PartialSortImpl<U>,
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
                __last = __last.sub(1);
                let a = *__last as *const T;
                if <U as CallWithValue<T>>::call(*__comp, a, *__first) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy_ref(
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
                __sort4_ref(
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
                __sort5_ref(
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
                __insertion_sort_ptr_ptr_ref(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_ref(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ref_classic_alg_policy_ptr(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_ref(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_classic_alg_policy_ref(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_classic_alg_policy_ref(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_classic_alg_policy_ref(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_classic_alg_policy_ref(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !<U as CallWithValue<T>>::call(*__comp, *__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_ptr_ptr_ref(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_ptr_ptr_ref(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_ref(__first, i, __comp);
            if __insertion_sort_incomplete_ref(i.add(1), __last, __comp) {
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
        __introsort_ref(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __introsort_enum_index_comparator<T: Copy, U: Copy>(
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
                    (*SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>))
                        .deref()
                        .to_u32(),
                    __first.deref().to_u32(),
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_classic_alg_policy_enum_index_comparator::<_, U>(
                    __first,
                    __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(1),
                    *SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>),
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_enum_index_comparator::<_, U>(
                    __first,
                    __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(1),
                    __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(2),
                    *SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>),
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_enum_index_comparator::<_, U>(
                    __first,
                    __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(1),
                    __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(2),
                    __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(3),
                    *SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>),
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_atomic_slot::<_, U>(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_enum_index_comparator::<_, U>(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_enum_index_comparator::<_, U>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_classic_alg_policy_enum_index_comparator::<_, U>(
                __first,
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(half_len as u32),
                SlotBase::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                    1,
                ),
                __comp,
            );
            __sort3_classic_alg_policy_enum_index_comparator::<_, U>(
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(1),
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>((half_len - 1) as u32),
                SlotBase::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                    2,
                ),
                __comp,
            );
            __sort3_classic_alg_policy_enum_index_comparator::<_, U>(
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(2),
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>((half_len + 1) as u32),
                SlotBase::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>,
                    3,
                ),
                __comp,
            );
            __sort3_classic_alg_policy_enum_index_comparator::<_, U>(
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>((half_len - 1) as u32),
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(half_len as u32),
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>((half_len + 1) as u32),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(half_len as u32));
        } else {
            __sort3_classic_alg_policy_enum_index_comparator::<_, U>(
                __first.base.add::<{ SLOT_DATA_SIZE_U32 }>(half_len as u32),
                __first,
                SlotBase::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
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
                SlotBase::sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(
                    &raw mut __first as *mut SlotBase<AtomicSlot, u32, 4>,
                    1,
                )
                .deref()
                .to_u32(),
                __first.deref().to_u32(),
            )
        {
            __first = __partition_with_equals_on_left_atomic_slot::<_, U>(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_atomic_slot::<_, U>(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_enum_index_comparator::<_, U>(__first, i, __comp);
            if __insertion_sort_incomplete_enum_index_comparator::<_, U>(
                i.base.add::<{ SLOT_DATA_SIZE_U32 }>(1),
                __last,
                __comp,
            ) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                __first = *SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_enum_index_comparator::<_, U>(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        __first = *SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut i as *mut SlotBase<AtomicSlot, u32, 4>);
    }
}

#[cfg(feature = "redline")]
rt::forward!(*mut *const Tunable as IntrosortWasmCode<*const Tunable>: __introsort(__first: Self, __last: Self, __comp: impl Fn(*const Tunable, *const Tunable) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_tunable);
#[cfg(feature = "redline")]
rt::forward!(*mut vector<usize, allocator<usize>> as Introsort<DataflowReducerReduceClosure>: __introsort(__first: Self, __last: Self, __comp: *mut DataflowReducerReduceClosure, __depth: isize, __leftmost: bool) = __introsort_reduce_closure);
#[cfg(feature = "v8")]
rt::forward!(*mut FastIterateArrayEntry as IntrosortWasmCode<FastIterateArrayEntry>: __introsort(__first: Self, __last: Self, __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_fast_iterate_array_entry);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut TurbofanCompilationJob, *mut *mut TurbofanCompilationJob, *mut *mut *mut TurbofanCompilationJob> as IntrosortTurbofanCompilationJob<TurbofanCompilationJob>: __introsort(__first: Self, __last: Self, __comp: impl Fn(*const TurbofanCompilationJob, *const TurbofanCompilationJob) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_turbofan_compilation_job);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<*mut DeoptimizationExit, *mut *mut DeoptimizationExit, *mut *mut *mut DeoptimizationExit> as IntrosortTurbofanCompilationJob<DeoptimizationExit>: __introsort(__first: Self, __last: Self, __comp: impl Fn(*const DeoptimizationExit, *const DeoptimizationExit) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_deoptimization_exit);
#[cfg(feature = "v8")]
rt::forward!(*mut *const TemplateHashMapEntryMap as IntrosortWasmCode<*const TemplateHashMapEntryMap>: __introsort(__first: Self, __last: Self, __comp: impl Fn(*const TemplateHashMapEntryMap, *const TemplateHashMapEntryMap) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_map);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as IntrosortWasmCode<usize>: __introsort(__first: Self, __last: Self, __comp: impl Fn(usize, usize) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_i32_i32_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, u32> as IntrosortWasmCode<pair<usize, u32>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_usize_pair);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<*const rt::c_void, *const rt::c_void> as Introsort<GetNodeBoundsClosure>: __introsort(__first: Self, __last: Self, __comp: *mut GetNodeBoundsClosure, __depth: isize, __leftmost: bool) = __introsort_void);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut BasePage as IntrosortWasmCode<*const BasePage>: __introsort(__first: Self, __last: Self, __comp: impl Fn(*const BasePage, *const BasePage) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_base_page);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, *mut NormalPage> as IntrosortWasmCode<pair<usize, *mut NormalPage>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(pair<usize, *mut NormalPage>, pair<usize, *mut NormalPage>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_usize_pair_2);
#[cfg(feature = "v8")]
rt::forward!(*mut ObjectStatsObjectData as IntrosortWasmCode<*const ObjectStatsObjectData>: __introsort(__first: Self, __last: Self, __comp: impl Fn(*const ObjectStatsObjectData, *const ObjectStatsObjectData) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_object_data);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ControlNode as IntrosortWasmCode<*mut ControlNode>: __introsort(__first: Self, __last: Self, __comp: impl Fn(*mut ControlNode, *mut ControlNode) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_control_node);
#[cfg(feature = "v8")]
rt::forward!(*mut Handle<String> as IntrosortWasmCode<Handle<String>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(Handle<String>, Handle<String>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_string);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut variables::Variable as IntrosortWasmCode<*mut variables::Variable>: __introsort(__first: Self, __last: Self, __comp: impl Fn(*mut variables::Variable, *mut variables::Variable) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_variable);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut Cluster as IntrosortWasmCode<*const Cluster>: __introsort(__first: Self, __last: Self, __comp: impl Fn(*const Cluster, *const Cluster) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_cluster);
#[cfg(feature = "v8")]
rt::forward!(*mut BuiltinDensitySlot as IntrosortWasmCode<BuiltinDensitySlot>: __introsort(__first: Self, __last: Self, __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_builtin_density_slot);
#[cfg(feature = "v8")]
rt::forward!(*mut LiftoffStackSlotsSlot as IntrosortWasmCode<*const LiftoffStackSlotsSlot>: __introsort(__first: Self, __last: Self, __comp: impl Fn(*const LiftoffStackSlotsSlot, *const LiftoffStackSlotsSlot) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_liftoff_stack_slots_slot);
#[cfg(feature = "v8")]
rt::forward!(*mut unique_ptr<WasmCode, default_delete<WasmCode>> as IntrosortWasmCode<unique_ptr<WasmCode, default_delete<WasmCode>>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool + Copy, __depth: isize, __leftmost: bool) = algorithm::__introsort_wasm_code);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as IntrosortWasmCode<u32>: __introsort(__first: Self, __last: Self, __comp: impl Fn(u32, u32) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_u32_u32);

#[cfg(feature = "v8")]
impl IntrosortWasmCode<*mut WasmCode> for *mut *mut WasmCode {
    #[inline(always)]
    unsafe fn __introsort(
        __first: Self,
        __last: Self,
        __comp: impl Fn(*mut WasmCode, *mut WasmCode) -> bool + Copy,
        __depth: isize,
        __leftmost: bool,
    ) {
        __introsort_wasm_code(__first, __last, __comp, __depth, __leftmost)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut StateTransition as IntrosortWasmCode<*const StateTransition>: __introsort(__first: Self, __last: Self, __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_state_transition);
#[cfg(feature = "unittests")]
rt::forward!(*mut pair<string, *mut Regexp> as IntrosortWasmCode<*const pair<string, *mut Regexp>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy, __depth: isize, __leftmost: bool) = crate::test_::unittests::copies::lib::algorithm::__introsort_string);
#[cfg(feature = "testing")]
rt::forward!(*mut InstructionStatisticsEntry as IntrosortWasmCode<InstructionStatisticsEntry>: __introsort(__first: Self, __last: Self, __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_instruction_statistics_entry);
#[cfg(feature = "testing")]
rt::forward!(*mut pair<i32, i32> as IntrosortWasmCode<pair<i32, u32>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_i32);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as Introsort<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>, __depth: isize, __leftmost: bool) = __introsort_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as Introsort<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>, __depth: isize, __leftmost: bool) = __introsort_fn_ptr::<BreakLocation>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as Introsort<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>, __depth: isize, __leftmost: bool) = __introsort_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as Introsort<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>, __depth: isize, __leftmost: bool) = __introsort_fn_ptr::<NumberFormatSpan>);

impl<T: Copy> Introsort<Option<unsafe fn(*const T, *const T) -> bool>> for *mut *mut T {
    #[inline(always)]
    unsafe fn __introsort(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
        __depth: isize,
        __leftmost: bool,
    ) {
        __introsort_fn_ptr_ptr::<T>(__first, __last, __comp, __depth, __leftmost)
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
impl<T: Copy, const N: usize> IntrosortUnalignedSlot<Option<unsafe fn(T, T) -> bool>, N> for UnalignedSlot<T>
where
    Self: Sub,
{
    #[inline(always)]
    unsafe fn __introsort(
        __first: Self,
        __last: Self,
        __comp: *mut Option<unsafe fn(T, T) -> bool>,
        __depth: i32,
        __leftmost: bool,
    ) {
        __introsort_fn_unaligned_slot::<T, N>(__first, __last, __comp, __depth, __leftmost)
    }
}

#[cfg(feature = "testing")]
rt::forward!(*mut pair<u32, u32> as Introsort<Option<unsafe fn(usize, usize) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>, __depth: isize, __leftmost: bool) = __introsort_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut f64 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_f64);
#[cfg(feature = "v8")]
rt::forward!(*mut f32 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_f32);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_i32_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut isize as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_isize);
#[cfg(feature = "v8")]
rt::forward!(*mut i16 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_i16);
#[cfg(feature = "v8")]
rt::forward!(*mut i8 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_i8);
#[cfg(feature = "v8")]
rt::forward!(*mut u8 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_u8);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_u32_fn);
#[cfg(feature = "v8")]
rt::forward!(*mut usize as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>, __depth: isize, __leftmost: bool) = __introsort_usize_ptr);
#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_void_ptr::<*const CompilationDependency>);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_void_ptr::<pair<usize, usize>>);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_void_ptr::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_void_ptr::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut ObjectData as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_void_ptr::<*mut ObjectData>);
#[cfg(feature = "shell")]
rt::forward!(*mut pair<string, *mut Counter> as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_void_ptr_2::<pair<string, *mut Counter>>);
#[cfg(feature = "v8")]
rt::forward!(*mut string as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_void_ptr_2::<string>);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_void_ptr_2::<SharedFunctionInfoAndCount>);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> IntrosortUnalignedSlot<LessVoid, N> for UnalignedSlot<T>
where
    Self: Sub,
    UnalignedSlotReference<T>: Lt,
    LessVoid:
        CallWithLhsF64<T, UnalignedSlotReference<T>> + CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    #[inline(always)]
    unsafe fn __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: i32, __leftmost: bool) {
        __introsort_void_unaligned_slot::<T, N>(__first, __last, __comp, __depth, __leftmost)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(*mut ObjectSlotKind as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: *mut LessVoid, __depth: isize, __leftmost: bool) = __introsort_object_slot_kind);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut Capture as Introsort<CaptureIndexLess>: __introsort(__first: Self, __last: Self, __comp: *mut CaptureIndexLess, __depth: isize, __leftmost: bool) = __introsort_ref::<Capture, CaptureIndexLess>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut LiveRange as Introsort<InactiveLiveRangeOrdering>: __introsort(__first: Self, __last: Self, __comp: *mut InactiveLiveRangeOrdering, __depth: isize, __leftmost: bool) = __introsort_ref::<LiveRange, InactiveLiveRangeOrdering>);
#[cfg(feature = "v8")]
rt::forward!(*mut *mut TopLevelLiveRange as Introsort<LiveRangeOrdering>: __introsort(__first: Self, __last: Self, __comp: *mut LiveRangeOrdering, __depth: isize, __leftmost: bool) = __introsort_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(*mut LoopInfo as Introsort<ProjectedPred>: __introsort(__first: Self, __last: Self, __comp: *mut ProjectedPred, __depth: isize, __leftmost: bool) = __introsort_loop_info);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as Introsort<greater<i32>>: __introsort(__first: Self, __last: Self, __comp: *mut greater<i32>, __depth: isize, __leftmost: bool) = __introsort_i32_i32_greater);

pub trait IntrosortWasmCode<T>: Sized {
    unsafe fn __introsort(
        __first: Self,
        __last: Self,
        __comp: impl Fn(T, T) -> bool + Copy,
        __depth: isize,
        __leftmost: bool,
    );
}

pub trait Introsort<T>: Sized {
    unsafe fn __introsort(__first: Self, __last: Self, __comp: *mut T, __depth: isize, __leftmost: bool);
}

pub trait IntrosortTurbofanCompilationJob<T>: Sized {
    unsafe fn __introsort(
        __first: Self,
        __last: Self,
        __comp: impl Fn(*const T, *const T) -> bool + Copy,
        __depth: isize,
        __leftmost: bool,
    );
}

pub trait IntrosortUnalignedSlot<T, const N: usize>: Sized {
    unsafe fn __introsort(__first: Self, __last: Self, __comp: *mut T, __depth: i32, __leftmost: bool);
}

#[inline]
pub unsafe fn __sort_dispatch_ptr<T: Copy, U: Copy>(
    __first: *mut T,
    __last: *mut T,
    __comp: impl Fn(U, U) -> bool + Copy,
) where
    *mut T: IntrosortWasmCode<U>,
{
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    <*mut T as IntrosortWasmCode<U>>::__introsort(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_dispatch<_Comp: Copy, T: Copy>(__first: *mut T, __last: *mut T, __comp: *mut _Comp)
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

#[inline]
pub unsafe fn __sort_dispatch_deque_iterator<T: Copy>(
    __first: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __last: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __comp: impl Fn(*const T, *const T) -> bool + Copy,
) where
    __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>: IntrosortTurbofanCompilationJob<T>,
{
    // log(0) is undefined, so don't try computing the depth
    if deque::eq(__first, __last) {
        return;
    }
    let depth_limit =
        2usize.wrapping_mul(__bit_log2(__to_unsigned_like(deque::sub::<_, 64>(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    <__deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T> as IntrosortTurbofanCompilationJob<T>>::__introsort(
        __first,
        __last,
        __comp,
        depth_limit,
        true,
    );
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
    __introsort_enum_index_comparator::<_, U>(__first, __last, __comp, depth_limit, true);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_dispatch_unaligned_slot<_Comp: Copy, T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: *mut _Comp,
) where
    UnalignedSlot<T>: Sub + IntrosortUnalignedSlot<_Comp, N>,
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
    <UnalignedSlot<T> as IntrosortUnalignedSlot<_Comp, N>>::__introsort(__first, __last, __comp, depth_limit, true);
}

impl<U: Copy, T: Copy> SortDispatchFastIterateArrayEntry<U> for *mut T
where
    Self: IntrosortWasmCode<U>,
{
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: impl Fn(U, U) -> bool + Copy) {
        __sort_dispatch_ptr::<T, U>(__first, __last, __comp)
    }
}

impl<_Comp: Copy, T: Copy> SortDispatchCompilationDependency<_Comp, 0, ()> for *mut T
where
    Self: Introsort<_Comp>,
{
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: *mut _Comp) {
        __sort_dispatch::<_Comp, T>(__first, __last, __comp)
    }
}

impl<T: Copy> SortDispatchFastIterateArrayEntry<*const T> for __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>
where
    Self: IntrosortTurbofanCompilationJob<T>,
{
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: impl Fn(*const T, *const T) -> bool + Copy) {
        __sort_dispatch_deque_iterator::<T>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(AtomicSlot as SortDispatchFastIterateArrayEntry<u32>: __sort_dispatch(__first: Self, __last: Self, __comp: impl Fn(u32, u32) -> bool + Copy) = algorithm::__sort_dispatch);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> SortDispatchCompilationDependency<EnumIndexComparator<T>, 0, U> for AtomicSlot
where
    Dictionary<T, U>: DetailsAt,
{
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: *mut EnumIndexComparator<T>) {
        __sort_dispatch_atomic_slot::<T, U>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
impl<_Comp: Copy, T: Copy, const N: usize> SortDispatchCompilationDependency<_Comp, N, ()> for UnalignedSlot<T>
where
    Self: Sub + IntrosortUnalignedSlot<_Comp, N>,
{
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: *mut _Comp) {
        __sort_dispatch_unaligned_slot::<_Comp, T, N>(__first, __last, __comp)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut i8 as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = crate::test_::unittests::copies::lib::algorithm::__sort_dispatch);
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

pub trait SortDispatchFastIterateArrayEntry<T>: Sized {
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: impl Fn(T, T) -> bool + Copy);
}

pub trait SortDispatchCompilationDependency<_Comp, const N: usize, T>: Sized {
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: *mut _Comp);
}

pub trait SortDispatch: Sized {
    unsafe fn __sort_dispatch(__first: Self, __last: Self, p3: LessVoid);
}

#[inline]
pub unsafe fn __sort_impl<_Comp: Copy, T: Copy>(__first: *mut T, __last: *mut T, __comp: *mut _Comp)
where
    *mut T: Introsort<_Comp>,
{
    __sort_dispatch(__unwrap_iter(__first), __unwrap_iter(__last), __comp);
}

#[inline]
pub unsafe fn __sort_impl_void<T: Copy>(__first: *mut T, __last: *mut T, __comp: *mut LessVoid)
where
    *mut T: SortDispatch,
{
    <*mut T as SortDispatch>::__sort_dispatch(__unwrap_iter(__first), __unwrap_iter(__last), *__comp);
}

#[inline]
pub unsafe fn __sort_impl_ptr<T: Copy, U: Copy>(__first: *mut T, __last: *mut T, __comp: impl Fn(U, U) -> bool + Copy)
where
    *mut T: IntrosortWasmCode<U>,
{
    __sort_dispatch_ptr(__unwrap_iter(__first), __unwrap_iter(__last), __comp);
}

#[inline]
pub unsafe fn __sort_impl_2<_RandomAccessIterator: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
    __comp: impl Fn(T, T) -> bool + Copy,
) where
    U: SortDispatchFastIterateArrayEntry<T>,
    V: Unwrap<_RandomAccessIterator, U>,
{
    <U as SortDispatchFastIterateArrayEntry<T>>::__sort_dispatch(
        __unwrap_iter_2::<_, V, U>(__first),
        __unwrap_iter_2::<_, V, U>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_void_wrap_iter<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __comp: *mut LessVoid,
) where
    *mut T: SortDispatch,
{
    <*mut T as SortDispatch>::__sort_dispatch(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut T>>, _>(__first),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<*mut T>>, _>(__last),
        *__comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_classic_alg_policy<
    _RandomAccessIterator: Copy,
    _Comp: Copy,
    T: Copy,
    const N: usize,
    U: Copy,
    V: Copy,
>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
    __comp: *mut _Comp,
) where
    T: SortDispatchCompilationDependency<_Comp, N, U>,
    V: Unwrap<_RandomAccessIterator, T>,
{
    <T as SortDispatchCompilationDependency<_Comp, N, U>>::__sort_dispatch(
        __unwrap_iter_2::<_, V, T>(__first),
        __unwrap_iter_2::<_, V, T>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn sort_with_comp_ptr<_Comp: Copy, T: Copy>(__first: *mut T, __last: *mut T, mut __comp: _Comp)
where
    *mut T: Introsort<_Comp>,
{
    __sort_impl(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_with_comp_void<T: Copy>(__first: *mut T, __last: *mut T, mut __comp: LessVoid)
where
    *mut T: SortDispatch,
{
    __sort_impl_void(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_with_comp_ptr_2<T: Copy, U: Copy>(
    __first: *mut T,
    __last: *mut T,
    __comp: impl Fn(U, U) -> bool + Copy,
) where
    *mut T: IntrosortWasmCode<U>,
{
    __sort_impl_ptr(__first, __last, __comp);
}

#[inline]
pub unsafe fn sort_with_comp_2<_RandomAccessIterator: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
    __comp: impl Fn(T, T) -> bool + Copy,
) where
    U: SortDispatchFastIterateArrayEntry<T>,
    V: Unwrap<_RandomAccessIterator, U>,
{
    __sort_impl_2::<_, _, U, V>(__first, __last, __comp);
}

#[inline]
pub unsafe fn sort_with_comp_void_wrap_iter<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    mut __comp: LessVoid,
) where
    *mut T: SortDispatch,
{
    __sort_impl_void_wrap_iter(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_with_comp<_RandomAccessIterator: Copy, _Comp: Copy, T: Copy, const N: usize, U: Copy, V: Copy>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
    mut __comp: _Comp,
) where
    T: SortDispatchCompilationDependency<_Comp, N, U>,
    V: Unwrap<_RandomAccessIterator, T>,
{
    __sort_impl_classic_alg_policy::<_, _, T, N, U, V>(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_2<T: Copy>(__first: *mut T, __last: *mut T)
where
    *mut T: SortDispatch,
{
    sort_with_comp_void(__first, __last, rt::zeroed!(LessVoid));
}

#[inline]
pub unsafe fn sort_wrap_iter<T: Copy>(__first: __wrap_iter<*mut T>, __last: __wrap_iter<*mut T>)
where
    *mut T: SortDispatch,
{
    sort_with_comp_void_wrap_iter(__first, __last, rt::zeroed!(LessVoid));
}

#[inline]
pub unsafe fn sort<_RandomAccessIterator: Copy, T: Copy, const N: usize, U: Copy>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
) where
    T: SortDispatchCompilationDependency<LessVoid, N, ()>,
    U: Unwrap<_RandomAccessIterator, T>,
{
    sort_with_comp::<_, LessVoid, T, N, (), U>(__first, __last, rt::zeroed!(LessVoid));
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

#[inline]
pub unsafe fn __sort_heap_ptr<T: Copy, U: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: impl Fn(U, U) -> bool + Copy,
) where
    *mut T: FloydSiftDownWasmCode<U> + SiftUpWasmCode<U>,
{
    let __comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_ptr_ptr(__first, __last, __comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap_ref_ptr_2<T: Copy, U: Copy>(__first: *mut T, mut __last: *mut T, __comp: *mut U)
where
    T: rt::Destroy + NewWithZone<*mut T, (), false, (), (), false> + OpAssign<*mut T, (), (), ()>,
    *mut T: FloydSiftDownString<U> + SiftUpUsizeVector<U>,
{
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_ptr_3(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap_ptr_deque_iterator<T: Copy>(
    __first: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    mut __last: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __comp: impl Fn(*const T, *const T) -> bool + Copy,
) where
    __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>:
        FloydSiftDownTurbofanCompilationJob<T> + SiftUpTurbofanCompilationJob<T>,
{
    let __comp_ref = __comp;
    let mut n = deque::sub::<_, 64>(__last, __first);
    while n > 1 {
        __pop_heap_deque_iterator(__first, __last, __comp_ref, n);
        __deque_iterator::dec::<64>(&raw mut __last);
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap_pair<T: Copy, U: Copy, V: Copy>(
    __first: *mut pair<T, U>,
    mut __last: *mut pair<T, U>,
    __comp: impl Fn(pair<T, V>, pair<T, V>) -> bool + Copy,
) where
    *mut pair<T, U>: FloydSiftDownUsize<T, V> + SiftUpUsize<T, V>,
{
    let __comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_ptr(__first, __last, __comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap_ref_ptr<T: Copy, U: Copy>(__first: *mut T, mut __last: *mut T, __comp: *mut U)
where
    *mut T: FloydSiftDownString<U> + SiftUpVoid<U>,
    T: OpAssign<*mut T, (), (), ()>,
{
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_ptr_2(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap<T: Copy, U: Copy>(__first: *mut T, mut __last: *mut T, __comp: *mut U)
where
    *mut T: FloydSiftDown<U> + SiftUp<U>,
{
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_heap_ref_unaligned_slot<T: Copy, U: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: *mut U,
) where
    UnalignedSlot<T>: Sub + FloydSiftDownUnalignedSlot<U, N> + SiftUpUnalignedSlot<U, N>,
{
    let comp_ref = __comp;
    let mut n = <UnalignedSlot<T> as Sub>::sub(__last, __first);
    while n > 1 {
        __pop_heap_unaligned_slot::<_, _, N>(__first, __last, comp_ref, n);
        SlotBase::dec::<N>(&raw mut __last as *mut SlotBase<UnalignedSlot<T>, T, 1>);
        n -= 1;
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_heap_enum_index_comparator<T: Copy, U: Copy>(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<T>,
) where
    Dictionary<T, U>: DetailsAt,
{
    let comp_ref = __comp;
    let mut n = slots_atomic::sub(__last, __first);
    while n > 1 {
        __pop_heap_atomic_slot::<_, U>(__first, __last, comp_ref, n);
        SlotBase::dec::<{ SLOT_DATA_SIZE_U32 }>(&raw mut __last as *mut SlotBase<AtomicSlot, u32, 4>);
        n -= 1;
    }
}

#[cfg(feature = "redline")]
rt::forward!(*mut vector<usize, allocator<usize>> as SortHeap<DataflowReducerReduceClosure>: __sort_heap(__first: Self, __last: Self, __comp: *mut DataflowReducerReduceClosure) = __sort_heap_ref_ptr_2::<vector<usize, allocator<usize>>, DataflowReducerReduceClosure>);
#[cfg(feature = "v8")]
rt::forward!(*mut string as SortHeap<LessVoid>: __sort_heap(__first: Self, __last: Self, __comp: *mut LessVoid) = __sort_heap_ref_ptr_2::<string, LessVoid>);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<*const rt::c_void, *const rt::c_void> as SortHeap<GetNodeBoundsClosure>: __sort_heap(__first: Self, __last: Self, __comp: *mut GetNodeBoundsClosure) = __sort_heap_ref_ptr::<pair<*const rt::c_void, *const rt::c_void>, GetNodeBoundsClosure>);
#[cfg(feature = "v8")]
rt::forward!(*mut BreakLocation as SortHeap<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>) = __sort_heap_ref_ptr::<BreakLocation, Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>);
#[cfg(feature = "testing")]
rt::forward!(*mut pair<u32, u32> as SortHeap<Option<unsafe fn(usize, usize) -> bool>>: __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(usize, usize) -> bool>) = __sort_heap_ref_ptr::<pair<u32, u32>, Option<unsafe fn(usize, usize) -> bool>>);
#[cfg(feature = "v8")]
rt::forward!(*mut pair<usize, usize> as SortHeap<LessVoid>: __sort_heap(__first: Self, __last: Self, __comp: *mut LessVoid) = __sort_heap_ref_ptr::<pair<usize, usize>, LessVoid>);
#[cfg(feature = "v8")]
rt::forward!(*mut SharedFunctionInfoAndCount as SortHeap<LessVoid>: __sort_heap(__first: Self, __last: Self, __comp: *mut LessVoid) = __sort_heap_ref_ptr::<SharedFunctionInfoAndCount, LessVoid>);
#[cfg(feature = "unittests")]
rt::forward!(*mut IndexValue<i32> as SortHeap<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>) = __sort_heap::<IndexValue<i32>, Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>);
#[cfg(feature = "v8")]
rt::forward!(*mut CoverageBlock as SortHeap<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>) = __sort_heap::<CoverageBlock, Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>);

impl<T: Copy, U: Copy> SortHeap<T> for *mut *mut U
where
    Self: FloydSiftDown<T> + SiftUp<T>,
{
    #[inline(always)]
    unsafe fn __sort_heap(__first: Self, __last: Self, __comp: *mut T) {
        __sort_heap::<*mut U, T>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut NumberFormatSpan as SortHeap<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>) = __sort_heap::<NumberFormatSpan, Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>);

impl<T: Copy> SortHeap<Option<unsafe fn(T, T) -> bool>> for *mut f64
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(T, T) -> bool>) {
        __sort_heap::<f64, Option<unsafe fn(T, T) -> bool>>(__first, __last, __comp)
    }
}

impl<T: Copy> SortHeap<Option<unsafe fn(T, T) -> bool>> for *mut f32
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(T, T) -> bool>) {
        __sort_heap::<f32, Option<unsafe fn(T, T) -> bool>>(__first, __last, __comp)
    }
}

impl<T: Copy> SortHeap<Option<unsafe fn(T, T) -> bool>> for *mut i32
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(T, T) -> bool>) {
        __sort_heap::<i32, Option<unsafe fn(T, T) -> bool>>(__first, __last, __comp)
    }
}

impl<T: Copy> SortHeap<Option<unsafe fn(T, T) -> bool>> for *mut isize
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(T, T) -> bool>) {
        __sort_heap::<isize, Option<unsafe fn(T, T) -> bool>>(__first, __last, __comp)
    }
}

impl<T: Copy> SortHeap<Option<unsafe fn(T, T) -> bool>> for *mut i16
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(T, T) -> bool>) {
        __sort_heap::<i16, Option<unsafe fn(T, T) -> bool>>(__first, __last, __comp)
    }
}

impl<T: Copy> SortHeap<Option<unsafe fn(T, T) -> bool>> for *mut i8
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(T, T) -> bool>) {
        __sort_heap::<i8, Option<unsafe fn(T, T) -> bool>>(__first, __last, __comp)
    }
}

impl<T: Copy> SortHeap<Option<unsafe fn(T, T) -> bool>> for *mut u8
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(T, T) -> bool>) {
        __sort_heap::<u8, Option<unsafe fn(T, T) -> bool>>(__first, __last, __comp)
    }
}

impl<T: Copy> SortHeap<Option<unsafe fn(T, T) -> bool>> for *mut u32
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(T, T) -> bool>) {
        __sort_heap::<u32, Option<unsafe fn(T, T) -> bool>>(__first, __last, __comp)
    }
}

impl<T: Copy> SortHeap<Option<unsafe fn(T, T) -> bool>> for *mut usize
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(T, T) -> bool>) {
        __sort_heap::<usize, Option<unsafe fn(T, T) -> bool>>(__first, __last, __comp)
    }
}

rt::forward!(*mut u16 as SortHeap<Option<unsafe fn(u16, u16) -> bool>>: __sort_heap(__first: Self, __last: Self, __comp: *mut Option<unsafe fn(u16, u16) -> bool>) = __sort_heap::<u16, Option<unsafe fn(u16, u16) -> bool>>);
#[cfg(feature = "v8")]
rt::forward!(*mut *const CompilationDependency as SortHeap<LessVoid>: __sort_heap(__first: Self, __last: Self, __comp: *mut LessVoid) = __sort_heap::<*const CompilationDependency, LessVoid>);
#[cfg(feature = "unittests")]
rt::forward!(*mut SnapshotScopeId as SortHeap<LessVoid>: __sort_heap(__first: Self, __last: Self, __comp: *mut LessVoid) = __sort_heap::<SnapshotScopeId, LessVoid>);
#[cfg(feature = "unittests")]
rt::forward!(*mut TaggedObject as SortHeap<LessVoid>: __sort_heap(__first: Self, __last: Self, __comp: *mut LessVoid) = __sort_heap::<TaggedObject, LessVoid>);
#[cfg(feature = "shell")]
rt::forward!(*mut pair<string, *mut Counter> as SortHeap<LessVoid>: __sort_heap(__first: Self, __last: Self, __comp: *mut LessVoid) = crate::src::d8::copies::lib::algorithm::__sort_heap);
#[cfg(feature = "torque_base")]
rt::forward!(*mut ObjectSlotKind as SortHeap<LessVoid>: __sort_heap(__first: Self, __last: Self, __comp: *mut LessVoid) = __sort_heap_object_slot_kind);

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
    if !eq_wrap_iter(__first1, __last1) {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(unique_ptr_2<T, *mut __destruct_n>, h = unique_ptr_2::with_ptr(__first2, &raw mut d));
        let mut last2 = __first2;
        __construct_at_with_arg::<T>(last2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
        last2 = last2.add(1);
        while !eq_wrap_iter(*__wrap_iter::<*mut T>::inc(&raw mut __first1), __last1) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if <U as CallWithContext<T, T, bool>>::call(__comp, *__first1.deref(), *i2) {
                __construct_at_with_arg(j2, *i2);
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
                *j2 = *IterOpsClassicAlgPolicy::__iter_move_2(__first1);
            } else {
                __construct_at_with_arg::<T>(j2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            }
            last2 = last2.add(1);
        }
        unique_ptr_2::release(&raw mut h);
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
    if !eq_wrap_iter(__first1, __last1) {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(
            unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>,
            h = unique_ptr_2::with_ptr(__first2, &raw mut d)
        );
        let mut last2 = __first2;
        __construct_at_with_arg_2(last2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
        last2 = last2.add(1);
        while !eq_wrap_iter(*__wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first1), __last1) {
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
                __construct_at_with_arg_2(j2, i2);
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
                    pair::assign_move(j2, i2);
                    j2 = j2.sub(1);
                }
                pair::assign_move(j2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            } else {
                __construct_at_with_arg_2(j2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            }
            last2 = last2.add(1);
        }
        unique_ptr_2::release(&raw mut h);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_move_flush_nodes_to_block_closure<T: Copy>(
    mut __first1: *mut pair<i32, *mut maglev_ir::Node>,
    __last1: *mut pair<i32, *mut maglev_ir::Node>,
    __first2: *mut pair<i32, *mut maglev_ir::Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(
            unique_ptr_2<pair<i32, *mut maglev_ir::Node>, *mut __destruct_n>,
            h = unique_ptr_2::with_ptr(__first2, &raw mut d)
        );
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
            if FlushNodesToBlockClosure::call(__comp, *__first1, *i2) {
                __construct_at_with_arg(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && FlushNodesToBlockClosure::call(__comp, *__first1, *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair::assign_move(j2, i2);
                    j2 = j2.sub(1);
                }
                pair::assign_move(j2, IterOpsClassicAlgPolicy::__iter_move(__first1));
            } else {
                __construct_at_with_arg(j2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
            }
            last2 = last2.add(1);
        }
        unique_ptr_2::release(&raw mut h);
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
        rt::scoped!(unique_ptr_2<*mut Tree, *mut __destruct_n>, h = unique_ptr_2::with_ptr(__first2, &raw mut d));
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
            if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
                __comp, __first1, i2,
            ) {
                __construct_at_with_arg(j2, *i2);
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
                *j2 = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            } else {
                __construct_at_with_arg(j2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
            }
            last2 = last2.add(1);
        }
        unique_ptr_2::release(&raw mut h);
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
    rt::scoped!(unique_ptr_2<T, *mut __destruct_n>, h = unique_ptr_2::with_ptr(__result, &raw mut d));
    loop {
        if eq_wrap_iter(__first1, __last1) {
            while !eq_wrap_iter(__first2, __last2) {
                __construct_at_with_arg::<T>(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first2));
                __wrap_iter::<*mut T>::inc(&raw mut __first2);
                __result = __result.add(1);
            }
            unique_ptr_2::release(&raw mut h);
            return;
        }
        if eq_wrap_iter(__first2, __last2) {
            while !eq_wrap_iter(__first1, __last1) {
                __construct_at_with_arg::<T>(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __wrap_iter::<*mut T>::inc(&raw mut __first1);
                __result = __result.add(1);
            }
            unique_ptr_2::release(&raw mut h);
            return;
        }
        if <U as CallWithContext<T, T, bool>>::call(__comp, *__first2.deref(), *__first1.deref()) {
            __construct_at_with_arg::<T>(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first2));
            __wrap_iter::<*mut T>::inc(&raw mut __first2);
        } else {
            __construct_at_with_arg::<T>(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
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
        h = unique_ptr_2::with_ptr(__result, &raw mut d)
    );
    loop {
        if eq_wrap_iter(__first1, __last1) {
            while !eq_wrap_iter(__first2, __last2) {
                __construct_at_with_arg_2(__result, IterOpsClassicAlgPolicy::__iter_move_2(__first2));
                __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first2);
                __result = __result.add(1);
            }
            unique_ptr_2::release(&raw mut h);
            return;
        }
        if eq_wrap_iter(__first2, __last2) {
            while !eq_wrap_iter(__first1, __last1) {
                __construct_at_with_arg_2(__result, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first1);
                __result = __result.add(1);
            }
            unique_ptr_2::release(&raw mut h);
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
            __construct_at_with_arg_2(__result, IterOpsClassicAlgPolicy::__iter_move_2(__first2));
            __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first2);
        } else {
            __construct_at_with_arg_2(__result, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __merge_move_construct_flush_nodes_to_block_closure<T: Copy>(
    mut __first1: *mut pair<i32, *mut maglev_ir::Node>,
    __last1: *mut pair<i32, *mut maglev_ir::Node>,
    mut __first2: *mut pair<i32, *mut maglev_ir::Node>,
    __last2: *mut pair<i32, *mut maglev_ir::Node>,
    mut __result: *mut pair<i32, *mut maglev_ir::Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
) {
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(
        unique_ptr_2<pair<i32, *mut maglev_ir::Node>, *mut __destruct_n>,
        h = unique_ptr_2::with_ptr(__result, &raw mut d)
    );
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move(__first2));
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            unique_ptr_2::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move(__first1));
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            unique_ptr_2::release(&raw mut h);
            return;
        }
        if FlushNodesToBlockClosure::call(__comp, *__first2, *__first1) {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move(__first2));
            __first2 = __first2.add(1);
        } else {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move(__first1));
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
    rt::scoped!(unique_ptr_2<*mut Tree, *mut __destruct_n>, h = unique_ptr_2::with_ptr(__result, &raw mut d));
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move(__first2));
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            unique_ptr_2::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move(__first1));
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            unique_ptr_2::release(&raw mut h);
            return;
        }
        if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
            __comp, __first2, __first1,
        ) {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move(__first2));
            __first2 = __first2.add(1);
        } else {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move(__first1));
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
                *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
                __first1 = __first1.add(1);
                __wrap_iter::<*mut T>::inc(&raw mut __result);
            }
            return;
        }
        if <U as CallWithContext<T, T, bool>>::call(__comp, *__first2, *__first1) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut T>::inc(&raw mut __result);
    }
    while __first2 != __last2 {
        *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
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
                pair::assign_move(__result.deref(), IterOpsClassicAlgPolicy::__iter_move(__first1));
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
            pair::assign_move(__result.deref(), IterOpsClassicAlgPolicy::__iter_move(__first2));
            __first2 = __first2.add(1);
        } else {
            pair::assign_move(__result.deref(), IterOpsClassicAlgPolicy::__iter_move(__first1));
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __result);
    }
    while __first2 != __last2 {
        pair::assign_move(__result.deref(), IterOpsClassicAlgPolicy::__iter_move(__first2));
        __first2 = __first2.add(1);
        __wrap_iter::<*mut pair<BuilderSlot, *mut Statement>>::inc(&raw mut __result);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __merge_move_assign_flush_nodes_to_block_closure<T: Copy>(
    mut __first1: *mut pair<i32, *mut maglev_ir::Node>,
    __last1: *mut pair<i32, *mut maglev_ir::Node>,
    mut __first2: *mut pair<i32, *mut maglev_ir::Node>,
    __last2: *mut pair<i32, *mut maglev_ir::Node>,
    mut __result: *mut pair<i32, *mut maglev_ir::Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair::assign_move(__result, IterOpsClassicAlgPolicy::__iter_move(__first1));
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if FlushNodesToBlockClosure::call(__comp, *__first2, *__first1) {
            pair::assign_move(__result, IterOpsClassicAlgPolicy::__iter_move(__first2));
            __first2 = __first2.add(1);
        } else {
            pair::assign_move(__result, IterOpsClassicAlgPolicy::__iter_move(__first1));
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        pair::assign_move(__result, IterOpsClassicAlgPolicy::__iter_move(__first2));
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
                *__result = *IterOpsClassicAlgPolicy::__iter_move(__first1);
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
            __comp, __first2, __first1,
        ) {
            *__result = *IterOpsClassicAlgPolicy::__iter_move(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        *__result = *IterOpsClassicAlgPolicy::__iter_move(__first2);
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
            __construct_at_with_arg::<T>(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(unique_ptr_2<T, *mut __destruct_n>, h2 = unique_ptr_2::with_ptr(__first2, &raw mut d));
            if <U as CallWithContext<T, T, bool>>::call(
                __comp,
                *(*__wrap_iter::<*mut T>::dec(&raw mut __last1)).deref(),
                *__first1.deref(),
            ) {
                __construct_at_with_arg::<T>(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__last1));
                __first2 = __first2.add(1);
                __construct_at_with_arg::<T>(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            } else {
                __construct_at_with_arg::<T>(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first2 = __first2.add(1);
                __construct_at_with_arg::<T>(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__last1));
            }
            unique_ptr_2::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.add(l2);
    __stable_sort(__first1, m, __comp, l2, __first2, l2);
    __stable_sort(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct(__first1, m, m, __last1, __first2, __comp);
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
            __construct_at_with_arg_2(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(
                unique_ptr_2<pair<BuilderSlot, *mut Statement>, *mut __destruct_n>,
                h2 = unique_ptr_2::with_ptr(__first2, &raw mut d)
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
                __construct_at_with_arg_2(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__last1));
                __first2 = __first2.add(1);
                __construct_at_with_arg_2(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            } else {
                __construct_at_with_arg_2(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first2 = __first2.add(1);
                __construct_at_with_arg_2(__first2, IterOpsClassicAlgPolicy::__iter_move_2(__last1));
            }
            unique_ptr_2::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_mutate_closure(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.add(l2);
    __stable_sort_mutate_closure(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_mutate_closure(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct_mutate_closure(__first1, m, m, __last1, __first2, __comp);
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_move<T: Copy>(
    __first1: *mut pair<i32, *mut maglev_ir::Node>,
    mut __last1: *mut pair<i32, *mut maglev_ir::Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
    __len: isize,
    mut __first2: *mut pair<i32, *mut maglev_ir::Node>,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(
                unique_ptr_2<pair<i32, *mut maglev_ir::Node>, *mut __destruct_n>,
                h2 = unique_ptr_2::with_ptr(__first2, &raw mut d)
            );
            __last1 = __last1.sub(1);
            let p = __last1 as *const pair<i32, *mut maglev_ir::Node>;
            let p_2 = __first1 as *const pair<i32, *mut maglev_ir::Node>;
            if FlushNodesToBlockClosure::call(__comp, *p, *p_2) {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__last1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
            } else {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__last1));
            }
            unique_ptr_2::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_flush_nodes_to_block_closure(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.offset(l2);
    __stable_sort_flush_nodes_to_block_closure(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_flush_nodes_to_block_closure(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct_flush_nodes_to_block_closure(__first1, m, m, __last1, __first2, __comp);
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
            __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(unique_ptr_2<*mut Tree, *mut __destruct_n>, h2 = unique_ptr_2::with_ptr(__first2, &raw mut d));
            __last1 = __last1.sub(1);
            if <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
                __comp, __last1, __first1,
            ) {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__last1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
            } else {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__last1));
            }
            unique_ptr_2::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_stable_sort_closure(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.offset(l2);
    __stable_sort_stable_sort_closure(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_stable_sort_closure(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct_stable_sort_closure(__first1, m, m, __last1, __first2, __comp);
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
                IterOpsClassicAlgPolicy::iter_swap_ref(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_ptr_wrap_iter(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, &raw mut d));
        __stable_sort_move_ref(__first, m, __comp, l2, __buff);
        __stable_sort_move_ref(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_first(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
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
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_builder_slot(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, &raw mut d));
        __stable_sort_move_mutate_closure(__first, m, __comp, l2, __buff);
        __stable_sort_move_mutate_closure(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign_mutate_closure(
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
    __stable_sort_mutate_closure(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_mutate_closure(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_first_mutate_closure(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_flush_nodes_to_block_closure<T: Copy>(
    __first: *mut pair<i32, *mut maglev_ir::Node>,
    mut __last: *mut pair<i32, *mut maglev_ir::Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
    __len: isize,
    __buff: *mut pair<i32, *mut maglev_ir::Node>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            let p = __last as *const pair<i32, *mut maglev_ir::Node>;
            let p_2 = __first as *const pair<i32, *mut maglev_ir::Node>;
            if FlushNodesToBlockClosure::call(__comp, *p, *p_2) {
                IterOpsClassicAlgPolicy::iter_swap_ptr(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_pair(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, &raw mut d));
        __stable_sort_move(__first, m, __comp, l2, __buff);
        __stable_sort_move(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign_flush_nodes_to_block_closure(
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
    __stable_sort_flush_nodes_to_block_closure(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_flush_nodes_to_block_closure(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_first_flush_nodes_to_block_closure(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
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
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_tree(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, &raw mut d));
        __stable_sort_move_stable_sort_closure(__first, m, __comp, l2, __buff);
        __stable_sort_move_stable_sort_closure(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign_stable_sort_closure(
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
    __stable_sort_stable_sort_closure(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_stable_sort_closure(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_first_stable_sort_closure(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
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
impl<T: Copy> StableSortI32<FlushNodesToBlockClosure<T>> for *mut pair<i32, *mut maglev_ir::Node> {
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
pub unsafe fn __stable_sort_impl_ptr___wrap_iter<_Compare: Copy, T: Copy, const N: isize>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __comp: *mut _Compare,
) where
    unique_ptr_2<T, __temporary_buffer_deleter<T>>: rt::Destroy,
    __wrap_iter<*mut T>: StableSort<_Compare, T>,
{
    let len = sub_wrap_iter_ptr_ptr(__last, __first);
    rt::scoped!(unique_ptr_2<T, __temporary_buffer_deleter<T>>, unique_buf = <unique_ptr_2<T, __temporary_buffer_deleter<T>>>::new());
    let mut buf = pair::<*mut T, isize>::with_t1(ptr::null_mut(), 0);
    if len > N {
        <unique_ptr_2<T, __temporary_buffer_deleter<T>>>::assign_move(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<T>(len)).0,
        );
        buf.first = unique_buf.get_2();
        buf.second = (*unique_ptr_2::get_deleter(&raw mut unique_buf)).__count;
    }
    <__wrap_iter<*mut T> as StableSort<_Compare, T>>::__stable_sort(
        __first, __last, __comp, len, buf.first, buf.second,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_impl<_Compare: Copy, T: Copy, const N: isize>(
    __first: *mut T,
    __last: *mut T,
    __comp: *mut _Compare,
) where
    unique_ptr_2<T, __temporary_buffer_deleter<T>>: rt::Destroy,
    *mut T: StableSortI32<_Compare>,
{
    let len: isize = rt::ptr_diff(__last, __first);
    rt::scoped!(unique_ptr_2<T, __temporary_buffer_deleter<T>>, unique_buf = <unique_ptr_2<T, __temporary_buffer_deleter<T>>>::new());
    let mut buf = pair::<*mut T, isize>::with_t1(ptr::null_mut(), 0);
    if len > N {
        <unique_ptr_2<T, __temporary_buffer_deleter<T>>>::assign_move(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<T>(len)).0,
        );
        buf.first = unique_buf.get_2();
        buf.second = (*unique_ptr_2::get_deleter(&raw mut unique_buf)).__count;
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
        __stable_sort_impl_ptr___wrap_iter::<_Compare, T, N>(__first, __last, __comp)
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
        __stable_sort_impl::<_Compare, T, N>(__first, __last, __comp)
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
        IterOpsClassicAlgPolicy::iter_swap(__first1, __first2);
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
    while !eq_wrap_iter(__first1, __last1) {
        IterOpsClassicAlgPolicy::iter_swap_ref(__first1, __first2);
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
    while !eq_wrap_iter(__first, __last) {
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
    while !eq_wrap_iter(__first, __last) {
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
    while !eq_wrap_iter(__first, __last) {
        *__result.deref() = rt::known(__op)(*__first.deref() as i32) as i8;
        __wrap_iter::<*mut i8>::inc(&raw mut __first);
        __wrap_iter::<*mut i8>::inc(&raw mut __result);
    }
    __result
}

// unique

#[inline]
pub unsafe fn __unique_ptr<T: Copy>(
    mut __first: *mut T,
    __last: *mut T,
    __pred: *mut __equal_to,
) -> pair<*mut T, *mut T>
where
    __equal_to: CallWithLhs<T, T, bool, T, T>,
{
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
            if !<__equal_to as CallWithLhs<T, T, bool, T, T>>::call(*__pred, *__first, *i) {
                *{
                    __first = __first.add(1);
                    __first
                } = *IterOpsClassicAlgPolicy::__iter_move(i);
            }
        }
        __first = __first.add(1);
        return pair::with_u1(__first, i);
    }
    pair::with_u1(__first, __first)
}

#[inline]
pub unsafe fn __unique<T: Copy>(
    mut __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __pred: *mut __equal_to,
) -> pair<__wrap_iter<*mut T>, __wrap_iter<*mut T>>
where
    __equal_to: CallWithLhs<T, T, bool, T, T>,
{
    let proj = rt::room!(__identity);
    __first = __adjacent_find(__first, __last, *__pred, proj);
    if !eq_wrap_iter(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter::<*mut T>::inc(&raw mut i);
        while !eq_wrap_iter(*__wrap_iter::<*mut T>::inc(&raw mut i), __last) {
            if !<__equal_to as CallWithLhs<T, T, bool, T, T>>::call(*__pred, *__first.deref(), *i.deref()) {
                *(*__wrap_iter::<*mut T>::inc(&raw mut __first)).deref() = *IterOpsClassicAlgPolicy::__iter_move_2(i);
            }
        }
        __wrap_iter::<*mut T>::inc(&raw mut __first);
        return pair::with_u1(__first, i);
    }
    pair::with_u1(__first, __first)
}

impl<T: Copy> Unique for *mut T
where
    __equal_to: CallWithLhs<T, T, bool, T, T>,
{
    #[inline(always)]
    unsafe fn __unique(__first: Self, __last: Self, __pred: *mut __equal_to) -> pair<*mut T, *mut T> {
        __unique_ptr::<T>(__first, __last, __pred)
    }
}

impl<T: Copy> Unique for __wrap_iter<*mut T>
where
    __equal_to: CallWithLhs<T, T, bool, T, T>,
{
    #[inline(always)]
    unsafe fn __unique(
        __first: Self,
        __last: Self,
        __pred: *mut __equal_to,
    ) -> pair<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
        __unique::<T>(__first, __last, __pred)
    }
}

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
    pub _of: PhantomData<_Iter>,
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
    UnwrapIterImplFalse<__tree_const_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>>>;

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
    pub _of: PhantomData<_Iter>,
}

#[cfg(feature = "unittests")]
pub type UnwrapIterImplI8 = __unwrap_iter_impl<*const variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeVariant =
    __unwrap_iter_impl<*const variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeVariant_2 =
    __unwrap_iter_impl<*const variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplFlag = __unwrap_iter_impl<*const variant_2<__traits<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "testing")]
pub type UnwrapIterImplWasmValue =
    __unwrap_iter_impl<*const variant_2<__traits<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>;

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
pub type UnwrapIterImplI8_2 = __unwrap_iter_impl<*mut variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeVariant_3 =
    __unwrap_iter_impl<*mut variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeVariant_4 =
    __unwrap_iter_impl<*mut variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplFlag_2 = __unwrap_iter_impl<*mut variant_2<__traits<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "testing")]
pub type UnwrapIterImplWasmValue_2 =
    __unwrap_iter_impl<*mut variant_2<__traits<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>;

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
        __orig_iter.add(rt::ptr_diff(__unwrapped_iter, __to_address(__orig_iter)))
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
pub unsafe fn __unwrap_iter_2<_Iter: Copy, _Impl: Copy, T: Copy>(__i: _Iter) -> T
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
    pair::<_Iter, _Iter>::with_u1(__unwrap_iter(__first), __unwrap_iter(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2<_Iter: Copy, T: Copy, U: Copy>(__first: _Iter, __last: _Iter) -> pair<T, T>
where
    U: Unwrap<_Iter, T>,
{
    pair::<T, T>::with_u1(__unwrap_iter_2::<_, U, T>(__first), __unwrap_iter_2::<_, U, T>(__last))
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
    __rewrap_iter::<_Sent, _, T>(__orig_iter, __iter)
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
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if __invoke_ref_2::<_, _, _Tp, bool>(__comp, *__value, *__invoke::<*mut _Tp, _, _, _>(*__proj, mid.deref())) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut _Tp>::inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_pair<T: Copy, U: Copy, V: Copy>(
    mut __first: __wrap_iter<*mut pair<T, U>>,
    __last: __wrap_iter<*mut pair<T, U>>,
    __value: *const pair<T, U>,
    __comp: *mut V,
    __proj: *mut __identity,
) -> __wrap_iter<*mut pair<T, U>>
where
    *mut V: InvokeMutateClosure<T, U, *const pair<T, U>, *mut pair<T, U>>,
{
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if <*mut V as InvokeMutateClosure<T, U, *const pair<T, U>, *mut pair<T, U>>>::__invoke(
            __comp,
            __value,
            __invoke::<*mut pair<T, U>, _, _, _>(*__proj, mid.deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut pair<T, U>>::inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_ptr<_Tp: Copy, T: Copy, U: Copy>(
    mut __first: *const T,
    __last: *const T,
    __value: *const _Tp,
    __comp: impl Fn(_Tp, U) -> bool + Copy,
    __proj: *mut __identity,
) -> *const T
where
    _Tp: InvokeOpIndex<U, T, *const _Tp, *const T>,
{
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if <_Tp as InvokeOpIndex<U, T, *const _Tp, *const T>>::__invoke(
            __comp,
            *__value,
            *__invoke::<*const T, _, _, _>(*__proj, mid),
        ) {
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
    mut __first: *mut pair<i32, *mut maglev_ir::Node>,
    __last: *mut pair<i32, *mut maglev_ir::Node>,
    __value: *const pair<i32, *mut maglev_ir::Node>,
    __comp: *mut FlushNodesToBlockClosure<T>,
    __proj: *mut __identity,
) -> *mut pair<i32, *mut maglev_ir::Node> {
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if __invoke_with_3_args_2::<_, _, pair<i32, *mut maglev_ir::Node>, _, _, _, _, _, _, _, _, _, _, _>(
            __comp,
            *__value,
            *__invoke::<*mut pair<i32, *mut maglev_ir::Node>, _, _, _>(*__proj, mid),
        ) {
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
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if __invoke_tree_ref(__comp, __value, __invoke::<*mut *mut Tree, _, _, _>(*__proj, mid)) {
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
    _Compare: CallWithValue<LiveRange>,
{
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if __invoke_ref_5(*__comp, *__value, *__invoke::<*mut *mut LiveRange, _, _, _>(*__proj, mid)) {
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

pub trait InvokeOpIndex<T, U, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: impl Fn(Self, T) -> bool + Copy, __args_2: Self, __args_3: U) -> bool;
}

#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<*mut u32> as UpperBound<u32, OnAddedClosure>: __upper_bound(__first: Self, __last: Self, __value: *const u32, __comp: *mut OnAddedClosure, __proj: *mut __identity) -> Self = __upper_bound::<u32, OnAddedClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut CaseInfo> as UpperBound<CaseInfo, CasesSortedByValueClosure>: __upper_bound(__first: Self, __last: Self, __value: *const CaseInfo, __comp: *mut CasesSortedByValueClosure, __proj: *mut __identity) -> Self = __upper_bound::<CaseInfo, CasesSortedByValueClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut WasmExport> as UpperBound<WasmExport, DecodeExportSectionClosure>: __upper_bound(__first: Self, __last: Self, __value: *const WasmExport, __comp: *mut DecodeExportSectionClosure, __proj: *mut __identity) -> Self = __upper_bound::<WasmExport, DecodeExportSectionClosure>);
#[cfg(feature = "v8")]
rt::forward!(*mut UseInterval as UpperBoundBlock<LifetimePosition, UseInterval>: __upper_bound(__first: Self, __last: Self, __value: *const LifetimePosition, __comp: impl Fn(LifetimePosition, UseInterval) -> bool + Copy, __proj: *mut __identity) -> Self = __upper_bound_use_interval);

impl<_Tp: Copy, U: Copy, T: Copy> UpperBoundBlock<_Tp, U> for *const T
where
    _Tp: InvokeOpIndex<U, T, *const _Tp, Self>,
{
    #[inline(always)]
    unsafe fn __upper_bound(
        __first: Self,
        __last: Self,
        __value: *const _Tp,
        __comp: impl Fn(_Tp, U) -> bool + Copy,
        __proj: *mut __identity,
    ) -> Self {
        __upper_bound_ptr::<_Tp, T, U>(__first, __last, __value, __comp, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const i32> as UpperBoundBlock<*const i8, i32>: __upper_bound(__first: Self, __last: Self, __value: *const *const i8, __comp: impl Fn(*const i8, i32) -> bool + Copy, __proj: *mut __identity) -> Self = algorithm::__upper_bound_i32);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*const pair<*const rt::c_void, *const rt::c_void>> as UpperBoundLiveRange<*const rt::c_void, TryFindNodeClosure>: __upper_bound(__first: Self, __last: Self, __value: *const *const rt::c_void, __comp: *mut TryFindNodeClosure, __proj: *mut __identity) -> Self = __upper_bound_try_find_node_closure);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<*mut SpillSlotInfo> as UpperBoundBlock<u32, SpillSlotInfo>: __upper_bound(__first: Self, __last: Self, __value: *const u32, __comp: impl Fn(u32, SpillSlotInfo) -> bool + Copy, __proj: *mut __identity) -> Self = __upper_bound_spill_slot_info);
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
    _Compare: CallWithValue<LiveRange>,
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

pub trait UpperBoundBlock<_Tp, T>: Sized {
    unsafe fn __upper_bound(
        __first: Self,
        __last: Self,
        __value: *const _Tp,
        __comp: impl Fn(_Tp, T) -> bool + Copy,
        __proj: *mut __identity,
    ) -> Self;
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
pub unsafe fn upper_bound_with_comp_2<_ForwardIterator: Copy, _Tp: Copy, _Compare: Copy>(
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

#[inline]
pub unsafe fn upper_bound_with_comp<_ForwardIterator: Copy, _Tp: Copy, T: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: *const _Tp,
    __comp: impl Fn(_Tp, T) -> bool + Copy,
) -> _ForwardIterator
where
    _ForwardIterator: UpperBoundBlock<_Tp, T>,
{
    <_ForwardIterator as UpperBoundBlock<_Tp, T>>::__upper_bound(
        __first,
        __last,
        __value,
        __comp,
        &mut rt::zeroed!(__identity),
    )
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
    upper_bound_with_comp_2::<_, _, LessVoid>(__first, __last, __value, rt::zeroed!(LessVoid))
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/algorithm.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
