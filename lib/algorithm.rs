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
// From third_party/libc++/src/include/__algorithm/adjacent_find.h, third_party/libc++/src/include/__algorithm/all_of.h, third_party/libc++/src/include/__algorithm/any_of.h, third_party/libc++/src/include/__algorithm/binary_search.h, third_party/libc++/src/include/__algorithm/clamp.h, third_party/libc++/src/include/__algorithm/comp.h, third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/copy_backward.h, third_party/libc++/src/include/__algorithm/copy_if.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/count.h, third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/equal.h, third_party/libc++/src/include/__algorithm/fill.h, third_party/libc++/src/include/__algorithm/fill_n.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/find_end.h, third_party/libc++/src/include/__algorithm/find_first_of.h, third_party/libc++/src/include/__algorithm/find_if.h, third_party/libc++/src/include/__algorithm/for_each.h, third_party/libc++/src/include/__algorithm/for_each_segment.h, third_party/libc++/src/include/__algorithm/half_positive.h, third_party/libc++/src/include/__algorithm/in_out_result.h, third_party/libc++/src/include/__algorithm/includes.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/iter_swap.h, third_party/libc++/src/include/__algorithm/iterator_operations.h, third_party/libc++/src/include/__algorithm/lexicographical_compare.h, third_party/libc++/src/include/__algorithm/lexicographical_compare_three_way.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/make_heap.h, third_party/libc++/src/include/__algorithm/make_projected.h, third_party/libc++/src/include/__algorithm/max.h, third_party/libc++/src/include/__algorithm/max_element.h, third_party/libc++/src/include/__algorithm/min.h, third_party/libc++/src/include/__algorithm/min_element.h, third_party/libc++/src/include/__algorithm/mismatch.h, third_party/libc++/src/include/__algorithm/move.h, third_party/libc++/src/include/__algorithm/move_backward.h, third_party/libc++/src/include/__algorithm/none_of.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/partition.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/ranges_all_of.h, third_party/libc++/src/include/__algorithm/ranges_any_of.h, third_party/libc++/src/include/__algorithm/ranges_equal.h, third_party/libc++/src/include/__algorithm/ranges_fill.h, third_party/libc++/src/include/__algorithm/ranges_lower_bound.h, third_party/libc++/src/include/__algorithm/ranges_max_element.h, third_party/libc++/src/include/__algorithm/ranges_min_element.h, third_party/libc++/src/include/__algorithm/ranges_sort.h, third_party/libc++/src/include/__algorithm/ranges_transform.h, third_party/libc++/src/include/__algorithm/ranges_upper_bound.h, third_party/libc++/src/include/__algorithm/remove.h, third_party/libc++/src/include/__algorithm/remove_if.h, third_party/libc++/src/include/__algorithm/replace.h, third_party/libc++/src/include/__algorithm/reverse.h, third_party/libc++/src/include/__algorithm/rotate.h, third_party/libc++/src/include/__algorithm/search.h, third_party/libc++/src/include/__algorithm/set_intersection.h, third_party/libc++/src/include/__algorithm/shuffle.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/simd_utils.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/sort_heap.h, third_party/libc++/src/include/__algorithm/stable_sort.h, third_party/libc++/src/include/__algorithm/swap_ranges.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/unique.h, third_party/libc++/src/include/__algorithm/unique_copy.h, third_party/libc++/src/include/__algorithm/unwrap_iter.h, third_party/libc++/src/include/__algorithm/unwrap_range.h, third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_platform::{IdleTask, Task};
use crate::lib::{deque, iterator, map, memory};
use crate::lib::array::array;
use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::bit::{__bit_log2, __countr_zero};
use crate::lib::compare::{
    Closure, CmpUnspecifiedParam, eq_strong_ordering_2, ge, lt_strong_ordering, lt_strong_ordering_2, strong_ordering,
};
use crate::lib::deque::{__deque_iterator, __segmented_iterator_traits};
use crate::lib::functional::{RangesLess, __bind_front_t, __identity, greater, identity, less};
use crate::lib::hash_table::{HashNodeU32Usize, __hash_const_iterator, __hash_node, __hash_node_base};
use crate::lib::iterator::{
    ADVANCE, Advance, DISTANCE, Distance, ITER_MOVE, ITER_SWAP, IterSwapFn, MoveIteratorTask, NEXT,
    SpecializedAlgorithmStr, WrapIterU8Span, __advance, __distance, __fn, __next, __wrap_iter, advance,
    back_insert_iterator, bidirectional_iterator_tag, cmp, distance, eq_reverse_iterator, eq_reverse_iterator_ptr,
    eq_wrap_iter, forward_iterator_tag, insert_iterator, move_iterator, ne, ne_ptr___wrap_iter, next,
    ostreambuf_iterator, prev_with_n, random_access_iterator_tag, reverse_iterator, sub_wrap_iter,
};
use crate::lib::list::list;
use crate::lib::map::{MapIteratorU32U32, __map_const_iterator};
use crate::lib::memory::{
    CallI32, __allocate_unique_temporary_buffer, __assume_valid_range, __assume_valid_range_ptr_2,
    __assume_valid_range_ptr_ref, __assume_valid_range_ptr_wrap_iter, __assume_valid_range_wrap_iter,
    __construct_at_with_arg, __construct_at_with_arg_3, __destruct_n, __temporary_buffer_deleter, __to_address,
    allocator, default_delete, shared_ptr, unique_ptr, unique_ptr_2,
};
use crate::lib::span::span;
use crate::lib::string::{
    __constexpr_memchr, __constexpr_memchr_const, __constexpr_memcmp_equal, __constexpr_memmove,
    __constexpr_memmove_ptr, eq, eq_str, string,
};
use crate::lib::string_view::string_view;
use crate::lib::tree::{__tree_const_iterator, __tree_node, __tree_node_2, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::tuple::{TupleListList, tuple_3, tuple_4};
use crate::lib::type_traits::{
    CallWithVal, __invoke, __invoke_2, __invoke_closure, __invoke_closure_3, __invoke_equal_to,
    __invoke_find_generic_closure, __invoke_find_generic_closure_2, __invoke_find_generic_closure_ref, __invoke_fn_ref,
    __invoke_identity, __invoke_void, __to_unsigned_like, __to_unsigned_like_i32,
};
use crate::lib::unordered_map::{__hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::utility::{
    PairI32TreeConstIteratorI32, PairUsizeHashNodeHashConstIteratorUsize, __element_count, eq_fn, integer_sequence_4,
    make_pair, pair, swap, swap_mut, swap_string,
};
use crate::lib::vector::{MoveBackward, Remove, RemoveIfPooledVirtualMemory, vector};
use crate::opaque::{__single_iterator, __value_type};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::iterator::New;
use crate::src::base::logging::{EqUsize, Ne};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::SmallVector;
use crate::src::maglev::maglev_kna_map;
use crate::src::maglev::maglev_kna_map::{LeafNode, LeafNode_2, TreeNodeBase};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_iterator;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::copies::lib::algorithm::{__cond_swap, __partially_sorted_swap};
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporterRun;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::mutate_command::PrintAuditClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::algorithm;
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::algorithm::{
    __half_inplace_merge_mutate_closure, __half_inplace_merge_mutate_closure_2, __half_inplace_merge_on_added_closure,
    __stable_sort_mutate_closure, __stable_sort_mutate_closure_2, __stable_sort_on_added_closure, iter_swap_usize,
    iter_swap_variable,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::BuilderSlot;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, NativeFunction,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::OnAddedClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::stages::CaptureTrigger;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "redline")]
use crate::experimental::redline::minimizer::minimizer::DataflowReducerReduceClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::ExploreMutatorMutateClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::ProbingMutatorMutateClosure;
#[cfg(feature = "shell")]
use crate::lib::hash_table::HashNodeCounter;
#[cfg(feature = "shell")]
use crate::lib::tuple::TuplePromise;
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
use crate::src::torque::ast::{ClassFieldExpression, ConditionalAnnotation};
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::algorithm::{
    __copy_move_unwrap_iters_extern_macro_reverse_iterator, __copy_move_unwrap_iters_extern_macro_wrap_iter,
    __copy_n_string, __find_if_expression_key_closure, __introsort_object_slot_kind, __pop_heap_object_slot_kind,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{ExternMacro, Method};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::Instruction;
#[cfg(feature = "torque_base")]
use crate::src::torque::layout_loader::ExpressionKeyClosure;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{Field, ObjectSlotKind, Type, TypeChecker, VisitResult};
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::ContainsUpperCaseClosure;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, OpKind, SourceModuleSpec, StmtSpec,
    SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
#[cfg(feature = "unittests")]
use crate::lib::iterator::{WrapIterI32, WrapIterU16, WrapIterU8Vector};
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::map::{MapConstIteratorI32MachineRepresentation, MapConstIteratorInterpreterStateKey};
#[cfg(feature = "unittests")]
use crate::lib::tree::TreeNodeI32MachineRepresentation;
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
    __count_i32_deque_iterator, __count_i32_ptr, __count_instruction_operand, __find_if_machine_representation,
    __insertion_sort_incomplete_state_transition, __insertion_sort_incomplete_string,
    __insertion_sort_state_transition, __insertion_sort_string, __insertion_sort_unguarded_state_transition,
    __insertion_sort_unguarded_string, __partition_with_equals_on_left_state_transition,
    __partition_with_equals_on_left_string, __partition_with_equals_on_right_state_transition,
    __partition_with_equals_on_right_string, __pop_heap_state_transition, __pop_heap_string,
    __sift_down_state_transition, iter_swap_fuzz_test_fuzzer_impl_input, iter_swap_state_transition,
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
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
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
use crate::include::v8_isolate;
#[cfg(feature = "v8")]
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::{V8InspectorSessionInspectable, V8StackTraceId};
#[cfg(feature = "v8")]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::{AllocationProfileSample, CpuProfileDeoptFrame, EmbedderGraph};
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::lib::{concepts, ranges};
#[cfg(feature = "v8")]
use crate::lib::bit_reference::{__bit_iterator, __middle_mask, __specialized_algorithm, __trailing_mask, sub};
#[cfg(feature = "v8")]
use crate::lib::bitset::{__bitset, __bitset_1};
#[cfg(feature = "v8")]
use crate::lib::iterator::InsertIteratorHeapObjectHeader;
#[cfg(feature = "v8")]
use crate::lib::map::MapConstIteratorFieldInfo_2;
#[cfg(feature = "v8")]
use crate::lib::memory::{UniquePtrPersistentNode, __assume_valid_range_ptr, __assume_valid_range_ref};
#[cfg(feature = "v8")]
use crate::lib::random::{
    Construct, Eval, __independent_bits_engine, uniform_int_distribution, uniform_int_distribution_param_type,
};
#[cfg(feature = "v8")]
use crate::lib::ranges::{BEGIN, END, EndFn};
#[cfg(feature = "v8")]
use crate::lib::regex::csub_match;
#[cfg(feature = "v8")]
use crate::lib::tree::{TreeConstIteratorNodeValueType, TreeConstIteratorValueNode, TreeNodeMapRefZoneCompactSet};
#[cfg(feature = "v8")]
use crate::lib::type_traits::{
    __invoke_closure_2, __invoke_elements_kind, __invoke_pop_best_candidate_closure, __invoke_stable_sort_closure,
};
#[cfg(feature = "v8")]
use crate::lib::utility::{PairDefaultForegroundTaskRunnerNestability, PairString16, PairU8SpanDomainDispatcher};
#[cfg(feature = "v8")]
use crate::lib::variant::VariantStatsCounterUpdate;
#[cfg(feature = "v8")]
use crate::src::api::api::FastIterateArrayEntry;
#[cfg(feature = "v8")]
use crate::src::base::container_utils::{RemoveIf, Sort};
#[cfg(feature = "v8")]
use crate::src::base::discriminated_union::DiscriminatedUnionExternalReferenceKind;
#[cfg(feature = "v8")]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::TurbofanCompilationJob;
#[cfg(feature = "v8")]
use crate::src::codegen::handler_table::LookupReturnIterator;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionSchedulerScheduleClosure, InstructionSchedulerSchedulingQueuePopBestCandidateClosure,
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2, ScheduleGraphNode,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, CasesSortedByValueClosure};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    LifetimePosition, LiveRangeOrdering, SlotUseKind, TopLevelLiveRange, UseInterval, UsePosition,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::LoopInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::Variable;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{MapRef, ObjectData, eq_object_ref};
#[cfg(feature = "v8")]
use crate::src::compiler::node::{Node, UsesConstIterator};
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::IterationOrder;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::ReduceInputGraphBranchClosure;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::KeyData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{
    PhiOp, Simd128BinopOpKind, Simd128UnaryOpKind, SwitchOpCase, VariableData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableSnapshot, SnapshotTableSnapshotData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{PackNode, ShufflePackNode};
#[cfg(feature = "v8")]
use crate::src::copies::lib::algorithm::{
    UpperBoundCallClosure, __all_of_i8, __any_of_with_last_const_iterator, __any_of_with_last_context_worklist_pair,
    __any_of_with_last_sample_info, __any_of_with_last_value_node, __any_of_with_last_wasm_data_segment,
    __copy_backward_impl, __copy_if_heap_object_header, __copy_if_page_iterator, __count_bitset, __count_builtin,
    __count_op_index, __count_u8, __count_value_type, __equal_iter_impl_canonical_type,
    __equal_iter_impl_canonical_value_type, __equal_iter_impl_node, __fill_n_free_list_entry, __fill_n_u32_atomic,
    __fill_n_u32_ptr_u32, __fill_n_u8_u32, __fill_n_u8_wrap_iter, __fill_n_value_type,
    __find_first_external_pointer_tag, __find_first_fn, __find_first_not_set_i8, __find_first_usize, __find_if_isolate,
    __find_if_map_ref_find_generic_closure, __find_if_persistent_node, __find_if_pre_finalizer, __find_vectorized_u16,
    __find_vectorized_usize_const, __floyd_sift_down_builtin_density_slot, __floyd_sift_down_capture,
    __floyd_sift_down_f32, __floyd_sift_down_f64, __floyd_sift_down_fast_iterate_array_entry, __floyd_sift_down_i16,
    __floyd_sift_down_i32_fn, __floyd_sift_down_i32_i32_greater, __floyd_sift_down_i32_i32_ptr, __floyd_sift_down_i8,
    __floyd_sift_down_inlining_tree, __floyd_sift_down_isize, __floyd_sift_down_maglev_call_site_info,
    __floyd_sift_down_string, __floyd_sift_down_top_level_live_range, __floyd_sift_down_u32_fn,
    __floyd_sift_down_u32_u32, __floyd_sift_down_u8, __floyd_sift_down_used_node, __floyd_sift_down_usize_pair_usize,
    __floyd_sift_down_usize_pair_usize_2, __floyd_sift_down_usize_pair_void, __floyd_sift_down_usize_ptr,
    __floyd_sift_down_variable, __floyd_sift_down_void, __half_inplace_merge_cases_sorted_by_value_closure,
    __half_inplace_merge_decode_export_section_closure, __half_inplace_merge_reduce_input_graph_branch_closure,
    __insertion_sort_break_location, __insertion_sort_incomplete_break_location, __insertion_sort_incomplete_loop_info,
    __insertion_sort_incomplete_shared_function_info_and_count, __insertion_sort_incomplete_string_2,
    __insertion_sort_incomplete_used_node, __insertion_sort_incomplete_usize_pair_void, __insertion_sort_loop_info,
    __insertion_sort_shared_function_info_and_count, __insertion_sort_string_2,
    __insertion_sort_unguarded_break_location, __insertion_sort_unguarded_loop_info,
    __insertion_sort_unguarded_shared_function_info_and_count, __insertion_sort_unguarded_string_2,
    __insertion_sort_unguarded_used_node, __insertion_sort_unguarded_usize_pair_void, __insertion_sort_used_node,
    __insertion_sort_usize_pair_void, __introsort_builtin_density_slot, __introsort_capture, __introsort_f32,
    __introsort_f64, __introsort_fast_iterate_array_entry, __introsort_i16, __introsort_i32_fn,
    __introsort_i32_i32_greater, __introsort_i32_i32_ptr, __introsort_i8, __introsort_isize, __introsort_string,
    __introsort_top_level_live_range, __introsort_u32_fn, __introsort_u32_u32, __introsort_u8, __introsort_usize_pair,
    __introsort_usize_pair_2, __introsort_usize_ptr, __introsort_variable, __introsort_void, __introsort_wasm_code,
    __lower_bound_bisecting_call_closure, __lower_bound_bisecting_fn, __lower_bound_bisecting_less,
    __partial_sort_impl_builtin_density_slot, __partial_sort_impl_capture, __partial_sort_impl_f32,
    __partial_sort_impl_f64, __partial_sort_impl_fast_iterate_array_entry, __partial_sort_impl_i16,
    __partial_sort_impl_i32_fn, __partial_sort_impl_i32_i32_greater, __partial_sort_impl_i32_i32_ptr,
    __partial_sort_impl_i8, __partial_sort_impl_isize, __partial_sort_impl_string,
    __partial_sort_impl_top_level_live_range, __partial_sort_impl_u32_fn, __partial_sort_impl_u32_u32,
    __partial_sort_impl_u8, __partial_sort_impl_usize_pair, __partial_sort_impl_usize_pair_2,
    __partial_sort_impl_usize_ptr, __partial_sort_impl_variable, __partial_sort_impl_void,
    __partial_sort_impl_wasm_code, __partition_with_equals_on_left_break_location,
    __partition_with_equals_on_left_loop_info, __partition_with_equals_on_left_shared_function_info_and_count,
    __partition_with_equals_on_left_string_2, __partition_with_equals_on_left_used_node,
    __partition_with_equals_on_left_usize_pair_void, __partition_with_equals_on_right_break_location,
    __partition_with_equals_on_right_loop_info, __partition_with_equals_on_right_shared_function_info_and_count,
    __partition_with_equals_on_right_string_2, __partition_with_equals_on_right_used_node,
    __partition_with_equals_on_right_usize_pair_void, __pop_heap_break_location, __pop_heap_delayed_entry,
    __pop_heap_loop_info, __pop_heap_shared_function_info_and_count, __pop_heap_wasm_code, __sift_down_break_location,
    __sift_down_builtin_density_slot, __sift_down_capture, __sift_down_f32_assume_both_children,
    __sift_down_f64_assume_both_children, __sift_down_fast_iterate_array_entry, __sift_down_i16_assume_both_children,
    __sift_down_i32_fn_assume_both_children, __sift_down_i32_i32_greater_assume_both_children,
    __sift_down_i32_i32_ptr_assume_both_children, __sift_down_i8_assume_both_children,
    __sift_down_isize_assume_both_children, __sift_down_loop_info, __sift_down_maglev_call_site_info,
    __sift_down_shared_function_info_and_count, __sift_down_string, __sift_down_top_level_live_range,
    __sift_down_u32_assume_both_children_fn, __sift_down_u32_assume_both_children_u32,
    __sift_down_u8_assume_both_children, __sift_down_used_node, __sift_down_usize_pair_usize,
    __sift_down_usize_pair_usize_2, __sift_down_usize_pair_void, __sift_down_usize_ptr_assume_both_children,
    __sift_down_variable, __sift_down_void, __sift_down_wasm_code, __sift_up_builtin_density_slot, __sift_up_capture,
    __sift_up_delayed_entry, __sift_up_f32, __sift_up_f64, __sift_up_fast_iterate_array_entry, __sift_up_i16,
    __sift_up_i32_fn, __sift_up_i32_i32_greater, __sift_up_i32_i32_ptr, __sift_up_i8, __sift_up_inlining_tree,
    __sift_up_isize, __sift_up_maglev_call_site_info, __sift_up_string, __sift_up_top_level_live_range,
    __sift_up_u32_fn, __sift_up_u32_u32, __sift_up_u8, __sift_up_used_node, __sift_up_usize_pair_usize,
    __sift_up_usize_pair_usize_2, __sift_up_usize_pair_void, __sift_up_usize_ptr, __sift_up_variable, __sift_up_void,
    __sort_dispatch_ptr_f32, __sort_dispatch_ptr_f64, __sort_dispatch_ptr_i16, __sort_dispatch_ptr_i32,
    __sort_dispatch_ptr_isize, __sort_dispatch_ptr_u16, __sort_dispatch_ptr_u32, __sort_dispatch_ptr_u8,
    __sort_dispatch_ptr_usize, __stable_sort_cases_sorted_by_value_closure,
    __stable_sort_decode_export_section_closure, __stable_sort_reduce_input_graph_branch_closure, copy_n_i32,
    iter_swap_atomic_slot, iter_swap_break_location, iter_swap_frame_summary, iter_swap_shared_function_info_and_count,
    iter_swap_u8, remove_if_pooled_page, remove_if_pooled_virtual_memory, remove_if_weak_script_handle,
    remove_string16,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::bit::{__bit_log2_u32, __popcount_usize};
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::{integer_sequence_16, integer_sequence_32};
#[cfg(feature = "v8")]
use crate::src::debug::debug::BreakLocation;
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::{CoverageBlock, SharedFunctionInfoAndCount};
#[cfg(feature = "v8")]
use crate::src::execution::frames::FrameSummary;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::flags::flags::FlagValue;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl::Flag;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandleUnchecked, Handle, Handle_2};
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::GetNodeBoundsClosure;
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserverCounter;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::free_list::FreeListEntry;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::persistent_node::IterateClosure;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::stats_collector::StatsCollectorAllocationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::ContextWorklistPair;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::ObjectStatsObjectData;
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::ScavengedObjectListEntry;
#[cfg(feature = "v8")]
use crate::src::heap::spaces::ConstPageIterator;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::V8ConsoleMessage;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_profiler_agent_impl::ProfileDescriptor;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::StackFrame;
#[cfg(feature = "v8")]
use crate::src::json::json_stringifier;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::{DelayedEntry, DelayedEntryCompare};
#[cfg(feature = "v8")]
use crate::src::logging::metrics::DelayedEventBase;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevCallSiteInfo, MaglevGraphBuilder, MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_interpreter_frame_state::WritesContextSlotOffsetClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{Phi, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{AvailableExpression, NodeInfo};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::UsedNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{FlushNodesToBlockClosure, SubgraphBaseVariable};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::SpillSlotInfo;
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
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
#[cfg(feature = "v8")]
use crate::src::objects::union::{JSAny, Union, Union3};
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CpuProfile, CpuProfileSampleInfo, SourcePositionTuple};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp::CaptureIndexLess;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, Interval, Tree};
#[cfg(feature = "v8")]
use crate::src::snapshot::sort_builtins::BuiltinDensitySlot;
#[cfg(feature = "v8")]
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlotsSlot;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{CanonicalEquality, CanonicalType};
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEventCallback;
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::CatchCase;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::WasmCompilationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::{InliningTree, TreeNodeOrdering};
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder_impl::DecodeExportSectionClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::{CachedDebuggingCode, EntryPositionLess, EntryValue};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::WeakScriptHandle;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::WasmExport;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module_builder::WasmModuleBuilderWasmDataSegment;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::StableSortClosure;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::{DomainDispatcher, FirstLessThan};
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::protocol_core::DeserializerDescriptorField;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::time::time::Time;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::hash_table::__hash_iterator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::MapConstIteratorUsizeString;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::ConstructAtChunkSourceChunk;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::split_buffer::__split_buffer;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::TupleList;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_map::__hash_map_iterator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorConstructTransaction;
#[cfg(not(feature = "libv8.so"))]
use crate::opaque::UntracedMemberTag;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Environment;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::experimental::redline::core_::builder;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::experimental::redline::core_::builder::PrivateName;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::NoWriteBarrierPolicy;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::member::BasicMember;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_debug::ScriptIdAndContext;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, __traits_2, variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::AllocatedOperand;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::graph::OperationIterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::operations::Operation;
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
use crate::src::profiler::profile_generator::CodeEntryAndPosition;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_flags;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::sparse_bit_vector::SparseBitVectorIterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::Nullability;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_value::WasmValue;

#[inline]
pub unsafe fn __adjacent_find_ptr<T: Copy>(
    mut __first: Ptr<T>,
    __last: Ptr<T>,
    __pred: __equal_to,
    __proj: __identity,
) -> Ptr<T>
where
    __equal_to: CallWithValue<T, T, T, T>,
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
        if __invoke_equal_to::<_, _, T, T>(__pred, *__invoke_identity(__proj, __first), *__invoke_identity(__proj, i)) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find<T: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter<Ptr<T>>
where
    __equal_to: CallWithValue<T, T, T, T>,
{
    if eq_wrap_iter(__first, __last) {
        return __first;
    }
    let i = __first;
    while !eq_wrap_iter(*i.inc(), __last) {
        if __invoke_equal_to::<_, _, T, T>(
            __pred,
            *__invoke_identity(__proj, __first.deref()),
            *__invoke_identity(__proj, i.deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __all_of_2<_Iter: Copy, _Proj: Copy, _Pred: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _Iter,
    __last: _Iter,
    __pred: Ptr<_Pred>,
    __proj: T,
) -> bool
where
    Ptr<_Pred>: InvokeAllOfClosure<U, V>,
    _Iter: AnyOf<U, T, _Proj>,
{
    let __negated_pred = move |__arg: U| !<Ptr<_Pred> as InvokeAllOfClosure<U, V>>::__invoke(__pred, __arg);
    !<_Iter as AnyOf<U, T, _Proj>>::__any_of(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of<_Iter: Copy, _Proj: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __first: _Iter,
    __last: _Iter,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: U,
) -> bool
where
    V: Invoke<T, W>,
    _Iter: AnyOf<V, U, _Proj>,
{
    let __negated_pred = move |__arg: V| !<V as Invoke<T, W>>::__invoke(__pred, __arg);
    !<_Iter as AnyOf<V, U, _Proj>>::__any_of(__first, __last, __negated_pred, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __all_of_u32(
    __first: Ptr<u32>,
    __last: Ptr<u32>,
    __pred: impl Fn(u32) -> bool + Copy,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: u32| !__invoke_closure_3(__pred, __arg);
    !__any_of_ptr_identity(__first, __last, __negated_pred, __proj)
}

pub trait AnyOf<T, U, _Proj>: Sized {
    unsafe fn __any_of(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: U) -> bool;
}

pub trait Invoke<T, _Args1>: Sized {
    unsafe fn __invoke(__args: impl Fn(T) -> bool + Copy, __args_2: Self) -> bool;
}

pub trait InvokeAllOfClosure<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T) -> bool;
}

#[inline]
pub unsafe fn all_of_2<_InputIterator: Copy, _Predicate: Copy, T: Copy, U: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    mut __pred: _Predicate,
) -> bool
where
    Ptr<_Predicate>: InvokeAllOfClosure<T, Ptr<U>>,
    _InputIterator: AnyOf<T, __identity, __identity>,
{
    let proj = rt::room!(__identity);
    __all_of_2::<_, __identity, _, _, T, Ptr<U>>(__first, __last, __pred.p(), proj)
}

#[inline]
pub unsafe fn all_of<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> bool
where
    T: Invoke<T, Ptr<T>>,
    _InputIterator: AnyOf<T, __identity, __identity>,
{
    let proj = rt::room!(__identity);
    __all_of::<_, __identity, _, _, T, Ptr<T>>(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn all_of_3<_InputIterator: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> bool
where
    U: Invoke<T, V>,
    _InputIterator: AnyOf<U, Ptr<__identity>, __identity>,
{
    let mut proj = rt::room!(__identity);
    __all_of::<_, __identity, _, _, U, V>(__first, __last, __pred, proj.p())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn all_of_u32(__first: Ptr<u32>, __last: Ptr<u32>, __pred: impl Fn(u32) -> bool + Copy) -> bool {
    let proj = rt::room!(__identity);
    __all_of_u32(__first, __last, __pred, proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn all_of_all_of_instance_types_unsafe_closure<_Predicate: Copy>(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: Ptr<_Predicate>,
) -> bool
where
    Ptr<_Predicate>: InvokeAllOfClosure<MapRef, MapRef>,
{
    let mut proj = rt::room!(__identity);
    __all_of_2::<_, _, _, _, _, MapRef>(__first, __last, __pred, proj.p())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __any_of<_Proj: Copy, T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: _Proj,
) -> bool
where
    T: Invoke<T, Ptr<T>>,
    _Proj: InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<_Proj>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>,
{
    __find_if(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_ptr_identity_2<_Proj: Copy, T: Copy, U: Copy, V: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __pred: impl Fn(U) -> bool + Copy,
    __proj: V,
) -> bool
where
    Ptr<T>: FindIf<U, V, Ptr<_Proj>, 0>,
{
    <Ptr<T> as FindIf<U, V, Ptr<_Proj>, 0>>::__find_if(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_identity<_Iter: Copy, T: Copy, U: Copy>(
    __first: _Iter,
    __last: _Iter,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: __identity,
) -> bool
where
    _Iter: Ne<U> + FindIfIsolate<T>,
{
    <_Iter as Ne<U>>::ne(<_Iter as FindIfIsolate<T>>::__find_if(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_2<_Iter: Copy, _Pred: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _Iter,
    __last: _Iter,
    __pred: Ptr<_Pred>,
    __proj: T,
) -> bool
where
    _Iter: EqUsize<U> + FindIfUsize<_Pred, T, Ptr<_Pred>, Ptr<__identity>, V>,
{
    !<_Iter as EqUsize<U>>::eq(
        <_Iter as FindIfUsize<_Pred, T, Ptr<_Pred>, Ptr<__identity>, V>>::__find_if(__first, __last, __pred, __proj),
        __last,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __any_of_elements_kind(
    __first: __tree_const_iterator<ElementsKind, Ptr<__tree_node_2<ElementsKind>>>,
    __last: __tree_const_iterator<ElementsKind, Ptr<__tree_node_2<ElementsKind>>>,
    __pred: impl Fn(ElementsKind) -> bool + Copy,
    __proj: __identity,
) -> bool {
    ne_tree_const_iterator(__find_if_elements_kind(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_wrap_iter<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: __identity,
) -> bool
where
    T: Invoke<T, Ptr<T>>,
{
    !eq_wrap_iter(__find_if_wrap_iter_2(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_ptr_wrap_iter_identity_3<_Proj: Copy, T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
    __proj: _Proj,
) -> bool
where
    _Proj: InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<_Proj>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>,
{
    !eq_wrap_iter(__find_if_wrap_iter_wrap_iter(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_ptr_wrap_iter_identity<T: Copy, U: Copy, V: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(U) -> bool + Copy,
    __proj: V,
) -> bool
where
    __wrap_iter<Ptr<T>>: FindIf<U, V, Ptr<__identity>, 0>,
{
    !eq_wrap_iter(
        <__wrap_iter<Ptr<T>> as FindIf<U, V, Ptr<__identity>, 0>>::__find_if(__first, __last, __pred, __proj),
        __last,
    )
}

#[inline]
pub unsafe fn __any_of_ptr_wrap_iter_identity_2<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
    __proj: __identity,
) -> bool {
    !eq_wrap_iter(__find_if_wrap_iter_wrap_iter_2(__first, __last, __pred, __proj), __last)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __any_of_ptr_identity<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: __identity,
) -> bool
where
    T: Invoke<T, Ptr<T>>,
{
    __find_if_ptr_2(__first, __last, __pred, __proj) != __last
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __any_of_const_iterator_2(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: impl Fn(MapRef) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> bool {
    __find_if_const_iterator(__first, __last, __pred, __proj).ne(__last)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __any_of_const_iterator<_Pred: Copy>(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: Ptr<_Pred>,
    __proj: Ptr<__identity>,
) -> bool
where
    Ptr<_Pred>: InvokeFindGenericClosure<MapRef, MapRef>,
{
    __find_if_identity_ref_const_iterator(__first, __last, __pred, __proj).ne(__last)
}

#[inline]
pub unsafe fn __any_of_ptr_ptr<_Proj: Copy, T: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
    __proj: _Proj,
) -> bool
where
    _Proj: InvokeHashEqHash<
            Ptr<Ptr<T>>,
            Ptr<Ptr<T>>,
            Ptr<_Proj>,
            Ptr<Ptr<T>>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >,
{
    __find_if_ptr_ptr(__first, __last, __pred, __proj) != __last
}

pub trait FindIf<T, U, _Proj, const N: isize>: Sized {
    unsafe fn __find_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: U) -> Self;
}

pub trait FindIfIsolate<T>: Sized {
    unsafe fn __find_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: __identity) -> Self;
}

pub trait FindIfUsize<T, U, _Pred, _Proj, V>: Sized {
    unsafe fn __find_if(__first: Self, __last: Self, __pred: _Pred, __proj: U) -> Self;
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<bool> as AnyOf<bool, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(bool) -> bool + Copy, __proj: __identity) -> bool = __any_of::<__identity, bool>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<i32> as AnyOf<i32, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(i32) -> bool + Copy, __proj: __identity) -> bool = __any_of::<__identity, i32>);

#[cfg(feature = "v8")]
impl AnyOf<u8, __identity, __identity> for Ptr<u8> {
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: impl Fn(u8) -> bool + Copy, __proj: __identity) -> bool {
        __any_of::<__identity, u8>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<usize> as AnyOf<usize, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(usize) -> bool + Copy, __proj: __identity) -> bool = __any_of::<__identity, usize>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Float32> as AnyOf<Float32, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(Float32) -> bool + Copy, __proj: __identity) -> bool = __any_of::<__identity, Float32>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Simd128> as AnyOf<Simd128, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(Simd128) -> bool + Copy, __proj: __identity) -> bool = __any_of::<__identity, Simd128>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<OpIndex> as AnyOf<OpIndex, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(OpIndex) -> bool + Copy, __proj: __identity) -> bool = __any_of::<__identity, OpIndex>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<OpIndex> as AnyOf<OpIndex, identity, identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(OpIndex) -> bool + Copy, __proj: identity) -> bool = __any_of::<identity, OpIndex>);

#[cfg(feature = "v8")]
impl AnyOf<ValueType, __identity, __identity> for Ptr<ValueType> {
    #[inline(always)]
    unsafe fn __any_of(
        __first: Self,
        __last: Self,
        __pred: impl Fn(ValueType) -> bool + Copy,
        __proj: __identity,
    ) -> bool {
        __any_of::<__identity, ValueType>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "redline")]
rt::forward!(Ptr<Ptr<i8>> as AnyOf<Ptr<i8>, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(Ptr<i8>) -> bool + Copy, __proj: __identity) -> bool = algorithm::__any_of);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> AnyOf<T, Ptr<U>, U> for Ptr<T>
where
    T: Invoke<T, Self>,
    U: InvokeHashEqHash<Self, Self, Ptr<U>, Self, (), (), (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: Ptr<U>) -> bool {
        __any_of_ptr_identity_2::<U, T, T, Ptr<U>>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
impl AnyOf<Ptr<CatchCase>, __identity, __identity> for Ptr<CatchCase> {
    #[inline(always)]
    unsafe fn __any_of(
        __first: Self,
        __last: Self,
        __pred: impl Fn(Ptr<CatchCase>) -> bool + Copy,
        __proj: __identity,
    ) -> bool {
        __any_of_ptr_identity_2::<__identity, CatchCase, Ptr<CatchCase>, __identity>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<WasmModuleBuilderWasmDataSegment> as AnyOf<Ptr<WasmModuleBuilderWasmDataSegment>, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(Ptr<WasmModuleBuilderWasmDataSegment>) -> bool + Copy, __proj: __identity) -> bool = __any_of_with_last_wasm_data_segment);
#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<CpuProfileSampleInfo> as AnyOf<Ptr<CpuProfileSampleInfo>, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(Ptr<CpuProfileSampleInfo>) -> bool + Copy, __proj: __identity) -> bool = __any_of_with_last_sample_info);
#[cfg(feature = "v8")]
rt::forward!(__hash_const_iterator<Ptr<__hash_node<Ptr<Isolate>, Ptr<Isolate>>>> as AnyOf<Ptr<Isolate>, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(Ptr<Isolate>) -> bool + Copy, __proj: __identity) -> bool = __any_of_identity::<__hash_const_iterator<Ptr<__hash_node<Ptr<Isolate>, Ptr<Isolate>>>>, Ptr<Isolate>, Ptr<__hash_node<Ptr<Isolate>, Ptr<Isolate>>>>);
#[cfg(feature = "unittests")]
rt::forward!(MapConstIteratorI32MachineRepresentation as AnyOf<pair<MachineRepresentation, i32>, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(pair<MachineRepresentation, i32>) -> bool + Copy, __proj: __identity) -> bool = __any_of_identity::<MapConstIteratorI32MachineRepresentation, pair<MachineRepresentation, i32>, __tree_const_iterator<__value_type<MachineRepresentation, i32>, Ptr<TreeNodeI32MachineRepresentation>>>);

impl<T: Copy> AnyOfUsize<T, Ptr<__identity>, ()>
    for __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeU32Usize>>>
where
    Ptr<T>: InvokePopContextClosure,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: Ptr<T>, __proj: Ptr<__identity>) -> bool {
        __any_of_2::<
            __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeU32Usize>>>,
            T,
            Ptr<__identity>,
            __hash_const_iterator<Ptr<HashNodeU32Usize>>,
            (),
        >(__first, __last, __pred, __proj)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> AnyOfUsize<T, U, W> for __wrap_iter<Ptr<V>>
where
    Self: FindIfUsize<T, U, Ptr<T>, Ptr<__identity>, W>,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: Ptr<T>, __proj: U) -> bool {
        __any_of_2::<__wrap_iter<Ptr<V>>, T, U, Ptr<V>, W>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeConstIteratorValueNode as AnyOfValueNode<WritesContextSlotOffsetClosure>: __any_of(__first: Self, __last: Self, __pred: Ptr<WritesContextSlotOffsetClosure>, __proj: __identity) -> bool = __any_of_with_last_value_node);

#[cfg(feature = "v8")]
impl AnyOf<ElementsKind, __identity, __identity>
    for __tree_const_iterator<ElementsKind, Ptr<__tree_node_2<ElementsKind>>>
{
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

#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<Ptr<i8>> as AnyOfValueNode<ContainsUpperCaseClosure>: __any_of(__first: Self, __last: Self, __pred: Ptr<ContainsUpperCaseClosure>, __proj: __identity) -> bool = crate::src::torque::copies::lib::algorithm::__any_of);

impl AnyOf<i8, __identity, __identity> for __wrap_iter<Ptr<i8>> {
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: impl Fn(i8) -> bool + Copy, __proj: __identity) -> bool {
        __any_of_wrap_iter::<i8>(__first, __last, __pred, __proj)
    }
}

impl AnyOf<u8, __identity, __identity> for __wrap_iter<Ptr<u8>> {
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: impl Fn(u8) -> bool + Copy, __proj: __identity) -> bool {
        __any_of_wrap_iter::<u8>(__first, __last, __pred, __proj)
    }
}

rt::forward!(__wrap_iter<Ptr<u32>> as AnyOf<u32, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(u32) -> bool + Copy, __proj: __identity) -> bool = __any_of_wrap_iter::<u32>);

impl<T: Copy, _Proj: Copy> AnyOf<Ptr<T>, _Proj, _Proj> for __wrap_iter<Ptr<T>>
where
    _Proj: InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<_Proj>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: impl Fn(Ptr<T>) -> bool + Copy, __proj: _Proj) -> bool {
        __any_of_ptr_wrap_iter_identity_3::<_Proj, T>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<ContextWorklistPair>> as AnyOf<ContextWorklistPair, Ptr<__identity>, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(ContextWorklistPair) -> bool + Copy, __proj: Ptr<__identity>) -> bool = __any_of_with_last_context_worklist_pair);

#[cfg(feature = "v8")]
impl AnyOf<MapRef, Ptr<__identity>, __identity> for ZoneCompactSetConstIterator {
    #[inline(always)]
    unsafe fn __any_of(
        __first: Self,
        __last: Self,
        __pred: impl Fn(MapRef) -> bool + Copy,
        __proj: Ptr<__identity>,
    ) -> bool {
        __any_of_const_iterator_2(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
impl<_Pred: Copy> AnyOfUsize<_Pred, Ptr<__identity>, ()> for ZoneCompactSetConstIterator
where
    Ptr<_Pred>: InvokeFindGenericClosure<MapRef, MapRef>,
{
    #[inline(always)]
    unsafe fn __any_of(__first: Self, __last: Self, __pred: Ptr<_Pred>, __proj: Ptr<__identity>) -> bool {
        __any_of_const_iterator::<_Pred>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(UsesConstIterator as AnyOf<Ptr<Node>, __identity, __identity>: __any_of(__first: Self, __last: Self, __pred: impl Fn(Ptr<Node>) -> bool + Copy, __proj: __identity) -> bool = __any_of_with_last_const_iterator);

pub trait AnyOfUsize<_Pred, T, U>: Sized {
    unsafe fn __any_of(__first: Self, __last: Self, __pred: Ptr<_Pred>, __proj: T) -> bool;
}

pub trait AnyOfValueNode<_Pred>: Sized {
    unsafe fn __any_of(__first: Self, __last: Self, __pred: Ptr<_Pred>, __proj: __identity) -> bool;
}

#[inline]
pub unsafe fn any_of<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> bool
where
    _InputIterator: AnyOf<T, __identity, __identity>,
{
    let proj = rt::room!(__identity);
    <_InputIterator as AnyOf<T, __identity, __identity>>::__any_of(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn any_of_4<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> bool
where
    _InputIterator: AnyOf<T, Ptr<__identity>, __identity>,
{
    let mut proj = rt::room!(__identity);
    <_InputIterator as AnyOf<T, Ptr<__identity>, __identity>>::__any_of(__first, __last, __pred, proj.p())
}

#[inline]
pub unsafe fn any_of_2<_InputIterator: Copy, _Predicate: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    mut __pred: _Predicate,
) -> bool
where
    _InputIterator: AnyOfUsize<_Predicate, Ptr<__identity>, ()>,
{
    let mut proj = rt::room!(__identity);
    <_InputIterator as AnyOfUsize<_Predicate, Ptr<__identity>, ()>>::__any_of(__first, __last, __pred.p(), proj.p())
}

#[inline]
pub unsafe fn any_of_3<_InputIterator: Copy, _Predicate: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    mut __pred: _Predicate,
) -> bool
where
    _InputIterator: AnyOfValueNode<_Predicate>,
{
    let proj = rt::room!(__identity);
    <_InputIterator as AnyOfValueNode<_Predicate>>::__any_of(__first, __last, __pred.p(), proj)
}

#[inline]
pub unsafe fn any_of_ptr<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_ptr_wrap_iter_identity(__first, __last, __pred, proj.p())
}

#[inline]
pub unsafe fn binary_search_with_comp<_Tp: Copy>(
    mut __first: Ptr<_Tp>,
    __last: Ptr<_Tp>,
    __value: Ptr<_Tp>,
    mut __comp: LessVoid,
) -> bool
where
    LessVoid: CallWithLhs<_Tp, _Tp>,
{
    __first = lower_bound_with_comp_ref(__first, __last, __value, __comp.p());
    __first != __last && !<LessVoid as CallWithLhs<_Tp, _Tp>>::call(&__comp, *__value, *__first)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn binary_search_with_comp_i32(
    mut __first: __wrap_iter<Ptr<i32>>,
    __last: __wrap_iter<Ptr<i32>>,
    __value: Ptr<i32>,
    mut __comp: LessVoid,
) -> bool {
    __first = lower_bound_with_comp_ref(__first, __last, __value, __comp.p());
    !eq_wrap_iter(__first, __last) && !__comp.call_i32_i32(*__value, *__first.deref())
}

pub trait CallWithLhs<T, _Tp>: Sized {
    unsafe fn call(&self, __lhs: T, __rhs: T) -> bool;
}

impl<_Tp: Copy> BinarySearch<_Tp> for Ptr<_Tp>
where
    LessVoid: CallWithLhs<_Tp, _Tp>,
{
    #[inline(always)]
    unsafe fn binary_search(__first: Self, __last: Self, __value: Self, __comp: LessVoid) -> bool {
        binary_search_with_comp::<_Tp>(__first, __last, __value, __comp)
    }
}

#[cfg(feature = "v8")]
impl BinarySearch<i32> for __wrap_iter<Ptr<i32>> {
    #[inline(always)]
    unsafe fn binary_search(__first: Self, __last: Self, __value: Ptr<i32>, __comp: LessVoid) -> bool {
        binary_search_with_comp_i32(__first, __last, __value, __comp)
    }
}

pub trait BinarySearch<_Tp>: Sized {
    unsafe fn binary_search(__first: Self, __last: Self, __value: Ptr<_Tp>, __comp: LessVoid) -> bool;
}

#[inline]
pub unsafe fn binary_search<_ForwardIterator: Copy, _Tp: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: Ptr<_Tp>,
) -> bool
where
    _ForwardIterator: BinarySearch<_Tp>,
{
    <_ForwardIterator as BinarySearch<_Tp>>::binary_search(__first, __last, __value, rt::zeroed!(LessVoid))
}

#[inline]
pub unsafe fn clamp_with_comp<_Tp: Copy>(__v: Ptr<_Tp>, __lo: Ptr<_Tp>, __hi: Ptr<_Tp>, __comp: LessVoid) -> Ptr<_Tp>
where
    LessVoid: CallWithLhs<_Tp, _Tp>,
{
    rt::check!(
        !<LessVoid as CallWithLhs<_Tp, _Tp>>::call(&__comp, *__hi, *__lo),
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"clamp.h:30: libc++ Hardening assertion !__comp(__hi, __lo) failed: Bad bounds passed to std::clamp\n"
                .as_ptr() as *mut i8
        )
    );
    if <LessVoid as CallWithLhs<_Tp, _Tp>>::call(&__comp, *__v, *__lo) {
        __lo
    } else if <LessVoid as CallWithLhs<_Tp, _Tp>>::call(&__comp, *__hi, *__v) {
        __hi
    } else {
        __v
    }
}

#[inline]
pub unsafe fn clamp<_Tp: Copy>(__v: Ptr<_Tp>, __lo: Ptr<_Tp>, __hi: Ptr<_Tp>) -> Ptr<_Tp>
where
    LessVoid: CallWithLhs<_Tp, _Tp>,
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
    pub unsafe fn call_ptr<T: Copy>(self, __x: Ptr<T>, __y: Ptr<T>) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy>(self, __x: T, __y: T) -> bool
    where
        T: Eq<U, V>,
    {
        <T as Eq<U, V>>::eq(__x, __y)
    }
}

pub trait Eq<_T1, _T2>: Sized {
    unsafe fn eq(__x: Self, __y: Self) -> bool;
}

#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<i8, i8, i8, i8>: call(self, __x: i8, __y: i8) -> bool = Self::call_i8_i8);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<i8, u8, i8, u8>: call(self, __x: i8, __y: u8) -> bool = Self::call_i8_u8);

impl<T: Copy> CallWithValue<Ptr<T>, Ptr<T>, Ptr<T>, Ptr<T>> for __equal_to {
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<T>, __y: Ptr<T>) -> bool { __equal_to::call_ptr::<T>(*self, __x, __y) }
}

#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<f64, f64, f64, f64>: call(self, __x: f64, __y: f64) -> bool = Self::call_f64);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<f32, f32, f32, f32>: call(self, __x: f32, __y: f32) -> bool = Self::call_f32);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<i32, i32, i32, i32>: call(self, __x: i32, __y: i32) -> bool = Self::call_i32);

impl<T: Copy, U: Copy, V: Copy> CallWithValue<T, T, pair<U, V>, pair<U, V>> for __equal_to
where
    T: Eq<U, V>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: T, __y: T) -> bool { __equal_to::call::<T, U, V>(*self, __x, __y) }
}

#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<Ptr<string>, Ptr<string>, string, string>: call(self, __x: Ptr<string>, __y: Ptr<string>) -> bool = Self::call_string);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<u8, i8, u8, i8>: call(self, __x: u8, __y: i8) -> bool = Self::call_u8_i8);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as CallWithValue<u8, u8, u8, u8>: call(self, __x: u8, __y: u8) -> bool = Self::call_u8_u8);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<u32, u32, u32, u32>: call(self, __x: u32, __y: u32) -> bool = Self::call_u32);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<usize, usize, usize, usize>: call(self, __x: usize, __y: usize) -> bool = Self::call_usize);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<u16, i8, u16, i8>: call(self, __x: u16, __y: i8) -> bool = Self::call_u16_i8);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<u16, u16, u16, u16>: call(self, __x: u16, __y: u16) -> bool = Self::call_u16_u16);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as CallWithValue<TestClass1, TestClass1, TestClass1, TestClass1>: call(self, __x: TestClass1, __y: TestClass1) -> bool = Self::call_test_class1);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<MachineType, MachineType, MachineType, MachineType>: call(self, __x: MachineType, __y: MachineType) -> bool = Self::call_machine_type);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as CallWithValue<Ptr<NumberFormatSpan>, Ptr<NumberFormatSpan>, NumberFormatSpan, NumberFormatSpan>: call(self, __x: Ptr<NumberFormatSpan>, __y: Ptr<NumberFormatSpan>) -> bool = Self::call_number_format_span);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as CallWithValue<TaggedObject, TaggedObject, TaggedObject, TaggedObject>: call(self, __x: TaggedObject, __y: TaggedObject) -> bool = Self::call_object);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<Variable, Variable, Variable, Variable>: call(self, __x: Variable, __y: Variable) -> bool = Self::call_variable);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<OpIndex, OpIndex, OpIndex, OpIndex>: call(self, __x: OpIndex, __y: OpIndex) -> bool = Self::call_op_index);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as CallWithValue<Ptr<DebugSideTableEntry>, Ptr<DebugSideTableEntry>, DebugSideTableEntry, DebugSideTableEntry>: call(self, __x: Ptr<DebugSideTableEntry>, __y: Ptr<DebugSideTableEntry>) -> bool = Self::call_debug_side_table_entry);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as CallWithValue<Ptr<EntryValue>, Ptr<EntryValue>, EntryValue, EntryValue>: call(self, __x: Ptr<EntryValue>, __y: Ptr<EntryValue>) -> bool = Self::call_entry_value);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as CallWithValue<ValueType, ValueType, ValueType, ValueType>: call(self, __x: ValueType, __y: ValueType) -> bool = Self::call_value_type);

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
    pub unsafe fn call_2<T: Copy>(self, __lhs: Ptr<T>, __rhs: Ptr<T>) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy>(self, __lhs: T, __rhs: T) -> bool
    where
        T: Cmp<strong_ordering, U, V>,
    {
        lt_strong_ordering_2(<T as Cmp<strong_ordering, U, V>>::cmp(__lhs, __rhs), CmpUnspecifiedParam { _empty: 0 })
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_unaligned_slot_reference_unaligned_slot_reference<T: Copy>(
        self,
        __lhs: UnalignedSlotReference<T>,
        __rhs: UnalignedSlotReference<T>,
    ) -> bool
    where
        UnalignedSlotReference<T>: Lt,
    {
        <UnalignedSlotReference<T> as Lt>::lt(&__lhs, __rhs)
    }
}

pub trait Lt: Sized {
    unsafe fn lt(&self, other: Self) -> bool;
}

pub trait Cmp<T, _T1, _T2>: Sized {
    unsafe fn cmp(__x: Self, __y: Self) -> T;
}

#[cfg(feature = "unittests")]
rt::forward!(LessVoid as CallWithLhs<Time, Time>: call(self, __lhs: Time, __rhs: Time) -> bool = Self::call_time);

impl<T: Copy> CallWithLhs<Ptr<T>, Ptr<T>> for LessVoid {
    #[inline(always)]
    unsafe fn call(&self, __lhs: Ptr<T>, __rhs: Ptr<T>) -> bool { LessVoid::call_2::<T>(*self, __lhs, __rhs) }
}

#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<HeapMarkingType, HeapMarkingType>: call(self, __lhs: HeapMarkingType, __rhs: HeapMarkingType) -> bool = Self::call_marking_type);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<HeapSweepingType, HeapSweepingType>: call(self, __lhs: HeapSweepingType, __rhs: HeapSweepingType) -> bool = Self::call_sweeping_type);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<f64, f64>: call(self, __lhs: f64, __rhs: f64) -> bool = Self::call_f64_f64);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<f64, UnalignedSlotReference<f64>>: call(self, __lhs: f64, __rhs: UnalignedSlotReference<f64>) -> bool = Self::call_f64_unaligned_slot_reference);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<f32, UnalignedSlotReference<f32>>: call(self, __lhs: f32, __rhs: UnalignedSlotReference<f32>) -> bool = Self::call_f32);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<i32, i32>: call(self, __lhs: i32, __rhs: i32) -> bool = Self::call_i32_i32);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<i32, UnalignedSlotReference<i32>>: call(self, __lhs: i32, __rhs: UnalignedSlotReference<i32>) -> bool = Self::call_i32_unaligned_slot_reference);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<isize, UnalignedSlotReference<isize>>: call(self, __lhs: isize, __rhs: UnalignedSlotReference<isize>) -> bool = Self::call_isize);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<i16, UnalignedSlotReference<i16>>: call(self, __lhs: i16, __rhs: UnalignedSlotReference<i16>) -> bool = Self::call_i16);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<i8, UnalignedSlotReference<i8>>: call(self, __lhs: i8, __rhs: UnalignedSlotReference<i8>) -> bool = Self::call_i8);

impl<T: Copy, U: Copy, V: Copy> CallWithLhs<T, pair<U, V>> for LessVoid
where
    T: Cmp<strong_ordering, U, V>,
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: T, __rhs: T) -> bool { LessVoid::call::<T, U, V>(*self, __lhs, __rhs) }
}

#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<Ptr<string>, string>: call(self, __lhs: Ptr<string>, __rhs: Ptr<string>) -> bool = Self::call_string_2);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<u8, u8>: call(self, __lhs: u8, __rhs: u8) -> bool = Self::call_u8_u8);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<u8, UnalignedSlotReference<u8>>: call(self, __lhs: u8, __rhs: UnalignedSlotReference<u8>) -> bool = Self::call_u8_unaligned_slot_reference);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<u32, u32>: call(self, __lhs: u32, __rhs: u32) -> bool = Self::call_u32_u32);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<u32, UnalignedSlotReference<u32>>: call(self, __lhs: u32, __rhs: UnalignedSlotReference<u32>) -> bool = Self::call_u32_unaligned_slot_reference);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<usize, usize>: call(self, __lhs: usize, __rhs: usize) -> bool = Self::call_usize_usize);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<usize, UnalignedSlotReference<usize>>: call(self, __lhs: usize, __rhs: UnalignedSlotReference<usize>) -> bool = Self::call_usize_unaligned_slot_reference);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsF64<u16, UnalignedSlotReference<u16>>: call(self, __lhs: u16, __rhs: UnalignedSlotReference<u16>) -> bool = Self::call_u16);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<TimeDelta, TimeDelta>: call(self, __lhs: TimeDelta, __rhs: TimeDelta) -> bool = Self::call_time_delta);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<Ptr<SharedFunctionInfoAndCount>, SharedFunctionInfoAndCount>: call(self, __lhs: Ptr<SharedFunctionInfoAndCount>, __rhs: Ptr<SharedFunctionInfoAndCount>) -> bool = Self::call_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(LessVoid as CallWithLhs<SnapshotScopeId, SnapshotScopeId>: call(self, __lhs: SnapshotScopeId, __rhs: SnapshotScopeId) -> bool = Self::call_snapshot_scope_id);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<ElementsKind, ElementsKind>: call(self, __lhs: ElementsKind, __rhs: ElementsKind) -> bool = Self::call_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<FlagValue<i32>, FlagValue<i32>>: call(self, __lhs: FlagValue<i32>, __rhs: FlagValue<i32>) -> bool = Self::call_i32_flag_value);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<SourcePositionTuple, SourcePositionTuple>: call(self, __lhs: SourcePositionTuple, __rhs: SourcePositionTuple) -> bool = Self::call_source_position_tuple);
#[cfg(feature = "unittests")]
rt::forward!(LessVoid as CallWithLhs<TaggedObject, TaggedObject>: call(self, __lhs: TaggedObject, __rhs: TaggedObject) -> bool = Self::call_object);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<f64, UnalignedSlotReference<f64>>: call(self, __lhs: UnalignedSlotReference<f64>, __rhs: f64) -> bool = Self::call_unaligned_slot_reference_f64);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<f32, UnalignedSlotReference<f32>>: call(self, __lhs: UnalignedSlotReference<f32>, __rhs: f32) -> bool = Self::call_unaligned_slot_reference_f32);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<i32, UnalignedSlotReference<i32>>: call(self, __lhs: UnalignedSlotReference<i32>, __rhs: i32) -> bool = Self::call_unaligned_slot_reference_i32);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<isize, UnalignedSlotReference<isize>>: call(self, __lhs: UnalignedSlotReference<isize>, __rhs: isize) -> bool = Self::call_unaligned_slot_reference_isize);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<i16, UnalignedSlotReference<i16>>: call(self, __lhs: UnalignedSlotReference<i16>, __rhs: i16) -> bool = Self::call_unaligned_slot_reference_i16);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<i8, UnalignedSlotReference<i8>>: call(self, __lhs: UnalignedSlotReference<i8>, __rhs: i8) -> bool = Self::call_unaligned_slot_reference_i8);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<u8, UnalignedSlotReference<u8>>: call(self, __lhs: UnalignedSlotReference<u8>, __rhs: u8) -> bool = Self::call_unaligned_slot_reference_u8);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<u32, UnalignedSlotReference<u32>>: call(self, __lhs: UnalignedSlotReference<u32>, __rhs: u32) -> bool = Self::call_unaligned_slot_reference_u32);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<usize, UnalignedSlotReference<usize>>: call(self, __lhs: UnalignedSlotReference<usize>, __rhs: usize) -> bool = Self::call_unaligned_slot_reference_usize);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhsUnalignedSlotReference<u16, UnalignedSlotReference<u16>>: call(self, __lhs: UnalignedSlotReference<u16>, __rhs: u16) -> bool = Self::call_unaligned_slot_reference_u16);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<LifetimePosition, LifetimePosition>: call(self, __lhs: LifetimePosition, __rhs: LifetimePosition) -> bool = Self::call_lifetime_position);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<SlotUseKind, SlotUseKind>: call(self, __lhs: SlotUseKind, __rhs: SlotUseKind) -> bool = Self::call_slot_use_kind);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<UseInterval, UseInterval>: call(self, __lhs: UseInterval, __rhs: UseInterval) -> bool = Self::call_use_interval);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<StoreObservability, StoreObservability>: call(self, __lhs: StoreObservability, __rhs: StoreObservability) -> bool = Self::call_store_observability);
#[cfg(feature = "torque_base")]
rt::forward!(LessVoid as CallWithLhs<ObjectSlotKind, ObjectSlotKind>: call(self, __lhs: ObjectSlotKind, __rhs: ObjectSlotKind) -> bool = Self::call_object_slot_kind);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithLhs<CanonicalTypeIndex, CanonicalTypeIndex>: call(self, __lhs: CanonicalTypeIndex, __rhs: CanonicalTypeIndex) -> bool = Self::call_canonical_type_index);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_impl {
    pub _empty: u8,
}

impl __copy_impl {
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy>(
        self,
        mut __first: Ptr<T>,
        __last: Ptr<T>,
        __result: back_insert_iterator<U>,
    ) -> __in_out_result<Ptr<T>, back_insert_iterator<U>>
    where
        back_insert_iterator<U>: AssignWithValue<T>,
    {
        while __first != __last {
            <back_insert_iterator<U> as AssignWithValue<T>>::assign(&__result.deref(), *__first);
            __first = __first.add(1);
        }
        __in_out_result::<Ptr<T>, back_insert_iterator<U>> { __in: __first, __out: __result }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<T: Copy>(
        self,
        mut __first: Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
        __last: Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
        mut __result: Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
    ) -> __in_out_result<Ptr<DictionaryEntry<vector<T, allocator<T>>>>, Ptr<DictionaryEntry<vector<T, allocator<T>>>>>
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        Ptr<T>: CopyN<Ptr<T>, ()>,
    {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<DictionaryEntry<vector<T, allocator<T>>>>, Ptr<DictionaryEntry<vector<T, allocator<T>>>>> {
            __in: __first,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_pair_ptr<T: Copy, U: Copy>(
        self,
        mut __first: Ptr<pair<T, U>>,
        __last: Ptr<pair<T, U>>,
        mut __result: Ptr<pair<T, U>>,
    ) -> __in_out_result<Ptr<pair<T, U>>, Ptr<pair<T, U>>>
    where
        pair<T, U>: Assign,
    {
        while __first != __last {
            <pair<T, U> as Assign>::assign(&__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<pair<T, U>>, Ptr<pair<T, U>>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_string_ptr_2(
        self,
        mut __first: Ptr<string>,
        __last: Ptr<string>,
        mut __result: Ptr<string>,
    ) -> __in_out_result<Ptr<string>, Ptr<string>> {
        while __first != __last {
            __result.assign_str_str_2(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<string>, Ptr<string>> { __in: __first, __out: __result }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_i32(
        self,
        mut __first: Ptr<NonTrivial>,
        __last: Ptr<NonTrivial>,
        mut __result: Ptr<NonTrivial>,
    ) -> __in_out_result<Ptr<NonTrivial>, Ptr<NonTrivial>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<NonTrivial>, Ptr<NonTrivial>> { __in: __first, __out: __result }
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
    pub unsafe fn call_ptr<_In: Copy, _Out: Copy>(
        self,
        __first: Ptr<_In>,
        __last: Ptr<_In>,
        __result: Ptr<_Out>,
    ) -> __in_out_result<Ptr<_In>, Ptr<_Out>> {
        __copy_trivial_impl(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ptr_ptr<_In: Copy, const N: usize>(
        self,
        __first: Ptr<_In>,
        __last: Ptr<_In>,
        __result: Ptr<_In>,
    ) -> __in_out_result<Ptr<_In>, Ptr<_In>> {
        __copy_trivial_impl_ptr::<_, N>(__first, __last, __result)
    }
}

pub trait AssignWithValue<T>: Sized {
    unsafe fn assign(&self, __value: T) -> Ptr<Self>;
}

pub trait Assign: Sized {
    unsafe fn assign(&self, __p: Ptr<Self>) -> Ptr<Self>;
}

#[cfg(feature = "benchmarks")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<BenchmarkReporterRun>, BenchmarkReporterRun, Ptr<BenchmarkReporterRun>>: call(self, __first: Ptr<BenchmarkReporterRun>, __last: Ptr<BenchmarkReporterRun>, __result: Ptr<BenchmarkReporterRun>) -> __in_out_result<Ptr<BenchmarkReporterRun>, Ptr<BenchmarkReporterRun>> = Self::call_benchmark_reporter_run);
#[cfg(feature = "unittests")]
rt::forward!(__copy_impl as CallWithFirstStr<bool, __bit_iterator<VectorBool, false>, Ptr<bool>>: call(self, __first: Ptr<bool>, __last: Ptr<bool>, __result: __bit_iterator<VectorBool, false>) -> __in_out_result<Ptr<bool>, __bit_iterator<VectorBool, false>> = Self::call_bool);

impl<T: Copy, U: Copy> CallWithFirstStr<T, back_insert_iterator<U>, Ptr<T>> for __copy_impl
where
    back_insert_iterator<U>: AssignWithValue<T>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<T>,
        __last: Ptr<T>,
        __result: back_insert_iterator<U>,
    ) -> __in_out_result<Ptr<T>, back_insert_iterator<U>> {
        __copy_impl::call_2::<T, U>(*self, __first, __last, __result)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<i8>, u16, Ptr<u16>>: call(self, __first: Ptr<i8>, __last: Ptr<i8>, __result: Ptr<u16>) -> __in_out_result<Ptr<i8>, Ptr<u16>> = Self::call_str);
#[cfg(feature = "unittests")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<CopyableAny>, CopyableAny, Ptr<CopyableAny>>: call(self, __first: Ptr<CopyableAny>, __last: Ptr<CopyableAny>, __result: Ptr<CopyableAny>) -> __in_out_result<Ptr<CopyableAny>, Ptr<CopyableAny>> = Self::call_copyable_any);
#[cfg(feature = "unittests")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<DictionaryEntry<string>>, DictionaryEntry<string>, Ptr<DictionaryEntry<string>>>: call(self, __first: Ptr<DictionaryEntry<string>>, __last: Ptr<DictionaryEntry<string>>, __result: Ptr<DictionaryEntry<string>>) -> __in_out_result<Ptr<DictionaryEntry<string>>, Ptr<DictionaryEntry<string>>> = Self::call_string_ptr);
#[cfg(feature = "unittests")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>, DictionaryEntry<vector<i32, allocator<i32>>>, Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>>: call(self, __first: Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>, __last: Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>, __result: Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>) -> InOutResultI32Vector = Self::call::<i32>);
#[cfg(feature = "unittests")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>, DictionaryEntry<vector<u16, allocator<u16>>>, Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>>: call(self, __first: Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>, __last: Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>, __result: Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>) -> InOutResultU16DictionaryEntry = Self::call::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>, DictionaryEntry<vector<u8, allocator<u8>>>, Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>>: call(self, __first: Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>, __last: Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>, __result: Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>) -> InOutResultU8DictionaryEntry = Self::call_u8_dictionary_entry);
#[cfg(feature = "unittests")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<ASTNode>, ASTNode, Ptr<ASTNode>>: call(self, __first: Ptr<ASTNode>, __last: Ptr<ASTNode>, __result: Ptr<ASTNode>) -> __in_out_result<Ptr<ASTNode>, Ptr<ASTNode>> = Self::call_ast_node);
#[cfg(feature = "redline")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<BuiltinGlobal>, BuiltinGlobal, Ptr<BuiltinGlobal>>: call(self, __first: Ptr<BuiltinGlobal>, __last: Ptr<BuiltinGlobal>, __result: Ptr<BuiltinGlobal>) -> __in_out_result<Ptr<BuiltinGlobal>, Ptr<BuiltinGlobal>> = Self::call_builtin_global);
#[cfg(feature = "redline")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<BuiltinType>, BuiltinType, Ptr<BuiltinType>>: call(self, __first: Ptr<BuiltinType>, __last: Ptr<BuiltinType>, __result: Ptr<BuiltinType>) -> __in_out_result<Ptr<BuiltinType>, Ptr<BuiltinType>> = Self::call_builtin_type);
#[cfg(feature = "redline")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<JsonValue>, JsonValue, Ptr<JsonValue>>: call(self, __first: Ptr<JsonValue>, __last: Ptr<JsonValue>, __result: Ptr<JsonValue>) -> __in_out_result<Ptr<JsonValue>, Ptr<JsonValue>> = Self::call_json_value);
#[cfg(feature = "v8")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<csub_match>, csub_match, Ptr<csub_match>>: call(self, __first: Ptr<csub_match>, __last: Ptr<csub_match>, __result: Ptr<csub_match>) -> __in_out_result<Ptr<csub_match>, Ptr<csub_match>> = Self::call_csub_match);

impl<T: Copy, U: Copy> CallWithFirst<Ptr<pair<T, U>>, pair<T, U>, Ptr<pair<T, U>>> for __copy_impl
where
    pair<T, U>: Assign,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<pair<T, U>>,
        __last: Ptr<pair<T, U>>,
        __result: Ptr<pair<T, U>>,
    ) -> __in_out_result<Ptr<pair<T, U>>, Ptr<pair<T, U>>> {
        __copy_impl::call_pair_ptr::<T, U>(*self, __first, __last, __result)
    }
}

impl CallWithFirst<Ptr<string>, string, Ptr<string>> for __copy_impl {
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<string>,
        __last: Ptr<string>,
        __result: Ptr<string>,
    ) -> __in_out_result<Ptr<string>, Ptr<string>> {
        __copy_impl::call_string_ptr_2(*self, __first, __last, __result)
    }
}

#[cfg(feature = "redline")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<string_view>, string, Ptr<string>>: call(self, __first: Ptr<string_view>, __last: Ptr<string_view>, __result: Ptr<string>) -> __in_out_result<Ptr<string_view>, Ptr<string>> = Self::call_string_view);
#[cfg(feature = "v8")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<vector<u8, allocator<u8>>>, vector<u8, allocator<u8>>, Ptr<vector<u8, allocator<u8>>>>: call(self, __first: Ptr<vector<u8, allocator<u8>>>, __last: Ptr<vector<u8, allocator<u8>>>, __result: Ptr<vector<u8, allocator<u8>>>) -> InOutResultU8Vector = Self::call_u8_ptr);
#[cfg(feature = "v8")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<u8>, u16, Ptr<u16>>: call(self, __first: Ptr<u8>, __last: Ptr<u8>, __result: Ptr<u16>) -> __in_out_result<Ptr<u8>, Ptr<u16>> = Self::call_str_2);
#[cfg(feature = "v8")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<u16>, u8, Ptr<u8>>: call(self, __first: Ptr<u16>, __last: Ptr<u16>, __result: Ptr<u8>) -> __in_out_result<Ptr<u16>, Ptr<u8>> = Self::call_u16);

#[cfg(feature = "unittests")]
impl CallWithFirst<Ptr<NonTrivial>, NonTrivial, Ptr<NonTrivial>> for __copy_impl {
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<NonTrivial>,
        __last: Ptr<NonTrivial>,
        __result: Ptr<NonTrivial>,
    ) -> __in_out_result<Ptr<NonTrivial>, Ptr<NonTrivial>> {
        __copy_impl::call_i32(*self, __first, __last, __result)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<ClassFieldExpression>, ClassFieldExpression, Ptr<ClassFieldExpression>>: call(self, __first: Ptr<ClassFieldExpression>, __last: Ptr<ClassFieldExpression>, __result: Ptr<ClassFieldExpression>) -> __in_out_result<Ptr<ClassFieldExpression>, Ptr<ClassFieldExpression>> = Self::call_class_field_expression);
#[cfg(feature = "torque_base")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<ConditionalAnnotation>, ConditionalAnnotation, Ptr<ConditionalAnnotation>>: call(self, __first: Ptr<ConditionalAnnotation>, __last: Ptr<ConditionalAnnotation>, __result: Ptr<ConditionalAnnotation>) -> __in_out_result<Ptr<ConditionalAnnotation>, Ptr<ConditionalAnnotation>> = Self::call_conditional_annotation);
#[cfg(feature = "torque_base")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<Field>, Field, Ptr<Field>>: call(self, __first: Ptr<Field>, __last: Ptr<Field>, __result: Ptr<Field>) -> __in_out_result<Ptr<Field>, Ptr<Field>> = Self::call_field);
#[cfg(feature = "v8")]
rt::forward!(__copy_impl as CallWithFirst<MoveIteratorTask, unique_ptr<Task, default_delete<Task>>, Ptr<unique_ptr<Task, default_delete<Task>>>>: call(self, __first: MoveIteratorTask, __last: MoveIteratorTask, __result: Ptr<unique_ptr<Task, default_delete<Task>>>) -> InOutResultTaskWrapIter = Self::call_task);
#[cfg(feature = "v8")]
rt::forward!(__copy_impl as CallWithFirst<move_iterator<__wrap_iter<Ptr<PooledVirtualMemory>>>, PooledVirtualMemory, Ptr<PooledVirtualMemory>>: call(self, __first: move_iterator<__wrap_iter<Ptr<PooledVirtualMemory>>>, __last: move_iterator<__wrap_iter<Ptr<PooledVirtualMemory>>>, __result: Ptr<PooledVirtualMemory>) -> __in_out_result<move_iterator<__wrap_iter<Ptr<PooledVirtualMemory>>>, Ptr<PooledVirtualMemory>> = Self::call_pooled_virtual_memory);
#[cfg(feature = "v8")]
rt::forward!(__copy_impl as CallWithFirst<move_iterator<__wrap_iter<Ptr<PooledPage>>>, PooledPage, Ptr<PooledPage>>: call(self, __first: move_iterator<__wrap_iter<Ptr<PooledPage>>>, __last: move_iterator<__wrap_iter<Ptr<PooledPage>>>, __result: Ptr<PooledPage>) -> __in_out_result<move_iterator<__wrap_iter<Ptr<PooledPage>>>, Ptr<PooledPage>> = Self::call_pooled_page);
#[cfg(feature = "v8")]
rt::forward!(__copy_impl as CallWithFirst<move_iterator<__wrap_iter<Ptr<DeserializationUnit>>>, DeserializationUnit, Ptr<DeserializationUnit>>: call(self, __first: move_iterator<__wrap_iter<Ptr<DeserializationUnit>>>, __last: move_iterator<__wrap_iter<Ptr<DeserializationUnit>>>, __result: Ptr<DeserializationUnit>) -> __in_out_result<move_iterator<__wrap_iter<Ptr<DeserializationUnit>>>, Ptr<DeserializationUnit>> = Self::call_deserialization_unit);
#[cfg(feature = "v8")]
rt::forward!(__copy_impl as CallWithFirst<move_iterator<__wrap_iter<Ptr<UnpublishedWasmCode>>>, UnpublishedWasmCode, Ptr<UnpublishedWasmCode>>: call(self, __first: move_iterator<__wrap_iter<Ptr<UnpublishedWasmCode>>>, __last: move_iterator<__wrap_iter<Ptr<UnpublishedWasmCode>>>, __result: Ptr<UnpublishedWasmCode>) -> __in_out_result<move_iterator<__wrap_iter<Ptr<UnpublishedWasmCode>>>, Ptr<UnpublishedWasmCode>> = Self::call_unpublished_wasm_code);
#[cfg(feature = "torque_base")]
rt::forward!(__copy_impl as CallWithFirst<reverse_iterator<__wrap_iter<Ptr<string>>>, string, Ptr<string>>: call(self, __first: reverse_iterator<__wrap_iter<Ptr<string>>>, __last: reverse_iterator<__wrap_iter<Ptr<string>>>, __result: Ptr<string>) -> __in_out_result<reverse_iterator<__wrap_iter<Ptr<string>>>, Ptr<string>> = Self::call_string_wrap_iter);
#[cfg(feature = "shell")]
rt::forward!(__copy_impl as CallWithFirstStr<string, ostream_iterator, Ptr<string>>: call(self, __first: Ptr<string>, __last: Ptr<string>, __result: ostream_iterator) -> __in_out_result<Ptr<string>, ostream_iterator> = Self::call_string_ostream_iterator);
#[cfg(feature = "v8")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<V<Object>>, OpIndex, Ptr<OpIndex>>: call(self, __first: Ptr<V<Object>>, __last: Ptr<V<Object>>, __result: Ptr<OpIndex>) -> __in_out_result<Ptr<V<Object>>, Ptr<OpIndex>> = Self::call_object);
#[cfg(feature = "torque_base")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<Instruction>, Instruction, Ptr<Instruction>>: call(self, __first: Ptr<Instruction>, __last: Ptr<Instruction>, __result: Ptr<Instruction>) -> __in_out_result<Ptr<Instruction>, Ptr<Instruction>> = Self::call_instruction);
#[cfg(feature = "torque_base")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<TypeChecker>, TypeChecker, Ptr<TypeChecker>>: call(self, __first: Ptr<TypeChecker>, __last: Ptr<TypeChecker>, __result: Ptr<TypeChecker>) -> __in_out_result<Ptr<TypeChecker>, Ptr<TypeChecker>> = Self::call_type_checker);
#[cfg(feature = "torque_base")]
rt::forward!(__copy_impl as CallWithFirst<Ptr<VisitResult>, VisitResult, Ptr<VisitResult>>: call(self, __first: Ptr<VisitResult>, __last: Ptr<VisitResult>, __result: Ptr<VisitResult>) -> __in_out_result<Ptr<VisitResult>, Ptr<VisitResult>> = Self::call_visit_result);

pub trait CallWithFirstBitset<T, U>: Sized {
    unsafe fn call(__first: T, __last: T, __result: U) -> __in_out_result<T, U>;
}

#[inline]
pub unsafe fn __copy_2<_InIter: Copy, _OutIter: Copy, T: Copy>(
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
pub unsafe fn __copy<_InIter: Copy, _OutIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<Ptr<T>>,
    __copy_impl: CallWithFirstStr<T, _OutIter, Ptr<T>>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, Ptr<T>>,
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
pub unsafe fn __copy_ptr<_InIter: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: Ptr<T>,
) -> __in_out_result<_InIter, Ptr<T>>
where
    _InIter: UnwrapRange<U>,
    __copy_impl: CallWithFirst<U, T, Ptr<T>>,
    V: Rewrap<_InIter, U>,
{
    __copy_move_unwrap_iters_ptr_copy_impl::<_, _, U, V>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_ptr_2<_InIter: Copy, T: Copy, const N: usize>(
    __first: _InIter,
    __last: _InIter,
    __result: Ptr<T>,
) -> __in_out_result<_InIter, Ptr<T>>
where
    _InIter: UnwrapRange<Ptr<T>>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, Ptr<T>>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_2::<_, _, N>(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_ptr_3<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: Ptr<T>,
) -> __in_out_result<_InIter, Ptr<T>>
where
    _InIter: UnwrapRange<Ptr<T>>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, Ptr<T>>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_3(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_ptr_4<_InIter: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: Ptr<T>,
) -> __in_out_result<_InIter, Ptr<T>>
where
    _InIter: UnwrapRange<U>,
    __copy_impl: CallWithFirst<U, T, Ptr<T>>,
    V: Rewrap<_InIter, U>,
{
    __copy_move_unwrap_iters_ptr_copy_impl_4::<_, _, U, V>(__first, __last, __result)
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
    __copy_2::<_, _, T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_2<_InputIterator: Copy, _OutputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: _OutputIterator,
) -> _OutputIterator
where
    _InputIterator: UnwrapRange<Ptr<T>>,
    __copy_impl: CallWithFirstStr<T, _OutputIterator, Ptr<T>>,
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, Ptr<T>>,
{
    __copy::<_, _, T>(__first, __last, __result).__out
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
pub unsafe fn copy_ptr<_InputIterator: Copy, T: Copy, U: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __result: Ptr<T>,
) -> Ptr<T>
where
    _InputIterator: UnwrapRange<Ptr<U>>,
    __copy_impl: CallWithFirst<Ptr<U>, T, Ptr<T>>,
    __unwrap_iter_impl<_InputIterator>: Rewrap<_InputIterator, Ptr<U>>,
{
    __copy_ptr::<_, _, Ptr<U>, __unwrap_iter_impl<_InputIterator>>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_ptr_2<T: Copy, const N: usize>(__first: Ptr<T>, __last: Ptr<T>, __result: Ptr<T>) -> Ptr<T> {
    __copy_ptr_2::<_, _, N>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_ptr_3<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __result: Ptr<T>) -> Ptr<T> {
    __copy_ptr_3(__first, __last, __result).__out
}

#[cfg(feature = "v8")]
impl __copy_backward_impl {
    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call<_In: Copy>(
        self,
        __first: Ptr<_In>,
        __last: Ptr<_In>,
        __result: Ptr<_In>,
    ) -> __in_out_result<Ptr<_In>, Ptr<_In>> {
        __copy_backward_trivial_impl(__first, __last, __result)
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __copy_backward<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __result: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>> {
    __copy_move_unwrap_iters_ptr_classic_alg_policy_copy_backward_impl(__first, __last, __result)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn copy_backward<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __result: Ptr<T>) -> Ptr<T> {
    __copy_backward(__first, __last, __result).__out
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __copy_if<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __result: back_insert_iterator<vector<T, allocator<T>>>,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> __in_out_result<__wrap_iter<Ptr<T>>, back_insert_iterator<vector<T, allocator<T>>>>
where
    __split_buffer<T>: rt::Destroy,
    T: Invoke<T, Ptr<T>>,
    Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
{
    while !eq_wrap_iter(__first, __last) {
        if <T as Invoke<T, Ptr<T>>>::__invoke(__pred, *__invoke_identity(*__proj, __first.deref())) {
            __result.deref().assign_copy(*__first.deref());
        }
        __first.inc();
    }
    __in_out_result::<__wrap_iter<Ptr<T>>, back_insert_iterator<vector<T, allocator<T>>>> {
        __in: __first,
        __out: __result,
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __copy_if_schedule_graph_node<const N: u8, const M: u8>(
    mut __first: Ptr<Ptr<ScheduleGraphNode>>,
    __last: Ptr<Ptr<ScheduleGraphNode>>,
    __result: back_insert_iterator<SmallVector<Ptr<ScheduleGraphNode>, 8>>,
    __pred: Ptr<InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<N, M>>,
    __proj: Ptr<__identity>,
) -> InOutResultScheduleGraphNode {
    while __first != __last {
        if __invoke_pop_best_candidate_closure(__pred, *__invoke_identity(*__proj, __first)) {
            __result.deref().assign_copy(*__first);
        }
        __first = __first.add(1);
    }
    InOutResultScheduleGraphNode { __in: __first, __out: __result }
}

#[cfg(feature = "v8")]
rt::forward!(__tree_const_iterator<Ptr<HeapObjectHeader>, Ptr<__tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>> as CopyIf<InsertIteratorHeapObjectHeader, Ptr<HeapObjectHeader>>: __copy_if(__first: Self, __last: Self, __result: InsertIteratorHeapObjectHeader, __pred: impl Fn(Ptr<HeapObjectHeader>) -> bool + Copy, __proj: Ptr<__identity>) -> InOutResultHeapObjectHeader = __copy_if_heap_object_header);

#[cfg(feature = "unittests")]
impl<T: Copy> CopyIf<back_insert_iterator<vector<T, allocator<T>>>, T> for __wrap_iter<Ptr<T>>
where
    __split_buffer<T>: rt::Destroy,
    T: Invoke<T, Ptr<T>>,
    Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __copy_if(
        __first: Self,
        __last: Self,
        __result: back_insert_iterator<vector<T, allocator<T>>>,
        __pred: impl Fn(T) -> bool + Copy,
        __proj: Ptr<__identity>,
    ) -> __in_out_result<__wrap_iter<Ptr<T>>, back_insert_iterator<vector<T, allocator<T>>>> {
        __copy_if::<T>(__first, __last, __result, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(ConstPageIterator as CopyIf<back_insert_iterator<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>, Ptr<NormalPage>>: __copy_if(__first: Self, __last: Self, __result: back_insert_iterator<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>, __pred: impl Fn(Ptr<NormalPage>) -> bool + Copy, __proj: Ptr<__identity>) -> InOutResultPageIterator = __copy_if_page_iterator);

pub trait CopyIf<_OutIter, T>: Sized {
    unsafe fn __copy_if(
        __first: Self,
        __last: Self,
        __result: _OutIter,
        __pred: impl Fn(T) -> bool + Copy,
        __proj: Ptr<__identity>,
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
    <_InputIterator as CopyIf<_OutputIterator, T>>::__copy_if(__first, __last, __result, __pred, proj.p()).__out
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn copy_if_schedule_graph_node<const N: u8, const M: u8>(
    __first: Ptr<Ptr<ScheduleGraphNode>>,
    __last: Ptr<Ptr<ScheduleGraphNode>>,
    __result: back_insert_iterator<SmallVector<Ptr<ScheduleGraphNode>, 8>>,
    mut __pred: InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<N, M>,
) -> back_insert_iterator<SmallVector<Ptr<ScheduleGraphNode>, 8>> {
    let mut proj = rt::room!(__identity);
    __copy_if_schedule_graph_node(__first, __last, __result, __pred.p(), proj.p()).__out
}

// `memmove` algorithms implementation.

#[inline]
pub unsafe fn __copy_trivial_impl<_In: Copy, _Out: Copy>(
    __first: Ptr<_In>,
    __last: Ptr<_In>,
    __result: Ptr<_Out>,
) -> __in_out_result<Ptr<_In>, Ptr<_Out>> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove(__result, __first, n);
    __in_out_result::<Ptr<_In>, Ptr<_Out>> { __in: __last, __out: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_ptr<_In: Copy, const N: usize>(
    __first: Ptr<_In>,
    __last: Ptr<_In>,
    __result: Ptr<_In>,
) -> __in_out_result<Ptr<_In>, Ptr<_In>> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ptr::<_, N>(__result, __first, n);
    __in_out_result::<Ptr<_In>, Ptr<_In>> { __in: __last, __out: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl<_In: Copy>(
    __first: Ptr<_In>,
    __last: Ptr<_In>,
    mut __result: Ptr<_In>,
) -> __in_out_result<Ptr<_In>, Ptr<_In>> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove(__result, __first, n);
    __in_out_result::<Ptr<_In>, Ptr<_In>> { __in: __last, __out: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_2<_In: Copy, const N: usize>(
    __first: Ptr<_In>,
    __last: Ptr<_In>,
    mut __result: Ptr<_In>,
) -> __in_out_result<Ptr<_In>, Ptr<_In>> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_ptr::<_, N>(__result, __first, n);
    __in_out_result::<Ptr<_In>, Ptr<_In>> { __in: __last, __out: __result }
}

pub trait CallWithFirst<_InIter, T, _OutIter>: Sized {
    unsafe fn call(&self, __first: _InIter, __last: _InIter, __result: _OutIter) -> __in_out_result<_InIter, _OutIter>;
}

pub trait CallWithFirstStr<T, _OutIter, _InIter>: Sized {
    unsafe fn call(&self, __first: _InIter, __last: _InIter, __result: _OutIter) -> __in_out_result<_InIter, _OutIter>;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_copy_backward_impl<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __out_first: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>> {
    let range = __unwrap_range_2(__first, __last);
    let result = rt::zeroed!(__copy_backward_impl).call(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<Ptr<T>, Ptr<T>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<T>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters<_InIter: Copy, T: Copy, U: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: Ptr<T>,
) -> __in_out_result<_InIter, Ptr<T>>
where
    _InIter: UnwrapRange<Ptr<U>>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, Ptr<U>>,
{
    let range = <_InIter as UnwrapRange<Ptr<U>>>::__unwrap_range(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_ptr(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<_InIter, Ptr<T>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<Ptr<T>, Ptr<T>, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_copy_impl<_InIter: Copy, _OutIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<Ptr<T>>,
    __copy_impl: CallWithFirstStr<T, _OutIter, Ptr<T>>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, Ptr<T>>,
{
    let range = <_InIter as UnwrapRange<Ptr<T>>>::__unwrap_range(__first, __last);
    let result = <__copy_impl as CallWithFirstStr<T, _OutIter, Ptr<T>>>::call(
        &rt::zeroed!(__copy_impl),
        range.first,
        range.second,
        __unwrap_iter_2::<_, UnwrapIterImplFalse<_OutIter>, _>(__out_first),
    );
    __in_out_result::<_InIter, _OutIter> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<_OutIter, _OutIter, UnwrapIterImplFalse<_OutIter>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_i8(
    __first: Ptr<i8>,
    __last: Ptr<i8>,
    __out_first: ostreambuf_iterator,
) -> __in_out_result<Ptr<i8>, ostreambuf_iterator> {
    let range: pair<Ptr<i8>, Ptr<i8>> = __unwrap_range_2(__first, __last);
    let result: __in_out_result<Ptr<i8>, ostreambuf_iterator> =
        __copy_impl::call_mut::<_, ostreambuf_iterator, SpecializedAlgorithmStr>(
            range.first,
            range.second,
            __unwrap_iter_2::<_, UnwrapIterImplFalse<ostreambuf_iterator>, _>(__out_first),
        );
    __in_out_result::<Ptr<i8>, ostreambuf_iterator> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<i8>>>(__first, result.__in),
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
    __out_first: Ptr<T>,
) -> __in_out_result<_InIter, Ptr<T>>
where
    _InIter: UnwrapRange<U>,
    __copy_impl: CallWithFirst<U, T, Ptr<T>>,
    V: Rewrap<_InIter, U>,
{
    let range = <_InIter as UnwrapRange<U>>::__unwrap_range(__first, __last);
    let result = <__copy_impl as CallWithFirst<U, T, Ptr<T>>>::call(
        &rt::zeroed!(__copy_impl),
        range.first,
        range.second,
        __unwrap_iter(__out_first),
    );
    __in_out_result::<_InIter, Ptr<T>> {
        __in: __rewrap_range::<_, _, V>(__first, result.__in),
        __out: __rewrap_iter::<Ptr<T>, Ptr<T>, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_2<_InIter: Copy, T: Copy, const N: usize>(
    __first: _InIter,
    __last: _InIter,
    __out_first: Ptr<T>,
) -> __in_out_result<_InIter, Ptr<T>>
where
    _InIter: UnwrapRange<Ptr<T>>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, Ptr<T>>,
{
    let range = <_InIter as UnwrapRange<Ptr<T>>>::__unwrap_range(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_ptr_ptr::<_, N>(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<_InIter, Ptr<T>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<Ptr<T>, Ptr<T>, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_3<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: Ptr<T>,
) -> __in_out_result<_InIter, Ptr<T>>
where
    _InIter: UnwrapRange<Ptr<T>>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, Ptr<T>>,
{
    let range: pair<Ptr<T>, Ptr<T>> = <_InIter as UnwrapRange<Ptr<T>>>::__unwrap_range(__first, __last);
    let result: __in_out_result<Ptr<T>, Ptr<T>> =
        rt::zeroed!(__copy_impl).call_ptr::<_, T>(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<_InIter, Ptr<T>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<Ptr<T>, Ptr<T>, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_copy_impl_4<_InIter: Copy, T: Copy, U: Copy, V: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: Ptr<T>,
) -> __in_out_result<_InIter, Ptr<T>>
where
    _InIter: UnwrapRange<U>,
    __copy_impl: CallWithFirst<U, T, Ptr<T>>,
    V: Rewrap<_InIter, U>,
{
    let range: pair<U, U> = <_InIter as UnwrapRange<U>>::__unwrap_range(__first, __last);
    let result: __in_out_result<U, Ptr<T>> = <__copy_impl as CallWithFirst<U, T, Ptr<T>>>::call(
        &rt::zeroed!(__copy_impl),
        range.first,
        range.second,
        __unwrap_iter(__out_first),
    );
    __in_out_result::<_InIter, Ptr<T>> {
        __in: __rewrap_range::<_, _, V>(__first, result.__in),
        __out: __rewrap_iter::<Ptr<T>, Ptr<T>, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_wrap_iter<_InIter: Copy, T: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: __wrap_iter<Ptr<T>>,
) -> __in_out_result<_InIter, __wrap_iter<Ptr<T>>>
where
    _InIter: UnwrapRange<Ptr<T>>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, Ptr<T>>,
{
    let range = <_InIter as UnwrapRange<Ptr<T>>>::__unwrap_range(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_ptr::<_, T>(
        range.first,
        range.second,
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__out_first),
    );
    __in_out_result::<_InIter, __wrap_iter<Ptr<T>>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<__wrap_iter<Ptr<T>>, Ptr<T>, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>>(
            __out_first,
            result.__out,
        ),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_2<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __out_first: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>>
where
    __move_backward_impl: CallWithFirstString<T, Ptr<T>>,
{
    let range = __unwrap_range_2(__first, __last);
    let result = <__move_backward_impl as CallWithFirstString<T, Ptr<T>>>::call(
        &rt::zeroed!(__move_backward_impl),
        range.first,
        range.second,
        __unwrap_iter(__out_first),
    );
    __in_out_result::<Ptr<T>, Ptr<T>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<T>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __out_first: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>> {
    let range = __unwrap_range_2(__first, __last);
    let result = rt::zeroed!(__move_backward_impl).call_0(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<Ptr<T>, Ptr<T>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<T>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_move_backward_impl<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __out_first: Ptr<Ptr<T>>,
) -> __in_out_result<Ptr<Ptr<T>>, Ptr<Ptr<T>>> {
    let range: pair<Ptr<Ptr<T>>, Ptr<Ptr<T>>> = __unwrap_range_2(__first, __last);
    let result: __in_out_result<Ptr<Ptr<T>>, Ptr<Ptr<T>>> =
        rt::zeroed!(__move_backward_impl).call_0(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<Ptr<Ptr<T>>, Ptr<Ptr<T>>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<Ptr<T>>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<Ptr<T>>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_4<T: Copy, const N: usize>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __out_first: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>> {
    let range = __unwrap_range_2(__first, __last);
    let result =
        rt::zeroed!(__move_backward_impl).call_0_2::<_, N>(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<Ptr<T>, Ptr<T>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<T>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_classic_alg_policy_move_backward_impl<
    _InIter: Copy,
    _OutIter: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    const N: usize,
>(
    __first: _InIter,
    __last: _InIter,
    __out_first: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<T>,
    __move_backward_impl: CallWithFirstFormatterState<T, U, V, W, N>,
    X: Unwrap<_OutIter, U> + Rewrap<_OutIter, U>,
    Y: Rewrap<_InIter, T>,
{
    let range = <_InIter as UnwrapRange<T>>::__unwrap_range(__first, __last);
    let result = <__move_backward_impl as CallWithFirstFormatterState<T, U, V, W, N>>::call(
        &rt::zeroed!(__move_backward_impl),
        range.first,
        range.second,
        __unwrap_iter_2::<_, X, U>(__out_first),
    );
    __in_out_result::<_InIter, _OutIter> {
        __in: __rewrap_range::<_, _, Y>(__first, result.__in),
        __out: __rewrap_iter::<_, _, X>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_3<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __out_first: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>>
where
    __move_backward_impl: CallWithFirstStringPtr<T, Ptr<T>>,
{
    let range: pair<Ptr<T>, Ptr<T>> = __unwrap_range_2(__first, __last);
    let result: __in_out_result<Ptr<T>, Ptr<T>> = <__move_backward_impl as CallWithFirstStringPtr<T, Ptr<T>>>::call(
        &rt::zeroed!(__move_backward_impl),
        range.first,
        range.second,
        __unwrap_iter(__out_first),
    );
    __in_out_result::<Ptr<T>, Ptr<T>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<T>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl_2<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __out_first: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>>
where
    __move_impl: CallWithFirstMut<Ptr<T>, Ptr<T>>,
{
    let range = __unwrap_range_2(__first, __last);
    let result = <__move_impl as CallWithFirstMut<Ptr<T>, Ptr<T>>>::call(
        &rt::zeroed!(__move_impl),
        range.first,
        range.second,
        __unwrap_iter(__out_first),
    );
    __in_out_result::<Ptr<T>, Ptr<T>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<T>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __out_first: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>> {
    let range = __unwrap_range_2(__first, __last);
    let result = rt::zeroed!(__move_impl).call_ptr_ptr(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<Ptr<T>, Ptr<T>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<T>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_move_impl<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __out_first: Ptr<Ptr<T>>,
) -> __in_out_result<Ptr<Ptr<T>>, Ptr<Ptr<T>>> {
    let range: pair<Ptr<Ptr<T>>, Ptr<Ptr<T>>> = __unwrap_range_2(__first, __last);
    let result: __in_out_result<Ptr<Ptr<T>>, Ptr<Ptr<T>>> =
        rt::zeroed!(__move_impl).call_ptr_ptr(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<Ptr<Ptr<T>>, Ptr<Ptr<T>>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<Ptr<T>>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<Ptr<T>>>>(__out_first, result.__out),
    }
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __copy_move_unwrap_iters_extern_macro<_InIter: Copy>(
    __first: _InIter,
    __last: _InIter,
    __out_first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
) -> __in_out_result<_InIter, __wrap_iter<Ptr<Ptr<ExternMacro>>>>
where
    _InIter: UnwrapRange<Ptr<Ptr<ExternMacro>>>,
    __unwrap_iter_impl<_InIter>: Rewrap<_InIter, Ptr<Ptr<ExternMacro>>>,
{
    let range: pair<Ptr<Ptr<ExternMacro>>, Ptr<Ptr<ExternMacro>>> =
        <_InIter as UnwrapRange<Ptr<Ptr<ExternMacro>>>>::__unwrap_range(__first, __last);
    let result: __in_out_result<Ptr<Ptr<ExternMacro>>, Ptr<Ptr<ExternMacro>>> = rt::zeroed!(__move_impl).call_ptr_ptr(
        range.first,
        range.second,
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<ExternMacro>>>>, _>(__out_first),
    );
    __in_out_result::<_InIter, __wrap_iter<Ptr<Ptr<ExternMacro>>>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<_InIter>>(__first, result.__in),
        __out: __rewrap_iter::<
            __wrap_iter<Ptr<Ptr<ExternMacro>>>,
            Ptr<Ptr<ExternMacro>>,
            __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<ExternMacro>>>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl_3<T: Copy, const N: usize>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __out_first: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>> {
    let range = __unwrap_range_2(__first, __last);
    let result = rt::zeroed!(__move_impl).call_ptr_ptr_2::<_, N>(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<Ptr<T>, Ptr<T>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<T>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<T>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_classic_alg_policy_move_impl<
    _InIter: Copy,
    _OutIter: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    const N: usize,
>(
    __first: _InIter,
    __last: _InIter,
    __out_first: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<T>,
    __move_impl: CallWithFirstFormatterState_2<T, U, V, W, N>,
    X: Unwrap<_OutIter, U> + Rewrap<_OutIter, U>,
    Y: Rewrap<_InIter, T>,
{
    let range = <_InIter as UnwrapRange<T>>::__unwrap_range(__first, __last);
    let result = <__move_impl as CallWithFirstFormatterState_2<T, U, V, W, N>>::call(
        &rt::zeroed!(__move_impl),
        range.first,
        range.second,
        __unwrap_iter_2::<_, X, U>(__out_first),
    );
    __in_out_result::<_InIter, _OutIter> {
        __in: __rewrap_range::<_, _, Y>(__first, result.__in),
        __out: __rewrap_iter::<_, _, X>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_classic_alg_policy_move_impl_2<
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
    __move_impl: CallWithFirstMut<T, U>,
    V: Unwrap<_OutIter, U> + Rewrap<_OutIter, U>,
    W: Rewrap<_InIter, T>,
{
    let range = <_InIter as UnwrapRange<T>>::__unwrap_range(__first, __last);
    let result = <__move_impl as CallWithFirstMut<T, U>>::call(
        &rt::zeroed!(__move_impl),
        range.first,
        range.second,
        __unwrap_iter_2::<_, V, U>(__out_first),
    );
    __in_out_result::<_InIter, _OutIter> {
        __in: __rewrap_range::<_, _, W>(__first, result.__in),
        __out: __rewrap_iter::<_, _, V>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_reverse_iterator<T: Copy, U: Copy, V: Copy>(
    __first: reverse_iterator<Ptr<pair<T, U>>>,
    __last: reverse_iterator<Ptr<pair<T, U>>>,
    __out_first: reverse_iterator<V>,
) -> __in_out_result<reverse_iterator<Ptr<pair<T, U>>>, reverse_iterator<V>>
where
    reverse_iterator<V>: Deref<pair<T, U>> + Inc,
    pair<T, U>: maglev_kna_map::AssignMove,
{
    let range =
        __unwrap_range::<_, reverse_iterator<Ptr<pair<T, U>>>, UnwrapIterImplFalse<reverse_iterator<Ptr<pair<T, U>>>>>(
            __first, __last,
        );
    let result = rt::zeroed!(__move_impl).call_ptr::<_, _, V>(
        range.first,
        range.second,
        __unwrap_iter_2::<_, UnwrapIterImplFalse<reverse_iterator<V>>, _>(__out_first),
    );
    __in_out_result::<reverse_iterator<Ptr<pair<T, U>>>, reverse_iterator<V>> {
        __in: __rewrap_range::<_, _, UnwrapIterImplFalse<reverse_iterator<Ptr<pair<T, U>>>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, UnwrapIterImplFalse<reverse_iterator<V>>>(__out_first, result.__out),
    }
}

pub trait CallWithFirstMut<_InIter, _OutIter>: Sized {
    unsafe fn call(&self, __first: _InIter, __last: _InIter, __result: _OutIter) -> __in_out_result<_InIter, _OutIter>;
}

pub trait CallWithFirstFormatterState_2<T, U, _In, _Out, const N: usize>: Sized {
    unsafe fn call(&self, __first: T, __last: T, __result: U) -> __in_out_result<T, U>;
}

pub trait CallWithFirstString<T, _InIter>: Sized {
    unsafe fn call(&self, __first: _InIter, __last: _InIter, __result: _InIter) -> __in_out_result<_InIter, _InIter>;
}

pub trait CallWithFirstStringPtr<T, _InIter>: Sized {
    unsafe fn call(&self, __first: _InIter, __last: _InIter, __result: _InIter) -> __in_out_result<_InIter, _InIter>;
}

pub trait CallWithFirstFormatterState<T, U, _In, _Out, const N: usize>: Sized {
    unsafe fn call(&self, __first: T, __last: T, __result: U) -> __in_out_result<T, U>;
}

pub trait UnwrapRange<T>: Sized {
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<T, T>;
}

impl<T: Copy, _InIter: Copy, U: Copy> CopyMoveUnwrapIters<Ptr<T>, U> for _InIter
where
    Self: UnwrapRange<Ptr<U>>,
    __unwrap_iter_impl<Self>: Rewrap<Self, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: Ptr<T>,
    ) -> __in_out_result<_InIter, Ptr<T>> {
        __copy_move_unwrap_iters::<_InIter, T, U>(__first, __last, __out_first)
    }
}

rt::forward!(Ptr<i8> as CopyMoveUnwrapIters<ostreambuf_iterator, ()>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: ostreambuf_iterator) -> __in_out_result<Ptr<i8>, ostreambuf_iterator> = __copy_move_unwrap_iters_i8);

impl<T: Copy, _InIter: Copy> CopyMoveUnwrapIters<__wrap_iter<Ptr<T>>, ()> for _InIter
where
    Self: UnwrapRange<Ptr<T>>,
    __unwrap_iter_impl<Self>: Rewrap<Self, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: __wrap_iter<Ptr<T>>,
    ) -> __in_out_result<_InIter, __wrap_iter<Ptr<T>>> {
        __copy_move_unwrap_iters_wrap_iter::<_InIter, T>(__first, __last, __out_first)
    }
}

impl<T: Copy> CopyMoveUnwrapItersFormatterState_2 for Ptr<T> {
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: Self,
    ) -> __in_out_result<Ptr<T>, Ptr<T>> {
        __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl::<T>(__first, __last, __out_first)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<Ptr<Ptr<ExternMacro>>> as CopyMoveUnwrapItersFormatterState_2: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: Self) -> __in_out_result<__wrap_iter<Ptr<Ptr<ExternMacro>>>, __wrap_iter<Ptr<Ptr<ExternMacro>>>> = __copy_move_unwrap_iters_extern_macro_wrap_iter);

impl<T: Copy> CopyMoveUnwrapItersFormatterState<Ptr<T>> for Ptr<T> {
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: Self,
    ) -> __in_out_result<Ptr<T>, Ptr<T>> {
        __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl::<T>(__first, __last, __out_first)
    }
}

#[cfg(feature = "torque_base")]
impl<_InIter: Copy> CopyMoveUnwrapItersFormatterState<__wrap_iter<Ptr<Ptr<ExternMacro>>>> for _InIter
where
    Self: UnwrapRange<Ptr<Ptr<ExternMacro>>>,
    __unwrap_iter_impl<Self>: Rewrap<Self, Ptr<Ptr<ExternMacro>>>,
{
    #[inline(always)]
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    ) -> __in_out_result<_InIter, __wrap_iter<Ptr<Ptr<ExternMacro>>>> {
        __copy_move_unwrap_iters_extern_macro::<_InIter>(__first, __last, __out_first)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(reverse_iterator<Ptr<Ptr<ExternMacro>>> as CopyMoveUnwrapItersFormatterState<reverse_iterator<__wrap_iter<Ptr<Ptr<ExternMacro>>>>>: __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: reverse_iterator<__wrap_iter<Ptr<Ptr<ExternMacro>>>>) -> InOutResultExternMacro = __copy_move_unwrap_iters_extern_macro_reverse_iterator);

#[inline]
pub unsafe fn __copy_n<_OutIter: Copy, T: Copy, U: Copy>(
    __first: Ptr<T>,
    __n: isize,
    __result: _OutIter,
) -> __in_out_result<Ptr<T>, _OutIter>
where
    Ptr<T>: CopyMoveUnwrapIters<_OutIter, U>,
{
    if __n <= 0 {
        return __in_out_result::<Ptr<T>, _OutIter> { __in: __first, __out: __result };
    }
    __copy_2::<_, _, U>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ptr<T: Copy, U: Copy>(
    __first: Ptr<T>,
    __n: isize,
    __result: Ptr<U>,
) -> __in_out_result<Ptr<T>, Ptr<U>>
where
    __copy_impl: CallWithFirst<Ptr<T>, U, Ptr<U>>,
{
    if __n <= 0 {
        return __in_out_result::<Ptr<T>, Ptr<U>> { __in: __first, __out: __result };
    }
    __copy_ptr::<_, _, _, __unwrap_iter_impl<Ptr<T>>>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ptr_2<T: Copy, const N: usize>(
    __first: Ptr<T>,
    __n: isize,
    __result: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>> {
    if __n <= 0 {
        return __in_out_result::<Ptr<T>, Ptr<T>> { __in: __first, __out: __result };
    }
    __copy_ptr_2::<_, _, N>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ptr_4<T: Copy>(__first: Ptr<T>, __n: isize, __result: Ptr<T>) -> __in_out_result<Ptr<T>, Ptr<T>>
where
    __copy_impl: CallWithFirst<Ptr<T>, T, Ptr<T>>,
{
    if __n <= 0 {
        return __in_out_result::<Ptr<T>, Ptr<T>> { __in: __first, __out: __result };
    }
    __copy_ptr_4::<_, _, _, __unwrap_iter_impl<Ptr<T>>>(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ptr_3<T: Copy>(
    __first: Ptr<T>,
    __n: isize,
    __result: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>> {
    if __n <= 0 {
        return __in_out_result::<Ptr<T>, Ptr<T>> { __in: __first, __out: __result };
    }
    __copy_ptr_3(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_wrap_iter_ptr<T: Copy, U: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __n: isize,
    __result: Ptr<U>,
) -> __in_out_result<__wrap_iter<Ptr<T>>, Ptr<U>>
where
    __copy_impl: CallWithFirst<Ptr<T>, U, Ptr<U>>,
{
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<Ptr<T>>, Ptr<U>> { __in: __first, __out: __result };
    }
    __copy_ptr::<_, _, _, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>>(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_wrap_iter_wrap_iter<_OutIter: Copy, T: Copy, U: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __n: isize,
    __result: _OutIter,
) -> __in_out_result<__wrap_iter<Ptr<T>>, _OutIter>
where
    __wrap_iter<Ptr<T>>: CopyMoveUnwrapIters<_OutIter, U>,
{
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<Ptr<T>>, _OutIter> { __in: __first, __out: __result };
    }
    __copy_2::<_, _, U>(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_wrap_iter_ptr_3<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __n: isize,
    __result: Ptr<T>,
) -> __in_out_result<__wrap_iter<Ptr<T>>, Ptr<T>>
where
    __copy_impl: CallWithFirst<Ptr<T>, T, Ptr<T>>,
{
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<Ptr<T>>, Ptr<T>> { __in: __first, __out: __result };
    }
    __copy_ptr_4::<__wrap_iter<Ptr<T>>, _, _, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>>(
        __first,
        __first.add(__n),
        __result,
    )
}

#[inline]
pub unsafe fn __copy_n_wrap_iter_ptr_2<T: Copy, const N: usize>(
    __first: __wrap_iter<Ptr<T>>,
    __n: isize,
    __result: Ptr<T>,
) -> __in_out_result<__wrap_iter<Ptr<T>>, Ptr<T>> {
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<Ptr<T>>, Ptr<T>> { __in: __first, __out: __result };
    }
    __copy_ptr_2::<_, _, N>(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_move_iterator<T: Copy>(
    __first: move_iterator<__wrap_iter<Ptr<T>>>,
    __n: isize,
    __result: Ptr<T>,
) -> __in_out_result<move_iterator<__wrap_iter<Ptr<T>>>, Ptr<T>>
where
    __copy_impl: CallWithFirst<move_iterator<__wrap_iter<Ptr<T>>>, T, Ptr<T>>,
{
    if __n <= 0 {
        return __in_out_result::<move_iterator<__wrap_iter<Ptr<T>>>, Ptr<T>> { __in: __first, __out: __result };
    }
    __copy_ptr::<_, _, _, UnwrapIterImplFalse<move_iterator<__wrap_iter<Ptr<T>>>>>(__first, __first.add(__n), __result)
}

impl<T: Copy> CopyN<Ptr<T>, ()> for Ptr<i8> {
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: Ptr<T>) -> __in_out_result<Ptr<i8>, Ptr<T>> {
        __copy_n::<Ptr<T>, i8, i8>(__first, __n, __result)
    }
}

impl CopyN<Ptr<u16>, ()> for Ptr<u16> {
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<u16>, Ptr<u16>> {
        __copy_n::<Ptr<u16>, u16, u16>(__first, __n, __result)
    }
}

rt::forward!(Ptr<f64> as CopyN<Ptr<f64>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<f64>, Ptr<f64>> = __copy_n::<Ptr<f64>, f64, f64>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RegexpDFAEdge> as CopyN<Ptr<RegexpDFAEdge>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<RegexpDFAEdge>, Ptr<RegexpDFAEdge>> = __copy_n::<Ptr<RegexpDFAEdge>, RegexpDFAEdge, RegexpDFAEdge>);

impl CopyN<Ptr<i32>, ()> for Ptr<i32> {
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<i32>, Ptr<i32>> {
        __copy_n::<Ptr<i32>, i32, i32>(__first, __n, __result)
    }
}

#[cfg(feature = "redline")]
rt::forward!(Ptr<BuiltinFunction> as CopyN<Ptr<BuiltinFunction>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<BuiltinFunction>, Ptr<BuiltinFunction>> = __copy_n::<Ptr<BuiltinFunction>, BuiltinFunction, BuiltinFunction>);
#[cfg(feature = "redline")]
rt::forward!(Ptr<CaptureTrigger> as CopyN<Ptr<CaptureTrigger>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<CaptureTrigger>, Ptr<CaptureTrigger>> = __copy_n::<Ptr<CaptureTrigger>, CaptureTrigger, CaptureTrigger>);

impl<T: Copy, U: Copy> CopyN<T, U> for Ptr<u8>
where
    Self: CopyMoveUnwrapIters<T, U>,
{
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: T) -> __in_out_result<Ptr<u8>, T> {
        __copy_n::<T, u8, U>(__first, __n, __result)
    }
}

rt::forward!(Ptr<string_view> as CopyN<Ptr<string_view>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<string_view>, Ptr<string_view>> = __copy_n::<Ptr<string_view>, string_view, string_view>);
rt::forward!(Ptr<u32> as CopyN<Ptr<u32>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<u32>, Ptr<u32>> = __copy_n::<Ptr<u32>, u32, u32>);

impl CopyN<Ptr<usize>, ()> for Ptr<usize> {
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<usize>, Ptr<usize>> {
        __copy_n::<Ptr<usize>, usize, usize>(__first, __n, __result)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<AllocationProfileSample> as CopyN<Ptr<AllocationProfileSample>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<AllocationProfileSample>, Ptr<AllocationProfileSample>> = __copy_n::<Ptr<AllocationProfileSample>, AllocationProfileSample, AllocationProfileSample>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CpuProfileDeoptFrame> as CopyN<Ptr<CpuProfileDeoptFrame>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<CpuProfileDeoptFrame>, Ptr<CpuProfileDeoptFrame>> = __copy_n::<Ptr<CpuProfileDeoptFrame>, CpuProfileDeoptFrame, CpuProfileDeoptFrame>);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<ScriptIdAndContext> as CopyN<Ptr<ScriptIdAndContext>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<ScriptIdAndContext>, Ptr<ScriptIdAndContext>> = __copy_n::<Ptr<ScriptIdAndContext>, ScriptIdAndContext, ScriptIdAndContext>);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<CodeEntryAndPosition> as CopyN<Ptr<CodeEntryAndPosition>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<CodeEntryAndPosition>, Ptr<CodeEntryAndPosition>> = __copy_n::<Ptr<CodeEntryAndPosition>, CodeEntryAndPosition, CodeEntryAndPosition>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ValueType> as CopyN<Ptr<ValueType>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<ValueType>, Ptr<ValueType>> = __copy_n::<Ptr<ValueType>, ValueType, ValueType>);

impl<T: Copy> CopyN<Ptr<Ptr<T>>, ()> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<Ptr<T>>, Ptr<Ptr<T>>> {
        __copy_n::<Ptr<Ptr<T>>, Ptr<T>, Ptr<T>>(__first, __n, __result)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CopyN<Ptr<IndexValue<T>>, ()> for Ptr<IndexValue<T>> {
    #[inline(always)]
    unsafe fn __copy_n(
        __first: Self,
        __n: isize,
        __result: Self,
    ) -> __in_out_result<Ptr<IndexValue<T>>, Ptr<IndexValue<T>>> {
        __copy_n::<Ptr<IndexValue<T>>, IndexValue<T>, IndexValue<T>>(__first, __n, __result)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<Flag> as CopyN<Ptr<Flag>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<Flag>, Ptr<Flag>> = __copy_n::<Ptr<Flag>, Flag, Flag>);
#[cfg(feature = "redline")]
rt::forward!(Ptr<NativeFunction> as CopyN<Ptr<NativeFunction>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<NativeFunction>, Ptr<NativeFunction>> = __copy_n_ptr_2::<NativeFunction, 21>);
#[cfg(feature = "redline")]
rt::forward!(Ptr<PrivateName> as CopyN<Ptr<PrivateName>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<PrivateName>, Ptr<PrivateName>> = __copy_n_ptr_2::<PrivateName, 21>);
#[cfg(feature = "redline")]
rt::forward!(Ptr<builder::Variable> as CopyN<Ptr<builder::Variable>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<builder::Variable>, Ptr<builder::Variable>> = __copy_n_ptr_2::<builder::Variable, 33>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ScavengedObjectListEntry> as CopyN<Ptr<ScavengedObjectListEntry>, ()>: __copy_n(__first: Self, __n: isize, __result: Self) -> __in_out_result<Ptr<ScavengedObjectListEntry>, Ptr<ScavengedObjectListEntry>> = __copy_n_ptr_2::<ScavengedObjectListEntry, 20>);
rt::forward!(__wrap_iter<Ptr<i8>> as CopyN<Ptr<i8>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<i8>) -> __in_out_result<__wrap_iter<Ptr<i8>>, Ptr<i8>> = __copy_n_wrap_iter_wrap_iter::<Ptr<i8>, i8, i8>);
rt::forward!(__wrap_iter<Ptr<i32>> as CopyN<Ptr<i32>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<i32>) -> __in_out_result<__wrap_iter<Ptr<i32>>, Ptr<i32>> = __copy_n_wrap_iter_wrap_iter::<Ptr<i32>, i32, i32>);
rt::forward!(__wrap_iter<Ptr<i16>> as CopyN<Ptr<i16>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<i16>) -> __in_out_result<__wrap_iter<Ptr<i16>>, Ptr<i16>> = __copy_n_wrap_iter_wrap_iter::<Ptr<i16>, i16, i16>);

impl<T: Copy, U: Copy> CopyN<T, U> for __wrap_iter<Ptr<u8>>
where
    Self: CopyMoveUnwrapIters<T, U>,
{
    #[inline(always)]
    unsafe fn __copy_n(__first: Self, __n: isize, __result: T) -> __in_out_result<__wrap_iter<Ptr<u8>>, T> {
        __copy_n_wrap_iter_wrap_iter::<T, u8, U>(__first, __n, __result)
    }
}

rt::forward!(__wrap_iter<Ptr<u16>> as CopyN<Ptr<u16>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<u16>) -> __in_out_result<__wrap_iter<Ptr<u16>>, Ptr<u16>> = __copy_n_wrap_iter_wrap_iter::<Ptr<u16>, u16, u16>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<DiscriminatedUnionExternalReferenceKind>> as CopyN<Ptr<DiscriminatedUnionExternalReferenceKind>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<DiscriminatedUnionExternalReferenceKind>) -> __in_out_result<__wrap_iter<Ptr<DiscriminatedUnionExternalReferenceKind>>, Ptr<DiscriminatedUnionExternalReferenceKind>> = __copy_n_wrap_iter_wrap_iter::<Ptr<DiscriminatedUnionExternalReferenceKind>, DiscriminatedUnionExternalReferenceKind, DiscriminatedUnionExternalReferenceKind>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<ValType>> as CopyN<Ptr<ValType>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<ValType>) -> __in_out_result<__wrap_iter<Ptr<ValType>>, Ptr<ValType>> = __copy_n_wrap_iter_wrap_iter::<Ptr<ValType>, ValType, ValType>);

impl<T: Copy> CopyN<Ptr<Ptr<T>>, ()> for __wrap_iter<Ptr<Ptr<T>>> {
    #[inline(always)]
    unsafe fn __copy_n(
        __first: Self,
        __n: isize,
        __result: Ptr<Ptr<T>>,
    ) -> __in_out_result<__wrap_iter<Ptr<Ptr<T>>>, Ptr<Ptr<T>>> {
        __copy_n_wrap_iter_wrap_iter::<Ptr<Ptr<T>>, Ptr<T>, Ptr<T>>(__first, __n, __result)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<RegexpDFAEdge>> as CopyN<Ptr<RegexpDFAEdge>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<RegexpDFAEdge>) -> __in_out_result<__wrap_iter<Ptr<RegexpDFAEdge>>, Ptr<RegexpDFAEdge>> = __copy_n_wrap_iter_wrap_iter::<Ptr<RegexpDFAEdge>, RegexpDFAEdge, RegexpDFAEdge>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<VariantStatsCounterUpdate>> as CopyN<Ptr<VariantStatsCounterUpdate>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<VariantStatsCounterUpdate>) -> __in_out_result<__wrap_iter<Ptr<VariantStatsCounterUpdate>>, Ptr<VariantStatsCounterUpdate>> = __copy_n_wrap_iter_wrap_iter::<Ptr<VariantStatsCounterUpdate>, VariantStatsCounterUpdate, VariantStatsCounterUpdate>);
rt::forward!(__wrap_iter<Ptr<u32>> as CopyN<Ptr<u32>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<u32>) -> __in_out_result<__wrap_iter<Ptr<u32>>, Ptr<u32>> = __copy_n_wrap_iter_wrap_iter::<Ptr<u32>, u32, u32>);
rt::forward!(__wrap_iter<Ptr<AddressRegion>> as CopyN<Ptr<AddressRegion>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<AddressRegion>) -> __in_out_result<__wrap_iter<Ptr<AddressRegion>>, Ptr<AddressRegion>> = __copy_n_wrap_iter_wrap_iter::<Ptr<AddressRegion>, AddressRegion, AddressRegion>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<Handle_2<FixedArray>>> as CopyN<Ptr<Handle_2<FixedArray>>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<Handle_2<FixedArray>>) -> InOutResultFixedArrayHandle = __copy_n_wrap_iter_wrap_iter::<Ptr<Handle_2<FixedArray>>, Handle_2<FixedArray>, Handle_2<FixedArray>>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<TaggedHeapObject>> as CopyN<Ptr<TaggedHeapObject>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<TaggedHeapObject>) -> __in_out_result<__wrap_iter<Ptr<TaggedHeapObject>>, Ptr<TaggedHeapObject>> = __copy_n_wrap_iter_wrap_iter::<Ptr<TaggedHeapObject>, TaggedHeapObject, TaggedHeapObject>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<FieldType>> as CopyN<Ptr<FieldType>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<FieldType>) -> __in_out_result<__wrap_iter<Ptr<FieldType>>, Ptr<FieldType>> = __copy_n_wrap_iter_ptr_2::<FieldType, 29>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<WasmCompilationUnit>> as CopyN<Ptr<WasmCompilationUnit>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<WasmCompilationUnit>) -> __in_out_result<__wrap_iter<Ptr<WasmCompilationUnit>>, Ptr<WasmCompilationUnit>> = __copy_n_wrap_iter_ptr_2::<WasmCompilationUnit, 7>);

impl<T: Copy> CopyN<Ptr<T>, ()> for move_iterator<__wrap_iter<Ptr<T>>>
where
    __copy_impl: CallWithFirst<Self, T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __copy_n(
        __first: Self,
        __n: isize,
        __result: Ptr<T>,
    ) -> __in_out_result<move_iterator<__wrap_iter<Ptr<T>>>, Ptr<T>> {
        __copy_n_move_iterator::<T>(__first, __n, __result)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(reverse_iterator<__wrap_iter<Ptr<string>>> as CopyN<Ptr<string>, ()>: __copy_n(__first: Self, __n: isize, __result: Ptr<string>) -> __in_out_result<reverse_iterator<__wrap_iter<Ptr<string>>>, Ptr<string>> = __copy_n_string);

pub trait CopyN<_OutIter, T>: Sized {
    unsafe fn __copy_n(__first: Self, __n: isize, __result: _OutIter) -> __in_out_result<Self, _OutIter>;
}

#[inline]
pub unsafe fn copy_n_usize<T: Copy>(__first: Ptr<T>, __n: usize, __result: Ptr<T>) -> Ptr<T> {
    let converted = __n;
    __copy_n::<_, _, T>(__first, converted as isize, __result).__out
}

#[inline]
pub unsafe fn copy_n<_InputIterator: Copy, _OutputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __n: i32,
    __result: _OutputIterator,
) -> _OutputIterator
where
    _InputIterator: CopyN<_OutputIterator, T>,
{
    let converted = __n;
    <_InputIterator as CopyN<_OutputIterator, T>>::__copy_n(__first, converted as isize, __result).__out
}

#[inline]
pub unsafe fn copy_n_u8<_InputIterator: Copy>(
    __first: _InputIterator,
    __n: u8,
    __result: __wrap_iter<Ptr<u8>>,
) -> __wrap_iter<Ptr<u8>>
where
    _InputIterator: CopyN<__wrap_iter<Ptr<u8>>, ()>,
{
    let converted = __n as i32;
    <_InputIterator as CopyN<__wrap_iter<Ptr<u8>>, ()>>::__copy_n(__first, converted as isize, __result).__out
}

#[inline]
pub unsafe fn copy_n_u16<T: Copy>(__first: Ptr<T>, __n: u16, __result: Ptr<T>) -> Ptr<T>
where
    Ptr<T>: CopyN<Ptr<T>, ()>,
{
    let converted = __n as i32;
    <Ptr<T> as CopyN<Ptr<T>, ()>>::__copy_n(__first, converted as isize, __result).__out
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> json_stringifier::CopyN<Ptr<u8>, U> for Ptr<T>
where
    Self: CopyN<Ptr<u8>, U>,
{
    #[inline(always)]
    unsafe fn copy_n(__first: Self, __n: i32, __result: Ptr<u8>) -> Ptr<u8> {
        copy_n::<Ptr<T>, Ptr<u8>, U>(__first, __n, __result)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> json_stringifier::CopyN<__wrap_iter<Ptr<u8>>, ()> for T
where
    Self: CopyN<__wrap_iter<Ptr<u8>>, ()>,
{
    #[inline(always)]
    unsafe fn copy_n(__first: Self, __n: i32, __result: __wrap_iter<Ptr<u8>>) -> __wrap_iter<Ptr<u8>> {
        copy_n::<T, __wrap_iter<Ptr<u8>>, ()>(__first, __n, __result)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<i32> as json_stringifier::CopyN<Ptr<i32>, ()>: copy_n(__first: Self, __n: i32, __result: Self) -> Self = copy_n::<Ptr<i32>, Ptr<i32>, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy> json_stringifier::CopyN<Ptr<IndexValue<T>>, ()> for Ptr<IndexValue<T>> {
    #[inline(always)]
    unsafe fn copy_n(__first: Self, __n: i32, __result: Self) -> Self {
        copy_n::<Ptr<IndexValue<T>>, Ptr<IndexValue<T>>, ()>(__first, __n, __result)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<usize> as json_stringifier::CopyN<Ptr<usize>, ()>: copy_n(__first: Self, __n: i32, __result: Self) -> Self = copy_n::<Ptr<usize>, Ptr<usize>, ()>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as json_stringifier::CopyN<Ptr<u16>, ()>: copy_n(__first: Self, __n: i32, __result: Ptr<u16>) -> Ptr<u16> = copy_n_i32);

/// generic implementation
#[inline]
pub unsafe fn __count(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __value: Ptr<i8>,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !eq_wrap_iter(__first, __last) {
        if *__invoke_identity(__proj, __first.deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __first.inc();
    }
    r
}

#[inline]
pub unsafe fn __count_ptr_ptr___wrap_iter<T: Copy>(
    __first: __wrap_iter<Ptr<Ptr<T>>>,
    __last: __wrap_iter<Ptr<Ptr<T>>>,
    __value: Ptr<Ptr<T>>,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !eq_wrap_iter(__first, __last) {
        if *__invoke_identity(__proj, __first.deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __first.inc();
    }
    r
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<Builtin> as Count<Ptr<Builtin>>: __count(__first: Self, __last: Self, __value: Self, __proj: __identity) -> isize = __count_builtin);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<InstructionOperand> as Count<Ptr<InstructionOperand>>: __count(__first: Self, __last: Self, __value: Self, __proj: __identity) -> isize = __count_instruction_operand);
#[cfg(feature = "v8")]
rt::forward!(Ptr<OpIndex> as Count<Ptr<OpIndex>>: __count(__first: Self, __last: Self, __value: Self, __proj: __identity) -> isize = __count_op_index);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ValueType> as Count<Ptr<ValueType>>: __count(__first: Self, __last: Self, __value: Self, __proj: __identity) -> isize = __count_value_type);
#[cfg(feature = "unittests")]
rt::forward!(__deque_iterator<i32> as Count<Ptr<i32>>: __count(__first: Self, __last: Self, __value: Ptr<i32>, __proj: __identity) -> isize = __count_i32_deque_iterator);

impl Count<Ptr<i8>> for __wrap_iter<Ptr<i8>> {
    #[inline(always)]
    unsafe fn __count(__first: Self, __last: Self, __value: Ptr<i8>, __proj: __identity) -> isize {
        __count(__first, __last, __value, __proj)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<i32>> as Count<Ptr<i32>>: __count(__first: Self, __last: Self, __value: Ptr<i32>, __proj: __identity) -> isize = __count_i32_ptr);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<Ptr<string>> as Count<Ptr<[i8; 18]>>: __count(__first: Self, __last: Self, __value: Ptr<[i8; 18]>, __proj: __identity) -> isize = algorithm::__count);

impl<T: Copy> Count<Ptr<Ptr<T>>> for __wrap_iter<Ptr<Ptr<T>>> {
    #[inline(always)]
    unsafe fn __count(__first: Self, __last: Self, __value: Ptr<Ptr<T>>, __proj: __identity) -> isize {
        __count_ptr_ptr___wrap_iter::<T>(__first, __last, __value, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<u8> as Count<Ptr<i32>>: __count(__first: Self, __last: Self, __value: Ptr<i32>, __proj: __identity) -> isize = __count_u8);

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

#[inline]
pub unsafe fn __count_if<_Pred: Copy, T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: Ptr<_Pred>,
    __proj: __identity,
) -> isize
where
    Ptr<_Pred>: InvokeNewInstanceClosure<T, Ptr<T>>,
{
    let mut counter: isize = 0;
    while !eq_wrap_iter(__first, __last) {
        if <Ptr<_Pred> as InvokeNewInstanceClosure<T, Ptr<T>>>::__invoke(
            __pred,
            *__invoke_identity::<T>(__proj, __first.deref()),
        ) {
            counter = counter.wrapping_add(1);
        }
        __first.inc();
    }
    counter
}

pub trait InvokeNewInstanceClosure<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T) -> bool;
}

#[cfg(feature = "benchmarks")]
rt::forward!(__wrap_iter<Ptr<BenchmarkReporterRun>> as CountIf<Ptr<BenchmarkReporterRun>>: __count_if(__first: Self, __last: Self, __pred: impl Fn(Ptr<BenchmarkReporterRun>) -> bool + Copy, __proj: __identity) -> isize = crate::test_::benchmarks::cpp::copies::lib::algorithm::__count_if);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<Ptr<u32>> as CountIf<u32>: __count_if(__first: Self, __last: Self, __pred: impl Fn(u32) -> bool + Copy, __proj: __identity) -> isize = algorithm::__count_if);
#[cfg(feature = "unittests")]
rt::forward!(OperationIterator as CountIf<Ptr<Operation>>: __count_if(__first: Self, __last: Self, __pred: impl Fn(Ptr<Operation>) -> bool + Copy, __proj: __identity) -> isize = crate::test_::unittests::copies::lib::algorithm::__count_if);

pub trait CountIf<T>: Sized {
    unsafe fn __count_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: __identity) -> isize;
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
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    mut __pred: _Predicate,
) -> isize
where
    Ptr<_Predicate>: InvokeNewInstanceClosure<T, Ptr<T>>,
{
    let proj = rt::room!(__identity);
    __count_if(__first, __last, __pred.p(), proj)
}

#[inline]
pub unsafe fn __equal_iter_impl<_Tp: Copy, _BinaryPredicate: Copy, _Proj1: Copy>(
    __first1: Ptr<_Tp>,
    __last1: Ptr<_Tp>,
    __first2: Ptr<_Tp>,
    p4: _BinaryPredicate,
    p5: _Proj1,
    p6: _Proj1,
) -> bool {
    __constexpr_memcmp_equal(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_identity<T: Copy, U: Copy>(
    mut __first1: Ptr<T>,
    __last1: Ptr<T>,
    mut __first2: Ptr<U>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool
where
    __equal_to: CallWithValue<T, U, T, U>,
{
    while __first1 != __last1 {
        if !__invoke_equal_to::<_, _, T, U>(
            __pred,
            *__invoke_identity(__proj1, __first1),
            *__invoke_identity(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __equal_iter_impl_identity_string(
    mut __first1: Ptr<string>,
    __last1: Ptr<string>,
    mut __first2: Ptr<string>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_equal_to::<_, _, string, string>(
            __pred,
            __invoke_identity(__proj1, __first1),
            __invoke_identity(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_identity_ptr<_Pred: Copy, T: Copy>(
    mut __first1: Ptr<T>,
    __last1: Ptr<T>,
    mut __first2: Ptr<T>,
    __pred: Ptr<_Pred>,
    __proj1: Ptr<__identity>,
    __proj2: Ptr<__identity>,
) -> bool
where
    _Pred: InvokeEqualTo<Ptr<T>, Ptr<T>, Ptr<_Pred>, Ptr<T>, Ptr<T>>,
{
    while __first1 != __last1 {
        if !<_Pred as InvokeEqualTo<Ptr<T>, Ptr<T>, Ptr<_Pred>, Ptr<T>, Ptr<T>>>::__invoke(
            *__pred,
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
pub unsafe fn __equal_iter_impl_identity_value_type<T: Copy, U: Copy, V: Copy>(
    __first1: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>,
    __last1: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>,
    __first2: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool
where
    pair<T, U>: Eq<T, U>,
    __tree_const_iterator<__value_type<T, U>, Ptr<V>>: gtest_printers::Deref<pair<T, U>>,
{
    while map::ne_tree_const_iterator(__first1, __last1) {
        if !__invoke_equal_to::<_, _, pair<T, U>, _>(
            __pred,
            *__invoke_identity(__proj1, __first1.deref()),
            *__invoke_identity(__proj2, __first2.deref()),
        ) {
            return false;
        }
        __first1.inc();
        __first2.inc();
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_identity_tree_const_iterator<T: Copy, U: Copy>(
    __first1: __tree_const_iterator<T, Ptr<U>>,
    __last1: __tree_const_iterator<T, Ptr<U>>,
    __first2: __tree_const_iterator<T, Ptr<U>>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool
where
    __equal_to: CallWithValue<T, T, T, T>,
    __tree_const_iterator<T, Ptr<U>>: gtest_printers::Deref<T>,
{
    while ne_tree_const_iterator(__first1, __last1) {
        if !__invoke_equal_to::<_, _, T, T>(
            __pred,
            *__invoke_identity::<T>(
                __proj1,
                <__tree_const_iterator<T, Ptr<U>> as gtest_printers::Deref<T>>::deref(&__first1),
            ),
            *__invoke_identity::<T>(
                __proj2,
                <__tree_const_iterator<T, Ptr<U>> as gtest_printers::Deref<T>>::deref(&__first2),
            ),
        ) {
            return false;
        }
        __first1.inc();
        __first2.inc();
    }
    true
}

pub trait InvokeEqualTo<T, U, _Args0, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> bool;
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as EqualIterImpl<Ptr<u8>, __equal_to, __identity, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Ptr<u8>, __pred: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_iter_impl_identity::<i8, u8>);
rt::forward!(Ptr<pair<i32, i32>> as EqualIterImpl<Ptr<pair<i32, i32>>, __equal_to, __identity, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_iter_impl_identity::<pair<i32, i32>, pair<i32, i32>>);

impl<T: Copy> EqualIterImpl<Ptr<i8>, __equal_to, __identity, __equal_to> for Ptr<T>
where
    __equal_to: CallWithValue<T, i8, T, i8>,
{
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: Ptr<i8>,
        __pred: __equal_to,
        __proj1: __identity,
        __proj2: __identity,
    ) -> bool {
        __equal_iter_impl_identity::<T, i8>(__first1, __last1, __first2, __pred, __proj1, __proj2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<TestClass1> as EqualIterImpl<Ptr<TestClass1>, __equal_to, __identity, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_iter_impl_identity::<TestClass1, TestClass1>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TaggedObject> as EqualIterImpl<Ptr<TaggedObject>, __equal_to, __identity, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_iter_impl_identity::<TaggedObject, TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<OpIndex> as EqualIterImpl<Ptr<OpIndex>, __equal_to, __identity, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_iter_impl_identity::<OpIndex, OpIndex>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ValueType> as EqualIterImpl<Ptr<ValueType>, __equal_to, __identity, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_iter_impl_identity::<ValueType, ValueType>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MachineType> as EqualIterImpl<Ptr<MachineType>, __equal_to, __identity, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_iter_impl_identity::<MachineType, MachineType>);

#[cfg(feature = "v8")]
impl EqualIterImpl<Ptr<string>, __equal_to, __identity, __equal_to> for Ptr<string> {
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __pred: __equal_to,
        __proj1: __identity,
        __proj2: __identity,
    ) -> bool {
        __equal_iter_impl_identity_string(__first1, __last1, __first2, __pred, __proj1, __proj2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<NumberFormatSpan> as EqualIterImpl<Ptr<NumberFormatSpan>, Ptr<__equal_to>, Ptr<__identity>, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: Ptr<__equal_to>, __proj1: Ptr<__identity>, __proj2: Ptr<__identity>) -> bool = __equal_iter_impl_identity_ptr::<__equal_to, NumberFormatSpan>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DebugSideTableEntry> as EqualIterImpl<Ptr<DebugSideTableEntry>, Ptr<__equal_to>, Ptr<__identity>, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: Ptr<__equal_to>, __proj1: Ptr<__identity>, __proj2: Ptr<__identity>) -> bool = __equal_iter_impl_identity_ptr::<__equal_to, DebugSideTableEntry>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<wasm_debug::DebugSideTableEntry> as EqualIterImpl<Ptr<wasm_debug::DebugSideTableEntry>, Ptr<Option<unsafe fn(*const wasm_debug::DebugSideTableEntry, *const wasm_debug::DebugSideTableEntry) -> bool>>, Ptr<__identity>, Option<unsafe fn(*const wasm_debug::DebugSideTableEntry, *const wasm_debug::DebugSideTableEntry) -> bool>>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: Ptr<Option<unsafe fn(*const wasm_debug::DebugSideTableEntry, *const wasm_debug::DebugSideTableEntry) -> bool>>, __proj1: Ptr<__identity>, __proj2: Ptr<__identity>) -> bool = __equal_iter_impl_identity_ptr::<Option<unsafe fn(*const wasm_debug::DebugSideTableEntry, *const wasm_debug::DebugSideTableEntry) -> bool>, wasm_debug::DebugSideTableEntry>);

#[cfg(feature = "unittests")]
impl<T: Copy> EqualIterImpl<Ptr<EntryValue>, Ptr<T>, Ptr<__identity>, T> for Ptr<EntryValue>
where
    T: InvokeEqualTo<Self, Self, Ptr<T>, Self, Self>,
{
    #[inline(always)]
    unsafe fn __equal_iter_impl(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __pred: Ptr<T>,
        __proj1: Ptr<__identity>,
        __proj2: Ptr<__identity>,
    ) -> bool {
        __equal_iter_impl_identity_ptr::<T, EntryValue>(__first1, __last1, __first2, __pred, __proj1, __proj2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<CanonicalValueType> as EqualIterImpl<Ptr<CanonicalValueType>, Ptr<__bind_front_t<Ptr<CanonicalEquality>>>, Ptr<__identity>, __bind_front_t<Ptr<CanonicalEquality>>>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: Ptr<__bind_front_t<Ptr<CanonicalEquality>>>, __proj1: Ptr<__identity>, __proj2: Ptr<__identity>) -> bool = __equal_iter_impl_canonical_value_type);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CanonicalType> as EqualIterImpl<Ptr<CanonicalType>, Ptr<__bind_front_t<Ptr<CanonicalEquality>>>, Ptr<__identity>, __bind_front_t<Ptr<CanonicalEquality>>>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: Ptr<__bind_front_t<Ptr<CanonicalEquality>>>, __proj1: Ptr<__identity>, __proj2: Ptr<__identity>) -> bool = __equal_iter_impl_canonical_type);

impl<T: Copy>
    EqualIterImpl<
        __map_const_iterator<
            __tree_const_iterator<__value_type<i32, T>, Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
        >,
        __equal_to,
        __identity,
        __equal_to,
    >
    for __map_const_iterator<
        __tree_const_iterator<__value_type<i32, T>, Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
    >
where
    pair<i32, T>: Eq<i32, T>,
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
        __equal_iter_impl_identity_value_type::<i32, T, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>(
            __first1, __last1, __first2, __pred, __proj1, __proj2,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__map_const_iterator<TreeConstIteratorNodeValueType> as EqualIterImpl<__map_const_iterator<TreeConstIteratorNodeValueType>, __equal_to, __identity, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = __equal_iter_impl_identity_value_type::<Ptr<Node>, ZoneCompactSet<MapRef>, TreeNodeMapRefZoneCompactSet>);
#[cfg(feature = "v8")]
rt::forward!(MapConstIteratorFieldInfo_2 as EqualIterImpl<MapConstIteratorFieldInfo_2, Ptr<__equal_to>, Ptr<__identity>, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: Ptr<__equal_to>, __proj1: Ptr<__identity>, __proj2: Ptr<__identity>) -> bool = __equal_iter_impl_node);
#[cfg(feature = "unittests")]
rt::forward!(MapConstIteratorInterpreterStateKey as EqualIterImpl<MapConstIteratorInterpreterStateKey, __equal_to, __identity, __equal_to>: __equal_iter_impl(__first1: Self, __last1: Self, __first2: Self, __pred: __equal_to, __proj1: __identity, __proj2: __identity) -> bool = crate::test_::unittests::copies::lib::algorithm::__equal_iter_impl);

impl<T: Copy, U: Copy> EqualIterImpl<__tree_const_iterator<T, Ptr<U>>, __equal_to, __identity, __equal_to>
    for __tree_const_iterator<T, Ptr<U>>
where
    __equal_to: CallWithValue<T, T, T, T>,
    Self: gtest_printers::Deref<T>,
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
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: Ptr<T>,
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
    T: EqualIterImpl<T, Ptr<__equal_to>, Ptr<__identity>, __equal_to>,
    U: Unwrap<_InputIterator1, T>,
{
    let mut proj = rt::room!(__identity);
    <T as EqualIterImpl<T, Ptr<__equal_to>, Ptr<__identity>, __equal_to>>::__equal_iter_impl(
        __unwrap_iter_2::<_, U, T>(__first1),
        __unwrap_iter_2::<_, U, T>(__last1),
        __unwrap_iter_2::<_, U, T>(__first2),
        __pred.p(),
        proj.p(),
        proj.p(),
    )
}

#[inline]
pub unsafe fn equal_with_pred_wrap_iter<T: Copy>(
    __first1: __wrap_iter<Ptr<T>>,
    __last1: __wrap_iter<Ptr<T>>,
    __first2: __wrap_iter<Ptr<T>>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl::<T, _, _>(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__first1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_3<T: Copy>(__first1: Ptr<T>, __last1: Ptr<T>, __first2: Ptr<T>) -> bool {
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
    T: EqualIterImpl<T, Ptr<__equal_to>, Ptr<__identity>, __equal_to>,
    U: Unwrap<_InputIterator1, T>,
{
    equal_with_pred_2::<_, T, U>(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_wrap_iter<T: Copy>(
    __first1: __wrap_iter<Ptr<T>>,
    __last1: __wrap_iter<Ptr<T>>,
    __first2: __wrap_iter<Ptr<T>>,
) -> bool {
    equal_with_pred_wrap_iter(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __equal_impl<_Pred: Copy, _Proj1: Copy, T: Copy>(
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: Ptr<T>,
    __last2: Ptr<T>,
    __comp: _Pred,
    __proj1: _Proj1,
    __proj2: _Proj1,
) -> bool {
    __equal_iter_impl(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_2<_Pred: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: Ptr<U>,
    __last2: Ptr<U>,
    __comp: V,
    __proj1: W,
    __proj2: W,
) -> bool
where
    Ptr<T>: EqualIterImpl<Ptr<U>, V, W, _Pred>,
{
    <Ptr<T> as EqualIterImpl<Ptr<U>, V, W, _Pred>>::__equal_iter_impl(
        __first1, __last1, __first2, __comp, __proj1, __proj2,
    )
}

#[inline]
pub unsafe fn equal_with_last2_and_pred_2<T: Copy>(
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: Ptr<T>,
    __last2: Ptr<T>,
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
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: __wrap_iter<Ptr<T>>,
    __last2: __wrap_iter<Ptr<T>>,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != sub_wrap_iter(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl(
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__first2),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_last2_and_pred_str<T: Copy>(
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: __wrap_iter<Ptr<i8>>,
    __last2: __wrap_iter<Ptr<i8>>,
    __pred: __equal_to,
) -> bool
where
    __equal_to: CallWithValue<T, i8, T, i8>,
{
    if rt::ptr_diff(__last1, __first1) != sub_wrap_iter(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_2(
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__first2),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_last2_and_pred_ptr<T: Copy>(
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: Ptr<T>,
    __last2: Ptr<T>,
    __pred: __equal_to,
) -> bool
where
    Ptr<T>: EqualIterImpl<Ptr<T>, __equal_to, __identity, __equal_to>,
{
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_2::<__equal_to, _, _, _, _>(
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
pub unsafe fn equal_with_last2_and_pred<_BinaryPredicate: Copy, T: Copy>(
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: Ptr<T>,
    __last2: Ptr<T>,
    mut __pred: _BinaryPredicate,
) -> bool
where
    Ptr<T>: EqualIterImpl<Ptr<T>, Ptr<_BinaryPredicate>, Ptr<__identity>, _BinaryPredicate>,
{
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_2::<_BinaryPredicate, _, _, _, _>(
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter(__first2),
        __unwrap_iter(__last2),
        __pred.p(),
        proj.p(),
        proj.p(),
    )
}

#[inline]
pub unsafe fn equal_with_last2_and_pred_wrap_iter_ptr___wrap_iter<T: Copy>(
    __first1: __wrap_iter<Ptr<T>>,
    __last1: __wrap_iter<Ptr<T>>,
    __first2: __wrap_iter<Ptr<T>>,
    __last2: __wrap_iter<Ptr<T>>,
    __pred: __equal_to,
) -> bool {
    if sub_wrap_iter(__last1, __first1) != sub_wrap_iter(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl::<_, _, T>(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__first1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__first2),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_last2_and_pred_ptr_wrap_iter<T: Copy>(
    __first1: __wrap_iter<Ptr<T>>,
    __last1: __wrap_iter<Ptr<T>>,
    __first2: __wrap_iter<Ptr<T>>,
    __last2: __wrap_iter<Ptr<T>>,
    mut __pred: Option<unsafe fn(*const T, *const T) -> bool>,
) -> bool
where
    Ptr<T>: EqualIterImpl<
            Ptr<T>,
            Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
            Ptr<__identity>,
            Option<unsafe fn(*const T, *const T) -> bool>,
        >,
{
    if sub_wrap_iter(__last1, __first1) != sub_wrap_iter(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_2::<Option<unsafe fn(*const T, *const T) -> bool>, T, T, _, _>(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__first1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__first2),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__last2),
        __pred.p(),
        proj.p(),
        proj.p(),
    )
}

impl<T: Copy> Equal<Ptr<T>> for Ptr<T> {
    #[inline(always)]
    unsafe fn equal(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __pred: __equal_to) -> bool {
        equal_with_last2_and_pred_2::<T>(__first1, __last1, __first2, __last2, __pred)
    }
}

impl<T: Copy> Equal<__wrap_iter<Ptr<T>>> for Ptr<T> {
    #[inline(always)]
    unsafe fn equal(
        __first1: Self,
        __last1: Self,
        __first2: __wrap_iter<Ptr<T>>,
        __last2: __wrap_iter<Ptr<T>>,
        __pred: __equal_to,
    ) -> bool {
        equal_with_last2_and_pred_wrap_iter::<T>(__first1, __last1, __first2, __last2, __pred)
    }
}

impl<T: Copy> Equal<__wrap_iter<Ptr<T>>> for __wrap_iter<Ptr<T>> {
    #[inline(always)]
    unsafe fn equal(
        __first1: Self,
        __last1: Self,
        __first2: __wrap_iter<Ptr<T>>,
        __last2: __wrap_iter<Ptr<T>>,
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
pub unsafe fn equal_with_last2_str<T: Copy>(
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: __wrap_iter<Ptr<i8>>,
    __last2: __wrap_iter<Ptr<i8>>,
) -> bool
where
    __equal_to: CallWithValue<T, i8, T, i8>,
{
    equal_with_last2_and_pred_str(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_with_last2_ptr<T: Copy>(
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: Ptr<T>,
    __last2: Ptr<T>,
) -> bool
where
    Ptr<T>: EqualIterImpl<Ptr<T>, __equal_to, __identity, __equal_to>,
{
    equal_with_last2_and_pred_ptr(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

pub trait Sub: Sized {
    unsafe fn sub(a: Self, b: Self) -> i32;
}

#[inline]
pub unsafe fn __fill<_Tp: Copy>(__first: Ptr<_Tp>, __last: Ptr<_Tp>, __value: Ptr<_Tp>) -> Ptr<_Tp> {
    __fill_n_ptr_isize(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_ptr<_Tp: Copy, T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __value: Ptr<_Tp>,
) -> __wrap_iter<Ptr<T>>
where
    __wrap_iter<Ptr<T>>: FillNI8<_Tp>,
{
    <__wrap_iter<Ptr<T>> as FillNI8<_Tp>>::__fill_n(__first, sub_wrap_iter(__last, __first), __value)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __fill_unaligned_slot<_Tp: Copy, const N: usize>(
    __first: UnalignedSlot<_Tp>,
    __last: UnalignedSlot<_Tp>,
    __value: Ptr<_Tp>,
) -> UnalignedSlot<_Tp>
where
    UnalignedSlot<_Tp>: Sub,
{
    __fill_n_unaligned_slot::<_, N>(__first, <UnalignedSlot<_Tp> as Sub>::sub(__last, __first), __value)
}

pub trait FillNI8<_Tp>: Sized {
    unsafe fn __fill_n(__first: Self, __n: isize, __value: Ptr<_Tp>) -> Self;
}

impl<_Tp: Copy> Fill<_Tp, 0> for Ptr<_Tp> {
    #[inline(always)]
    unsafe fn __fill(__first: Self, __last: Self, __value: Self) -> Self { __fill::<_Tp>(__first, __last, __value) }
}

impl<_Tp: Copy, T: Copy> Fill<_Tp, 0> for __wrap_iter<Ptr<T>>
where
    Self: FillNI8<_Tp>,
{
    #[inline(always)]
    unsafe fn __fill(__first: Self, __last: Self, __value: Ptr<_Tp>) -> Self {
        __fill_ptr::<_Tp, T>(__first, __last, __value)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, const N: usize> Fill<_Tp, N> for UnalignedSlot<_Tp>
where
    Self: Sub,
{
    #[inline(always)]
    unsafe fn __fill(__first: Self, __last: Self, __value: Ptr<_Tp>) -> Self {
        __fill_unaligned_slot::<_Tp, N>(__first, __last, __value)
    }
}

pub trait Fill<_Tp, const N: usize>: Sized {
    unsafe fn __fill(__first: Self, __last: Self, __value: Ptr<_Tp>) -> Self;
}

#[inline]
pub unsafe fn fill<_ForwardIterator: Copy, _Tp: Copy, const N: usize>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: Ptr<_Tp>,
) where
    _ForwardIterator: Fill<_Tp, N>,
{
    <_ForwardIterator as Fill<_Tp, N>>::__fill(__first, __last, __value);
}

// fill_n isn't specialized for std::memset, because the compiler already optimizes the loop to a call to std::memset.

#[inline]
pub unsafe fn __fill_n_ptr_isize<_Tp: Copy>(mut __first: Ptr<_Tp>, mut __n: isize, __value: Ptr<_Tp>) -> Ptr<_Tp> {
    while __n > 0 {
        *__first.m() = *__value;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n<_Tp: Copy>(mut __first: Ptr<_Tp>, mut __n: usize, __value: Ptr<_Tp>) -> Ptr<_Tp> {
    while __n > 0 {
        *__first.m() = *__value;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_ptr_i32<_Tp: Copy>(mut __first: Ptr<_Tp>, mut __n: i32, __value: Ptr<_Tp>) -> Ptr<_Tp> {
    while __n > 0 {
        *__first.m() = *__value;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_hash_node<T: Copy, U: Copy>(
    mut __first: Ptr<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>,
    mut __n: usize,
    __value: Ptr<Ptr<rt::c_void>>,
) -> Ptr<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>> {
    while __n > 0 {
        *__first.m() = Ptr::null();
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_ptr_wrap_iter<_Tp: Copy>(
    __first: __wrap_iter<Ptr<_Tp>>,
    mut __n: isize,
    __value: Ptr<_Tp>,
) -> __wrap_iter<Ptr<_Tp>> {
    while __n > 0 {
        *__first.deref().m() = *__value;
        __first.inc();
        __n -= 1;
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __fill_n_unaligned_slot<_Tp: Copy, const N: usize>(
    mut __first: UnalignedSlot<_Tp>,
    mut __n: i32,
    __value: Ptr<_Tp>,
) -> UnalignedSlot<_Tp> {
    while __n > 0 {
        Ptr::to(&mut __first.deref()).assign_value(*__value);
        __first.inc::<N>();
        __n -= 1;
    }
    __first
}

impl<_Tp: Copy> FillN<usize, _Tp> for Ptr<_Tp> {
    #[inline(always)]
    unsafe fn __fill_n(__first: Self, __n: usize, __value: Self) -> Self { __fill_n::<_Tp>(__first, __n, __value) }
}

impl<_Tp: Copy> FillN<i32, _Tp> for Ptr<_Tp> {
    #[inline(always)]
    unsafe fn __fill_n(__first: Self, __n: i32, __value: Self) -> Self {
        __fill_n_ptr_i32::<_Tp>(__first, __n, __value)
    }
}

rt::forward!(__wrap_iter<Ptr<i8>> as FillNI8<i8>: __fill_n(__first: Self, __n: isize, __value: Ptr<i8>) -> Self = __fill_n_ptr_wrap_iter::<i8>);
rt::forward!(__wrap_iter<Ptr<u8>> as FillNI8<u8>: __fill_n(__first: Self, __n: isize, __value: Ptr<u8>) -> Self = __fill_n_ptr_wrap_iter::<u8>);
rt::forward!(__wrap_iter<Ptr<u16>> as FillNI8<u16>: __fill_n(__first: Self, __n: isize, __value: Ptr<u16>) -> Self = __fill_n_ptr_wrap_iter::<u16>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<Ptr<FreeListEntry>>> as FillNI8<Ptr<rt::c_void>>: __fill_n(__first: Self, __n: isize, __value: Ptr<Ptr<rt::c_void>>) -> Self = __fill_n_free_list_entry);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<u8>> as FillNI8<i32>: __fill_n(__first: Self, __n: isize, __value: Ptr<i32>) -> Self = __fill_n_u8_wrap_iter);
#[cfg(feature = "v8")]
rt::forward!(Ptr<atomic<u32, __atomic_base<u32>>> as FillN<u32, FlagValue<i32>>: __fill_n(__first: Self, __n: u32, __value: Ptr<FlagValue<i32>>) -> Self = __fill_n_u32_atomic);
#[cfg(feature = "benchmarks")]
rt::forward!(back_insert_iterator<vector<usize, allocator<usize>>> as FillN<i32, usize>: __fill_n(__first: Self, __n: i32, __value: Ptr<usize>) -> Self = crate::test_::benchmarks::cpp::copies::lib::algorithm::__fill_n);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u8> as FillN<u32, i32>: __fill_n(__first: Self, __n: u32, __value: Ptr<i32>) -> Self = __fill_n_u8_u32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as FillN<u32, i32>: __fill_n(__first: Self, __n: u32, __value: Ptr<i32>) -> Self = __fill_n_u32_ptr_u32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ValueType> as FillN<u32, ValueType>: __fill_n(__first: Self, __n: u32, __value: Self) -> Self = __fill_n_value_type);

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __fill_n_bit_iterator<_Size: Copy, _Tp: Copy, T: Copy>(
    __first: __bit_iterator<T, false>,
    __n: _Size,
    __value: Ptr<_Tp>,
) -> __bit_iterator<T, false>
where
    __specialized_algorithm<__single_iterator<__bit_iterator<T, false>>>: CallWithFirstBitsetWithN<T, _Size, _Tp>,
{
    <__specialized_algorithm<__single_iterator<__bit_iterator<T, false>>> as CallWithFirstBitsetWithN<T, _Size, _Tp>>::call(__first, __n, __value)
}

#[cfg(feature = "v8")]
pub trait CallWithFirstBitsetWithN<T, _Size, _Tp>: Sized {
    unsafe fn call(__first: __bit_iterator<T, false>, __n: _Size, __value: Ptr<_Tp>) -> __bit_iterator<T, false>;
}

#[cfg(feature = "v8")]
impl<_Size: Copy, _Tp: Copy, T: Copy> FillN<_Size, _Tp> for __bit_iterator<T, false>
where
    __specialized_algorithm<__single_iterator<Self>>: CallWithFirstBitsetWithN<T, _Size, _Tp>,
{
    #[inline(always)]
    unsafe fn __fill_n(__first: Self, __n: _Size, __value: Ptr<_Tp>) -> Self {
        __fill_n_bit_iterator::<_Size, _Tp, T>(__first, __n, __value)
    }
}

pub trait FillN<_Size, _Tp>: Sized {
    unsafe fn __fill_n(__first: Self, __n: _Size, __value: Ptr<_Tp>) -> Self;
}

#[inline]
pub unsafe fn fill_n<_OutputIterator: Copy, _Size: Copy, _Tp: Copy>(
    __first: _OutputIterator,
    __n: _Size,
    __value: Ptr<_Tp>,
) -> _OutputIterator
where
    _OutputIterator: FillN<_Size, _Tp>,
{
    <_OutputIterator as FillN<_Size, _Tp>>::__fill_n(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_hash_node_ptr___hash_node_base_ptr_ptr<T: Copy, U: Copy>(
    __first: Ptr<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>,
    __n: usize,
    __value: Ptr<Ptr<rt::c_void>>,
) -> Ptr<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>> {
    __fill_n_hash_node(__first, __n, __value)
}

/// generic implementation
#[inline]
pub unsafe fn __find_generic_4<_Tp: Copy, T: Copy, U: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __value: Ptr<_Tp>,
    __proj: __identity,
) -> Ptr<Ptr<T>>
where
    FindGenericClosure<Ptr<Ptr<T>>, _Tp>: CallWithVal<Ptr<T>, Ptr<Ptr<T>>>,
{
    __find_if_identity_ref_2::<_, _, U>(
        __first,
        __last,
        Ptr::to(&mut FindGenericClosure::<Ptr<Ptr<T>>, _Tp> { __value, _of: PhantomData }),
        __proj,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_generic<_Tp: Copy, T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __value: Ptr<_Tp>,
    __proj: __identity,
) -> Ptr<T>
where
    FindGenericClosure<Ptr<T>, _Tp>: CallWithVal<T, Ptr<T>>,
{
    __find_if_identity_ref(
        __first,
        __last,
        Ptr::to(&mut FindGenericClosure::<Ptr<T>, _Tp> { __value, _of: PhantomData }),
        __proj,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_generic_6<_Tp: Copy, T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __value: Ptr<_Tp>,
    __proj: __identity,
) -> Ptr<T>
where
    FindGenericClosure<Ptr<T>, _Tp>: CallWithVal<Ptr<T>, Ptr<T>>,
{
    __find_if_identity_ref_4(
        __first,
        __last,
        Ptr::to(&mut FindGenericClosure::<Ptr<T>, _Tp> { __value, _of: PhantomData }),
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_2<_Iter: Copy, _Tp: Copy, T: Copy, U: Copy>(
    __first: _Iter,
    __last: _Iter,
    __value: Ptr<_Tp>,
    __proj: T,
) -> _Iter
where
    _Iter: FindIfType<FindGenericClosure<_Iter, _Tp>, T, FindGenericClosure<_Iter, _Tp>, U>,
{
    <_Iter as FindIfType<FindGenericClosure<_Iter, _Tp>, T, FindGenericClosure<_Iter, _Tp>, U>>::__find_if(
        __first,
        __last,
        Ptr::to(&mut FindGenericClosure::<_Iter, _Tp> { __value, _of: PhantomData }),
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_ptr<T: Copy, U: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __value: Ptr<Ptr<U>>,
    __proj: __identity,
) -> Ptr<Ptr<T>> {
    __find_if_identity_ref_ptr_2(
        __first,
        __last,
        Ptr::to(&mut FindGenericClosure::<Ptr<Ptr<T>>, Ptr<U>> { __value, _of: PhantomData }),
        __proj,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_generic_5<_Tp: Copy, T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __value: Ptr<_Tp>,
    __proj: __identity,
) -> Ptr<T>
where
    FindGenericClosure<Ptr<T>, _Tp>: CallWithVal<Ptr<T>, Ptr<T>>,
{
    __find_if_2(__first, __last, Ptr::to(&mut FindGenericClosure::<Ptr<T>, _Tp> { __value, _of: PhantomData }), __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_generic_3<_Tp: Copy>(
    __first: Ptr<_Tp>,
    __last: Ptr<_Tp>,
    __value: Ptr<_Tp>,
    __proj: __identity,
) -> Ptr<_Tp>
where
    FindGenericClosure<Ptr<_Tp>, _Tp>: CallWithVal<_Tp, Ptr<_Tp>>,
{
    __find_if_identity_ref_3(
        __first,
        __last,
        Ptr::to(&mut FindGenericClosure::<Ptr<_Tp>, _Tp> { __value, _of: PhantomData }),
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_ptr_2<T: Copy, U: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __value: Ptr<Ptr<U>>,
    __proj: __identity,
) -> Ptr<Ptr<T>> {
    __find_if_identity_ref_ptr_3(
        __first,
        __last,
        Ptr::to(&mut FindGenericClosure::<Ptr<Ptr<T>>, Ptr<U>> { __value, _of: PhantomData }),
        __proj,
    )
}

pub trait FindIfType<T, U, _Pred, V>: Sized {
    unsafe fn __find_if(__first: Self, __last: Self, __pred: Ptr<T>, __proj: U) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindGenericClosure<_Iter, _Tp> {
    pub __value: Ptr<_Tp>,
    pub _of: PhantomData<_Iter>,
}

impl FindGenericClosure<Ptr<u16>, u16> {
    #[inline]
    pub unsafe fn call(&self, __val: u16) -> bool { __val == *self.__value }
}

impl<T: Copy> FindGenericClosure<Ptr<Ptr<T>>, Ptr<T>> {
    #[inline]
    pub unsafe fn call(&self, __val: Ptr<T>) -> bool { __val == *self.__value }
}

impl<const N: usize> FindGenericClosure<Ptr<string>, [i8; N]> {
    #[inline]
    pub unsafe fn call(&self, __val: Ptr<string>) -> bool { eq_str(__val, self.__value.cast()) }
}

impl FindGenericClosure<Ptr<string>, string> {
    #[inline]
    pub unsafe fn call(&self, __val: Ptr<string>) -> bool { eq(__val, self.__value) }
}

impl FindGenericClosure<Ptr<string_view>, string_view> {
    #[inline]
    pub unsafe fn call(&self, __val: string_view) -> bool { crate::lib::string_view::eq(__val, *self.__value) }
}

impl FindGenericClosure<Ptr<usize>, usize> {
    #[inline]
    pub unsafe fn call(&self, __val: usize) -> bool { __val == *self.__value }
}

#[cfg(feature = "v8")]
impl<_Iter: Copy> FindGenericClosure<_Iter, MapRef> {
    #[inline]
    pub unsafe fn call(&self, __val: MapRef) -> bool { eq_object_ref(__val.base.base, self.__value.base.base) }
}

impl<T: Copy, U: Copy> FindGenericClosure<Ptr<Ptr<T>>, Ptr<U>> {
    #[inline]
    pub unsafe fn call_ref(&self, __val: Ptr<T>) -> bool { __val == (*self.__value).cast() }

    #[inline]
    pub unsafe fn call_2(&self, __val: Ptr<T>) -> bool { __val.cast() == *self.__value }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> FindGenericClosure<Ptr<pair<Option<T>, Ptr<rt::c_void>>>, pair<Option<T>, Ptr<rt::c_void>>> {
    #[inline]
    pub unsafe fn call(&self, __val: pair<Option<T>, Ptr<rt::c_void>>) -> bool { eq_fn(__val, *self.__value) }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindGenericClosure<Ptr<Global<T>>, Local<T>> {
    #[inline]
    pub unsafe fn call(&self, __val: Ptr<Global<T>>) -> bool { (*__val).eq_local(self.__value) }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type FindGenericClosureFn = FindGenericClosure<
    Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>,
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type FindGenericClosureFn_2 = FindGenericClosure<
    Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, Ptr<rt::c_void>>>,
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, Ptr<rt::c_void>>,
>;

#[cfg(feature = "unittests")]
pub type FindGenericClosureGCed =
    FindGenericClosure<Ptr<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>, Ptr<GCed>>;

#[cfg(feature = "torque_base")]
rt::forward!(FindGenericClosure<Ptr<Ptr<i8>>, string> as CallWithVal<Ptr<i8>, Ptr<Ptr<i8>>>: call(&self, __val: Ptr<i8>) -> bool = Self::call);
#[cfg(feature = "torque_base")]
rt::forward!(FindGenericClosure<Ptr<Ptr<i8>>, string_view> as CallWithVal<Ptr<i8>, Ptr<Ptr<i8>>>: call(&self, __val: Ptr<i8>) -> bool = Self::call);

impl CallWithVal<u16, Ptr<u16>> for FindGenericClosure<Ptr<u16>, u16> {
    #[inline(always)]
    unsafe fn call(&self, __val: u16) -> bool { FindGenericClosure::<Ptr<u16>, u16>::call(self, __val) }
}

#[cfg(feature = "unittests")]
rt::forward!(FindGenericClosureGCed as CallWithVal<Ptr<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>, Ptr<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>>: call(&self, __val: Ptr<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>) -> bool = Self::call);

impl<T: Copy> CallWithVal<Ptr<T>, Ptr<Ptr<T>>> for FindGenericClosure<Ptr<Ptr<T>>, Ptr<T>> {
    #[inline(always)]
    unsafe fn call(&self, __val: Ptr<T>) -> bool { FindGenericClosure::<Ptr<Ptr<T>>, Ptr<T>>::call(self, __val) }
}

impl<const N: usize> CallWithVal<Ptr<string>, Ptr<string>> for FindGenericClosure<Ptr<string>, [i8; N]> {
    #[inline(always)]
    unsafe fn call(&self, __val: Ptr<string>) -> bool { FindGenericClosure::<Ptr<string>, [i8; N]>::call(self, __val) }
}

impl CallWithVal<Ptr<string>, Ptr<string>> for FindGenericClosure<Ptr<string>, string> {
    #[inline(always)]
    unsafe fn call(&self, __val: Ptr<string>) -> bool { FindGenericClosure::<Ptr<string>, string>::call(self, __val) }
}

#[cfg(feature = "redline")]
rt::forward!(FindGenericClosure<Ptr<string_view>, string> as CallWithVal<string_view, Ptr<string_view>>: call(&self, __val: string_view) -> bool = Self::call);

impl CallWithVal<string_view, Ptr<string_view>> for FindGenericClosure<Ptr<string_view>, string_view> {
    #[inline(always)]
    unsafe fn call(&self, __val: string_view) -> bool {
        FindGenericClosure::<Ptr<string_view>, string_view>::call(self, __val)
    }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<Ptr<u8>, i8> as CallWithVal<u8, Ptr<u8>>: call(&self, __val: u8) -> bool = Self::call);

impl CallWithVal<usize, Ptr<usize>> for FindGenericClosure<Ptr<usize>, usize> {
    #[inline(always)]
    unsafe fn call(&self, __val: usize) -> bool { FindGenericClosure::<Ptr<usize>, usize>::call(self, __val) }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<Ptr<u16>, i8> as CallWithVal<u16, Ptr<u16>>: call(&self, __val: u16) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy, _Iter: Copy> CallWithVal<MapRef, T> for FindGenericClosure<_Iter, MapRef> {
    #[inline(always)]
    unsafe fn call(&self, __val: MapRef) -> bool { FindGenericClosure::<_Iter, MapRef>::call(self, __val) }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<Ptr<OpIndex>, OpIndex> as CallWithVal<OpIndex, Ptr<OpIndex>>: call(&self, __val: OpIndex) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<Ptr<PairString16>, PairString16> as CallWithVal<Ptr<PairString16>, Ptr<PairString16>>: call(&self, __val: Ptr<PairString16>) -> bool = Self::call);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> CallWithVal<pair<Option<T>, Ptr<rt::c_void>>, Ptr<pair<Option<T>, Ptr<rt::c_void>>>>
    for FindGenericClosure<Ptr<pair<Option<T>, Ptr<rt::c_void>>>, pair<Option<T>, Ptr<rt::c_void>>>
{
    #[inline(always)]
    unsafe fn call(&self, __val: pair<Option<T>, Ptr<rt::c_void>>) -> bool {
        FindGenericClosure::<Ptr<pair<Option<T>, Ptr<rt::c_void>>>, pair<Option<T>, Ptr<rt::c_void>>>::call(self, __val)
    }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<Ptr<shared_ptr<BackingStore>>, shared_ptr<BackingStore>> as CallWithVal<shared_ptr<BackingStore>, Ptr<shared_ptr<BackingStore>>>: call(&self, __val: shared_ptr<BackingStore>) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithVal<Ptr<Global<T>>, Ptr<Global<T>>> for FindGenericClosure<Ptr<Global<T>>, Local<T>> {
    #[inline(always)]
    unsafe fn call(&self, __val: Ptr<Global<T>>) -> bool {
        FindGenericClosure::<Ptr<Global<T>>, Local<T>>::call(self, __val)
    }
}

#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<Ptr<InstructionOperand>, InstructionOperand> as CallWithVal<Ptr<InstructionOperand>, Ptr<InstructionOperand>>: call(&self, __val: Ptr<InstructionOperand>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<Ptr<String16>, String16> as CallWithVal<Ptr<String16>, Ptr<String16>>: call(&self, __val: Ptr<String16>) -> bool = Self::call);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(FindGenericClosure<Ptr<Option<unsafe fn(*mut v8_isolate::Isolate)>>, Option<unsafe fn(*mut v8_isolate::Isolate)>> as CallWithVal<Option<unsafe fn(*mut v8_isolate::Isolate)>, Ptr<Option<unsafe fn(*mut v8_isolate::Isolate)>>>: call(&self, __val: Option<unsafe fn(*mut v8_isolate::Isolate)>) -> bool = Self::call);

#[inline]
pub unsafe fn __find_str<_Tp: Copy>(
    __first: Ptr<Ptr<i8>>,
    __last: Ptr<Ptr<i8>>,
    __value: Ptr<_Tp>,
    __proj: __identity,
) -> Ptr<Ptr<i8>>
where
    FindGenericClosure<Ptr<Ptr<i8>>, _Tp>: CallWithVal<Ptr<i8>, Ptr<Ptr<i8>>>,
{
    __find_generic_4::<_, _, *const i8>(__first, __last, __value, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_4<_Tp: Copy, T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __value: Ptr<_Tp>,
    __proj: __identity,
) -> Ptr<T>
where
    FindGenericClosure<Ptr<T>, _Tp>: CallWithVal<Ptr<T>, Ptr<T>>,
{
    __find_generic_6(__first, __last, __value, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_2<_Tp: Copy, T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __value: Ptr<_Tp>,
    __proj: __identity,
) -> Ptr<T>
where
    FindGenericClosure<Ptr<T>, _Tp>: CallWithVal<T, Ptr<T>>,
{
    __find_generic(__first, __last, __value, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_map_ref<_Iter: Copy>(
    __first: _Iter,
    __last: _Iter,
    __value: Ptr<MapRef>,
    __proj: Ptr<__identity>,
) -> _Iter
where
    _Iter: FindIfType<FindGenericClosure<_Iter, MapRef>, Ptr<__identity>, FindGenericClosure<_Iter, MapRef>, ()>,
{
    __find_generic_2::<_, _, _, ()>(__first, __last, __value, __proj)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __find_base_page<T: Copy>(
    __first: Ptr<Ptr<BasePage>>,
    __last: Ptr<Ptr<BasePage>>,
    __value: Ptr<Ptr<T>>,
    __proj: __identity,
) -> Ptr<Ptr<BasePage>> {
    __find_generic_ptr(__first, __last, __value, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find<_Tp: Copy, T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __value: Ptr<_Tp>,
    __proj: __identity,
) -> Ptr<T>
where
    FindGenericClosure<Ptr<T>, _Tp>: CallWithVal<Ptr<T>, Ptr<T>>,
{
    __find_generic_5(__first, __last, __value, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_3<_Tp: Copy>(
    __first: Ptr<_Tp>,
    __last: Ptr<_Tp>,
    __value: Ptr<_Tp>,
    __proj: __identity,
) -> Ptr<_Tp>
where
    FindGenericClosure<Ptr<_Tp>, _Tp>: CallWithVal<_Tp, Ptr<_Tp>>,
{
    __find_generic_3(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_ptr<T: Copy, U: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __value: Ptr<Ptr<U>>,
    __proj: __identity,
) -> Ptr<Ptr<T>> {
    __find_generic_ptr_2(__first, __last, __value, __proj)
}

#[cfg(feature = "redline")]
impl<T: Copy> Find<T> for Ptr<string_view>
where
    FindGenericClosure<Self, T>: CallWithVal<string_view, Self>,
{
    #[inline(always)]
    unsafe fn __find(__first: Self, __last: Self, __value: Ptr<T>, __proj: __identity) -> Self {
        __find_2::<T, string_view>(__first, __last, __value, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<u8> as Find<i8>: __find(__first: Self, __last: Self, __value: Ptr<i8>, __proj: __identity) -> Self = __find_2::<i8, u8>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u16> as Find<i8>: __find(__first: Self, __last: Self, __value: Ptr<i8>, __proj: __identity) -> Self = __find_2::<i8, u16>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<OpIndex> as Find<OpIndex>: __find(__first: Self, __last: Self, __value: Self, __proj: __identity) -> Self = __find_2::<OpIndex, OpIndex>);

#[cfg(feature = "unittests")]
impl<T: Copy> Find<Ptr<T>> for Ptr<Ptr<BasePage>> {
    #[inline(always)]
    unsafe fn __find(__first: Self, __last: Self, __value: Ptr<Ptr<T>>, __proj: __identity) -> Self {
        __find_base_page::<T>(__first, __last, __value, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<StatsCollectorAllocationObserver>> as Find<Ptr<rt::c_void>>: __find(__first: Self, __last: Self, __value: Ptr<Ptr<rt::c_void>>, __proj: __identity) -> Self = crate::src::copies::lib::algorithm::__find);
#[cfg(feature = "v8")]
rt::forward!(Ptr<PairString16> as Find<PairString16>: __find(__first: Self, __last: Self, __value: Self, __proj: __identity) -> Self = __find::<PairString16, PairString16>);

#[cfg(feature = "v8")]
impl<T: Copy> Find<T> for Ptr<string>
where
    FindGenericClosure<Self, T>: CallWithVal<Self, Self>,
{
    #[inline(always)]
    unsafe fn __find(__first: Self, __last: Self, __value: Ptr<T>, __proj: __identity) -> Self {
        __find::<T, string>(__first, __last, __value, __proj)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Find<Local<T>> for Ptr<Global<T>> {
    #[inline(always)]
    unsafe fn __find(__first: Self, __last: Self, __value: Ptr<Local<T>>, __proj: __identity) -> Self {
        __find::<Local<T>, Global<T>>(__first, __last, __value, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<InstructionOperand> as Find<InstructionOperand>: __find(__first: Self, __last: Self, __value: Self, __proj: __identity) -> Self = __find::<InstructionOperand, InstructionOperand>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<String16> as Find<String16>: __find(__first: Self, __last: Self, __value: Self, __proj: __identity) -> Self = __find::<String16, String16>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<ShufflePackNode>> as Find<Ptr<PackNode>>: __find(__first: Self, __last: Self, __value: Ptr<Ptr<PackNode>>, __proj: __identity) -> Self = __find_ptr::<ShufflePackNode, PackNode>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<Phi>> as Find<Ptr<ValueNode>>: __find(__first: Self, __last: Self, __value: Ptr<Ptr<ValueNode>>, __proj: __identity) -> Self = __find_ptr::<Phi, ValueNode>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u16> as FindVectorized<u16>: __find_vectorized(__first: Self, __last: Self, __value: u16) -> Self = __find_vectorized_u16);
#[cfg(feature = "v8")]
rt::forward!(Ptr<usize> as FindVectorized<usize>: __find_vectorized(__first: Self, __last: Self, __value: usize) -> Self = __find_vectorized_usize_const);

pub trait FindVectorized<_Tp>: Sized {
    unsafe fn __find_vectorized(__first: Self, __last: Self, __value: _Tp) -> Self;
}

/// trivially equality comparable implementations
#[inline]
pub unsafe fn __find_identity_i8(__first: Ptr<i8>, __last: Ptr<i8>, __value: i8, p4: __identity) -> Ptr<i8> {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = __constexpr_memchr(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_identity_const<_Tp: Copy>(
    __first: Ptr<_Tp>,
    __last: Ptr<_Tp>,
    __value: _Tp,
    p4: __identity,
) -> Ptr<_Tp>
where
    Ptr<_Tp>: FindVectorized<_Tp>,
{
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    <Ptr<_Tp> as FindVectorized<_Tp>>::__find_vectorized(__first, __last, __value)
}

#[inline]
pub unsafe fn __find_identity_ptr_const<T: Copy, U: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __value: Ptr<Ptr<T>>,
    p4: __identity,
) -> Ptr<Ptr<T>> {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic_4::<_, _, U>(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn __find_identity<_Tp: Copy>(__first: Ptr<_Tp>, __last: Ptr<_Tp>, __value: _Tp, p4: __identity) -> Ptr<_Tp>
where
    Ptr<_Tp>: ConstexprWmemchr<_Tp>,
{
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = <Ptr<_Tp> as ConstexprWmemchr<_Tp>>::__constexpr_wmemchr(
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
pub unsafe fn __find_identity_const_2<_Tp: Copy>(
    __first: Ptr<_Tp>,
    __last: Ptr<_Tp>,
    __value: _Tp,
    p4: __identity,
) -> Ptr<_Tp> {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = __constexpr_memchr_const(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_identity_ptr<T: Copy, U: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __value: Ptr<Ptr<T>>,
    p4: __identity,
) -> Ptr<Ptr<T>> {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic_2::<_, _, _, U>(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn __find_identity_void<T: Copy>(
    __first: Ptr<Ptr<rt::c_void>>,
    __last: Ptr<Ptr<rt::c_void>>,
    __value: Ptr<Ptr<T>>,
    p4: __identity,
) -> Ptr<Ptr<rt::c_void>> {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic_ptr(__first, __last, __value, proj)
}

pub trait ConstexprWmemchr<_Tp>: Sized {
    unsafe fn __constexpr_wmemchr(__str: Self, __value: _Tp, __count: usize) -> Self;
}

impl FindType<i8, ()> for Ptr<i8> {
    #[inline(always)]
    unsafe fn __find(__first: Self, __last: Self, __value: i8, p4: __identity) -> Self {
        __find_identity_i8(__first, __last, __value, p4)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<ExternalPointerTag> as FindType<Ptr<ExternalPointerTag>, ()>: __find(__first: Self, __last: Self, __value: Self, p4: __identity) -> Self = __find_first_external_pointer_tag);

impl<T: Copy, U: Copy> FindType<Ptr<Ptr<T>>, U> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __find(__first: Self, __last: Self, __value: Self, p4: __identity) -> Self {
        __find_identity_ptr::<T, U>(__first, __last, __value, p4)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<usize> as FindType<usize, ()>: __find(__first: Self, __last: Self, __value: usize, p4: __identity) -> Self = __find_first_usize);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(Ptr<Option<unsafe fn(*mut v8_isolate::Isolate)>> as FindType<Ptr<Option<unsafe fn(*mut v8_isolate::Isolate)>>, ()>: __find(__first: Self, __last: Self, __value: Self, p4: __identity) -> Self = __find_first_fn);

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

pub trait Find<_Tp>: Sized {
    unsafe fn __find(__first: Self, __last: Self, __value: Ptr<_Tp>, __proj: __identity) -> Self;
}

pub trait FindType<T, U>: Sized {
    unsafe fn __find(__first: Self, __last: Self, __value: T, p4: __identity) -> Self;
}

/// public API
#[inline]
pub unsafe fn find<_Tp: Copy, T: Copy, U: Copy>(__first: Ptr<_Tp>, __last: Ptr<_Tp>, __value: T) -> Ptr<_Tp>
where
    Ptr<_Tp>: FindType<T, U>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<_Tp>>>(
        __first,
        <Ptr<_Tp> as FindType<T, U>>::__find(__unwrap_iter(__first), __unwrap_iter(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_str<_Tp: Copy>(__first: Ptr<Ptr<i8>>, __last: Ptr<Ptr<i8>>, __value: Ptr<_Tp>) -> Ptr<Ptr<i8>>
where
    FindGenericClosure<Ptr<Ptr<i8>>, _Tp>: CallWithVal<Ptr<i8>, Ptr<Ptr<i8>>>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, Ptr<Ptr<i8>>, __unwrap_iter_impl<Ptr<Ptr<i8>>>>(
        __first,
        __find_str(__unwrap_iter(__first), __unwrap_iter(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_2<_Tp: Copy, T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __value: Ptr<_Tp>) -> Ptr<T>
where
    Ptr<T>: Find<_Tp>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<T>>>(
        __first,
        <Ptr<T> as Find<_Tp>>::__find(__unwrap_iter(__first), __unwrap_iter(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_ptr<_Tp: Copy>(__first: Ptr<_Tp>, __last: Ptr<_Tp>, __value: _Tp) -> Ptr<_Tp>
where
    Ptr<_Tp>: ConstexprWmemchr<_Tp>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<_Tp>>>(
        __first,
        __find_identity(__unwrap_iter(__first), __unwrap_iter(__last), __value, proj),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_basic_block<T: Copy>(
    __first: Ptr<Ptr<BasicBlock>>,
    __last: Ptr<Ptr<BasicBlock>>,
    __value: Ptr<Ptr<BasicBlock>>,
) -> Ptr<Ptr<BasicBlock>> {
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<Ptr<BasicBlock>>>>(
        __first,
        __find_identity_ptr_const::<_, T>(__unwrap_iter(__first), __unwrap_iter(__last), __value, proj),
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
pub unsafe fn find_wrap_iter<_Tp: Copy, T: Copy, U: Copy>(
    __first: __wrap_iter<Ptr<_Tp>>,
    __last: __wrap_iter<Ptr<_Tp>>,
    __value: T,
) -> __wrap_iter<Ptr<_Tp>>
where
    Ptr<_Tp>: FindType<T, U>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, Ptr<_Tp>, __unwrap_iter_impl<__wrap_iter<Ptr<_Tp>>>>(
        __first,
        <Ptr<_Tp> as FindType<T, U>>::__find(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<_Tp>>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<_Tp>>>, _>(__last),
            __value,
            proj,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_ptr_wrap_iter_5<_Tp: Copy, T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __value: Ptr<_Tp>,
) -> __wrap_iter<Ptr<T>>
where
    FindGenericClosure<Ptr<T>, _Tp>: CallWithVal<Ptr<T>, Ptr<T>>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, Ptr<T>, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>>(
        __first,
        __find_4::<_, T>(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_ptr_ptr<T: Copy, U: Copy>(
    __first: __wrap_iter<Ptr<Ptr<T>>>,
    __last: __wrap_iter<Ptr<Ptr<T>>>,
    __value: Ptr<Ptr<T>>,
) -> __wrap_iter<Ptr<Ptr<T>>> {
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, Ptr<Ptr<T>>, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<T>>>>>(
        __first,
        __find_identity_ptr_const::<_, U>(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<T>>>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<T>>>>, _>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_ptr_wrap_iter_4<_Tp: Copy>(
    __first: __wrap_iter<Ptr<_Tp>>,
    __last: __wrap_iter<Ptr<_Tp>>,
    __value: _Tp,
) -> __wrap_iter<Ptr<_Tp>>
where
    Ptr<_Tp>: ConstexprWmemchr<_Tp>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, Ptr<_Tp>, __unwrap_iter_impl<__wrap_iter<Ptr<_Tp>>>>(
        __first,
        __find_identity(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<_Tp>>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<_Tp>>>, _>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_ptr_wrap_iter<_Tp: Copy, T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __value: Ptr<_Tp>,
) -> __wrap_iter<Ptr<T>>
where
    Ptr<T>: Find<_Tp>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, Ptr<T>, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>>(
        __first,
        <Ptr<T> as Find<_Tp>>::__find(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_ptr_wrap_iter_2<_Tp: Copy>(
    __first: __wrap_iter<Ptr<_Tp>>,
    __last: __wrap_iter<Ptr<_Tp>>,
    __value: _Tp,
) -> __wrap_iter<Ptr<_Tp>> {
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, Ptr<_Tp>, __unwrap_iter_impl<__wrap_iter<Ptr<_Tp>>>>(
        __first,
        __find_identity_const_2(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<_Tp>>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<_Tp>>>, _>(__last),
            __value,
            proj,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_ptr_wrap_iter_3<_Tp: Copy>(
    __first: __wrap_iter<Ptr<_Tp>>,
    __last: __wrap_iter<Ptr<_Tp>>,
    __value: Ptr<_Tp>,
) -> __wrap_iter<Ptr<_Tp>>
where
    FindGenericClosure<Ptr<_Tp>, _Tp>: CallWithVal<_Tp, Ptr<_Tp>>,
{
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, Ptr<_Tp>, __unwrap_iter_impl<__wrap_iter<Ptr<_Tp>>>>(
        __first,
        __find_3(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<_Tp>>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<_Tp>>>, _>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_void<T: Copy>(
    __first: __wrap_iter<Ptr<Ptr<rt::c_void>>>,
    __last: __wrap_iter<Ptr<Ptr<rt::c_void>>>,
    __value: Ptr<Ptr<T>>,
) -> __wrap_iter<Ptr<Ptr<rt::c_void>>> {
    let proj = rt::room!(__identity);
    __rewrap_iter::<_, Ptr<Ptr<rt::c_void>>, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<rt::c_void>>>>>(
        __first,
        __find_identity_void(
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<rt::c_void>>>>, _>(__first),
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<rt::c_void>>>>, _>(__last),
            __value,
            proj,
        ),
    )
}

rt::forward!(__wrap_iter<Ptr<i8>> as element_of_impl::Find<i8, ()>: find(__first: Self, __last: Self, __value: i8) -> Self = find_wrap_iter::<i8, i8, ()>);

impl<T: Copy, U: Copy> element_of_impl::Find<Ptr<T>, U> for __wrap_iter<Ptr<T>>
where
    Ptr<T>: FindType<Ptr<T>, U>,
{
    #[inline(always)]
    unsafe fn find(__first: Self, __last: Self, __value: Ptr<T>) -> Self {
        find_wrap_iter::<T, Ptr<T>, U>(__first, __last, __value)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<usize>> as element_of_impl::Find<usize, ()>: find(__first: Self, __last: Self, __value: usize) -> Self = find_wrap_iter::<usize, usize, ()>);

impl element_of_impl::Find<i32, ()> for __wrap_iter<Ptr<i32>> {
    #[inline(always)]
    unsafe fn find(__first: Self, __last: Self, __value: i32) -> Self {
        find_ptr_wrap_iter_4::<i32>(__first, __last, __value)
    }
}

impl element_of_impl::Find<u32, ()> for __wrap_iter<Ptr<u32>> {
    #[inline(always)]
    unsafe fn find(__first: Self, __last: Self, __value: u32) -> Self {
        find_ptr_wrap_iter_4::<u32>(__first, __last, __value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<DefaultExportKind>> as element_of_impl::Find<DefaultExportKind, ()>: find(__first: Self, __last: Self, __value: DefaultExportKind) -> Self = find_ptr_wrap_iter_2::<DefaultExportKind>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<DriverActionKind>> as element_of_impl::Find<DriverActionKind, ()>: find(__first: Self, __last: Self, __value: DriverActionKind) -> Self = find_ptr_wrap_iter_2::<DriverActionKind>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<EdgeKind>> as element_of_impl::Find<EdgeKind, ()>: find(__first: Self, __last: Self, __value: EdgeKind) -> Self = find_ptr_wrap_iter_2::<EdgeKind>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<OpKind>> as element_of_impl::Find<OpKind, ()>: find(__first: Self, __last: Self, __value: OpKind) -> Self = find_ptr_wrap_iter_2::<OpKind>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<SyntheticModuleKind>> as element_of_impl::Find<SyntheticModuleKind, ()>: find(__first: Self, __last: Self, __value: SyntheticModuleKind) -> Self = find_ptr_wrap_iter_2::<SyntheticModuleKind>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<ThenSettleKind>> as element_of_impl::Find<ThenSettleKind, ()>: find(__first: Self, __last: Self, __value: ThenSettleKind) -> Self = find_ptr_wrap_iter_2::<ThenSettleKind>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<WrapperKind>> as element_of_impl::Find<WrapperKind, ()>: find(__first: Self, __last: Self, __value: WrapperKind) -> Self = find_ptr_wrap_iter_2::<WrapperKind>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<Simd128BinopOpKind>> as element_of_impl::Find<Simd128BinopOpKind, ()>: find(__first: Self, __last: Self, __value: Simd128BinopOpKind) -> Self = find_ptr_wrap_iter_2::<Simd128BinopOpKind>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<Simd128UnaryOpKind>> as element_of_impl::Find<Simd128UnaryOpKind, ()>: find(__first: Self, __last: Self, __value: Simd128UnaryOpKind) -> Self = find_ptr_wrap_iter_2::<Simd128UnaryOpKind>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<Nullability>> as element_of_impl::Find<Nullability, ()>: find(__first: Self, __last: Self, __value: Nullability) -> Self = find_ptr_wrap_iter_2::<Nullability>);

#[inline]
pub unsafe fn __find_end_impl<T: Copy>(
    __first1: Ptr<T>,
    __sent1: Ptr<T>,
    __first2: Ptr<T>,
    __sent2: Ptr<T>,
    __pred: Option<unsafe fn(T, T) -> bool>,
    __proj1: Ptr<__identity>,
    __proj2: Ptr<__identity>,
    p8: random_access_iterator_tag,
    p9: random_access_iterator_tag,
) -> pair<Ptr<T>, Ptr<T>>
where
    pair<Ptr<T>, Ptr<T>>: New<Ptr<T>, Ptr<T>, Ptr<Ptr<T>>, Ptr<Ptr<T>>>,
{
    let last1: Ptr<T> = IterOpsClassicAlgPolicy::next(__first1, __sent1);
    let last2: Ptr<T> = IterOpsClassicAlgPolicy::next(__first2, __sent2);
    // Take advantage of knowing source and pattern lengths.  Stop short when source is smaller than pattern
    let len2: isize = rt::ptr_diff(last2, __first2);
    if len2 == 0 {
        return make_pair::<Ptr<Ptr<T>>, Ptr<Ptr<T>>, _, _, _, _>(last1, last1);
    }
    let len1: isize = rt::ptr_diff(last1, __first1);
    if len1 < len2 {
        return make_pair::<Ptr<Ptr<T>>, Ptr<Ptr<T>>, _, _, _, _>(last1, last1);
    }
    let s = __first1.offset(len2.wrapping_sub(1)); // End of pattern match can't go before here
    let mut l1 = last1;
    let mut l2 = last2;
    l2 = l2.sub(1);
    loop {
        loop {
            if s == l1 {
                return make_pair::<Ptr<Ptr<T>>, Ptr<Ptr<T>>, _, _, _, _>(last1, last1);
            }
            l1 = l1.sub(1);
            let p = __invoke_identity(*__proj1, l1);
            let p_2 = __invoke_identity(*__proj2, l2);
            if __invoke_2::<_, _, bool>(__pred, *p, *p_2) {
                break;
            }
        }
        let mut last_match = l1;
        let mut m1 = l1;
        let mut m2 = l2;
        loop {
            if m2 == __first2 {
                last_match = last_match.add(1);
                return make_pair::<Ptr<Ptr<T>>, Ptr<Ptr<T>>, _, _, _, _>(m1, last_match);
            }
            // no need to check range on __m1 because __s guarantees we have enough source
            m2 = m2.sub(1);
            m1 = m1.sub(1);
            let a = m1;
            let p = __invoke_identity(*__proj1, a);
            let p_2 = __invoke_identity(*__proj2, m2);
            if !__invoke_2::<_, _, bool>(__pred, *p, *p_2) {
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __find_end_impl_2<T: Copy>(
    __first1: Ptr<T>,
    __sent1: Ptr<T>,
    __first2: Ptr<T>,
    __sent2: Ptr<T>,
    __pred: Option<unsafe fn(T, T) -> bool>,
    __proj1: Ptr<__identity>,
    __proj2: Ptr<__identity>,
    p8: random_access_iterator_tag,
    p9: random_access_iterator_tag,
) -> pair<Ptr<T>, Ptr<T>>
where
    pair<Ptr<T>, Ptr<T>>: New<Ptr<T>, Ptr<T>, Ptr<Ptr<T>>, Ptr<Ptr<T>>>,
{
    let last1 = IterOpsClassicAlgPolicy::next(__first1, __sent1);
    let last2 = IterOpsClassicAlgPolicy::next(__first2, __sent2);
    // Take advantage of knowing source and pattern lengths.  Stop short when source is smaller than pattern
    let len2: isize = rt::ptr_diff(last2, __first2);
    if len2 == 0 {
        return make_pair::<Ptr<Ptr<T>>, Ptr<Ptr<T>>, _, _, _, _>(last1, last1);
    }
    let len1: isize = rt::ptr_diff(last1, __first1);
    if len1 < len2 {
        return make_pair::<Ptr<Ptr<T>>, Ptr<Ptr<T>>, _, _, _, _>(last1, last1);
    }
    let s = __first1.offset(len2.wrapping_sub(1)); // End of pattern match can't go before here
    let mut l1 = last1;
    let mut l2 = last2;
    l2 = l2.sub(1);
    loop {
        loop {
            if s == l1 {
                return make_pair::<Ptr<Ptr<T>>, Ptr<Ptr<T>>, _, _, _, _>(last1, last1);
            }
            l1 = l1.sub(1);
            let p = __invoke_identity(*__proj1, l1);
            let p_2 = __invoke_identity(*__proj2, l2);
            if __invoke_2::<_, _, bool>(__pred, *p, *p_2) {
                break;
            }
        }
        let mut last_match = l1;
        let mut m1 = l1;
        let mut m2 = l2;
        loop {
            if m2 == __first2 {
                last_match = last_match.add(1);
                return make_pair::<Ptr<Ptr<T>>, Ptr<Ptr<T>>, _, _, _, _>(m1, last_match);
            }
            // no need to check range on __m1 because __s guarantees we have enough source
            m2 = m2.sub(1);
            m1 = m1.sub(1);
            let a = m1;
            let p = __invoke_identity(*__proj1, a);
            let p_2 = __invoke_identity(*__proj2, m2);
            if !__invoke_2::<_, _, bool>(__pred, *p, *p_2) {
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __find_end_classic<T: Copy>(
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: Ptr<T>,
    __last2: Ptr<T>,
    __pred: Option<unsafe fn(T, T) -> bool>,
) -> Ptr<T>
where
    pair<Ptr<T>, Ptr<T>>: New<Ptr<T>, Ptr<T>, Ptr<Ptr<T>>, Ptr<Ptr<T>>>,
{
    let mut proj: __identity = rt::zeroed!(__identity);
    __find_end_impl(
        __first1,
        __last1,
        __first2,
        __last2,
        __pred,
        proj.p(),
        proj.p(),
        rt::zeroed!(random_access_iterator_tag),
        rt::zeroed!(random_access_iterator_tag),
    )
    .first
}

#[inline]
pub unsafe fn __find_end_classic_2<T: Copy>(
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: Ptr<T>,
    __last2: Ptr<T>,
    __pred: Option<unsafe fn(T, T) -> bool>,
) -> Ptr<T>
where
    pair<Ptr<T>, Ptr<T>>: New<Ptr<T>, Ptr<T>, Ptr<Ptr<T>>, Ptr<Ptr<T>>>,
{
    let mut proj: __identity = rt::zeroed!(__identity);
    __find_end_impl_2(
        __first1,
        __last1,
        __first2,
        __last2,
        __pred,
        proj.p(),
        proj.p(),
        rt::zeroed!(random_access_iterator_tag),
        rt::zeroed!(random_access_iterator_tag),
    )
    .first
}

#[inline]
pub unsafe fn __find_first_of_ce<T: Copy>(
    mut __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: Ptr<T>,
    __last2: Ptr<T>,
    __pred: Option<unsafe fn(T, T) -> bool>,
) -> Ptr<T> {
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

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if<T: Copy, U: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: U,
) -> Ptr<T>
where
    T: Invoke<T, Ptr<T>>,
    U: InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<U>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>,
{
    __assume_valid_range_ref(__first.p(), __last.p());
    while __first != __last {
        if <T as Invoke<T, Ptr<T>>>::__invoke(__pred, *<U as InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<U>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>>::__invoke(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ptr_3<T: Copy, U: Copy>(
    mut __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
    __proj: __identity,
) -> Ptr<Ptr<T>> {
    __assume_valid_range_ptr_2::<_, U>(__first.p(), __last.p());
    while __first != __last {
        if __invoke(__pred, *__invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_identity_ref_2<T: Copy, U: Copy, V: Copy>(
    mut __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __pred: Ptr<FindGenericClosure<Ptr<Ptr<T>>, U>>,
    __proj: __identity,
) -> Ptr<Ptr<T>>
where
    FindGenericClosure<Ptr<Ptr<T>>, U>: CallWithVal<Ptr<T>, Ptr<Ptr<T>>>,
{
    __assume_valid_range_ptr_2::<_, V>(__first.p(), __last.p());
    while __first != __last {
        if __invoke_find_generic_closure::<Ptr<Ptr<T>>, _, _, _>(__pred, *__invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_identity_ref<T: Copy, U: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __pred: Ptr<FindGenericClosure<Ptr<T>, U>>,
    __proj: __identity,
) -> Ptr<T>
where
    FindGenericClosure<Ptr<T>, U>: CallWithVal<T, Ptr<T>>,
{
    __assume_valid_range_ref(__first.p(), __last.p());
    while __first != __last {
        if __invoke_find_generic_closure::<Ptr<T>, _, _, _>(__pred, *__invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_identity_ref_4<T: Copy, U: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __pred: Ptr<FindGenericClosure<Ptr<T>, U>>,
    __proj: __identity,
) -> Ptr<T>
where
    FindGenericClosure<Ptr<T>, U>: CallWithVal<Ptr<T>, Ptr<T>>,
{
    __assume_valid_range_ref(__first.p(), __last.p());
    while __first != __last {
        if __invoke_find_generic_closure::<Ptr<T>, _, _, _>(__pred, __invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_3<T: Copy, U: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: Ptr<U>,
) -> Ptr<T>
where
    T: Invoke<T, Ptr<T>>,
    U: InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<U>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>,
{
    __assume_valid_range_ref(__first.p(), __last.p());
    while __first != __last {
        if <T as Invoke<T, Ptr<T>>>::__invoke(__pred, *<U as InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<U>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>>::__invoke(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_identity_ref_ptr<T: Copy, U: Copy>(
    mut __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __pred: Ptr<FindGenericClosure<Ptr<Ptr<T>>, Ptr<T>>>,
    __proj: __identity,
) -> Ptr<Ptr<T>> {
    __assume_valid_range_ptr_ref::<_, U>(__first.p(), __last.p());
    while __first != __last {
        if __invoke_find_generic_closure(__pred, *__invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_identity_ref_ptr_2<T: Copy, U: Copy>(
    mut __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __pred: Ptr<FindGenericClosure<Ptr<Ptr<T>>, Ptr<U>>>,
    __proj: __identity,
) -> Ptr<Ptr<T>> {
    __assume_valid_range_ptr_ref::<_, *mut T>(__first.p(), __last.p());
    while __first != __last {
        if __invoke_find_generic_closure_ref(__pred, *__invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_2<T: Copy, U: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __pred: Ptr<U>,
    __proj: __identity,
) -> Ptr<T>
where
    Ptr<U>: InvokeFindGenericClosure<Ptr<T>, Ptr<T>>,
{
    __assume_valid_range_ptr(__first.p(), __last.p());
    while __first != __last {
        if <Ptr<U> as InvokeFindGenericClosure<Ptr<T>, Ptr<T>>>::__invoke(__pred, __invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_ptr_2<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: __identity,
) -> Ptr<T>
where
    T: Invoke<T, Ptr<T>>,
{
    __assume_valid_range_ptr(__first.p(), __last.p());
    while __first != __last {
        if <T as Invoke<T, Ptr<T>>>::__invoke(__pred, *__invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_deque_iterator<T: Copy, const N: isize>(
    __first: __deque_iterator<T>,
    __last: __deque_iterator<T>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
    __proj: __identity,
) -> __deque_iterator<T> {
    while !deque::eq(__first, __last) {
        if __invoke(__pred, __invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc::<N>();
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_turbofan_compilation_job(
    __first: __deque_iterator<Ptr<TurbofanCompilationJob>>,
    __last: __deque_iterator<Ptr<TurbofanCompilationJob>>,
    __pred: impl Fn(Ptr<TurbofanCompilationJob>) -> bool + Copy,
    __proj: __identity,
) -> __deque_iterator<Ptr<TurbofanCompilationJob>> {
    while !deque::eq(__first, __last) {
        if __invoke(__pred, *__invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc::<64>();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_identity_ref_usize<T: Copy>(
    __first: __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeU32Usize>>>,
    __last: __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeU32Usize>>>,
    __pred: Ptr<T>,
    __proj: Ptr<__identity>,
) -> __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeU32Usize>>>
where
    Ptr<T>: InvokePopContextClosure,
{
    while !eq_hash_const_iterator(__first, __last) {
        if <Ptr<T> as InvokePopContextClosure>::__invoke(__pred, *__invoke_identity(*__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_elements_kind(
    __first: __tree_const_iterator<ElementsKind, Ptr<__tree_node_2<ElementsKind>>>,
    __last: __tree_const_iterator<ElementsKind, Ptr<__tree_node_2<ElementsKind>>>,
    __pred: impl Fn(ElementsKind) -> bool + Copy,
    __proj: __identity,
) -> __tree_const_iterator<ElementsKind, Ptr<__tree_node_2<ElementsKind>>> {
    while ne_tree_const_iterator(__first, __last) {
        if __invoke_elements_kind(__pred, *__invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_wrap_iter_3<T: Copy, U: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    mut __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(U) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<Ptr<T>>
where
    T: Invoke<U, Ptr<T>>,
{
    __assume_valid_range(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if <T as Invoke<U, Ptr<T>>>::__invoke(__pred, *__invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_wrap_iter<T: Copy, U: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    mut __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
    __proj: U,
) -> __wrap_iter<Ptr<T>>
where
    U: InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<U>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>,
{
    __assume_valid_range_wrap_iter(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if __invoke(__pred, <U as InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<U>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>>::__invoke(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_2<T: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    mut __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(T) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<Ptr<T>>
where
    T: Invoke<T, Ptr<T>>,
{
    __assume_valid_range_wrap_iter(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if <T as Invoke<T, Ptr<T>>>::__invoke(__pred, *__invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ptr<T: Copy, U: Copy, V: Copy>(
    mut __first: __wrap_iter<Ptr<Ptr<T>>>,
    mut __last: __wrap_iter<Ptr<Ptr<T>>>,
    __pred: Ptr<U>,
    __proj: __identity,
) -> __wrap_iter<Ptr<Ptr<T>>>
where
    Ptr<U>: InvokeOptimizeCfgClosure<T, Ptr<Ptr<T>>>,
{
    __assume_valid_range_ptr_wrap_iter::<_, V>(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if <Ptr<U> as InvokeOptimizeCfgClosure<T, Ptr<Ptr<T>>>>::__invoke(
            __pred,
            *__invoke_identity::<Ptr<T>>(__proj, __first.deref()),
        ) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_wrap_iter_4<T: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    mut __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<T>> {
    __assume_valid_range(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if __invoke(__pred, __invoke_identity(*__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_ptr_identity<T: Copy>(
    mut __first: __wrap_iter<Ptr<Ptr<T>>>,
    mut __last: __wrap_iter<Ptr<Ptr<T>>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<Ptr<T>>> {
    __assume_valid_range_ptr_wrap_iter::<_, *mut T>(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if __invoke(__pred, *__invoke_identity(*__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_identity<T: Copy, U: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    mut __last: __wrap_iter<Ptr<T>>,
    __pred: Ptr<U>,
    __proj: __identity,
) -> __wrap_iter<Ptr<T>>
where
    Ptr<U>: InvokeCompactMicrotaskQueuesClosure<T, Ptr<T>>,
{
    __assume_valid_range(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if <Ptr<U> as InvokeCompactMicrotaskQueuesClosure<T, Ptr<T>>>::__invoke(
            __pred,
            __invoke_identity(__proj, __first.deref()),
        ) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_wrap_iter_2<T: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    mut __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<Ptr<T>> {
    __assume_valid_range(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if __invoke(__pred, __invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter_ptr<T: Copy>(
    mut __first: __wrap_iter<Ptr<Ptr<T>>>,
    mut __last: __wrap_iter<Ptr<Ptr<T>>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<Ptr<Ptr<T>>> {
    __assume_valid_range_ptr_wrap_iter::<_, *mut T>(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if __invoke(__pred, *__invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wrap_iter<T: Copy, U: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    mut __last: __wrap_iter<Ptr<T>>,
    __pred: Ptr<U>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<T>>
where
    Ptr<U>: InvokeReleaseUpToClosure<T, Ptr<T>>,
{
    __assume_valid_range(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if <Ptr<U> as InvokeReleaseUpToClosure<T, Ptr<T>>>::__invoke(
            __pred,
            __invoke_identity::<T>(*__proj, __first.deref()),
        ) {
            break;
        }
        __first.inc();
    }
    __first
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_identity_ref_3<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __pred: Ptr<FindGenericClosure<Ptr<T>, T>>,
    __proj: __identity,
) -> Ptr<T>
where
    FindGenericClosure<Ptr<T>, T>: CallWithVal<T, Ptr<T>>,
{
    __assume_valid_range_ptr(__first.p(), __last.p());
    while __first != __last {
        if __invoke_find_generic_closure::<Ptr<T>, _, _, T>(__pred, *__invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_reverse_iterator<T: Copy, U: Copy>(
    __first: reverse_iterator<__wrap_iter<Ptr<T>>>,
    __last: reverse_iterator<__wrap_iter<Ptr<T>>>,
    __pred: impl Fn(U) -> bool + Copy,
    __proj: __identity,
) -> reverse_iterator<__wrap_iter<Ptr<T>>>
where
    T: Invoke<U, Ptr<T>>,
{
    while ne_ptr___wrap_iter(__first, __last) {
        if <T as Invoke<U, Ptr<T>>>::__invoke(__pred, *__invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_const_iterator(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: impl Fn(MapRef) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> ZoneCompactSetConstIterator {
    while __first.ne(__last) {
        let mut t = __first.deref();
        if __invoke_closure_2(__pred, *__invoke_identity(*__proj, t.p())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_identity_ref_const_iterator<T: Copy>(
    __first: ZoneCompactSetConstIterator,
    __last: ZoneCompactSetConstIterator,
    __pred: Ptr<T>,
    __proj: Ptr<__identity>,
) -> ZoneCompactSetConstIterator
where
    Ptr<T>: InvokeFindGenericClosure<MapRef, MapRef>,
{
    while __first.ne(__last) {
        let mut t = __first.deref();
        if <Ptr<T> as InvokeFindGenericClosure<MapRef, MapRef>>::__invoke(__pred, *__invoke_identity(*__proj, t.p())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ptr_ptr<T: Copy, U: Copy>(
    mut __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
    __proj: U,
) -> Ptr<Ptr<T>>
where
    U: InvokeHashEqHash<Ptr<Ptr<T>>, Ptr<Ptr<T>>, Ptr<U>, Ptr<Ptr<T>>, (), (), (), (), (), (), (), (), (), (), (), ()>,
{
    __assume_valid_range_ptr_ref::<_, *mut T>(__first.p(), __last.p());
    while __first != __last {
        if __invoke(
            __pred,
            *<U as InvokeHashEqHash<
                Ptr<Ptr<T>>,
                Ptr<Ptr<T>>,
                Ptr<U>,
                Ptr<Ptr<T>>,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >>::__invoke(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_if_ptr_4<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
    __proj: __identity,
) -> Ptr<T> {
    __assume_valid_range_ptr(__first.p(), __last.p());
    while __first != __last {
        if __invoke(__pred, __invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_identity_ref_ptr_3<T: Copy, U: Copy>(
    mut __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __pred: Ptr<FindGenericClosure<Ptr<Ptr<T>>, Ptr<U>>>,
    __proj: __identity,
) -> Ptr<Ptr<T>> {
    __assume_valid_range_ptr_2::<_, *mut T>(__first.p(), __last.p());
    while __first != __last {
        if __invoke_find_generic_closure_2(__pred, *__invoke_identity(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

pub trait InvokeFindGenericClosure<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T) -> bool;
}

pub trait InvokeCompactMicrotaskQueuesClosure<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1) -> bool;
}

pub trait InvokePopContextClosure: Sized {
    unsafe fn __invoke(__args: Self, __args_2: pair<usize, u32>) -> bool;
}

pub trait InvokeReleaseUpToClosure<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1) -> bool;
}

pub trait InvokeHashEqHash<T, U, _Args0, _Args1, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T) -> U;
}

pub trait InvokeOptimizeCfgClosure<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) -> bool;
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> FindIf<T, Ptr<U>, V, 0> for Ptr<T>
where
    T: Invoke<T, Self>,
    U: InvokeHashEqHash<Self, Self, Ptr<U>, Self, (), (), (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy, __proj: Ptr<U>) -> Self {
        __find_if_3::<T, U>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<MapRef> as FindIfType<FindGenericClosure<Ptr<MapRef>, MapRef>, Ptr<__identity>, FindGenericClosure<Ptr<MapRef>, MapRef>, ()>: __find_if(__first: Self, __last: Self, __pred: Ptr<FindGenericClosure<Ptr<MapRef>, MapRef>>, __proj: Ptr<__identity>) -> Self = __find_if_map_ref_find_generic_closure);

impl<T: Copy, U: Copy>
    FindIfType<FindGenericClosure<Ptr<Ptr<T>>, Ptr<T>>, __identity, FindGenericClosure<Ptr<Ptr<T>>, Ptr<T>>, U>
    for Ptr<Ptr<T>>
{
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: Ptr<FindGenericClosure<Ptr<Ptr<T>>, Ptr<T>>>,
        __proj: __identity,
    ) -> Self {
        __find_if_identity_ref_ptr::<T, U>(__first, __last, __pred, __proj)
    }
}

impl<T: Copy, U: Copy, const N: isize> FindIf<Ptr<T>, __identity, U, N> for __deque_iterator<T> {
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: impl Fn(Ptr<T>) -> bool + Copy,
        __proj: __identity,
    ) -> Self {
        __find_if_deque_iterator::<T, N>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__deque_iterator<Ptr<TurbofanCompilationJob>> as FindIf<Ptr<TurbofanCompilationJob>, Ptr<__identity>, __identity, 0>: __find_if(__first: Self, __last: Self, __pred: impl Fn(Ptr<TurbofanCompilationJob>) -> bool + Copy, __proj: Ptr<__identity>) -> Self = crate::src::copies::lib::algorithm::__find_if_turbofan_compilation_job);
#[cfg(feature = "v8")]
rt::forward!(__hash_const_iterator<Ptr<__hash_node<Ptr<Isolate>, Ptr<Isolate>>>> as FindIfIsolate<Ptr<Isolate>>: __find_if(__first: Self, __last: Self, __pred: impl Fn(Ptr<Isolate>) -> bool + Copy, __proj: __identity) -> Self = __find_if_isolate);

impl<T: Copy> FindIfUsize<T, Ptr<__identity>, Ptr<T>, Ptr<__identity>, ()>
    for __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeU32Usize>>>
where
    Ptr<T>: InvokePopContextClosure,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: Ptr<T>, __proj: Ptr<__identity>) -> Self {
        __find_if_identity_ref_usize::<T>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MapConstIteratorI32MachineRepresentation as FindIfIsolate<pair<MachineRepresentation, i32>>: __find_if(__first: Self, __last: Self, __pred: impl Fn(pair<MachineRepresentation, i32>) -> bool + Copy, __proj: __identity) -> Self = __find_if_machine_representation);

impl<U: Copy, T: Copy, T_2: Copy> FindIf<U, __identity, T, 0> for __wrap_iter<Ptr<T_2>>
where
    T_2: Invoke<U, Ptr<T_2>>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: impl Fn(U) -> bool + Copy, __proj: __identity) -> Self {
        __find_if_wrap_iter_wrap_iter_3::<T_2, U>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__wrap_iter<Ptr<i8>> as FindIfUsize<ExpressionKeyClosure, __identity, Ptr<ExpressionKeyClosure>, Ptr<__identity>, ()>: __find_if(__first: Self, __last: Self, __pred: Ptr<ExpressionKeyClosure>, __proj: __identity) -> Self = __find_if_expression_key_closure);

impl<U: Copy, T: Copy, T_2: Copy, V: Copy> FindIfUsize<U, __identity, Ptr<U>, T, V> for __wrap_iter<Ptr<Ptr<T_2>>>
where
    Ptr<U>: InvokeOptimizeCfgClosure<T_2, Ptr<Ptr<T_2>>>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: Ptr<U>, __proj: __identity) -> Self {
        __find_if_ptr::<T_2, U, V>(__first, __last, __pred, __proj)
    }
}

impl<T: Copy, U: Copy> FindIf<Ptr<T>, Ptr<__identity>, U, 0> for __wrap_iter<Ptr<T>> {
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: impl Fn(Ptr<T>) -> bool + Copy,
        __proj: Ptr<__identity>,
    ) -> Self {
        __find_if_wrap_iter_wrap_iter_4::<T>(__first, __last, __pred, __proj)
    }
}

impl<U: Copy, T: Copy, T_2: Copy> FindIfUsize<U, Ptr<__identity>, Ptr<U>, T, ()> for __wrap_iter<Ptr<T_2>>
where
    Ptr<U>: InvokeReleaseUpToClosure<T_2, Ptr<T_2>>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: Ptr<U>, __proj: Ptr<__identity>) -> Self {
        __find_if_wrap_iter::<T_2, U>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<UniquePtrPersistentNode>> as FindIfUsize<IterateClosure, __identity, Ptr<IterateClosure>, __identity, ()>: __find_if(__first: Self, __last: Self, __pred: Ptr<IterateClosure>, __proj: __identity) -> Self = __find_if_persistent_node);

impl<U: Copy, T: Copy> FindIf<U, __identity, __identity, 0> for reverse_iterator<__wrap_iter<Ptr<T>>>
where
    T: Invoke<U, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: impl Fn(U) -> bool + Copy, __proj: __identity) -> Self {
        __find_if_reverse_iterator::<T, U>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<__wrap_iter<Ptr<PreFinalizer>>> as FindIf<PreFinalizer, Ptr<__identity>, __identity, 0>: __find_if(__first: Self, __last: Self, __pred: impl Fn(PreFinalizer) -> bool + Copy, __proj: Ptr<__identity>) -> Self = __find_if_pre_finalizer);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> FindIfType<T, Ptr<__identity>, U, ()> for ZoneCompactSetConstIterator
where
    Ptr<T>: InvokeFindGenericClosure<MapRef, MapRef>,
{
    #[inline(always)]
    unsafe fn __find_if(__first: Self, __last: Self, __pred: Ptr<T>, __proj: Ptr<__identity>) -> Self {
        __find_if_identity_ref_const_iterator::<T>(__first, __last, __pred, __proj)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> FindIf<Ptr<T>, __identity, U, 0> for Ptr<T> {
    #[inline(always)]
    unsafe fn __find_if(
        __first: Self,
        __last: Self,
        __pred: impl Fn(Ptr<T>) -> bool + Copy,
        __proj: __identity,
    ) -> Self {
        __find_if_ptr_4::<T>(__first, __last, __pred, __proj)
    }
}

#[inline]
pub unsafe fn find_if_3<_InputIterator: Copy, T: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    __pred: impl Fn(T) -> bool + Copy,
) -> _InputIterator
where
    _InputIterator: FindIf<T, Ptr<__identity>, __identity, 0>,
{
    <_InputIterator as FindIf<T, Ptr<__identity>, __identity, 0>>::__find_if(
        __first,
        __last,
        __pred,
        Ptr::to(&mut rt::zeroed!(__identity)),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_if_u16(__first: Ptr<u16>, __last: Ptr<u16>, __pred: impl Fn(u16) -> bool + Copy) -> Ptr<u16> {
    __find_if::<_, __identity>(__first, __last, __pred, rt::zeroed!(__identity))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_if_ptr<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __pred: impl Fn(T) -> bool + Copy) -> Ptr<T>
where
    T: Invoke<T, Ptr<T>>,
{
    __find_if_ptr_2(__first, __last, __pred, rt::zeroed!(__identity))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_if_turbofan_compilation_job(
    __first: __deque_iterator<Ptr<TurbofanCompilationJob>>,
    __last: __deque_iterator<Ptr<TurbofanCompilationJob>>,
    __pred: impl Fn(Ptr<TurbofanCompilationJob>) -> bool + Copy,
) -> __deque_iterator<Ptr<TurbofanCompilationJob>> {
    __find_if_turbofan_compilation_job(__first, __last, __pred, rt::zeroed!(__identity))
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
pub unsafe fn find_if_wrap_iter_wrap_iter_closure<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
) -> __wrap_iter<Ptr<T>> {
    __find_if_wrap_iter_wrap_iter::<_, __identity>(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_wrap_iter_ptr<T: Copy>(
    __first: __wrap_iter<Ptr<Ptr<T>>>,
    __last: __wrap_iter<Ptr<Ptr<T>>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
) -> __wrap_iter<Ptr<Ptr<T>>> {
    __find_if_wrap_iter_ptr_identity(__first, __last, __pred, Ptr::to(&mut rt::zeroed!(__identity)))
}

#[inline]
pub unsafe fn find_if_2<T: Copy, U: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: Ptr<U>,
) -> __wrap_iter<Ptr<T>>
where
    Ptr<U>: InvokeCompactMicrotaskQueuesClosure<T, Ptr<T>>,
{
    __find_if_identity(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_wrap_iter_wrap_iter<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
) -> __wrap_iter<Ptr<T>> {
    __find_if_wrap_iter_wrap_iter_2(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_wrap_iter_ptr_closure<T: Copy>(
    __first: __wrap_iter<Ptr<Ptr<T>>>,
    __last: __wrap_iter<Ptr<Ptr<T>>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
) -> __wrap_iter<Ptr<Ptr<T>>> {
    __find_if_wrap_iter_ptr(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_ref<T: Copy, U: Copy, V: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: Ptr<U>,
) -> __wrap_iter<Ptr<T>>
where
    __wrap_iter<Ptr<T>>: FindIfUsize<U, __identity, Ptr<U>, __identity, V>,
{
    <__wrap_iter<Ptr<T>> as FindIfUsize<U, __identity, Ptr<U>, __identity, V>>::__find_if(
        __first,
        __last,
        __pred,
        rt::zeroed!(__identity),
    )
}

#[inline]
pub unsafe fn find_if_ptr_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
) -> Ptr<Ptr<T>> {
    __find_if_ptr_ptr::<_, __identity>(__first, __last, __pred, rt::zeroed!(__identity))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_if_use_position(
    __first: Ptr<Ptr<UsePosition>>,
    __last: Ptr<Ptr<UsePosition>>,
    __pred: impl Fn(Ptr<UsePosition>) -> bool + Copy,
) -> Ptr<Ptr<UsePosition>> {
    __find_if_ptr_3::<_, *mut UsePosition>(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __for_each_wrap_iter<T: Copy, U: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __func: Ptr<U>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<T>>
where
    Ptr<U>: InvokeLocalClosure<T, Ptr<T>>,
{
    while !eq_wrap_iter(__first, __last) {
        <Ptr<U> as InvokeLocalClosure<T, Ptr<T>>>::__invoke(__func, *__invoke_identity(*__proj, __first.deref()));
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __for_each<T: Copy, U: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __func: Ptr<U>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<T>>
where
    Ptr<U>: InvokeAddNegatedPowersClosure<T, Ptr<T>>,
{
    while !eq_wrap_iter(__first, __last) {
        <Ptr<U> as InvokeAddNegatedPowersClosure<T, Ptr<T>>>::__invoke(
            __func,
            __invoke_identity(*__proj, __first.deref()),
        );
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __for_each_ptr<T: Copy>(
    __first: __wrap_iter<Ptr<Ptr<T>>>,
    __last: __wrap_iter<Ptr<Ptr<T>>>,
    __func: Ptr<Option<unsafe fn(*mut T)>>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<Ptr<T>>> {
    while !eq_wrap_iter(__first, __last) {
        __invoke_fn_ref(*__func, *__invoke_identity(*__proj, __first.deref()));
        __first.inc();
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __for_each_instruction<T: Copy>(
    mut __first: Ptr<Ptr<instruction::Instruction>>,
    __last: Ptr<Ptr<instruction::Instruction>>,
    __func: Ptr<T>,
    __proj: Ptr<__identity>,
) -> Ptr<Ptr<instruction::Instruction>>
where
    Ptr<T>: InvokeScheduleClosure,
{
    while __first != __last {
        <Ptr<T> as InvokeScheduleClosure>::__invoke(__func, *__invoke_identity(*__proj, __first));
        __first = __first.add(1);
    }
    __first
}

#[cfg(feature = "v8")]
pub trait InvokeScheduleClosure: Sized {
    unsafe fn __invoke(__args: Self, __args_2: Ptr<instruction::Instruction>);
}

pub trait InvokeLocalClosure<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T);
}

pub trait InvokeAddNegatedPowersClosure<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1);
}

impl<U: Copy, T: Copy> ForEach<U, Ptr<U>> for __wrap_iter<Ptr<T>>
where
    Ptr<U>: InvokeAddNegatedPowersClosure<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __for_each(__first: Self, __last: Self, __func: Ptr<U>, __proj: Ptr<__identity>) -> Self {
        __for_each::<T, U>(__first, __last, __func, __proj)
    }
}

#[cfg(feature = "testing")]
rt::forward!(reverse_iterator<__wrap_iter<Ptr<Ptr<Environment>>>> as ForEach<Option<unsafe fn(*mut Environment)>, Ptr<Option<unsafe fn(*mut Environment)>>>: __for_each(__first: Self, __last: Self, __func: Ptr<Option<unsafe fn(*mut Environment)>>, __proj: Ptr<__identity>) -> Self = crate::test_::common::copies::lib::algorithm::__for_each);
#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<Ptr<Ptr<instruction::Instruction>>> as ForEach<InstructionSchedulerScheduleClosure, Ptr<InstructionSchedulerScheduleClosure>>: __for_each(__first: Self, __last: Self, __func: Ptr<InstructionSchedulerScheduleClosure>, __proj: Ptr<__identity>) -> Self = crate::src::copies::lib::algorithm::__for_each);

#[cfg(feature = "v8")]
impl<T: Copy> ForEach<T, Ptr<T>> for Ptr<Ptr<instruction::Instruction>>
where
    Ptr<T>: InvokeScheduleClosure,
{
    #[inline(always)]
    unsafe fn __for_each(__first: Self, __last: Self, __func: Ptr<T>, __proj: Ptr<__identity>) -> Self {
        __for_each_instruction::<T>(__first, __last, __func, __proj)
    }
}

pub trait ForEach<T, _Func>: Sized {
    unsafe fn __for_each(__first: Self, __last: Self, __func: _Func, __proj: Ptr<__identity>) -> Self;
}

#[inline]
pub unsafe fn for_each_wrap_iter<_Func: Copy, T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    mut __f: _Func,
) -> _Func
where
    Ptr<_Func>: InvokeLocalClosure<T, Ptr<T>>,
{
    let mut proj = rt::room!(__identity);
    __for_each_wrap_iter(__first, __last, __f.p(), proj.p());
    __f
}

#[inline]
pub unsafe fn for_each<_InputIterator: Copy, _Func: Copy>(
    __first: _InputIterator,
    __last: _InputIterator,
    mut __f: _Func,
) -> _Func
where
    _InputIterator: ForEach<_Func, Ptr<_Func>>,
{
    let mut proj = rt::room!(__identity);
    <_InputIterator as ForEach<_Func, Ptr<_Func>>>::__for_each(__first, __last, __f.p(), proj.p());
    __f
}

#[inline]
pub unsafe fn for_each_ptr<T: Copy>(
    __first: __wrap_iter<Ptr<Ptr<T>>>,
    __last: __wrap_iter<Ptr<Ptr<T>>>,
    mut __f: Option<unsafe fn(*mut T)>,
) -> Option<unsafe fn(*mut T)> {
    let mut proj = rt::room!(__identity);
    __for_each_ptr(__first, __last, __f.p(), proj.p());
    __f
}

// __for_each_segment is a utility function for optimizing iterating over segmented iterators linearly.
// __first and __last are expected to be a segmented range. __func is expected to take a range of local iterators.
// Anything that is returned from __func is ignored.

#[inline]
pub unsafe fn __for_each_segment<T: Copy, const N: usize>(
    __first: __deque_iterator<T>,
    __last: __deque_iterator<T>,
    __func: impl Fn(Ptr<T>, Ptr<T>) + Copy,
) {
    let mut sfirst = __segmented_iterator_traits::__segment(__first);
    let slast = __segmented_iterator_traits::__segment(__last);
    // We are in a single segment, so we might not be at the beginning or end
    if sfirst == slast {
        __func(__segmented_iterator_traits::__local(__first), __segmented_iterator_traits::__local(__last));
        return;
    }
    // We have more than one segment. Iterate over the first segment, since we might not start at the beginning
    __func(__segmented_iterator_traits::__local(__first), __segmented_iterator_traits::__end::<N>(sfirst));
    sfirst = sfirst.add(1);
    // iterate over the segments which are guaranteed to be completely in the range
    while sfirst != slast {
        __func(__segmented_iterator_traits::__begin(sfirst), __segmented_iterator_traits::__end::<N>(sfirst));
        sfirst = sfirst.add(1);
    }
    // iterate over the last segment
    __func(__segmented_iterator_traits::__begin(sfirst), __segmented_iterator_traits::__local(__last));
}

#[inline]
pub unsafe fn __for_each_segment_backward<T: Copy, const N: usize>(
    __first: __deque_iterator<T>,
    __last: __deque_iterator<T>,
    __func: impl Fn(Ptr<T>, Ptr<T>) + Copy,
) {
    let sfirst = __segmented_iterator_traits::__segment(__first);
    let mut slast = __segmented_iterator_traits::__segment(__last);
    // We are in a single segment, so we might not be at the beginning or end
    if sfirst == slast {
        __func(__segmented_iterator_traits::__local(__first), __segmented_iterator_traits::__local(__last));
        return;
    }
    // We have more than one segment. Iterate over the last segment, since we might not start at the end
    __func(__segmented_iterator_traits::__begin(slast), __segmented_iterator_traits::__local(__last));
    slast = slast.sub(1);
    // iterate over the segments which are guaranteed to be completely in the range
    while sfirst != slast {
        __func(__segmented_iterator_traits::__begin(slast), __segmented_iterator_traits::__end::<N>(slast));
        slast = slast.sub(1);
    }
    // iterate over the first segment
    __func(__segmented_iterator_traits::__local(__first), __segmented_iterator_traits::__end::<N>(slast));
}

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
pub type InOutResultI32Vector = __in_out_result<
    Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>,
    Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultU8DictionaryEntry =
    __in_out_result<Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>, Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultU16DictionaryEntry = __in_out_result<
    Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>,
    Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>,
>;

pub type InOutResultI32Ptr = __in_out_result<Ptr<i32>, back_insert_iterator<vector<i32, allocator<i32>>>>;

pub type InOutResultF64 = __in_out_result<Ptr<array<f64, 8>>, Ptr<array<f64, 8>>>;

pub type InOutResultF32 = __in_out_result<Ptr<array<f32, 16>>, Ptr<array<f32, 16>>>;

pub type InOutResultF32_2 = __in_out_result<Ptr<array<f32, 8>>, Ptr<array<f32, 8>>>;

pub type InOutResultI32Array = __in_out_result<Ptr<array<i32, 4>>, Ptr<array<i32, 4>>>;

pub type InOutResultI16 = __in_out_result<Ptr<array<i16, 16>>, Ptr<array<i16, 16>>>;

pub type InOutResultI8Array = __in_out_result<Ptr<array<i8, 32>>, Ptr<array<i8, 32>>>;

pub type InOutResultU8Array = __in_out_result<Ptr<array<u8, 16>>, Ptr<array<u8, 16>>>;

pub type InOutResultU8Array_2 = __in_out_result<Ptr<array<u8, 32>>, Ptr<array<u8, 32>>>;

pub type InOutResultUsizeArray = __in_out_result<Ptr<array<usize, 12>>, Ptr<array<usize, 12>>>;

pub type InOutResultUsizeArray_2 = __in_out_result<Ptr<array<usize, 4>>, Ptr<array<usize, 4>>>;

pub type InOutResultUsizeArray_3 = __in_out_result<Ptr<array<usize, 8>>, Ptr<array<usize, 8>>>;

pub type InOutResultU16Array = __in_out_result<Ptr<array<u16, 16>>, Ptr<array<u16, 16>>>;

pub type InOutResultI32Pair = __in_out_result<Ptr<pair<i32, i32>>, Ptr<pair<i32, i32>>>;

pub type InOutResultU8Pair = __in_out_result<Ptr<pair<span<u8>, span<u8>>>, Ptr<pair<span<u8>, span<u8>>>>;

#[cfg(feature = "redline")]
pub type InOutResultStringPair = __in_out_result<Ptr<pair<string, JsonValue>>, Ptr<pair<string, JsonValue>>>;

pub type InOutResultStringPair_2 = __in_out_result<Ptr<pair<string, string>>, Ptr<pair<string, string>>>;

pub type InOutResultStringView = __in_out_result<Ptr<pair<string_view, i32>>, Ptr<pair<string_view, i32>>>;

pub type InOutResultStringView_2 =
    __in_out_result<Ptr<pair<string_view, string_view>>, Ptr<pair<string_view, string_view>>>;

pub type InOutResultU32Ptr = __in_out_result<Ptr<pair<u32, u32>>, Ptr<pair<u32, u32>>>;

pub type InOutResultUsizePair = __in_out_result<Ptr<pair<usize, Ptr<i8>>>, Ptr<pair<usize, Ptr<i8>>>>;

#[cfg(feature = "v8")]
pub type InOutResultInstanceType = __in_out_result<Ptr<pair<InstanceType, MapRef>>, Ptr<pair<InstanceType, MapRef>>>;

#[cfg(feature = "unittests")]
pub type InOutResultI8Variant = __in_out_result<
    Ptr<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>,
    Ptr<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultElementOfImplCorpusType = __in_out_result<
    Ptr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>,
    Ptr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultElementOfImplCorpusType_2 = __in_out_result<
    Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>,
    Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultFlag = __in_out_result<
    Ptr<variant_3<__traits_2<regexp_flags::Flag, regexp_flags::Flag>, UnionFlag>>,
    Ptr<variant_3<__traits_2<regexp_flags::Flag, regexp_flags::Flag>, UnionFlag>>,
>;

#[cfg(feature = "testing")]
pub type InOutResultWasmValue = __in_out_result<
    Ptr<variant_3<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>,
    Ptr<variant_3<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>,
>;

pub type InOutResultU8Vector = __in_out_result<Ptr<vector<u8, allocator<u8>>>, Ptr<vector<u8, allocator<u8>>>>;

pub type InOutResultStr = __in_out_result<Ptr<u8>, back_insert_iterator<vector<u8, allocator<u8>>>>;

pub type InOutResultU16 = __in_out_result<Ptr<u16>, back_insert_iterator<vector<u16, allocator<u16>>>>;

#[cfg(feature = "v8")]
pub type InOutResultMicrotaskQueue = __in_out_result<
    Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>,
    Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultBitset =
    __in_out_result<__bit_iterator<__bitset<2, 128>, false>, __bit_iterator<__bitset<2, 128>, false>>;

#[cfg(feature = "unittests")]
pub type InOutResultBoolVector = __in_out_result<__bit_iterator<VectorBool, true>, __bit_iterator<VectorBool, false>>;

#[cfg(feature = "v8")]
pub type InOutResultHeapObjectHeader = __in_out_result<
    __tree_const_iterator<Ptr<HeapObjectHeader>, Ptr<__tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>>,
    InsertIteratorHeapObjectHeader,
>;

pub type InOutResultStrWrapIterI8 =
    __in_out_result<__wrap_iter<Ptr<i8>>, back_insert_iterator<vector<i8, allocator<i8>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultStringDictionaryEntry =
    __in_out_result<__wrap_iter<Ptr<DictionaryEntry<string>>>, Ptr<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type InOutResultI32VectorWrapIter = __in_out_result<WrapIterI32, Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultU8PtrVector = __in_out_result<WrapIterU8Vector, Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultU16Ptr = __in_out_result<WrapIterU16, Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>>;

pub type InOutResultI32PtrWrapIter =
    __in_out_result<__wrap_iter<Ptr<i32>>, back_insert_iterator<vector<i32, allocator<i32>>>>;

pub type InOutResultU8PtrSpan = __in_out_result<WrapIterU8Span, Ptr<pair<span<u8>, span<u8>>>>;

pub type InOutResultStrWrapIterU8 =
    __in_out_result<__wrap_iter<Ptr<u8>>, back_insert_iterator<vector<u8, allocator<u8>>>>;

pub type InOutResultU32WrapIter =
    __in_out_result<__wrap_iter<Ptr<u32>>, back_insert_iterator<vector<u32, allocator<u32>>>>;

pub type InOutResultStringPtrWrapIter =
    __in_out_result<__wrap_iter<Ptr<string>>, insert_iterator<vector<string, allocator<string>>>>;

#[cfg(feature = "v8")]
pub type InOutResultMemoryRangeWrapIter =
    __in_out_result<__wrap_iter<Ptr<MemoryRange>>, back_insert_iterator<vector<MemoryRange, allocator<MemoryRange>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultFixedArrayHandle =
    __in_out_result<__wrap_iter<Ptr<Handle_2<FixedArray>>>, Ptr<Handle_2<FixedArray>>>;

#[cfg(feature = "torque_base")]
pub type InOutResultClassFieldExpression = __in_out_result<
    __wrap_iter<Ptr<ClassFieldExpression>>,
    back_insert_iterator<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
>;

#[cfg(feature = "torque_base")]
pub type InOutResultMethod =
    __in_out_result<__wrap_iter<Ptr<Ptr<Method>>>, back_insert_iterator<vector<Ptr<Method>, allocator<Ptr<Method>>>>>;

pub type InOutResultTaskWrapIter = __in_out_result<MoveIteratorTask, Ptr<unique_ptr<Task, default_delete<Task>>>>;

#[cfg(feature = "v8")]
pub type InOutResultPendingAssessment =
    __in_out_result<Ptr<Ptr<pair<Ptr<PendingAssessment>, i32>>>, Ptr<Ptr<pair<Ptr<PendingAssessment>, i32>>>>;

#[cfg(feature = "v8")]
pub type InOutResultPhiOp = __in_out_result<Ptr<pair<Ptr<PhiOp>, OpIndex>>, Ptr<pair<Ptr<PhiOp>, OpIndex>>>;

pub type InOutResultI32Pair_2 = __in_out_result<Ptr<pair<i32, usize>>, Ptr<pair<i32, usize>>>;

#[cfg(feature = "v8")]
pub type InOutResultI32Pair_3 =
    __in_out_result<Ptr<pair<i32, Ptr<maglev_ir::Node>>>, Ptr<pair<i32, Ptr<maglev_ir::Node>>>>;

#[cfg(feature = "v8")]
pub type InOutResultI32PairPtr =
    __in_out_result<Ptr<Ptr<pair<i32, V8StackTraceId>>>, Ptr<Ptr<pair<i32, V8StackTraceId>>>>;

#[cfg(feature = "redline")]
pub type InOutResultBuilderSlotWrapIter =
    __in_out_result<Ptr<pair<BuilderSlot, Ptr<Statement>>>, __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>>;

#[cfg(feature = "redline")]
pub type InOutResultBuilderSlot =
    __in_out_result<Ptr<pair<BuilderSlot, Ptr<Statement>>>, Ptr<pair<BuilderSlot, Ptr<Statement>>>>;

pub type InOutResultU8PairWrapIter = __in_out_result<Ptr<pair<span<u8>, span<u8>>>, WrapIterU8Span>;

pub type InOutResultUsizePairWrapIter = __in_out_result<Ptr<pair<usize, i32>>, __wrap_iter<Ptr<pair<usize, i32>>>>;

pub type InOutResultUsizePair_2 = __in_out_result<Ptr<pair<usize, i32>>, Ptr<pair<usize, i32>>>;

pub type InOutResultUsizePtr = __in_out_result<Ptr<Ptr<pair<usize, usize>>>, Ptr<Ptr<pair<usize, usize>>>>;

#[cfg(feature = "v8")]
pub type InOutResultString = __in_out_result<Ptr<Ptr<pair<Tagged<String>, i32>>>, Ptr<Ptr<pair<Tagged<String>, i32>>>>;

#[cfg(feature = "v8")]
pub type InOutResultValueNodePair =
    __in_out_result<Ptr<pair<Ptr<ValueNode>, maglev_ir::Field>>, Ptr<pair<Ptr<ValueNode>, maglev_ir::Field>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type InOutResultFn = __in_out_result<
    Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, Ptr<rt::c_void>>>,
    Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, Ptr<rt::c_void>>>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type InOutResultFnPtr = __in_out_result<
    Ptr<Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>>,
    Ptr<Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type InOutResultFn_2 = __in_out_result<
    Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>,
    Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>,
>;

#[cfg(feature = "torque_base")]
pub type InOutResultExternMacro =
    __in_out_result<reverse_iterator<Ptr<Ptr<ExternMacro>>>, reverse_iterator<__wrap_iter<Ptr<Ptr<ExternMacro>>>>>;

#[cfg(feature = "v8")]
pub type InOutResultI32PairReverseIterator = __in_out_result<
    reverse_iterator<Ptr<pair<i32, Ptr<maglev_ir::Node>>>>,
    reverse_iterator<Ptr<pair<i32, Ptr<maglev_ir::Node>>>>,
>;

#[cfg(feature = "redline")]
pub type InOutResultBuilderSlotReverseIterator = __in_out_result<
    reverse_iterator<Ptr<pair<BuilderSlot, Ptr<Statement>>>>,
    reverse_iterator<__wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultU8PtrSpan_2 = __in_out_result<
    reverse_iterator<Ptr<PairU8SpanDomainDispatcher>>,
    reverse_iterator<__wrap_iter<Ptr<PairU8SpanDomainDispatcher>>>,
>;

pub type InOutResultUsizeReverseIterator =
    __in_out_result<reverse_iterator<Ptr<pair<usize, i32>>>, reverse_iterator<__wrap_iter<Ptr<pair<usize, i32>>>>>;

#[cfg(feature = "testing")]
pub type InOutResultTestInfo =
    __in_out_result<reverse_iterator<Ptr<Ptr<TestInfo>>>, reverse_iterator<__wrap_iter<Ptr<Ptr<TestInfo>>>>>;

pub type InOutResultU32ReverseIterator =
    __in_out_result<reverse_iterator<Ptr<u32>>, reverse_iterator<__wrap_iter<Ptr<u32>>>>;

#[cfg(feature = "v8")]
pub type InOutResultCaseInfo =
    __in_out_result<reverse_iterator<Ptr<CaseInfo>>, reverse_iterator<__wrap_iter<Ptr<CaseInfo>>>>;

#[cfg(feature = "v8")]
pub type InOutResultWasmExport =
    __in_out_result<reverse_iterator<Ptr<WasmExport>>, reverse_iterator<__wrap_iter<Ptr<WasmExport>>>>;

pub type InOutResultStringPtr = __in_out_result<Ptr<string>, insert_iterator<vector<string, allocator<string>>>>;

pub type InOutResultI32UniquePtr =
    __in_out_result<Ptr<unique_ptr<i32, default_delete<i32>>>, Ptr<unique_ptr<i32, default_delete<i32>>>>;

pub type InOutResultIdleTask = __in_out_result<
    Ptr<Ptr<unique_ptr<IdleTask, default_delete<IdleTask>>>>,
    Ptr<Ptr<unique_ptr<IdleTask, default_delete<IdleTask>>>>,
>;

#[cfg(feature = "shell")]
pub type InOutResultSerializationData = __in_out_result<
    Ptr<unique_ptr<SerializationData, default_delete<SerializationData>>>,
    Ptr<unique_ptr<SerializationData, default_delete<SerializationData>>>,
>;

pub type InOutResultTaskPtr =
    __in_out_result<Ptr<Ptr<unique_ptr<Task, default_delete<Task>>>>, Ptr<Ptr<unique_ptr<Task, default_delete<Task>>>>>;

pub type InOutResultTask =
    __in_out_result<Ptr<unique_ptr<Task, default_delete<Task>>>, Ptr<unique_ptr<Task, default_delete<Task>>>>;

#[cfg(feature = "v8")]
pub type InOutResultCpuProfile = __in_out_result<
    Ptr<unique_ptr<CpuProfile, default_delete<CpuProfile>>>,
    Ptr<unique_ptr<CpuProfile, default_delete<CpuProfile>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultHeapSnapshot = __in_out_result<
    Ptr<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>,
    Ptr<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultTurbofanCompilationJob = __in_out_result<
    Ptr<Ptr<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>>,
    Ptr<Ptr<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultDelayedEventBase = __in_out_result<
    Ptr<Ptr<unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>>,
    Ptr<Ptr<unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultCompilationEventCallback = __in_out_result<
    Ptr<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>,
    Ptr<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultV8ConsoleMessage = __in_out_result<
    Ptr<Ptr<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>>,
    Ptr<Ptr<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultV8InspectorSessionInspectable = __in_out_result<
    Ptr<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
    Ptr<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
>;

#[cfg(feature = "redline")]
pub type InOutResultArgSpec =
    __in_out_result<Ptr<Ptr<vector<ArgSpec, allocator<ArgSpec>>>>, Ptr<Ptr<vector<ArgSpec, allocator<ArgSpec>>>>>;

#[cfg(feature = "v8")]
pub type InOutResultDeserializationUnit = __in_out_result<
    Ptr<Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>>>,
    Ptr<Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>>>,
>;

pub type InOutResultU32 = __in_out_result<Ptr<u32>, back_insert_iterator<vector<u32, allocator<u32>>>>;

#[cfg(feature = "v8")]
pub type InOutResultMemoryRange =
    __in_out_result<Ptr<MemoryRange>, back_insert_iterator<vector<MemoryRange, allocator<MemoryRange>>>>;

#[cfg(feature = "v8")]
pub type InOutResultObject = __in_out_result<
    Ptr<DirectHandleUnchecked<Object, Handle<Object>>>,
    Ptr<DirectHandleUnchecked<Object, Handle<Object>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultJSAny =
    __in_out_result<Ptr<DirectHandleUnchecked<JSAny, Handle<JSAny>>>, Ptr<DirectHandleUnchecked<JSAny, Handle<JSAny>>>>;

#[cfg(feature = "v8")]
pub type InOutResultSourceTextModule = __in_out_result<
    Ptr<
        Ptr<
            Handle_2<
                InState2<
                    SourceTextModule,
                    { ModuleStatus::EvaluatingAsync as i32 },
                    { ModuleStatus::Evaluated as i32 },
                >,
            >,
        >,
    >,
    Ptr<
        Ptr<
            Handle_2<
                InState2<
                    SourceTextModule,
                    { ModuleStatus::EvaluatingAsync as i32 },
                    { ModuleStatus::Evaluated as i32 },
                >,
            >,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type InOutResultPageIterator =
    __in_out_result<ConstPageIterator, back_insert_iterator<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>>>;

#[cfg(feature = "v8")]
pub type InOutResultScheduleGraphNode =
    __in_out_result<Ptr<Ptr<ScheduleGraphNode>>, back_insert_iterator<SmallVector<Ptr<ScheduleGraphNode>, 8>>>;

#[cfg(feature = "unittests")]
pub type InOutResultSnapshotData = __in_out_result<
    Ptr<Ptr<SnapshotTableSnapshotData<bool, TestBodyKeyData>>>,
    Ptr<Ptr<SnapshotTableSnapshotData<bool, TestBodyKeyData>>>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultSnapshotData_2 = __in_out_result<
    Ptr<Ptr<SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>>,
    Ptr<Ptr<SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSnapshotData_3 = __in_out_result<
    Ptr<Ptr<SnapshotTableSnapshotData<OpIndex, KeyData>>>,
    Ptr<Ptr<SnapshotTableSnapshotData<OpIndex, KeyData>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSnapshotData_4 = __in_out_result<
    Ptr<Ptr<SnapshotTableSnapshotData<OpIndex, VariableData>>>,
    Ptr<Ptr<SnapshotTableSnapshotData<OpIndex, VariableData>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSnapshotData_5 = __in_out_result<
    Ptr<Ptr<SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>>,
    Ptr<Ptr<SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSnapshotData_6 = __in_out_result<
    Ptr<Ptr<SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>>,
    Ptr<Ptr<SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSnapshotTableSnapshot = __in_out_result<
    Ptr<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
    Ptr<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSnapshotData_7 = __in_out_result<
    Ptr<Ptr<SnapshotTableSnapshotData<Ptr<ValueNode>, ObjectField>>>,
    Ptr<Ptr<SnapshotTableSnapshotData<Ptr<ValueNode>, ObjectField>>>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultBoolSnapshotTableEntry = __in_out_result<
    Ptr<Ptr<SnapshotTableEntry<bool, TestBodyKeyData>>>,
    Ptr<Ptr<SnapshotTableEntry<bool, TestBodyKeyData>>>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultI32SnapshotTableEntry = __in_out_result<
    Ptr<Ptr<SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>>,
    Ptr<Ptr<SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultOpIndex =
    __in_out_result<Ptr<Ptr<SnapshotTableEntry<OpIndex, KeyData>>>, Ptr<Ptr<SnapshotTableEntry<OpIndex, KeyData>>>>;

#[cfg(feature = "v8")]
pub type InOutResultOpIndex_2 = __in_out_result<
    Ptr<Ptr<SnapshotTableEntry<OpIndex, VariableData>>>,
    Ptr<Ptr<SnapshotTableEntry<OpIndex, VariableData>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultOpIndex_3 = __in_out_result<
    Ptr<Ptr<SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>>,
    Ptr<Ptr<SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultStoreObservability = __in_out_result<
    Ptr<Ptr<SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>>,
    Ptr<Ptr<SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultValueNodeSnapshotTableEntry = __in_out_result<
    Ptr<Ptr<SnapshotTableEntry<Ptr<ValueNode>, ObjectField>>>,
    Ptr<Ptr<SnapshotTableEntry<Ptr<ValueNode>, ObjectField>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultFixedArrayUnion =
    __in_out_result<Ptr<V<Union<FixedArray, FixedDoubleArray>>>, Ptr<V<Union<FixedArray, FixedDoubleArray>>>>;

#[cfg(feature = "v8")]
pub type InOutResultHeapNumber =
    __in_out_result<Ptr<V<Union<HeapNumber, Undefined>>>, Ptr<V<Union<HeapNumber, Undefined>>>>;

#[cfg(feature = "v8")]
pub type InOutResultSmi =
    __in_out_result<Ptr<V<Union3<Smi, HeapNumber, Undefined>>>, Ptr<V<Union3<Smi, HeapNumber, Undefined>>>>;

pub type InOutResultLeafNode = __in_out_result<Ptr<Ptr<LeafNode_2<i32, i32, 4>>>, Ptr<Ptr<LeafNode_2<i32, i32, 4>>>>;

pub type InOutResultTreeNodeBase =
    __in_out_result<Ptr<Ptr<TreeNodeBase<i32, i32, 4>>>, Ptr<Ptr<TreeNodeBase<i32, i32, 4>>>>;

pub type InOutResultLeafNode_2 = __in_out_result<Ptr<Ptr<LeafNode_2<i32, i32>>>, Ptr<Ptr<LeafNode_2<i32, i32>>>>;

pub type InOutResultTreeNodeBase_2 =
    __in_out_result<Ptr<Ptr<TreeNodeBase<i32, i32>>>, Ptr<Ptr<TreeNodeBase<i32, i32>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultLeafNode_3 =
    __in_out_result<Ptr<Ptr<LeafNode_2<i32, MockNodeInfo, 4>>>, Ptr<Ptr<LeafNode_2<i32, MockNodeInfo, 4>>>>;

#[cfg(feature = "unittests")]
pub type InOutResultTreeNodeBase_3 =
    __in_out_result<Ptr<Ptr<TreeNodeBase<i32, MockNodeInfo, 4>>>, Ptr<Ptr<TreeNodeBase<i32, MockNodeInfo, 4>>>>;

#[cfg(feature = "v8")]
pub type InOutResultLeafNode_4 = __in_out_result<
    Ptr<Ptr<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>,
    Ptr<Ptr<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultTreeNodeBase_4 = __in_out_result<
    Ptr<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>,
    Ptr<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultLeafNode_5 = __in_out_result<
    Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>,
    Ptr<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultTreeNodeBase_5 = __in_out_result<
    Ptr<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>,
    Ptr<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultLeafNode_6 = __in_out_result<
    Ptr<Ptr<LeafNode_2<u32, MockAvailableExpression, 4>>>,
    Ptr<Ptr<LeafNode_2<u32, MockAvailableExpression, 4>>>,
>;

#[cfg(feature = "unittests")]
pub type InOutResultTreeNodeBase_6 = __in_out_result<
    Ptr<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>,
    Ptr<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultLeafNode_7 =
    __in_out_result<Ptr<Ptr<LeafNode<u32, AvailableExpression>>>, Ptr<Ptr<LeafNode<u32, AvailableExpression>>>>;

#[cfg(feature = "v8")]
pub type InOutResultTreeNodeBase_7 =
    __in_out_result<Ptr<Ptr<TreeNodeBase<u32, AvailableExpression>>>, Ptr<Ptr<TreeNodeBase<u32, AvailableExpression>>>>;

#[cfg(feature = "v8")]
pub type InOutResultLeafNode_8 =
    __in_out_result<Ptr<Ptr<LeafNode<Ptr<ValueNode>, NodeInfo>>>, Ptr<Ptr<LeafNode<Ptr<ValueNode>, NodeInfo>>>>;

#[cfg(feature = "v8")]
pub type InOutResultTreeNodeBase_8 =
    __in_out_result<Ptr<Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>>, Ptr<Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>>>;

#[cfg(feature = "v8")]
pub type InOutResultLeafNode_9 = __in_out_result<
    Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
    Ptr<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultTreeNodeBase_9 = __in_out_result<
    Ptr<Ptr<TreeNodeBase<Ptr<ValueNode>, Ptr<ValueNode>>>>,
    Ptr<Ptr<TreeNodeBase<Ptr<ValueNode>, Ptr<ValueNode>>>>,
>;

#[cfg(feature = "v8")]
pub type InOutResultSubgraphBaseVariable = __in_out_result<
    Ptr<Ptr<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>>,
    Ptr<Ptr<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>>,
>;

#[inline]
pub unsafe fn __includes<T: Copy>(
    __first1: __tree_const_iterator<T, Ptr<__tree_node<T, T>>>,
    __last1: __tree_const_iterator<T, Ptr<__tree_node<T, T>>>,
    __first2: __tree_const_iterator<T, Ptr<__tree_node<T, T>>>,
    __last2: __tree_const_iterator<T, Ptr<__tree_node<T, T>>>,
    __comp: LessVoid,
    __proj1: __identity,
    __proj2: __identity,
) -> bool
where
    LessVoid: CallWithLhs<T, T>,
{
    while ne_tree_const_iterator(__first2, __last2) {
        if eq_tree_const_iterator(__first1, __last1)
            || __invoke_void(
                __comp,
                *__invoke_identity(__proj2, __first2.deref()),
                *__invoke_identity(__proj1, __first1.deref()),
            )
        {
            return false;
        }
        if !__invoke_void(
            __comp,
            *__invoke_identity(__proj1, __first1.deref()),
            *__invoke_identity(__proj2, __first2.deref()),
        ) {
            __first2.inc();
        }
        __first1.inc();
    }
    true
}

#[inline]
pub unsafe fn includes_with_comp<T: Copy>(
    __first1: __tree_const_iterator<T, Ptr<__tree_node<T, T>>>,
    __last1: __tree_const_iterator<T, Ptr<__tree_node<T, T>>>,
    __first2: __tree_const_iterator<T, Ptr<__tree_node<T, T>>>,
    __last2: __tree_const_iterator<T, Ptr<__tree_node<T, T>>>,
    __comp: LessVoid,
) -> bool
where
    LessVoid: CallWithLhs<T, T>,
{
    __includes(__first1, __last1, __first2, __last2, __comp, rt::zeroed!(__identity), rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn includes<T: Copy>(
    __first1: __tree_const_iterator<T, Ptr<__tree_node<T, T>>>,
    __last1: __tree_const_iterator<T, Ptr<__tree_node<T, T>>>,
    __first2: __tree_const_iterator<T, Ptr<__tree_node<T, T>>>,
    __last2: __tree_const_iterator<T, Ptr<__tree_node<T, T>>>,
) -> bool
where
    LessVoid: CallWithLhs<T, T>,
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
    __invert<Ptr<FirstLessThan<unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>>>;

impl<T: Copy> __invert<Ptr<T>> {
    #[inline]
    pub unsafe fn new(__p: Ptr<T>) -> Self { Self { __p } }
}

#[cfg(feature = "v8")]
impl<T: Copy> __invert<Ptr<FlushNodesToBlockClosure<T>>> {
    #[inline]
    pub unsafe fn call(&self, __x: pair<i32, Ptr<maglev_ir::Node>>, __y: pair<i32, Ptr<maglev_ir::Node>>) -> bool {
        self.__p.call(__y, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __invert<Ptr<StableSortClosure<T>>> {
    #[inline]
    pub unsafe fn call(&self, __x: Ptr<Ptr<Tree>>, __y: Ptr<Ptr<Tree>>) -> bool
    where
        StableSortClosure<T>: CallWithValueAndValue,
    {
        <StableSortClosure<T> as CallWithValueAndValue>::call(&self.__p, __y, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __invert<Ptr<FirstLessThan<T>>> {
    #[inline]
    pub unsafe fn call(&self, __x: Ptr<pair<span<u8>, T>>, __y: Ptr<pair<span<u8>, T>>) -> bool {
        self.__p.call(__y, __x)
    }
}

#[cfg(feature = "v8")]
pub trait CallWithValueAndValue: Sized {
    unsafe fn call(&self, a: Ptr<Ptr<Tree>>, b: Ptr<Ptr<Tree>>) -> bool;
}

#[cfg(feature = "redline")]
rt::forward!(__invert<Ptr<OnAddedClosure>> as CallWithValueU32<u32>: call(&self, __x: u32, __y: u32) -> bool = Self::call);
#[cfg(feature = "redline")]
rt::forward!(__invert<Ptr<ExploreMutatorMutateClosure>> as CallWithValueU8<BuilderSlot, Ptr<Statement>, pair<BuilderSlot, Ptr<Statement>>>: call(&self, __x: Ptr<pair<BuilderSlot, Ptr<Statement>>>, __y: Ptr<pair<BuilderSlot, Ptr<Statement>>>) -> bool = Self::call);
#[cfg(feature = "redline")]
rt::forward!(__invert<Ptr<ProbingMutatorMutateClosure>> as CallWithValueU8<BuilderSlot, Ptr<Statement>, pair<BuilderSlot, Ptr<Statement>>>: call(&self, __x: Ptr<pair<BuilderSlot, Ptr<Statement>>>, __y: Ptr<pair<BuilderSlot, Ptr<Statement>>>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(__invert<Ptr<CasesSortedByValueClosure>> as CallWithValueU32<CaseInfo>: call(&self, __x: CaseInfo, __y: CaseInfo) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(__invert<Ptr<ReduceInputGraphBranchClosure>> as CallWithValueU32<SwitchOpCase>: call(&self, __x: SwitchOpCase, __y: SwitchOpCase) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithValue_2<i32, Ptr<maglev_ir::Node>, pair<i32, Ptr<maglev_ir::Node>>>
    for __invert<Ptr<FlushNodesToBlockClosure<T>>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<i32, Ptr<maglev_ir::Node>>, __y: pair<i32, Ptr<maglev_ir::Node>>) -> bool {
        __invert::<Ptr<FlushNodesToBlockClosure<T>>>::call(self, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__invert<Ptr<DecodeExportSectionClosure>> as CallWithValueU32<WasmExport>: call(&self, __x: WasmExport, __y: WasmExport) -> bool = Self::call);
#[cfg(feature = "testing")]
rt::forward!(__invert<Ptr<TestSuiteRunClosure>> as CallWithValueU32<Ptr<TestInfo>>: call(&self, __x: Ptr<TestInfo>, __y: Ptr<TestInfo>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(__invert<Ptr<LessVoid>> as CallWithValue_2<usize, i32, pair<usize, i32>>: call(&self, __x: pair<usize, i32>, __y: pair<usize, i32>) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithValueU8<span<u8>, T, pair<span<u8>, T>> for __invert<Ptr<FirstLessThan<T>>> {
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<span<u8>, T>>, __y: Ptr<pair<span<u8>, T>>) -> bool {
        __invert::<Ptr<FirstLessThan<T>>>::call(self, __x, __y)
    }
}

pub trait CallWithValueU32<_T1>: Sized {
    unsafe fn call(&self, __x: _T1, __y: _T1) -> bool;
}

pub trait CallWithValueU8<T, U, _T1>: Sized {
    unsafe fn call(&self, __x: Ptr<_T1>, __y: Ptr<_T1>) -> bool;
}

pub trait CallWithValue_2<T, U, _T1>: Sized {
    unsafe fn call(&self, __x: _T1, __y: _T1) -> bool;
}

#[cfg(feature = "v8")]
pub unsafe fn __half_inplace_merge_i32<T: Copy>(
    mut __first1: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __last1: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    mut __first2: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __last2: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    mut __result: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __comp: Ptr<FlushNodesToBlockClosure<T>>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __move_ptr::<pair<i32, Ptr<maglev_ir::Node>>>(__first1, __last1, __result);
            return;
        }
        if __comp.call(*__first2, *__first1) {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first2));
            __first2 = __first2.add(1);
        } else {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    // __first2 through __last2 are already in the right spot.
}

#[cfg(feature = "v8")]
pub unsafe fn __half_inplace_merge_tree<T: Copy>(
    mut __first1: Ptr<Ptr<Tree>>,
    __last1: Ptr<Ptr<Tree>>,
    mut __first2: Ptr<Ptr<Tree>>,
    __last2: Ptr<Ptr<Tree>>,
    mut __result: Ptr<Ptr<Tree>>,
    __comp: Ptr<StableSortClosure<T>>,
) where
    StableSortClosure<T>: CallWithValueAndValue,
{
    while __first1 != __last1 {
        if __first2 == __last2 {
            __move(__first1, __last1, __result);
            return;
        }
        if <StableSortClosure<T> as CallWithValueAndValue>::call(&__comp, __first2, __first1) {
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

pub unsafe fn __half_inplace_merge<T: Copy, U: Copy, V: Copy>(
    __first1: reverse_iterator<Ptr<T>>,
    __last1: reverse_iterator<Ptr<T>>,
    __first2: reverse_iterator<U>,
    __last2: reverse_iterator<U>,
    __result: reverse_iterator<U>,
    __comp: Ptr<__invert<Ptr<V>>>,
) where
    reverse_iterator<U>: EqI8 + Deref<T> + Inc,
    __invert<Ptr<V>>: CallWithValueU32<T>,
{
    while ne(__first1, __last1) {
        if <reverse_iterator<U> as EqI8>::eq(__first2, __last2) {
            __move_3::<
                reverse_iterator<Ptr<T>>,
                reverse_iterator<U>,
                reverse_iterator<Ptr<T>>,
                reverse_iterator<U>,
                UnwrapIterImplFalse<reverse_iterator<U>>,
                UnwrapIterImplFalse<reverse_iterator<Ptr<T>>>,
            >(__first1, __last1, __result);
            return;
        }
        if <__invert<Ptr<V>> as CallWithValueU32<T>>::call(
            &__comp,
            *<reverse_iterator<U> as Deref<T>>::deref(&__first2),
            *__first1.deref(),
        ) {
            *<reverse_iterator<U> as Deref<T>>::deref(&__result).m() =
                *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator_ref::<_, T>(__first2);
            <reverse_iterator<U> as Inc>::inc(&__first2);
        } else {
            *<reverse_iterator<U> as Deref<T>>::deref(&__result).m() =
                *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator_ref::<Ptr<T>, T>(__first1);
            __first1.inc();
        }
        <reverse_iterator<U> as Inc>::inc(&__result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_pair_ptr_reverse_iterator_pair<T: Copy, U: Copy, V: Copy>(
    __first1: reverse_iterator<Ptr<pair<T, U>>>,
    __last1: reverse_iterator<Ptr<pair<T, U>>>,
    __first2: reverse_iterator<__wrap_iter<Ptr<pair<T, U>>>>,
    __last2: reverse_iterator<__wrap_iter<Ptr<pair<T, U>>>>,
    __result: reverse_iterator<__wrap_iter<Ptr<pair<T, U>>>>,
    __comp: Ptr<__invert<Ptr<V>>>,
) where
    pair<T, U>: maglev_kna_map::AssignMove,
    __invert<Ptr<V>>: CallWithValueU8<T, U, pair<T, U>>,
{
    while ne(__first1, __last1) {
        if eq_reverse_iterator(__first2, __last2) {
            __move_pair(__first1, __last1, __result);
            return;
        }
        if <__invert<Ptr<V>> as CallWithValueU8<T, U, pair<T, U>>>::call(&__comp, __first2.deref(), __first1.deref()) {
            <pair<T, U> as maglev_kna_map::AssignMove>::assign_move(
                &__result.deref(),
                IterOpsClassicAlgPolicy::__iter_move_reverse_iterator_ref(__first2),
            );
            __first2.inc();
        } else {
            <pair<T, U> as maglev_kna_map::AssignMove>::assign_move(
                &__result.deref(),
                IterOpsClassicAlgPolicy::__iter_move_reverse_iterator_ref(__first1),
            );
            __first1.inc();
        }
        __result.inc();
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_pair_ptr_2_reverse_iterators<T: Copy, U: Copy, V: Copy, W: Copy>(
    __first1: reverse_iterator<Ptr<pair<T, U>>>,
    __last1: reverse_iterator<Ptr<pair<T, U>>>,
    __first2: reverse_iterator<V>,
    __last2: reverse_iterator<V>,
    __result: reverse_iterator<V>,
    __comp: Ptr<__invert<Ptr<W>>>,
) where
    reverse_iterator<V>: EqI8 + Deref<pair<T, U>> + Inc,
    pair<T, U>: maglev_kna_map::AssignMove,
    __invert<Ptr<W>>: CallWithValue_2<T, U, pair<T, U>>,
{
    while ne(__first1, __last1) {
        if <reverse_iterator<V> as EqI8>::eq(__first2, __last2) {
            __move_pair(__first1, __last1, __result);
            return;
        }
        if <__invert<Ptr<W>> as CallWithValue_2<T, U, pair<T, U>>>::call(
            &__comp,
            *<reverse_iterator<V> as Deref<pair<T, U>>>::deref(&__first2),
            *__first1.deref(),
        ) {
            <reverse_iterator<V> as Deref<pair<T, U>>>::deref(&__result)
                .assign_move(IterOpsClassicAlgPolicy::__iter_move_reverse_iterator_ref::<_, pair<T, U>>(__first2));
            <reverse_iterator<V> as Inc>::inc(&__first2);
        } else {
            <reverse_iterator<V> as Deref<pair<T, U>>>::deref(&__result).assign_move(
                IterOpsClassicAlgPolicy::__iter_move_reverse_iterator_ref::<Ptr<pair<T, U>>, pair<T, U>>(__first1),
            );
            __first1.inc();
        }
        <reverse_iterator<V> as Inc>::inc(&__result);
    }
    // __first2 through __last2 are already in the right spot.
}

#[cfg(feature = "v8")]
pub unsafe fn __half_inplace_merge_tree_reverse_iterator<T: Copy>(
    __first1: reverse_iterator<Ptr<Ptr<Tree>>>,
    __last1: reverse_iterator<Ptr<Ptr<Tree>>>,
    __first2: reverse_iterator<Ptr<Ptr<Tree>>>,
    __last2: reverse_iterator<Ptr<Ptr<Tree>>>,
    __result: reverse_iterator<Ptr<Ptr<Tree>>>,
    __comp: Ptr<__invert<Ptr<StableSortClosure<T>>>>,
) where
    StableSortClosure<T>: CallWithValueAndValue,
{
    while ne(__first1, __last1) {
        if eq_reverse_iterator_ptr(__first2, __last2) {
            __move_3::<
                reverse_iterator<Ptr<Ptr<Tree>>>,
                reverse_iterator<Ptr<Ptr<Tree>>>,
                reverse_iterator<Ptr<Ptr<Tree>>>,
                reverse_iterator<Ptr<Ptr<Tree>>>,
                UnwrapIterImplFalse<reverse_iterator<Ptr<Ptr<Tree>>>>,
                UnwrapIterImplFalse<reverse_iterator<Ptr<Ptr<Tree>>>>,
            >(__first1, __last1, __result);
            return;
        }
        if __comp.call(__first2.deref(), __first1.deref()) {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator_ref(__first2);
            __first2.inc();
        } else {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator_ref(__first1);
            __first1.inc();
        }
        __result.inc();
    }
    // __first2 through __last2 are already in the right spot.
}

#[cfg(feature = "v8")]
pub unsafe fn __half_inplace_merge_u8<T: Copy>(
    mut __first1: Ptr<pair<span<u8>, T>>,
    __last1: Ptr<pair<span<u8>, T>>,
    __first2: __wrap_iter<Ptr<pair<span<u8>, T>>>,
    __last2: __wrap_iter<Ptr<pair<span<u8>, T>>>,
    __result: __wrap_iter<Ptr<pair<span<u8>, T>>>,
    __comp: Ptr<FirstLessThan<T>>,
) where
    pair<span<u8>, T>: maglev_kna_map::AssignMove,
{
    while __first1 != __last1 {
        if eq_wrap_iter(__first2, __last2) {
            __move_3::<
                Ptr<pair<span<u8>, T>>,
                __wrap_iter<Ptr<pair<span<u8>, T>>>,
                Ptr<pair<span<u8>, T>>,
                Ptr<pair<span<u8>, T>>,
                __unwrap_iter_impl<__wrap_iter<Ptr<pair<span<u8>, T>>>>,
                __unwrap_iter_impl<Ptr<pair<span<u8>, T>>>,
            >(__first1, __last1, __result);
            return;
        }
        if __comp.call(__first2.deref(), __first1) {
            <pair<span<u8>, T> as maglev_kna_map::AssignMove>::assign_move(
                &__result.deref(),
                IterOpsClassicAlgPolicy::__iter_move_2(__first2),
            );
            __first2.inc();
        } else {
            <pair<span<u8>, T> as maglev_kna_map::AssignMove>::assign_move(
                &__result.deref(),
                IterOpsClassicAlgPolicy::__iter_move(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    // __first2 through __last2 are already in the right spot.
}

pub trait Deref<T>: Sized {
    unsafe fn deref(&self) -> Ptr<T>;
}

pub trait Inc: Sized {
    unsafe fn inc(&self) -> Ptr<Self>;
}

pub trait EqI8: Sized {
    unsafe fn eq(__x: Self, __y: Self) -> bool;
}

#[cfg(feature = "redline")]
rt::forward!(Ptr<u32> as HalfInplaceMergeU32<OnAddedClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<Ptr<u32>>, __last2: __wrap_iter<Ptr<u32>>, __result: __wrap_iter<Ptr<u32>>, __comp: Ptr<OnAddedClosure>) = __half_inplace_merge_on_added_closure);
#[cfg(feature = "redline")]
rt::forward!(Ptr<pair<BuilderSlot, Ptr<Statement>>> as HalfInplaceMergeU8<ExploreMutatorMutateClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>, __last2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>, __result: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>, __comp: Ptr<ExploreMutatorMutateClosure>) = __half_inplace_merge_mutate_closure);
#[cfg(feature = "redline")]
rt::forward!(Ptr<pair<BuilderSlot, Ptr<Statement>>> as HalfInplaceMergeU8<ProbingMutatorMutateClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>, __last2: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>, __result: __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>, __comp: Ptr<ProbingMutatorMutateClosure>) = __half_inplace_merge_mutate_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CaseInfo> as HalfInplaceMergeU32<CasesSortedByValueClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<Ptr<CaseInfo>>, __last2: __wrap_iter<Ptr<CaseInfo>>, __result: __wrap_iter<Ptr<CaseInfo>>, __comp: Ptr<CasesSortedByValueClosure>) = __half_inplace_merge_cases_sorted_by_value_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SwitchOpCase> as HalfInplaceMergeI32<ReduceInputGraphBranchClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __result: Self, __comp: Ptr<ReduceInputGraphBranchClosure>) = __half_inplace_merge_reduce_input_graph_branch_closure);

#[cfg(feature = "v8")]
impl<T: Copy> HalfInplaceMergeI32<FlushNodesToBlockClosure<T>> for Ptr<pair<i32, Ptr<maglev_ir::Node>>> {
    #[inline(always)]
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __result: Self,
        __comp: Ptr<FlushNodesToBlockClosure<T>>,
    ) {
        __half_inplace_merge_i32::<T>(__first1, __last1, __first2, __last2, __result, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<WasmExport> as HalfInplaceMergeU32<DecodeExportSectionClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<Ptr<WasmExport>>, __last2: __wrap_iter<Ptr<WasmExport>>, __result: __wrap_iter<Ptr<WasmExport>>, __comp: Ptr<DecodeExportSectionClosure>) = __half_inplace_merge_decode_export_section_closure);

#[cfg(feature = "v8")]
impl<T: Copy> HalfInplaceMergeI32<StableSortClosure<T>> for Ptr<Ptr<Tree>>
where
    StableSortClosure<T>: CallWithValueAndValue,
{
    #[inline(always)]
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __result: Self,
        __comp: Ptr<StableSortClosure<T>>,
    ) {
        __half_inplace_merge_tree::<T>(__first1, __last1, __first2, __last2, __result, __comp)
    }
}

#[cfg(feature = "testing")]
rt::forward!(Ptr<Ptr<TestInfo>> as HalfInplaceMergeU32<TestSuiteRunClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<Ptr<Ptr<TestInfo>>>, __last2: __wrap_iter<Ptr<Ptr<TestInfo>>>, __result: __wrap_iter<Ptr<Ptr<TestInfo>>>, __comp: Ptr<TestSuiteRunClosure>) = crate::test_::common::copies::lib::algorithm::__half_inplace_merge);
#[cfg(feature = "redline")]
rt::forward!(reverse_iterator<Ptr<u32>> as HalfInplaceMerge<__wrap_iter<Ptr<u32>>, OnAddedClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<Ptr<u32>>>, __last2: reverse_iterator<__wrap_iter<Ptr<u32>>>, __result: reverse_iterator<__wrap_iter<Ptr<u32>>>, __comp: Ptr<__invert<Ptr<OnAddedClosure>>>) = __half_inplace_merge::<u32, __wrap_iter<Ptr<u32>>, OnAddedClosure>);
#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<Ptr<CaseInfo>> as HalfInplaceMerge<__wrap_iter<Ptr<CaseInfo>>, CasesSortedByValueClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<Ptr<CaseInfo>>>, __last2: reverse_iterator<__wrap_iter<Ptr<CaseInfo>>>, __result: reverse_iterator<__wrap_iter<Ptr<CaseInfo>>>, __comp: Ptr<__invert<Ptr<CasesSortedByValueClosure>>>) = __half_inplace_merge::<CaseInfo, __wrap_iter<Ptr<CaseInfo>>, CasesSortedByValueClosure>);
#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<Ptr<SwitchOpCase>> as HalfInplaceMerge<Ptr<SwitchOpCase>, ReduceInputGraphBranchClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __result: Self, __comp: Ptr<__invert<Ptr<ReduceInputGraphBranchClosure>>>) = __half_inplace_merge::<SwitchOpCase, Ptr<SwitchOpCase>, ReduceInputGraphBranchClosure>);
#[cfg(feature = "v8")]
rt::forward!(reverse_iterator<Ptr<WasmExport>> as HalfInplaceMerge<__wrap_iter<Ptr<WasmExport>>, DecodeExportSectionClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<Ptr<WasmExport>>>, __last2: reverse_iterator<__wrap_iter<Ptr<WasmExport>>>, __result: reverse_iterator<__wrap_iter<Ptr<WasmExport>>>, __comp: Ptr<__invert<Ptr<DecodeExportSectionClosure>>>) = __half_inplace_merge::<WasmExport, __wrap_iter<Ptr<WasmExport>>, DecodeExportSectionClosure>);
#[cfg(feature = "testing")]
rt::forward!(reverse_iterator<Ptr<Ptr<TestInfo>>> as HalfInplaceMerge<__wrap_iter<Ptr<Ptr<TestInfo>>>, TestSuiteRunClosure>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: reverse_iterator<__wrap_iter<Ptr<Ptr<TestInfo>>>>, __last2: reverse_iterator<__wrap_iter<Ptr<Ptr<TestInfo>>>>, __result: reverse_iterator<__wrap_iter<Ptr<Ptr<TestInfo>>>>, __comp: Ptr<__invert<Ptr<TestSuiteRunClosure>>>) = __half_inplace_merge::<Ptr<TestInfo>, __wrap_iter<Ptr<Ptr<TestInfo>>>, TestSuiteRunClosure>);

impl<V: Copy, W: Copy, T: Copy, U: Copy> HalfInplaceMerge<V, W> for reverse_iterator<Ptr<pair<T, U>>>
where
    reverse_iterator<V>: EqI8 + Deref<pair<T, U>> + Inc,
    pair<T, U>: maglev_kna_map::AssignMove,
    __invert<Ptr<W>>: CallWithValue_2<T, U, pair<T, U>>,
{
    #[inline(always)]
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: reverse_iterator<V>,
        __last2: reverse_iterator<V>,
        __result: reverse_iterator<V>,
        __comp: Ptr<__invert<Ptr<W>>>,
    ) {
        __half_inplace_merge_pair_ptr_2_reverse_iterators::<T, U, V, W>(
            __first1, __last1, __first2, __last2, __result, __comp,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HalfInplaceMerge<Ptr<Ptr<Tree>>, StableSortClosure<T>> for reverse_iterator<Ptr<Ptr<Tree>>>
where
    StableSortClosure<T>: CallWithValueAndValue,
{
    #[inline(always)]
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __result: Self,
        __comp: Ptr<__invert<Ptr<StableSortClosure<T>>>>,
    ) {
        __half_inplace_merge_tree_reverse_iterator::<T>(__first1, __last1, __first2, __last2, __result, __comp)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<usize, i32>> as HalfInplaceMergeU32<LessVoid>: __half_inplace_merge(__first1: Self, __last1: Self, __first2: __wrap_iter<Ptr<pair<usize, i32>>>, __last2: __wrap_iter<Ptr<pair<usize, i32>>>, __result: __wrap_iter<Ptr<pair<usize, i32>>>, __comp: Ptr<LessVoid>) = crate::test_::unittests::copies::lib::algorithm::__half_inplace_merge);

#[cfg(feature = "v8")]
impl<T: Copy> HalfInplaceMergeU8<FirstLessThan<T>> for Ptr<pair<span<u8>, T>>
where
    pair<span<u8>, T>: maglev_kna_map::AssignMove,
{
    #[inline(always)]
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: __wrap_iter<Ptr<pair<span<u8>, T>>>,
        __last2: __wrap_iter<Ptr<pair<span<u8>, T>>>,
        __result: __wrap_iter<Ptr<pair<span<u8>, T>>>,
        __comp: Ptr<FirstLessThan<T>>,
    ) {
        __half_inplace_merge_u8::<T>(__first1, __last1, __first2, __last2, __result, __comp)
    }
}

pub trait HalfInplaceMergeU32<T>: Sized {
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: __wrap_iter<Self>,
        __last2: __wrap_iter<Self>,
        __result: __wrap_iter<Self>,
        __comp: Ptr<T>,
    );
}

pub trait HalfInplaceMergeU8<T>: Sized {
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: __wrap_iter<Self>,
        __last2: __wrap_iter<Self>,
        __result: __wrap_iter<Self>,
        __comp: Ptr<T>,
    );
}

pub trait HalfInplaceMergeI32<T>: Sized {
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __result: Self,
        __comp: Ptr<T>,
    );
}

pub trait HalfInplaceMerge<T, U>: Sized {
    unsafe fn __half_inplace_merge(
        __first1: Self,
        __last1: Self,
        __first2: reverse_iterator<T>,
        __last2: reverse_iterator<T>,
        __result: reverse_iterator<T>,
        __comp: Ptr<__invert<Ptr<U>>>,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn __buffered_inplace_merge<T: Copy, U: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __middle: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __comp: Ptr<U>,
    __len1: isize,
    __len2: isize,
    __buff: Ptr<T>,
) where
    unique_ptr_2<T, Ptr<__destruct_n>>: rt::Destroy,
    Ptr<T>: HalfInplaceMergeU32<U>,
    reverse_iterator<Ptr<T>>: HalfInplaceMerge<__wrap_iter<Ptr<T>>, U>,
{
    let mut d = __destruct_n::new_2(0);
    let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
    if __len1 <= __len2 {
        let mut p = __buff;
        let i = __first;
        while !eq_wrap_iter(i, __middle) {
            __construct_at_with_arg(p, *IterOpsClassicAlgPolicy::__iter_move_2(i));
            i.inc();
            p = p.add(1);
        }
        <Ptr<T> as HalfInplaceMergeU32<U>>::__half_inplace_merge(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p = __buff;
        let i = __middle;
        while !eq_wrap_iter(i, __last) {
            __construct_at_with_arg(p, *IterOpsClassicAlgPolicy::__iter_move_2(i));
            i.inc();
            p = p.add(1);
        }
        <reverse_iterator<Ptr<T>> as HalfInplaceMerge<__wrap_iter<Ptr<T>>, U>>::__half_inplace_merge(
            reverse_iterator::new(p),
            reverse_iterator::new(__buff),
            reverse_iterator::new(__middle),
            reverse_iterator::new(__first),
            reverse_iterator::new(__last),
            Ptr::to(&mut __invert::new(__comp)),
        );
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __buffered_inplace_merge_pair<T: Copy, U: Copy, V: Copy>(
    __first: __wrap_iter<Ptr<pair<T, U>>>,
    __middle: __wrap_iter<Ptr<pair<T, U>>>,
    __last: __wrap_iter<Ptr<pair<T, U>>>,
    __comp: Ptr<V>,
    __len1: isize,
    __len2: isize,
    __buff: Ptr<pair<T, U>>,
) where
    unique_ptr_2<pair<T, U>, Ptr<__destruct_n>>: rt::Destroy,
    Ptr<pair<T, U>>: HalfInplaceMergeU8<V>,
    pair<T, U>: maglev_kna_map::AssignMove,
    __invert<Ptr<V>>: CallWithValueU8<T, U, pair<T, U>>,
{
    let mut d = __destruct_n::new_2(0);
    let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
    if __len1 <= __len2 {
        let mut p = __buff;
        let i = __first;
        while !eq_wrap_iter(i, __middle) {
            __construct_at_with_arg_3(p, IterOpsClassicAlgPolicy::__iter_move_2(i));
            i.inc();
            p = p.add(1);
        }
        <Ptr<pair<T, U>> as HalfInplaceMergeU8<V>>::__half_inplace_merge(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p = __buff;
        let i = __middle;
        while !eq_wrap_iter(i, __last) {
            __construct_at_with_arg_3(p, IterOpsClassicAlgPolicy::__iter_move_2(i));
            i.inc();
            p = p.add(1);
        }
        __half_inplace_merge_pair_ptr_reverse_iterator_pair(
            reverse_iterator::new(p),
            reverse_iterator::new(__buff),
            reverse_iterator::new(__middle),
            reverse_iterator::new(__first),
            reverse_iterator::new(__last),
            Ptr::to(&mut __invert::new(__comp)),
        );
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __buffered_inplace_merge_ptr<T: Copy, U: Copy>(
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<U>,
    __len1: isize,
    __len2: isize,
    __buff: Ptr<T>,
) where
    unique_ptr_2<T, Ptr<__destruct_n>>: rt::Destroy,
    Ptr<T>: HalfInplaceMergeI32<U>,
    reverse_iterator<Ptr<T>>: HalfInplaceMerge<Ptr<T>, U>,
{
    let mut d = __destruct_n::new_2(0);
    let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __construct_at_with_arg(p, *IterOpsClassicAlgPolicy::__iter_move(i));
            i = i.add(1);
            p = p.add(1);
        }
        <Ptr<T> as HalfInplaceMergeI32<U>>::__half_inplace_merge(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p = __buff;
        let mut i = __middle;
        while i != __last {
            __construct_at_with_arg(p, *IterOpsClassicAlgPolicy::__iter_move(i));
            i = i.add(1);
            p = p.add(1);
        }
        <reverse_iterator<Ptr<T>> as HalfInplaceMerge<Ptr<T>, U>>::__half_inplace_merge(
            reverse_iterator::new(p),
            reverse_iterator::new(__buff),
            reverse_iterator::new(__middle),
            reverse_iterator::new(__first),
            reverse_iterator::new(__last),
            Ptr::to(&mut __invert::new(__comp)),
        );
    }
}

#[cfg(feature = "redline")]
impl<T: Copy> BufferedInplaceMerge<T, BuilderSlot, Ptr<Statement>>
    for __wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>
where
    Ptr<pair<BuilderSlot, Ptr<Statement>>>: HalfInplaceMergeU8<T>,
    __invert<Ptr<T>>: CallWithValueU8<BuilderSlot, Ptr<Statement>, pair<BuilderSlot, Ptr<Statement>>>,
{
    #[inline(always)]
    unsafe fn __buffered_inplace_merge(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: Ptr<T>,
        __len1: isize,
        __len2: isize,
        __buff: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    ) {
        __buffered_inplace_merge_pair::<BuilderSlot, Ptr<Statement>, T>(
            __first, __middle, __last, __comp, __len1, __len2, __buff,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(WrapIterU8Span as BufferedInplaceMerge<FirstLessThan<span<u8>>, span<u8>, span<u8>>: __buffered_inplace_merge(__first: Self, __middle: Self, __last: Self, __comp: Ptr<FirstLessThan<span<u8>>>, __len1: isize, __len2: isize, __buff: Ptr<pair<span<u8>, span<u8>>>) = __buffered_inplace_merge_pair::<span<u8>, span<u8>, FirstLessThan<span<u8>>>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<PairU8SpanDomainDispatcher>> as BufferedInplaceMerge<FirstLessThan<unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>, span<u8>, unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>: __buffered_inplace_merge(__first: Self, __middle: Self, __last: Self, __comp: Ptr<FirstLessThan<unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>>, __len1: isize, __len2: isize, __buff: Ptr<PairU8SpanDomainDispatcher>) = crate::src::copies::lib::algorithm::__buffered_inplace_merge);

pub trait BufferedInplaceMerge<T, U, V>: Sized {
    unsafe fn __buffered_inplace_merge(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: Ptr<T>,
        __len1: isize,
        __len2: isize,
        __buff: Ptr<pair<U, V>>,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn __inplace_merge_first<T: Copy>(
    mut __first: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    mut __middle: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    mut __last: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __comp: Ptr<FlushNodesToBlockClosure<T>>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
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
        let mut m1: Ptr<pair<i32, Ptr<maglev_ir::Node>>>; // "median" of [__first, __middle)
        let mut m2: Ptr<pair<i32, Ptr<maglev_ir::Node>>>; // "median" of [__middle, __last)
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

#[cfg(feature = "v8")]
pub unsafe fn __inplace_merge_first_stable_sort_closure<T: Copy>(
    mut __first: Ptr<Ptr<Tree>>,
    mut __middle: Ptr<Ptr<Tree>>,
    mut __last: Ptr<Ptr<Tree>>,
    __comp: Ptr<StableSortClosure<T>>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: Ptr<Ptr<Tree>>,
    __buff_size: isize,
) where
    StableSortClosure<T>: CallWithValueAndValue,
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
            if <StableSortClosure<T> as CallWithValueAndValue>::call(&__comp, __middle, __first) {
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
        let mut m1: Ptr<Ptr<Tree>>; // "median" of [__first, __middle)
        let mut m2: Ptr<Ptr<Tree>>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance(m2.p(), len21);
            m1 =
                __upper_bound_stable_sort_closure(__first, __middle, m2, __comp, Ptr::to(&mut rt::zeroed!(__identity)));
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
    mut __first: __wrap_iter<Ptr<pair<span<u8>, T>>>,
    mut __middle: __wrap_iter<Ptr<pair<span<u8>, T>>>,
    mut __last: __wrap_iter<Ptr<pair<span<u8>, T>>>,
    __comp: Ptr<FirstLessThan<T>>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: Ptr<pair<span<u8>, T>>,
    __buff_size: isize,
) where
    __wrap_iter<Ptr<pair<span<u8>, T>>>: BufferedInplaceMerge<FirstLessThan<T>, span<u8>, T> + IterSwap,
{
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            <__wrap_iter<Ptr<pair<span<u8>, T>>> as BufferedInplaceMerge<FirstLessThan<T>, span<u8>, T>>::__buffered_inplace_merge(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if __comp.call(__middle.deref(), __first.deref()) {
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
        let mut m1: __wrap_iter<Ptr<pair<span<u8>, T>>>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<Ptr<pair<span<u8>, T>>>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance(m2.p(), len21);
            m1 = __upper_bound_ref_pair(__first, __middle, m2.deref(), __comp, Ptr::to(&mut rt::zeroed!(__identity)));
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

#[cfg(feature = "v8")]
pub unsafe fn __inplace_merge<T: Copy>(
    __first: __wrap_iter<Ptr<pair<span<u8>, T>>>,
    __middle: __wrap_iter<Ptr<pair<span<u8>, T>>>,
    __last: __wrap_iter<Ptr<pair<span<u8>, T>>>,
    __comp: Ptr<FirstLessThan<T>>,
) where
    unique_ptr_2<pair<span<u8>, T>, __temporary_buffer_deleter<pair<span<u8>, T>>>: rt::Destroy,
    __wrap_iter<Ptr<pair<span<u8>, T>>>: BufferedInplaceMerge<FirstLessThan<T>, span<u8>, T> + IterSwap,
{
    let len1 = IterOpsClassicAlgPolicy::distance(__first, __middle);
    let len2 = IterOpsClassicAlgPolicy::distance(__middle, __last);
    let buf_size = len1.min(len2);
    rt::scoped!(
        unique_ptr_2<pair<span<u8>, T>, __temporary_buffer_deleter<pair<span<u8>, T>>>,
        unique_buf = __allocate_unique_temporary_buffer::<pair<span<u8>, T>>(buf_size)
    );
    __inplace_merge_first_first_less_than_ref(
        __first,
        __middle,
        __last,
        __comp,
        len1,
        len2,
        unique_buf.get_2(),
        unique_buf.get_deleter().__count,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn inplace_merge<T: Copy>(
    __first: __wrap_iter<Ptr<pair<span<u8>, T>>>,
    __middle: __wrap_iter<Ptr<pair<span<u8>, T>>>,
    __last: __wrap_iter<Ptr<pair<span<u8>, T>>>,
    mut __comp: FirstLessThan<T>,
) where
    unique_ptr_2<pair<span<u8>, T>, __temporary_buffer_deleter<pair<span<u8>, T>>>: rt::Destroy,
    __wrap_iter<Ptr<pair<span<u8>, T>>>: BufferedInplaceMerge<FirstLessThan<T>, span<u8>, T> + IterSwap,
{
    __inplace_merge(__first, __middle, __last, __comp.p());
}

#[inline]
pub unsafe fn iter_swap<T: Copy>(__a: Ptr<T>, __b: Ptr<T>) { swap_mut(__a, __b); }

#[inline]
pub unsafe fn iter_swap_deque_iterator<T: Copy>(__a: __deque_iterator<Ptr<T>>, __b: __deque_iterator<Ptr<T>>) {
    swap_mut(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_wrap_iter<T: Copy>(__a: __wrap_iter<Ptr<T>>, __b: __wrap_iter<Ptr<T>>) {
    swap_mut::<T>(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_ptr<T: Copy, U: Copy>(__a: __wrap_iter<Ptr<pair<T, U>>>, __b: __wrap_iter<Ptr<pair<T, U>>>) {
    swap(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_string_wrap_iter(__a: __wrap_iter<Ptr<string>>, __b: __wrap_iter<Ptr<string>>) {
    crate::lib::string::swap(__a.deref(), __b.deref());
}

#[inline]
pub unsafe fn iter_swap_ptr_2<T: Copy, U: Copy, V: Copy>(__a: Ptr<T>, __b: Ptr<T>)
where
    Ptr<T>: Swap<U, V>,
{
    <Ptr<T> as Swap<U, V>>::swap(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_string_ptr<T: Copy>(__a: Ptr<pair<string, Ptr<T>>>, __b: Ptr<pair<string, Ptr<T>>>) {
    swap_string(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_string(__a: Ptr<string>, __b: Ptr<string>) { crate::lib::string::swap(__a, __b); }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn iter_swap_unaligned_slot<T: Copy>(__a: UnalignedSlot<T>, __b: UnalignedSlot<T>) {
    slots::swap(__a.deref(), __b.deref());
}

pub trait Swap<_T1, _T2>: Sized {
    unsafe fn swap(__x: Self, __y: Self);
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<FastIterateArrayEntry> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<FastIterateArrayEntry>);
rt::forward!(Ptr<bool> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<bool>);

impl IterSwap for Ptr<i8> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap::<i8>(__a, __b) }
}

impl<T: Copy> IterSwap for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap::<Ptr<T>>(__a, __b) }
}

rt::forward!(Ptr<f64> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<f64>);
rt::forward!(Ptr<f32> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<f32>);
rt::forward!(Ptr<i32> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<i32>);
rt::forward!(Ptr<isize> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<isize>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IndexValue<i32>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<IndexValue<i32>>);
rt::forward!(Ptr<i16> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<i16>);
rt::forward!(Ptr<u8> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<u8>);
rt::forward!(Ptr<u32> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<u32>);
rt::forward!(Ptr<usize> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<usize>);
rt::forward!(Ptr<u16> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SnapshotScopeId> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<SnapshotScopeId>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BuiltinDensitySlot> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<BuiltinDensitySlot>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CoverageBlock> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Handle_2<String>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<Handle_2<String>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NumberFormatSpan> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ObjectStatsObjectData> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<ObjectStatsObjectData>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TaggedObject> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<RpoNumber> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<RpoNumber>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<UseInterval> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<UseInterval>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Variable> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<Variable>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<OpIndex> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<OpIndex>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> IterSwap for Ptr<SnapshotTableSnapshot<T, U>> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap::<SnapshotTableSnapshot<T, U>>(__a, __b) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<SwitchOpCase> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<SwitchOpCase>);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ObjectSlotKind> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<ObjectSlotKind>);
#[cfg(feature = "testing")]
rt::forward!(Ptr<InstructionStatisticsEntry> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<InstructionStatisticsEntry>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LiftoffStackSlotsSlot> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap::<LiftoffStackSlotsSlot>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<StateTransition> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_state_transition);

impl<T: Copy> IterSwap for __deque_iterator<Ptr<T>> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_deque_iterator::<T>(__a, __b) }
}

impl<T: Copy> IterSwap for __wrap_iter<Ptr<Ptr<T>>> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_wrap_iter::<Ptr<T>>(__a, __b) }
}

rt::forward!(__wrap_iter<Ptr<f64>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_wrap_iter::<f64>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<RegexpDFAEdge>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_wrap_iter::<RegexpDFAEdge>);
rt::forward!(__wrap_iter<Ptr<i32>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_wrap_iter::<i32>);
rt::forward!(__wrap_iter<Ptr<isize>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_wrap_iter::<isize>);
#[cfg(feature = "testing")]
rt::forward!(__wrap_iter<Ptr<EditType>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_wrap_iter::<EditType>);
rt::forward!(__wrap_iter<Ptr<u8>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_wrap_iter::<u8>);
rt::forward!(__wrap_iter<Ptr<u32>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_wrap_iter::<u32>);
rt::forward!(__wrap_iter<Ptr<usize>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_wrap_iter::<usize>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<AllocatedOperand>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_wrap_iter::<AllocatedOperand>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<CaseInfo>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_wrap_iter::<CaseInfo>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<WasmExport>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_wrap_iter::<WasmExport>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<FuzzTestFuzzerImplInput>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_fuzz_test_fuzzer_impl_input);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<Ptr<builder::Variable>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_variable);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_ptr::<BuilderSlot, Ptr<Statement>>);
rt::forward!(WrapIterU8Span as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_ptr::<span<u8>, span<u8>>);
rt::forward!(__wrap_iter<Ptr<pair<usize, i32>>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_ptr::<usize, i32>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<PairU8SpanDomainDispatcher>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_u8);

impl IterSwap for __wrap_iter<Ptr<string>> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_string_wrap_iter(__a, __b) }
}

rt::forward!(Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_ptr_2::<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>, Ptr<rt::c_void>, Ptr<rt::c_void>>);

impl<T: Copy> IterSwap for Ptr<pair<i32, T>> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_ptr_2::<pair<i32, T>, i32, T>(__a, __b) }
}

rt::forward!(Ptr<pair<u32, u32>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_ptr_2::<pair<u32, u32>, u32, u32>);

impl<T: Copy> IterSwap for Ptr<pair<usize, T>> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_ptr_2::<pair<usize, T>, usize, T>(__a, __b) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_ptr_2::<unique_ptr<WasmCode, default_delete<WasmCode>>, WasmCode, default_delete<WasmCode>>);

impl<T: Copy> IterSwap for Ptr<pair<string, Ptr<T>>> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_string_ptr::<T>(__a, __b) }
}

impl IterSwap for Ptr<string> {
    #[inline(always)]
    unsafe fn iter_swap(__a: Self, __b: Self) { iter_swap_string(__a, __b) }
}

#[cfg(feature = "redline")]
rt::forward!(Ptr<vector<usize, allocator<usize>>> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_usize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SharedFunctionInfoAndCount> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_shared_function_info_and_count);
#[cfg(feature = "v8")]
rt::forward!(AtomicSlot as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_atomic_slot);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BreakLocation> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_break_location);
#[cfg(feature = "v8")]
rt::forward!(Ptr<FrameSummary> as IterSwap: iter_swap(__a: Self, __b: Self) = iter_swap_frame_summary);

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
    pub unsafe fn advance<_Iter: Copy, T: Copy>(__iter: Ptr<_Iter>, __count: isize)
    where
        Ptr<_Iter>: Advance<T>,
    {
        advance::<_, T>(__iter, __count);
    }

    /// distance
    #[inline]
    pub unsafe fn distance<_Iter: Copy>(__first: _Iter, __last: _Iter) -> isize
    where
        _Iter: Distance,
    {
        distance(__first, __last)
    }

    /// iter_move
    #[inline]
    pub unsafe fn __iter_move<T: Copy>(__i: Ptr<T>) -> Ptr<T> { __i }

    #[inline]
    pub unsafe fn __iter_move_3<T: Copy>(__i: __deque_iterator<Ptr<T>>) -> Ptr<Ptr<T>> { __i.deref() }

    #[inline]
    pub unsafe fn __iter_move_2<T: Copy>(__i: __wrap_iter<Ptr<T>>) -> Ptr<T> { __i.deref() }

    #[inline]
    pub unsafe fn __iter_move_reverse_iterator_ref<T: Copy, U: Copy>(__i: reverse_iterator<T>) -> Ptr<U>
    where
        reverse_iterator<T>: Deref<U>,
    {
        <reverse_iterator<T> as Deref<U>>::deref(&__i)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __iter_move_4(__i: AtomicSlot) -> AtomicSlotReference { __i.deref() }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __iter_move_5<T: Copy>(__i: UnalignedSlot<T>) -> UnalignedSlotReference<T> { __i.deref() }

    /// iter_swap
    #[inline]
    pub unsafe fn iter_swap<T: Copy>(__a: T, __b: T)
    where
        T: IterSwap,
    {
        <T as IterSwap>::iter_swap(__a, __b);
    }

    /// next
    #[inline]
    pub unsafe fn next<_Iterator: Copy>(p1: _Iterator, __last: _Iterator) -> _Iterator { __last }

    #[inline]
    pub unsafe fn next_mut<T: Copy>(__it: T, __n: isize) -> T
    where
        Ptr<T>: Advance<random_access_iterator_tag>,
    {
        next::<_, random_access_iterator_tag>(__it, __n)
    }

    /// prev
    #[inline]
    pub unsafe fn prev<T: Copy>(__iter: T, __n: isize) -> T
    where
        Ptr<T>: Advance<random_access_iterator_tag>,
    {
        prev_with_n::<_, random_access_iterator_tag>(__iter, __n)
    }

    #[inline]
    pub unsafe fn __advance_to<_Iter: Copy>(__first: Ptr<_Iter>, __last: _Iter) { *__first.m() = __last; }

    /// advance with sentinel, a la std::ranges::advance
    #[inline]
    pub unsafe fn __advance_to_isize<_Iter: Copy, T: Copy, U: Copy>(
        __iter: Ptr<_Iter>,
        __count: isize,
        __sentinel: T,
    ) -> isize
    where
        Self: AdvanceTo<_Iter, T, U>,
    {
        <Self as AdvanceTo<_Iter, T, U>>::__advance_to(__iter, __count, __sentinel, rt::zeroed::<U>())
    }
}

pub trait IterSwap: Sized {
    unsafe fn iter_swap(__a: Self, __b: Self);
}

pub trait AdvanceTo<_BiDirIter, T, U>: Sized {
    unsafe fn __advance_to(__iter: Ptr<_BiDirIter>, __count: isize, __sentinel: T, p4: U) -> isize;
}

#[cfg(feature = "unittests")]
rt::forward!(IterOpsClassicAlgPolicy as AdvanceTo<__tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>, Ptr<__tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>>, bidirectional_iterator_tag>: __advance_to(__iter: Ptr<__tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>>, __count: isize, __sentinel: Ptr<__tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>>, p4: bidirectional_iterator_tag) -> isize = Self::__advance_to_usize);
#[cfg(feature = "redline")]
rt::forward!(IterOpsClassicAlgPolicy as AdvanceTo<__wrap_iter<Ptr<u32>>, __wrap_iter<Ptr<u32>>, random_access_iterator_tag>: __advance_to(__iter: Ptr<__wrap_iter<Ptr<u32>>>, __count: isize, __sentinel: __wrap_iter<Ptr<u32>>, p4: random_access_iterator_tag) -> isize = Self::__advance_to_u32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u16> as LexicographicalCompare: lexicographical_compare(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __comp: LessVoid) -> bool = crate::src::copies::lib::algorithm::lexicographical_compare);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<i8>> as LexicographicalCompare: lexicographical_compare(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __comp: LessVoid) -> bool = crate::test_::unittests::copies::lib::algorithm::lexicographical_compare);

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

/// Fast path for random access iterators which computes the number of loop iterations up-front and
/// then skips the iterator comparisons inside the loop.
#[inline]
pub unsafe fn __lexicographical_compare_three_way_fast_path<T: Copy>(
    __first1: __wrap_iter<Ptr<T>>,
    __last1: __wrap_iter<Ptr<T>>,
    __first2: __wrap_iter<Ptr<T>>,
    __last2: __wrap_iter<Ptr<T>>,
    __comp: Ptr<Closure>,
) -> strong_ordering
where
    Closure: CallVoid<T>,
{
    let len1 = sub_wrap_iter(__last1, __first1);
    let len2 = sub_wrap_iter(__last2, __first2);
    let min_len = len1.min(len2);
    for _ in 0..min_len {
        let c = <Closure as CallVoid<T>>::call(&__comp, *__first1.deref(), *__first2.deref());
        if !eq_strong_ordering_2(c, CmpUnspecifiedParam { _empty: 0 }) {
            return c;
        }
        __first1.inc();
        __first2.inc();
    }
    if len1 < len2 {
        strong_ordering::LESS
    } else if len1 > len2 {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

pub trait CallVoid<_Tp>: Sized {
    unsafe fn call(&self, __t: _Tp, __u: _Tp) -> strong_ordering;
}

#[inline]
pub unsafe fn lexicographical_compare_three_way<T: Copy>(
    __first1: __wrap_iter<Ptr<T>>,
    __last1: __wrap_iter<Ptr<T>>,
    __first2: __wrap_iter<Ptr<T>>,
    __last2: __wrap_iter<Ptr<T>>,
    mut __comp: Closure,
) -> strong_ordering
where
    Closure: CallVoid<T>,
{
    let wrapped_comp_ref = __comp.p();
    __lexicographical_compare_three_way_fast_path(__first1, __last1, __first2, __last2, wrapped_comp_ref)
}

#[inline]
pub unsafe fn __lower_bound_bisecting_2<_Type: Copy, _Comp: Copy>(
    mut __first: Ptr<_Type>,
    __value: Ptr<_Type>,
    mut __len: isize,
    __comp: Ptr<_Comp>,
    __proj: Ptr<__identity>,
) -> Ptr<_Type>
where
    _Comp: InvokeGetArgumentValuesAsTupleClosure<
            _Type,
            _Type,
            bool,
            Ptr<_Comp>,
            Ptr<_Type>,
            Ptr<_Type>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
        >,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if <_Comp as InvokeGetArgumentValuesAsTupleClosure<
            _Type,
            _Type,
            bool,
            Ptr<_Comp>,
            Ptr<_Type>,
            Ptr<_Type>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
        >>::__invoke(*__comp, *__invoke_identity(*__proj, m), *__value)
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
pub unsafe fn __lower_bound_bisecting_4<_Type: Copy, T: Copy>(
    mut __first: Ptr<T>,
    __value: Ptr<_Type>,
    mut __len: isize,
    __comp: impl Fn(T, _Type) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> Ptr<T>
where
    T: InvokeTargetFlagEntry<_Type, Ptr<T>, Ptr<_Type>>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if <T as InvokeTargetFlagEntry<_Type, Ptr<T>, Ptr<_Type>>>::__invoke(
            __comp,
            *__invoke_identity(*__proj, m),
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
pub unsafe fn __lower_bound_bisecting_5<_Type: Copy, T: Copy>(
    mut __first: Ptr<T>,
    __value: Ptr<_Type>,
    mut __len: isize,
    __comp: impl Fn(Ptr<T>, _Type) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> Ptr<T> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if __invoke_closure(__comp, __invoke_identity(*__proj, m), *__value) {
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
pub unsafe fn __lower_bound_bisecting<_Type: Copy, _Comp: Copy, T: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    __value: Ptr<_Type>,
    mut __len: isize,
    __comp: Ptr<_Comp>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<T>>
where
    Ptr<_Comp>: InvokeU8<T, _Type, Ptr<T>, Ptr<_Type>>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if <Ptr<_Comp> as InvokeU8<T, _Type, Ptr<T>, Ptr<_Type>>>::__invoke(
            __comp,
            __invoke_identity(*__proj, m.deref()),
            __value,
        ) {
            __first = *m.inc();
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_void<_Type: Copy>(
    mut __first: __wrap_iter<Ptr<_Type>>,
    __value: Ptr<_Type>,
    mut __len: isize,
    __comp: Ptr<LessVoid>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<_Type>>
where
    LessVoid: CallWithLhs<_Type, _Type>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if __invoke_void(*__comp, *__invoke_identity(*__proj, m.deref()), *__value) {
            __first = *m.inc();
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_wrap_iter_2<_Type: Copy, _Comp: Copy>(
    mut __first: __wrap_iter<Ptr<_Type>>,
    __value: Ptr<_Type>,
    mut __len: isize,
    __comp: Ptr<_Comp>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<_Type>>
where
    _Comp: InvokeEqualTo<Ptr<_Type>, Ptr<_Type>, Ptr<_Comp>, Ptr<_Type>, Ptr<_Type>>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if <_Comp as InvokeEqualTo<Ptr<_Type>, Ptr<_Type>, Ptr<_Comp>, Ptr<_Type>, Ptr<_Type>>>::__invoke(
            *__comp,
            __invoke_identity(*__proj, m.deref()),
            __value,
        ) {
            __first = *m.inc();
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_wrap_iter_3<_Type: Copy, T: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    __value: Ptr<_Type>,
    mut __len: isize,
    __comp: impl Fn(Ptr<T>, _Type) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<T>> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if __invoke_closure(__comp, __invoke_identity(*__proj, m.deref()), *__value) {
            __first = *m.inc();
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_wrap_iter_4<_Type: Copy, T: Copy, U: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    __value: Ptr<_Type>,
    mut __len: isize,
    __comp: impl Fn(T, U) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<T>>
where
    T: InvokeU32<U, _Type, Ptr<T>, Ptr<_Type>>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if <T as InvokeU32<U, _Type, Ptr<T>, Ptr<_Type>>>::__invoke(
            __comp,
            *__invoke_identity(*__proj, m.deref()),
            *__value,
        ) {
            __first = *m.inc();
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_wrap_iter<_Type: Copy, _Comp: Copy>(
    mut __first: __wrap_iter<Ptr<_Type>>,
    __value: Ptr<_Type>,
    mut __len: isize,
    __comp: Ptr<_Comp>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<_Type>>
where
    Ptr<_Comp>: InvokeOnAddedClosure<_Type, _Type, Ptr<_Type>, Ptr<_Type>>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if <Ptr<_Comp> as InvokeOnAddedClosure<_Type, _Type, Ptr<_Type>, Ptr<_Type>>>::__invoke(
            __comp,
            *__invoke_identity(*__proj, m.deref()),
            *__value,
        ) {
            __first = *m.inc();
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_3<_Type: Copy, _Comp: Copy>(
    mut __first: Ptr<_Type>,
    __value: Ptr<_Type>,
    mut __len: isize,
    __comp: Ptr<_Comp>,
    __proj: Ptr<__identity>,
) -> Ptr<_Type>
where
    Ptr<_Comp>: InvokeFlushNodesToBlockClosure<_Type, Ptr<_Type>>,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if <Ptr<_Comp> as InvokeFlushNodesToBlockClosure<_Type, Ptr<_Type>>>::__invoke(
            __comp,
            *__invoke_identity(*__proj, m),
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
    mut __first: Ptr<Ptr<Tree>>,
    __value: Ptr<Ptr<Tree>>,
    mut __len: isize,
    __comp: Ptr<StableSortClosure<T>>,
    __proj: Ptr<__identity>,
) -> Ptr<Ptr<Tree>>
where
    StableSortClosure<T>: CallWithValueAndValue,
{
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if __invoke_stable_sort_closure(__comp, __invoke_identity(*__proj, m), __value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

pub trait InvokeOnAddedClosure<T, U, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> bool;
}

pub trait InvokeTargetFlagEntry<T, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: impl Fn(Self, T) -> bool + Copy, __args_2: Self, __args_3: T) -> bool;
}

pub trait InvokeU8<T, U, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2) -> bool;
}

pub trait InvokeFlushNodesToBlockClosure<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> bool;
}

pub trait InvokeU32<T, U, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: impl Fn(Self, T) -> bool + Copy, __args_2: Self, __args_3: U) -> bool;
}

pub trait InvokeGetArgumentValuesAsTupleClosure<
    T,
    U,
    V,
    _Args0,
    _Args1,
    _Args2,
    W,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
>: Sized
{
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> V;
}

#[cfg(feature = "v8")]
rt::forward!(LookupReturnIterator as LowerBoundBisecting<i32, LessVoid>: __lower_bound_bisecting(__first: Self, __value: Ptr<i32>, __len: isize, __comp: Ptr<LessVoid>, __proj: Ptr<__identity>) -> Self = crate::src::copies::lib::algorithm::__lower_bound_bisecting_void);

impl<T: Copy> LowerBoundBisecting<T, LessVoid> for Ptr<T>
where
    LessVoid: CallWithLhs<T, T>,
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: Self,
        __len: isize,
        __comp: Ptr<LessVoid>,
        __proj: Ptr<__identity>,
    ) -> Self {
        __lower_bound_bisecting_2::<T, LessVoid>(__first, __value, __len, __comp, __proj)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> LowerBoundBisecting<Ptr<T>, LiveRangeOrdering> for Ptr<Ptr<T>>
where
    LiveRangeOrdering: InvokeGetArgumentValuesAsTupleClosure<
            Ptr<T>,
            Ptr<T>,
            bool,
            Ptr<LiveRangeOrdering>,
            Self,
            Self,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
        >,
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: Self,
        __len: isize,
        __comp: Ptr<LiveRangeOrdering>,
        __proj: Ptr<__identity>,
    ) -> Self {
        __lower_bound_bisecting_2::<Ptr<T>, LiveRangeOrdering>(__first, __value, __len, __comp, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as LowerBoundBisectingU8<usize, u32, usize>: __lower_bound_bisecting(__first: Self, __value: Ptr<usize>, __len: isize, __comp: impl Fn(u32, usize) -> bool + Copy, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_4::<usize, u32>);

#[cfg(feature = "v8")]
impl<T: Copy> LowerBoundBisectingU8<LifetimePosition, T, LifetimePosition> for Ptr<T>
where
    T: InvokeTargetFlagEntry<LifetimePosition, Self, Ptr<LifetimePosition>>,
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: Ptr<LifetimePosition>,
        __len: isize,
        __comp: impl Fn(T, LifetimePosition) -> bool + Copy,
        __proj: Ptr<__identity>,
    ) -> Self {
        __lower_bound_bisecting_4::<LifetimePosition, T>(__first, __value, __len, __comp, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<TrappingInstructionData> as LowerBoundBisecting<TrappingInstructionData, Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>>: __lower_bound_bisecting(__first: Self, __value: Self, __len: isize, __comp: Ptr<Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>>, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<DeserializerDescriptorField> as LowerBoundBisectingU8<span<i8>, Ptr<DeserializerDescriptorField>, span<i8>>: __lower_bound_bisecting(__first: Self, __value: Ptr<span<i8>>, __len: isize, __comp: impl Fn(Ptr<DeserializerDescriptorField>, span<i8>) -> bool + Copy, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_5::<span<i8>, DeserializerDescriptorField>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Flag> as LowerBoundBisectingU8<Ptr<rt::c_void>, Ptr<Flag>, Ptr<rt::c_void>>: __lower_bound_bisecting(__first: Self, __value: Ptr<Ptr<rt::c_void>>, __len: isize, __comp: impl Fn(Ptr<Flag>, Ptr<rt::c_void>) -> bool + Copy, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_5::<Ptr<rt::c_void>, Flag>);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<StateTransition>> as LowerBoundBisecting<vector<i16, allocator<i16>>, NextStateClosure>: __lower_bound_bisecting(__first: Self, __value: Ptr<vector<i16, allocator<i16>>>, __len: isize, __comp: Ptr<NextStateClosure>, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting::<vector<i16, allocator<i16>>, NextStateClosure, StateTransition>);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>> as LowerBoundBisecting<pair<BuilderSlot, Ptr<Statement>>, ExploreMutatorMutateClosure>: __lower_bound_bisecting(__first: Self, __value: Ptr<pair<BuilderSlot, Ptr<Statement>>>, __len: isize, __comp: Ptr<ExploreMutatorMutateClosure>, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting::<pair<BuilderSlot, Ptr<Statement>>, ExploreMutatorMutateClosure, pair<BuilderSlot, Ptr<Statement>>>);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>> as LowerBoundBisecting<pair<BuilderSlot, Ptr<Statement>>, ProbingMutatorMutateClosure>: __lower_bound_bisecting(__first: Self, __value: Ptr<pair<BuilderSlot, Ptr<Statement>>>, __len: isize, __comp: Ptr<ProbingMutatorMutateClosure>, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting::<pair<BuilderSlot, Ptr<Statement>>, ProbingMutatorMutateClosure, pair<BuilderSlot, Ptr<Statement>>>);

#[cfg(feature = "v8")]
impl<T: Copy> LowerBoundBisecting<pair<span<u8>, T>, FirstLessThan<T>> for __wrap_iter<Ptr<pair<span<u8>, T>>> {
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: Ptr<pair<span<u8>, T>>,
        __len: isize,
        __comp: Ptr<FirstLessThan<T>>,
        __proj: Ptr<__identity>,
    ) -> Self {
        __lower_bound_bisecting::<pair<span<u8>, T>, FirstLessThan<T>, pair<span<u8>, T>>(
            __first, __value, __len, __comp, __proj,
        )
    }
}

impl<_Type: Copy> LowerBoundBisecting<_Type, LessVoid> for __wrap_iter<Ptr<_Type>>
where
    LessVoid: CallWithLhs<_Type, _Type>,
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: Ptr<_Type>,
        __len: isize,
        __comp: Ptr<LessVoid>,
        __proj: Ptr<__identity>,
    ) -> Self {
        __lower_bound_bisecting_void::<_Type>(__first, __value, __len, __comp, __proj)
    }
}

rt::forward!(__wrap_iter<Ptr<pair<i32, i32>>> as LowerBoundBisecting<pair<i32, i32>, Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>>: __lower_bound_bisecting(__first: Self, __value: Ptr<pair<i32, i32>>, __len: isize, __comp: Ptr<Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>>, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_wrap_iter_2::<pair<i32, i32>, Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<wasm_debug::DebugSideTableEntry>> as LowerBoundBisecting<wasm_debug::DebugSideTableEntry, EntryPositionLess>: __lower_bound_bisecting(__first: Self, __value: Ptr<wasm_debug::DebugSideTableEntry>, __len: isize, __comp: Ptr<EntryPositionLess>, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_wrap_iter_2::<wasm_debug::DebugSideTableEntry, EntryPositionLess>);

impl<T: Copy> LowerBoundBisectingU8<span<u8>, Ptr<pair<span<u8>, T>>, span<u8>>
    for __wrap_iter<Ptr<pair<span<u8>, T>>>
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: Ptr<span<u8>>,
        __len: isize,
        __comp: impl Fn(Ptr<pair<span<u8>, T>>, span<u8>) -> bool + Copy,
        __proj: Ptr<__identity>,
    ) -> Self {
        __lower_bound_bisecting_wrap_iter_3::<span<u8>, pair<span<u8>, T>>(__first, __value, __len, __comp, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<EntryValue>> as LowerBoundBisectingU8<i32, Ptr<EntryValue>, i32>: __lower_bound_bisecting(__first: Self, __value: Ptr<i32>, __len: isize, __comp: impl Fn(Ptr<EntryValue>, i32) -> bool + Copy, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_wrap_iter_3::<i32, EntryValue>);

impl LowerBoundBisectingU8<pair<u32, i32>, pair<u32, u32>, pair<u32, u32>> for __wrap_iter<Ptr<pair<u32, u32>>> {
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: Ptr<pair<u32, i32>>,
        __len: isize,
        __comp: impl Fn(pair<u32, u32>, pair<u32, u32>) -> bool + Copy,
        __proj: Ptr<__identity>,
    ) -> Self {
        __lower_bound_bisecting_wrap_iter_4::<pair<u32, i32>, pair<u32, u32>, pair<u32, u32>>(
            __first, __value, __len, __comp, __proj,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<SpillSlotInfo>> as LowerBoundBisectingU8<u32, SpillSlotInfo, u32>: __lower_bound_bisecting(__first: Self, __value: Ptr<u32>, __len: isize, __comp: impl Fn(SpillSlotInfo, u32) -> bool + Copy, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_wrap_iter_4::<u32, SpillSlotInfo, u32>);
#[cfg(feature = "testing")]
rt::forward!(__wrap_iter<Ptr<Ptr<TestInfo>>> as LowerBoundBisecting<Ptr<TestInfo>, TestSuiteRunClosure>: __lower_bound_bisecting(__first: Self, __value: Ptr<Ptr<TestInfo>>, __len: isize, __comp: Ptr<TestSuiteRunClosure>, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_wrap_iter::<Ptr<TestInfo>, TestSuiteRunClosure>);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<Ptr<u32>> as LowerBoundBisecting<u32, OnAddedClosure>: __lower_bound_bisecting(__first: Self, __value: Ptr<u32>, __len: isize, __comp: Ptr<OnAddedClosure>, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_wrap_iter::<u32, OnAddedClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<CaseInfo>> as LowerBoundBisecting<CaseInfo, CasesSortedByValueClosure>: __lower_bound_bisecting(__first: Self, __value: Ptr<CaseInfo>, __len: isize, __comp: Ptr<CasesSortedByValueClosure>, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_wrap_iter::<CaseInfo, CasesSortedByValueClosure>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<WasmExport>> as LowerBoundBisecting<WasmExport, DecodeExportSectionClosure>: __lower_bound_bisecting(__first: Self, __value: Ptr<WasmExport>, __len: isize, __comp: Ptr<DecodeExportSectionClosure>, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_wrap_iter::<WasmExport, DecodeExportSectionClosure>);

#[cfg(feature = "v8")]
impl<T: Copy> LowerBoundBisecting<pair<i32, Ptr<maglev_ir::Node>>, FlushNodesToBlockClosure<T>>
    for Ptr<pair<i32, Ptr<maglev_ir::Node>>>
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: Self,
        __len: isize,
        __comp: Ptr<FlushNodesToBlockClosure<T>>,
        __proj: Ptr<__identity>,
    ) -> Self {
        __lower_bound_bisecting_3::<pair<i32, Ptr<maglev_ir::Node>>, FlushNodesToBlockClosure<T>>(
            __first, __value, __len, __comp, __proj,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<SwitchOpCase> as LowerBoundBisecting<SwitchOpCase, ReduceInputGraphBranchClosure>: __lower_bound_bisecting(__first: Self, __value: Self, __len: isize, __comp: Ptr<ReduceInputGraphBranchClosure>, __proj: Ptr<__identity>) -> Self = __lower_bound_bisecting_3::<SwitchOpCase, ReduceInputGraphBranchClosure>);

#[cfg(feature = "v8")]
impl<T: Copy> LowerBoundBisecting<Ptr<Tree>, StableSortClosure<T>> for Ptr<Ptr<Tree>>
where
    StableSortClosure<T>: CallWithValueAndValue,
{
    #[inline(always)]
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: Self,
        __len: isize,
        __comp: Ptr<StableSortClosure<T>>,
        __proj: Ptr<__identity>,
    ) -> Self {
        __lower_bound_bisecting_stable_sort_closure::<T>(__first, __value, __len, __comp, __proj)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<LoopInfo> as LowerBoundBisectingLoopInfo<UpperBoundCallClosure>: __lower_bound_bisecting(__first: Self, __value: Ptr<i32>, __len: isize, __comp: Ptr<UpperBoundCallClosure>, __proj: Ptr<rt::MemberFn>) -> Self = __lower_bound_bisecting_call_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LoopInfo> as LowerBoundBisectingLoopInfo<RangesLess>: __lower_bound_bisecting(__first: Self, __value: Ptr<i32>, __len: isize, __comp: Ptr<RangesLess>, __proj: Ptr<rt::MemberFn>) -> Self = __lower_bound_bisecting_less);

pub trait LowerBoundBisecting<_Type, _Comp>: Sized {
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: Ptr<_Type>,
        __len: isize,
        __comp: Ptr<_Comp>,
        __proj: Ptr<__identity>,
    ) -> Self;
}

pub trait LowerBoundBisectingU8<_Type, T, U>: Sized {
    unsafe fn __lower_bound_bisecting(
        __first: Self,
        __value: Ptr<_Type>,
        __len: isize,
        __comp: impl Fn(T, U) -> bool + Copy,
        __proj: Ptr<__identity>,
    ) -> Self;
}

#[cfg(feature = "v8")]
pub trait LowerBoundBisectingLoopInfo<_Comp>: Sized {
    unsafe fn __lower_bound_bisecting(
        __first: Ptr<LoopInfo>,
        __value: Ptr<i32>,
        __len: isize,
        __comp: Ptr<_Comp>,
        __proj: Ptr<rt::MemberFn>,
    ) -> Ptr<LoopInfo>;
}

#[inline]
pub unsafe fn __lower_bound<_ForwardIterator: Copy, _Type: Copy, _Comp: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: Ptr<_Type>,
    __comp: Ptr<_Comp>,
    __proj: Ptr<__identity>,
) -> _ForwardIterator
where
    _ForwardIterator: Distance + LowerBoundBisecting<_Type, _Comp>,
{
    let dist = IterOpsClassicAlgPolicy::distance(__first, __last);
    <_ForwardIterator as LowerBoundBisecting<_Type, _Comp>>::__lower_bound_bisecting(
        __first, __value, dist, __comp, __proj,
    )
}

#[inline]
pub unsafe fn __lower_bound_closure<_ForwardIterator: Copy, _Type: Copy, T: Copy, U: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: Ptr<_Type>,
    __comp: impl Fn(T, U) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> _ForwardIterator
where
    _ForwardIterator: Distance + LowerBoundBisectingU8<_Type, T, U>,
{
    let dist = IterOpsClassicAlgPolicy::distance(__first, __last);
    <_ForwardIterator as LowerBoundBisectingU8<_Type, T, U>>::__lower_bound_bisecting(
        __first, __value, dist, __comp, __proj,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __lower_bound_i32<_Comp: Copy>(
    __first: Ptr<LoopInfo>,
    __last: Ptr<LoopInfo>,
    __value: Ptr<i32>,
    __comp: Ptr<_Comp>,
    __proj: Ptr<rt::MemberFn>,
) -> Ptr<LoopInfo>
where
    Ptr<LoopInfo>: LowerBoundBisectingLoopInfo<_Comp>,
{
    let dist = IterOpsRangeAlgPolicy::DISTANCE.call_loop_info(__first, __last);
    <Ptr<LoopInfo> as LowerBoundBisectingLoopInfo<_Comp>>::__lower_bound_bisecting(
        __first, __value, dist, __comp, __proj,
    )
}

#[inline]
pub unsafe fn lower_bound_with_comp<_ForwardIterator: Copy, _Tp: Copy, _Compare: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: Ptr<_Tp>,
    mut __comp: _Compare,
) -> _ForwardIterator
where
    _ForwardIterator: Distance + LowerBoundBisecting<_Tp, _Compare>,
{
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound(__first, __last, __value, __comp.p(), proj.p())
}

#[inline]
pub unsafe fn lower_bound_with_comp_ref<_ForwardIterator: Copy, _Tp: Copy, T: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: Ptr<_Tp>,
    __comp: Ptr<T>,
) -> _ForwardIterator
where
    _ForwardIterator: Distance + LowerBoundBisecting<_Tp, T>,
{
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound(__first, __last, __value, __comp, proj.p())
}

#[inline]
pub unsafe fn lower_bound_with_comp_2<_ForwardIterator: Copy, _Tp: Copy, T: Copy, U: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: Ptr<_Tp>,
    __comp: impl Fn(T, U) -> bool + Copy,
) -> _ForwardIterator
where
    _ForwardIterator: Distance + LowerBoundBisectingU8<_Tp, T, U>,
{
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_closure(__first, __last, __value, __comp, proj.p())
}

#[inline]
pub unsafe fn lower_bound<_ForwardIterator: Copy, _Tp: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: Ptr<_Tp>,
) -> _ForwardIterator
where
    _ForwardIterator: Distance + LowerBoundBisecting<_Tp, LessVoid>,
{
    lower_bound_with_comp::<_, _, LessVoid>(__first, __last, __value, rt::zeroed!(LessVoid))
}

#[inline]
pub unsafe fn __make_heap_ptr<T: Copy, U: Copy>(__first: Ptr<T>, __last: Ptr<T>, __comp: impl Fn(U, U) -> bool + Copy)
where
    Ptr<T>: SiftDownTunable<U>,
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
            <Ptr<T> as SiftDownTunable<U>>::__sift_down(__first, __comp_ref, sift_down_n, start);
            start -= 1;
        }
    }
}

#[inline]
pub unsafe fn __make_heap<T: Copy, U: Copy>(__first: Ptr<T>, __last: Ptr<T>, __comp: Ptr<U>)
where
    Ptr<T>: SiftDown<U>,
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
            <Ptr<T> as SiftDown<U>>::__sift_down(__first, comp_ref, sift_down_n, start);
            start -= 1;
        }
    }
}

#[inline]
pub unsafe fn __make_heap_ptr_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) {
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
            __sift_down_deque_iterator(__first, __comp_ref, sift_down_n, start);
            start -= 1;
        }
    }
}

#[inline]
pub unsafe fn __make_heap_ptr_2<T: Copy, U: Copy>(__first: Ptr<T>, __last: Ptr<T>, __comp: impl Fn(U, U) -> bool + Copy)
where
    Ptr<T>: SiftDownI32<U> + SiftUpTunable<U>,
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
            <Ptr<T> as SiftDownI32<U>>::__sift_down(__first, __comp_ref, sift_down_n, start);
            start -= 1;
        }
        <Ptr<T> as SiftUpTunable<U>>::__sift_up(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_ref<T: Copy, U: Copy>(__first: Ptr<T>, __last: Ptr<T>, __comp: Ptr<U>)
where
    Ptr<T>: SiftDownF64<U> + SiftUp<U>,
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
            <Ptr<T> as SiftDownF64<U>>::__sift_down(__first, comp_ref, sift_down_n, start);
            start -= 1;
        }
        <Ptr<T> as SiftUp<U>>::__sift_up(__first, __last, __comp, n);
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __make_heap_ref_classic_alg_policy<T: Copy, U: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: Ptr<U>,
) where
    UnalignedSlot<T>: Sub + SiftDownF64UnalignedSlot<U> + SiftUpUnalignedSlot<U, N>,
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
        <UnalignedSlot<T> as SiftUpUnalignedSlot<U, N>>::__sift_up(__first, __last, __comp, n);
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __make_heap_enum_index_comparator<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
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
            __sift_down_ref_assume_both_children::<_, U>(__first, comp_ref, sift_down_n, start);
            start -= 1;
        }
        __sift_up_ref_enum_index_comparator::<_, U>(__first, __last, __comp, n);
    }
}

pub trait SiftUpTunable<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: impl Fn(T, T) -> bool + Copy, __len: isize);
}

pub trait SiftUp<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: Ptr<T>, __len: isize);
}

pub trait SiftUpUnalignedSlot<T, const N: usize>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: Ptr<T>, __len: i32);
}

pub trait SiftDownTunable<T>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: impl Fn(T, T) -> bool + Copy, __len: isize, __start: isize);
}

pub trait SiftDown<T>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: Ptr<T>, __len: isize, __start: isize);
}

pub trait SiftDownI32<T>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: impl Fn(T, T) -> bool + Copy, __len: isize, __start: isize);
}

pub trait SiftDownF64<T>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: Ptr<T>, __len: isize, __start: isize);
}

pub trait SiftDownF64UnalignedSlot<T>: Sized {
    unsafe fn __sift_down(__first: Self, __comp: Ptr<T>, __len: i32, __start: i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProjectedPred<_Pred, _Proj> {
    /// Can be a unary or a binary predicate.
    pub __pred: Ptr<_Pred>,
    pub __proj: Ptr<_Proj>,
}

impl<_Pred: Copy, _Proj: Copy> ProjectedPred<_Pred, _Proj> {
    #[inline]
    pub unsafe fn new(__pred_arg: Ptr<_Pred>, __proj_arg: Ptr<_Proj>) -> Self {
        Self { __pred: __pred_arg, __proj: __proj_arg }
    }
}

#[cfg(feature = "v8")]
rt::forward!(ProjectedPred<less<Ptr<ValueNode>>, isize> as CallWithLhsUsedNode<UsedNode, Ptr<UsedNode>>: call(&self, __lhs: Ptr<UsedNode>, __rhs: Ptr<UsedNode>) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(ProjectedPred<RangesLess, rt::MemberFn> as CallWithLhsUsedNode<LoopInfo, Ptr<LoopInfo>>: call(&self, __lhs: Ptr<LoopInfo>, __rhs: Ptr<LoopInfo>) -> bool = Self::call);

#[inline]
pub unsafe fn __make_projected<_Pred: Copy, _Proj: Copy>(
    __pred: Ptr<_Pred>,
    __proj: Ptr<_Proj>,
) -> ProjectedPred<_Pred, _Proj> {
    ProjectedPred::new(__pred, __proj)
}

#[inline]
pub unsafe fn max_with_comp<_Tp: Copy>(__a: Ptr<_Tp>, __b: Ptr<_Tp>, __comp: LessVoid) -> Ptr<_Tp>
where
    LessVoid: CallWithLhs<_Tp, _Tp>,
{
    if <LessVoid as CallWithLhs<_Tp, _Tp>>::call(&__comp, *__a, *__b) { __b } else { __a }
}

#[inline]
pub unsafe fn max<_Tp: Copy>(__a: Ptr<_Tp>, __b: Ptr<_Tp>) -> Ptr<_Tp>
where
    LessVoid: CallWithLhs<_Tp, _Tp>,
{
    max_with_comp(__a, __b, rt::zeroed!(LessVoid))
}

#[cfg(feature = "v8")]
pub trait CallWithValueAndValueAndValue: Sized {
    unsafe fn call(&self, l: Ptr<ScheduleGraphNode>, r: Ptr<ScheduleGraphNode>) -> bool;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __max_element<const N: u8, const M: u8>(
    mut __first: Ptr<Ptr<ScheduleGraphNode>>,
    __last: Ptr<Ptr<ScheduleGraphNode>>,
    __comp: Ptr<InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>>,
) -> Ptr<Ptr<ScheduleGraphNode>>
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
                &__comp, *__first, *i,
            ) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __max_element_2<T: Copy>(mut __first: Ptr<T>, __last: Ptr<T>, __comp: LessVoid) -> Ptr<T>
where
    LessVoid: CallWithLhs<T, T>,
{
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *__first, *i) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __max_element_ptr___wrap_iter<T: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __comp: LessVoid,
) -> __wrap_iter<Ptr<T>>
where
    LessVoid: CallWithLhs<T, T>,
{
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *__first.deref(), *i.deref()) {
                __first = i;
            }
        }
    }
    __first
}

#[cfg(feature = "redline")]
rt::forward!(MapConstIteratorUsizeString as MaxElementScheduleGraphNode<PrintAuditClosure, Ptr<PrintAuditClosure>>: __max_element(__first: Self, __last: Self, __comp: Ptr<PrintAuditClosure>) -> Self = algorithm::__max_element);

#[cfg(feature = "v8")]
impl<const N: u8, const M: u8>
    MaxElementScheduleGraphNode<
        InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>,
        Ptr<InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>>,
    > for Ptr<Ptr<ScheduleGraphNode>>
where
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>: CallWithValueAndValueAndValue,
{
    #[inline(always)]
    unsafe fn __max_element(
        __first: Self,
        __last: Self,
        __comp: Ptr<InstructionSchedulerSchedulingQueuePopBestCandidateClosure<N, M>>,
    ) -> Self {
        __max_element::<N, M>(__first, __last, __comp)
    }
}

impl<T: Copy> MaxElement for Ptr<T>
where
    LessVoid: CallWithLhs<T, T>,
{
    #[inline(always)]
    unsafe fn __max_element(__first: Self, __last: Self, __comp: LessVoid) -> Self {
        __max_element_2::<T>(__first, __last, __comp)
    }
}

impl<T: Copy> MaxElement for __wrap_iter<Ptr<T>>
where
    LessVoid: CallWithLhs<T, T>,
{
    #[inline(always)]
    unsafe fn __max_element(__first: Self, __last: Self, __comp: LessVoid) -> Self {
        __max_element_ptr___wrap_iter::<T>(__first, __last, __comp)
    }
}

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
    _ForwardIterator: MaxElementScheduleGraphNode<_Compare, Ptr<_Compare>>,
{
    <_ForwardIterator as MaxElementScheduleGraphNode<_Compare, Ptr<_Compare>>>::__max_element(
        __first,
        __last,
        __comp.p(),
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
pub unsafe fn min_with_comp<_Tp: Copy>(__a: Ptr<_Tp>, __b: Ptr<_Tp>, __comp: LessVoid) -> Ptr<_Tp>
where
    LessVoid: CallWithLhs<_Tp, _Tp>,
{
    if <LessVoid as CallWithLhs<_Tp, _Tp>>::call(&__comp, *__b, *__a) { __b } else { __a }
}

#[inline]
pub unsafe fn min<_Tp: Copy>(__a: Ptr<_Tp>, __b: Ptr<_Tp>) -> Ptr<_Tp>
where
    LessVoid: CallWithLhs<_Tp, _Tp>,
{
    min_with_comp(__a, __b, rt::zeroed!(LessVoid))
}

#[inline]
pub unsafe fn __min_element_with_proj_lookup_callable_closure<T: Copy>(
    mut __first: __wrap_iter<Ptr<usize>>,
    __last: __wrap_iter<Ptr<usize>>,
    __comp: Ptr<T>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<usize>>
where
    Ptr<T>: InvokeLookupCallableClosure,
{
    if eq_wrap_iter(__first, __last) {
        return __first;
    }
    let i = __first;
    while !{
        let p = i.inc();
        eq_wrap_iter(*p, __last)
    } {
        if rt::ok!(<Ptr<T> as InvokeLookupCallableClosure>::__invoke(
            __comp,
            *__invoke_identity::<usize>(*__proj, i.deref()),
            *__invoke_identity::<usize>(*__proj, __first.deref())
        )) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element_with_proj<_Proj: Copy, T: Copy, U: Copy, V: Copy>(
    mut __first: Ptr<T>,
    __last: Ptr<T>,
    __comp: U,
    __proj: _Proj,
) -> Ptr<T>
where
    U: InvokeGetArgumentValuesAsTupleClosure<T, T, bool, Ptr<V>, Ptr<T>, Ptr<T>, (), 0, 0, 0, 0, 0, 0>,
    _Proj: InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<_Proj>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>,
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
        if <U as InvokeGetArgumentValuesAsTupleClosure<T, T, bool, Ptr<V>, Ptr<T>, Ptr<T>, (), 0, 0, 0, 0, 0, 0>>::__invoke(__comp, *<_Proj as InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<_Proj>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>>::__invoke(__proj, i), *<_Proj as InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<_Proj>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>>::__invoke(__proj, __first)) {
            __first = i;
        }
    }
    __first
}

pub trait InvokeLookupCallableClosure: Sized {
    unsafe fn __invoke(__args: Self, __args_2: usize, __args_3: usize) -> bool;
}

impl<U: Copy, _Proj: Copy, T: Copy, T_2: Copy, V: Copy> MinElement<U, _Proj, T, V> for Ptr<T_2>
where
    U: InvokeGetArgumentValuesAsTupleClosure<T_2, T_2, bool, Ptr<V>, Self, Self, (), 0, 0, 0, 0, 0, 0>,
    _Proj: InvokeHashEqHash<Self, Self, Ptr<_Proj>, Self, (), (), (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn __min_element(__first: Self, __last: Self, __comp: U, __proj: _Proj) -> Self {
        __min_element_with_proj::<_Proj, T_2, U, V>(__first, __last, __comp, __proj)
    }
}

#[cfg(feature = "benchmarks")]
rt::forward!(__wrap_iter<Ptr<f64>> as MinElement<LessVoid, __identity, Ptr<LessVoid>, ()>: __min_element(__first: Self, __last: Self, __comp: LessVoid, __proj: __identity) -> Self = crate::test_::benchmarks::cpp::copies::lib::algorithm::__min_element);

pub trait MinElement<T, _Proj, _Comp, U>: Sized {
    unsafe fn __min_element(__first: Self, __last: Self, __comp: T, __proj: _Proj) -> Self;
}

#[inline]
pub unsafe fn __min_element_lookup_callable_closure<T: Copy>(
    __first: __wrap_iter<Ptr<usize>>,
    __last: __wrap_iter<Ptr<usize>>,
    __comp: Ptr<T>,
) -> __wrap_iter<Ptr<usize>>
where
    Ptr<T>: InvokeLookupCallableClosure,
{
    let mut proj: __identity = rt::zeroed!(__identity);
    rt::ok!(__min_element_with_proj_lookup_callable_closure(__first, __last, __comp, proj.p()))
}

#[inline]
pub unsafe fn __min_element<_Iter: Copy, T: Copy>(__first: _Iter, __last: _Iter, __comp: LessVoid) -> _Iter
where
    _Iter: MinElement<LessVoid, __identity, Ptr<LessVoid>, T>,
{
    let proj: __identity = rt::zeroed!(__identity);
    <_Iter as MinElement<LessVoid, __identity, Ptr<LessVoid>, T>>::__min_element(__first, __last, __comp, proj)
}

#[inline]
pub unsafe fn min_element<_Compare: Copy>(
    __first: __wrap_iter<Ptr<usize>>,
    __last: __wrap_iter<Ptr<usize>>,
    mut __comp: _Compare,
) -> __wrap_iter<Ptr<usize>>
where
    Ptr<_Compare>: InvokeLookupCallableClosure,
{
    rt::ok!(__min_element_lookup_callable_closure(__first, __last, __comp.p()))
}

#[inline]
pub unsafe fn __mismatch_loop<T: Copy>(
    mut __first1: Ptr<T>,
    __last1: Ptr<T>,
    mut __first2: Ptr<T>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> pair<Ptr<T>, Ptr<T>>
where
    __equal_to: CallWithValue<T, T, T, T>,
    pair<Ptr<T>, Ptr<T>>: New<Ptr<T>, Ptr<T>, Ptr<T>, Ptr<T>>,
{
    while __first1 != __last1 {
        if !__invoke_equal_to::<_, _, T, T>(
            __pred,
            *__invoke_identity(__proj1, __first1),
            *__invoke_identity(__proj2, __first2),
        ) {
            break;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    make_pair::<Ptr<T>, Ptr<T>, _, _, _, _>(__first1, __first2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __mismatch_vectorized(
    mut __first1: Ptr<i8>,
    __last1: Ptr<i8>,
    mut __first2: Ptr<i8>,
) -> pair<Ptr<i8>, Ptr<i8>> {
    let unroll_count: usize = 4;
    let vec_size: usize = 32;
    let orig_first1 = __first1;
    let last2 = __first2.offset(rt::ptr_diff(__last1, __first1));
    while rt::ptr_diff(__last1, __first1) as usize >= 4 * 32 {
        let mut lhs = rt::room!([rt::Vector<i8, 32>; 4]);
        let mut rhs = rt::room!([rt::Vector<i8, 32>; 4]);
        let mut i: usize = 0;
        while i != unroll_count {
            *lhs.p().cast::<rt::Vector<i8, 32>>().add(i).m() =
                __load_vector_i8x32(__first1.add(i.wrapping_mul(vec_size)));
            *rhs.p().cast::<rt::Vector<i8, 32>>().add(i).m() =
                __load_vector_i8x32(__first2.add(i.wrapping_mul(vec_size)));
            i = i.wrapping_add(1);
        }
        let mut i_2: usize = 0;
        while i_2 != unroll_count {
            {
                let cmp_res: rt::Vector<i8, 32> = rt::vector::eq(
                    *lhs.p().cast::<rt::Vector<i8, 32>>().add(i_2),
                    *rhs.p().cast::<rt::Vector<i8, 32>>().add(i_2),
                );
                if !__all_of_i8(cmp_res) {
                    let offset = i_2.wrapping_mul(vec_size).wrapping_add(__find_first_not_set_i8(cmp_res));
                    return pair::with_u1(__first1.add(offset), __first2.add(offset));
                }
            }
            i_2 = i_2.wrapping_add(1);
        }
        __first1 = __first1.add(4 * 32);
        __first2 = __first2.add(4 * 32);
    }
    // check the remaining 0-3 vectors
    while rt::ptr_diff(__last1, __first1) as usize >= vec_size {
        {
            let cmp_res: rt::Vector<i8, 32> =
                rt::vector::eq(__load_vector_i8x32(__first1), __load_vector_i8x32(__first2));
            if !__all_of_i8(cmp_res) {
                let offset = __find_first_not_set_i8(cmp_res);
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
        let offset =
            __find_first_not_set_i8(rt::vector::eq(__load_vector_i8x32(__first1), __load_vector_i8x32(__first2)));
        return pair::with_u1(__first1.add(offset), __first2.add(offset));
    } // else loop over the elements individually
    let pred = rt::room!(__equal_to);
    let proj = rt::room!(__identity);
    __mismatch_loop(__first1, __last1, __first2, pred, proj, proj)
}

#[cfg(feature = "v8")]
impl MismatchVectorized for Ptr<i8> {
    #[inline(always)]
    unsafe fn __mismatch_vectorized(__first1: Self, __last1: Self, __first2: Self) -> pair<Ptr<i8>, Ptr<i8>> {
        __mismatch_vectorized(__first1, __last1, __first2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<u16> as MismatchVectorized: __mismatch_vectorized(__first1: Self, __last1: Self, __first2: Self) -> pair<Ptr<u16>, Ptr<u16>> = crate::src::copies::lib::algorithm::__mismatch_vectorized);

pub trait MismatchVectorized: Sized {
    unsafe fn __mismatch_vectorized(__first1: Self, __last1: Self, __first2: Self) -> pair<Self, Self>;
}

#[inline]
pub unsafe fn __mismatch<_Tp: Copy>(
    __first1: Ptr<_Tp>,
    __last1: Ptr<_Tp>,
    __first2: Ptr<_Tp>,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> pair<Ptr<_Tp>, Ptr<_Tp>>
where
    Ptr<_Tp>: MismatchVectorized,
{
    <Ptr<_Tp> as MismatchVectorized>::__mismatch_vectorized(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __mismatch_last2<_Tp: Copy>(
    __first1: Ptr<_Tp>,
    __last1: Ptr<_Tp>,
    __first2: Ptr<_Tp>,
    __last2: Ptr<_Tp>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> pair<Ptr<_Tp>, Ptr<_Tp>>
where
    Ptr<_Tp>: MismatchVectorized,
{
    let len: isize = rt::ptr_diff(__last1, __first1).min(rt::ptr_diff(__last2, __first2));
    __mismatch(__first1, __first1.offset(len), __first2, __pred, __proj1, __proj2)
}

#[inline]
pub unsafe fn mismatch_ptr<T: Copy>(
    __first1: Ptr<T>,
    __last1: Ptr<T>,
    __first2: Ptr<T>,
    __last2: Ptr<T>,
    __pred: __equal_to,
) -> pair<Ptr<T>, Ptr<T>>
where
    Ptr<T>: MismatchVectorized,
{
    let proj = rt::room!(__identity);
    let res = __mismatch_last2(
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter(__first2),
        __unwrap_iter(__last2),
        __pred,
        proj,
        proj,
    );
    pair::with_u1(
        __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<T>>>(__first1, res.first),
        __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<T>>>(__first2, res.second),
    )
}

impl<T: Copy> Mismatch for Ptr<T>
where
    Self: MismatchVectorized,
{
    #[inline(always)]
    unsafe fn mismatch(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __pred: __equal_to,
    ) -> pair<Ptr<T>, Ptr<T>> {
        mismatch_ptr::<T>(__first1, __last1, __first2, __last2, __pred)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<i8>> as Mismatch: mismatch(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __pred: __equal_to) -> pair<__wrap_iter<Ptr<i8>>, __wrap_iter<Ptr<i8>>> = crate::src::copies::lib::algorithm::mismatch);

pub trait Mismatch: Sized {
    unsafe fn mismatch(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __pred: __equal_to,
    ) -> pair<Self, Self>;
}

#[inline]
pub unsafe fn mismatch<_InputIterator1: Copy>(
    __first1: _InputIterator1,
    __last1: _InputIterator1,
    __first2: _InputIterator1,
    __last2: _InputIterator1,
) -> pair<_InputIterator1, _InputIterator1>
where
    _InputIterator1: Mismatch,
{
    <_InputIterator1 as Mismatch>::mismatch(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_impl {
    pub _empty: u8,
}

impl __move_impl {
    #[inline]
    pub unsafe fn call_pair<T: Copy, U: Copy>(
        self,
        mut __first: Ptr<pair<T, U>>,
        __last: Ptr<pair<T, U>>,
        mut __result: Ptr<pair<T, U>>,
    ) -> __in_out_result<Ptr<pair<T, U>>, Ptr<pair<T, U>>>
    where
        pair<T, U>: maglev_kna_map::AssignMove,
    {
        while __first != __last {
            <pair<T, U> as maglev_kna_map::AssignMove>::assign_move(
                &__result,
                IterOpsClassicAlgPolicy::__iter_move(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<pair<T, U>>, Ptr<pair<T, U>>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call<T: Copy, U: Copy>(
        self,
        __first: reverse_iterator<Ptr<T>>,
        __last: reverse_iterator<Ptr<T>>,
        __result: reverse_iterator<U>,
    ) -> __in_out_result<reverse_iterator<Ptr<T>>, reverse_iterator<U>>
    where
        reverse_iterator<U>: Deref<T> + Inc,
    {
        while ne(__first, __last) {
            *<reverse_iterator<U> as Deref<T>>::deref(&__result).m() =
                *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator_ref::<Ptr<T>, T>(__first);
            __first.inc();
            <reverse_iterator<U> as Inc>::inc(&__result);
        }
        __in_out_result::<reverse_iterator<Ptr<T>>, reverse_iterator<U>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_ptr<T: Copy, U: Copy, V: Copy>(
        self,
        __first: reverse_iterator<Ptr<pair<T, U>>>,
        __last: reverse_iterator<Ptr<pair<T, U>>>,
        __result: reverse_iterator<V>,
    ) -> __in_out_result<reverse_iterator<Ptr<pair<T, U>>>, reverse_iterator<V>>
    where
        reverse_iterator<V>: Deref<pair<T, U>> + Inc,
        pair<T, U>: maglev_kna_map::AssignMove,
    {
        while ne(__first, __last) {
            <pair<T, U> as maglev_kna_map::AssignMove>::assign_move(
                &<reverse_iterator<V> as Deref<pair<T, U>>>::deref(&__result),
                IterOpsClassicAlgPolicy::__iter_move_reverse_iterator_ref::<Ptr<pair<T, U>>, pair<T, U>>(__first),
            );
            __first.inc();
            <reverse_iterator<V> as Inc>::inc(&__result);
        }
        __in_out_result::<reverse_iterator<Ptr<pair<T, U>>>, reverse_iterator<V>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_string_insert_iterator<T: Copy, U: Copy>(
        self,
        mut __first: Ptr<string>,
        __last: Ptr<string>,
        __result: insert_iterator<T, U>,
    ) -> __in_out_result<Ptr<string>, insert_iterator<T, U>>
    where
        insert_iterator<T, U>: AssignWithValueString,
    {
        while __first != __last {
            <insert_iterator<T, U> as AssignWithValueString>::assign(
                &__result.deref(),
                IterOpsClassicAlgPolicy::__iter_move(__first),
            );
            __first = __first.add(1);
        }
        __in_out_result::<Ptr<string>, insert_iterator<T, U>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_string_string(
        self,
        mut __first: Ptr<string>,
        __last: Ptr<string>,
        mut __result: Ptr<string>,
    ) -> __in_out_result<Ptr<string>, Ptr<string>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<string>, Ptr<string>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_unique_ptr<T: Copy>(
        self,
        mut __first: Ptr<unique_ptr<T, default_delete<T>>>,
        __last: Ptr<unique_ptr<T, default_delete<T>>>,
        mut __result: Ptr<unique_ptr<T, default_delete<T>>>,
    ) -> __in_out_result<Ptr<unique_ptr<T, default_delete<T>>>, Ptr<unique_ptr<T, default_delete<T>>>>
    where
        default_delete<T>: memory::Call<T, (), (), ()>,
    {
        while __first != __last {
            __result.assign_move::<(), (), ()>(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<unique_ptr<T, default_delete<T>>>, Ptr<unique_ptr<T, default_delete<T>>>> {
            __in: __first,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_deque_iterator<T: Copy, const N: usize>(
        self,
        __first: __deque_iterator<T>,
        __last: __deque_iterator<T>,
        mut __result: __deque_iterator<T>,
    ) -> __in_out_result<__deque_iterator<T>, __deque_iterator<T>>
    where
        Self: CallWithFirstFormatterState_2<Ptr<T>, __deque_iterator<T>, Ptr<T>, __deque_iterator<T>, 0>,
    {
        __for_each_segment::<_, N>(__first, __last, {
            let __result = __result.p();
            move |__lfirst: Ptr<T>, __llast: Ptr<T>| {
                *__result.m() = __move_2::<
                    Ptr<T>,
                    __deque_iterator<T>,
                    Ptr<T>,
                    __deque_iterator<T>,
                    Ptr<T>,
                    __deque_iterator<T>,
                    UnwrapIterImplFalse<__deque_iterator<T>>,
                    __unwrap_iter_impl<Ptr<T>>,
                    0,
                >(__lfirst, __llast, *__result)
                .__out;
            }
        });
        __in_out_result::<__deque_iterator<T>, __deque_iterator<T>> { __in: __last, __out: __result }
    }

    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_ptr_ptr<_In: Copy>(
        self,
        __first: Ptr<_In>,
        __last: Ptr<_In>,
        __result: Ptr<_In>,
    ) -> __in_out_result<Ptr<_In>, Ptr<_In>> {
        __copy_trivial_impl(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ptr_ptr_2<_In: Copy, const N: usize>(
        self,
        __first: Ptr<_In>,
        __last: Ptr<_In>,
        __result: Ptr<_In>,
    ) -> __in_out_result<Ptr<_In>, Ptr<_In>> {
        __copy_trivial_impl_ptr::<_, N>(__first, __last, __result)
    }
}

pub trait AssignWithValueString: Sized {
    unsafe fn assign(&self, __value: Ptr<string>) -> Ptr<Self>;
}

#[cfg(feature = "unittests")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<Value>, Ptr<Value>>: call(self, __first: Ptr<Value>, __last: Ptr<Value>, __result: Ptr<Value>) -> __in_out_result<Ptr<Value>, Ptr<Value>> = Self::call_value);
#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>, Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>>: call(self, __first: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>, __last: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>, __result: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>) -> InOutResultMicrotaskQueue = Self::call_microtask_queue);
#[cfg(feature = "unittests")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<ASTNode>, Ptr<ASTNode>>: call(self, __first: Ptr<ASTNode>, __last: Ptr<ASTNode>, __result: Ptr<ASTNode>) -> __in_out_result<Ptr<ASTNode>, Ptr<ASTNode>> = Self::call_ast_node);

impl<T: Copy, U: Copy> CallWithFirstMut<Ptr<pair<T, U>>, Ptr<pair<T, U>>> for __move_impl
where
    pair<T, U>: maglev_kna_map::AssignMove,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<pair<T, U>>,
        __last: Ptr<pair<T, U>>,
        __result: Ptr<pair<T, U>>,
    ) -> __in_out_result<Ptr<pair<T, U>>, Ptr<pair<T, U>>> {
        __move_impl::call_pair::<T, U>(*self, __first, __last, __result)
    }
}

impl<T: Copy, U: Copy> CallWithFirstMut<reverse_iterator<Ptr<T>>, reverse_iterator<U>> for __move_impl
where
    reverse_iterator<U>: Deref<T> + Inc,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: reverse_iterator<Ptr<T>>,
        __last: reverse_iterator<Ptr<T>>,
        __result: reverse_iterator<U>,
    ) -> __in_out_result<reverse_iterator<Ptr<T>>, reverse_iterator<U>> {
        __move_impl::call::<T, U>(*self, __first, __last, __result)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<shared_ptr<StackFrame>>, Ptr<shared_ptr<StackFrame>>>: call(self, __first: Ptr<shared_ptr<StackFrame>>, __last: Ptr<shared_ptr<StackFrame>>, __result: Ptr<shared_ptr<StackFrame>>) -> __in_out_result<Ptr<shared_ptr<StackFrame>>, Ptr<shared_ptr<StackFrame>>> = Self::call_stack_frame);

impl<T: Copy, U: Copy> CallWithFirstMut<Ptr<string>, insert_iterator<T, U>> for __move_impl
where
    insert_iterator<T, U>: AssignWithValueString,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<string>,
        __last: Ptr<string>,
        __result: insert_iterator<T, U>,
    ) -> __in_out_result<Ptr<string>, insert_iterator<T, U>> {
        __move_impl::call_string_insert_iterator::<T, U>(*self, __first, __last, __result)
    }
}

impl CallWithFirstMut<Ptr<string>, Ptr<string>> for __move_impl {
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<string>,
        __last: Ptr<string>,
        __result: Ptr<string>,
    ) -> __in_out_result<Ptr<string>, Ptr<string>> {
        __move_impl::call_string_string(*self, __first, __last, __result)
    }
}

#[cfg(feature = "shell")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<TuplePromise>, Ptr<TuplePromise>>: call(self, __first: Ptr<TuplePromise>, __last: Ptr<TuplePromise>, __result: Ptr<TuplePromise>) -> __in_out_result<Ptr<TuplePromise>, Ptr<TuplePromise>> = Self::call_promise);
#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<tuple_3<Ptr<ValueNode>>>, Ptr<tuple_3<Ptr<ValueNode>>>>: call(self, __first: Ptr<tuple_3<Ptr<ValueNode>>>, __last: Ptr<tuple_3<Ptr<ValueNode>>>, __result: Ptr<tuple_3<Ptr<ValueNode>>>) -> __in_out_result<Ptr<tuple_3<Ptr<ValueNode>>>, Ptr<tuple_3<Ptr<ValueNode>>>> = Self::call_value_node);

impl<T: Copy> CallWithFirstMut<Ptr<unique_ptr<T, default_delete<T>>>, Ptr<unique_ptr<T, default_delete<T>>>>
    for __move_impl
where
    default_delete<T>: memory::Call<T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<unique_ptr<T, default_delete<T>>>,
        __last: Ptr<unique_ptr<T, default_delete<T>>>,
        __result: Ptr<unique_ptr<T, default_delete<T>>>,
    ) -> __in_out_result<Ptr<unique_ptr<T, default_delete<T>>>, Ptr<unique_ptr<T, default_delete<T>>>> {
        __move_impl::call_unique_ptr::<T>(*self, __first, __last, __result)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<SourceModuleSpec>, Ptr<SourceModuleSpec>>: call(self, __first: Ptr<SourceModuleSpec>, __last: Ptr<SourceModuleSpec>, __result: Ptr<SourceModuleSpec>) -> __in_out_result<Ptr<SourceModuleSpec>, Ptr<SourceModuleSpec>> = Self::call_source_module_spec);
#[cfg(feature = "testing")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<Global<Context>>, Ptr<Global<Context>>>: call(self, __first: Ptr<Global<Context>>, __last: Ptr<Global<Context>>, __result: Ptr<Global<Context>>) -> __in_out_result<Ptr<Global<Context>>, Ptr<Global<Context>>> = Self::call_context);
#[cfg(feature = "unittests")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<NonTrivial>, Ptr<NonTrivial>>: call(self, __first: Ptr<NonTrivial>, __last: Ptr<NonTrivial>, __result: Ptr<NonTrivial>) -> __in_out_result<Ptr<NonTrivial>, Ptr<NonTrivial>> = Self::call_i32);
#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<FrameSummary>, Ptr<FrameSummary>>: call(self, __first: Ptr<FrameSummary>, __last: Ptr<FrameSummary>, __result: Ptr<FrameSummary>) -> __in_out_result<Ptr<FrameSummary>, Ptr<FrameSummary>> = Self::call_frame_summary);
#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<PooledVirtualMemory>, Ptr<PooledVirtualMemory>>: call(self, __first: Ptr<PooledVirtualMemory>, __last: Ptr<PooledVirtualMemory>, __result: Ptr<PooledVirtualMemory>) -> __in_out_result<Ptr<PooledVirtualMemory>, Ptr<PooledVirtualMemory>> = Self::call_pooled_virtual_memory);
#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<PooledPage>, Ptr<PooledPage>>: call(self, __first: Ptr<PooledPage>, __last: Ptr<PooledPage>, __result: Ptr<PooledPage>) -> __in_out_result<Ptr<PooledPage>, Ptr<PooledPage>> = Self::call_pooled_page);
#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<WeakScriptHandle>, Ptr<WeakScriptHandle>>: call(self, __first: Ptr<WeakScriptHandle>, __last: Ptr<WeakScriptHandle>, __result: Ptr<WeakScriptHandle>) -> __in_out_result<Ptr<WeakScriptHandle>, Ptr<WeakScriptHandle>> = Self::call_weak_script_handle);
#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<CachedDebuggingCode>, Ptr<CachedDebuggingCode>>: call(self, __first: Ptr<CachedDebuggingCode>, __last: Ptr<CachedDebuggingCode>, __result: Ptr<CachedDebuggingCode>) -> __in_out_result<Ptr<CachedDebuggingCode>, Ptr<CachedDebuggingCode>> = Self::call_cached_debugging_code);
#[cfg(feature = "unittests")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<Module>, Ptr<Module>>: call(self, __first: Ptr<Module>, __last: Ptr<Module>, __result: Ptr<Module>) -> __in_out_result<Ptr<Module>, Ptr<Module>> = Self::call_module);
#[cfg(feature = "unittests")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<RecursionGroup>, Ptr<RecursionGroup>>: call(self, __first: Ptr<RecursionGroup>, __last: Ptr<RecursionGroup>, __result: Ptr<RecursionGroup>) -> __in_out_result<Ptr<RecursionGroup>, Ptr<RecursionGroup>> = Self::call_recursion_group);
#[cfg(feature = "unittests")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<SubType>, Ptr<SubType>>: call(self, __first: Ptr<SubType>, __last: Ptr<SubType>, __result: Ptr<SubType>) -> __in_out_result<Ptr<SubType>, Ptr<SubType>> = Self::call_sub_type);
#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<String16>, Ptr<String16>>: call(self, __first: Ptr<String16>, __last: Ptr<String16>, __result: Ptr<String16>) -> __in_out_result<Ptr<String16>, Ptr<String16>> = Self::call_string16);
#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirstMut<Ptr<ProfileDescriptor>, Ptr<ProfileDescriptor>>: call(self, __first: Ptr<ProfileDescriptor>, __last: Ptr<ProfileDescriptor>, __result: Ptr<ProfileDescriptor>) -> __in_out_result<Ptr<ProfileDescriptor>, Ptr<ProfileDescriptor>> = Self::call_profile_descriptor);

impl<T: Copy, const N: usize>
    CallWithFirstFormatterState_2<__deque_iterator<T>, __deque_iterator<T>, __deque_iterator<T>, __deque_iterator<T>, N>
    for __move_impl
where
    Self: CallWithFirstFormatterState_2<Ptr<T>, __deque_iterator<T>, Ptr<T>, __deque_iterator<T>, 0>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: __deque_iterator<T>,
        __last: __deque_iterator<T>,
        __result: __deque_iterator<T>,
    ) -> __in_out_result<__deque_iterator<T>, __deque_iterator<T>> {
        __move_impl::call_deque_iterator::<T, N>(*self, __first, __last, __result)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirstFormatterState_2<Ptr<PairDefaultForegroundTaskRunnerNestability>, __deque_iterator<PairDefaultForegroundTaskRunnerNestability>, Ptr<PairDefaultForegroundTaskRunnerNestability>, __deque_iterator<PairDefaultForegroundTaskRunnerNestability>, 0>: call(self, __first: Ptr<PairDefaultForegroundTaskRunnerNestability>, __last: Ptr<PairDefaultForegroundTaskRunnerNestability>, __result: __deque_iterator<PairDefaultForegroundTaskRunnerNestability>) -> __in_out_result<Ptr<PairDefaultForegroundTaskRunnerNestability>, __deque_iterator<PairDefaultForegroundTaskRunnerNestability>> = Self::call_ptr_default_foreground_task_runner_nestability);
#[cfg(feature = "v8")]
rt::forward!(__move_impl as CallWithFirstFormatterState_2<Ptr<Ptr<TurbofanCompilationJob>>, __deque_iterator<Ptr<TurbofanCompilationJob>>, Ptr<Ptr<TurbofanCompilationJob>>, __deque_iterator<Ptr<TurbofanCompilationJob>>, 0>: call(self, __first: Ptr<Ptr<TurbofanCompilationJob>>, __last: Ptr<Ptr<TurbofanCompilationJob>>, __result: __deque_iterator<Ptr<TurbofanCompilationJob>>) -> __in_out_result<Ptr<Ptr<TurbofanCompilationJob>>, __deque_iterator<Ptr<TurbofanCompilationJob>>> = Self::call_ptr_turbofan_compilation_job);

impl<_In: Copy> CallWithFirstFormatterState_2<Ptr<_In>, Ptr<_In>, _In, _In, 0> for __move_impl {
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<_In>,
        __last: Ptr<_In>,
        __result: Ptr<_In>,
    ) -> __in_out_result<Ptr<_In>, Ptr<_In>> {
        __move_impl::call_ptr_ptr::<_In>(*self, __first, __last, __result)
    }
}

pub trait CopyMoveUnwrapItersFormatterState<_OutIter>: Sized {
    unsafe fn __copy_move_unwrap_iters(
        __first: Self,
        __last: Self,
        __out_first: _OutIter,
    ) -> __in_out_result<Self, _OutIter>;
}

#[inline]
pub unsafe fn __move_ptr<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __result: Ptr<T>) -> __in_out_result<Ptr<T>, Ptr<T>>
where
    __move_impl: CallWithFirstMut<Ptr<T>, Ptr<T>>,
{
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl_2::<T>(__first, __last, __result)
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
pub unsafe fn __move_ptr_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __result: Ptr<Ptr<T>>,
) -> __in_out_result<Ptr<Ptr<T>>, Ptr<Ptr<T>>> {
    __copy_move_unwrap_iters_ptr_move_impl(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ptr_2<T: Copy, const N: usize>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __result: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>> {
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_impl_3::<_, N>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2<
    _InIter: Copy,
    _OutIter: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    const N: usize,
>(
    __first: _InIter,
    __last: _InIter,
    __result: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<T>,
    __move_impl: CallWithFirstFormatterState_2<T, U, V, W, N>,
    X: Unwrap<_OutIter, U> + Rewrap<_OutIter, U>,
    Y: Rewrap<_InIter, T>,
{
    __copy_move_unwrap_iters_classic_alg_policy_move_impl::<_, _, T, U, V, W, X, Y, N>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_3<_InIter: Copy, _OutIter: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __first: _InIter,
    __last: _InIter,
    __result: _OutIter,
) -> __in_out_result<_InIter, _OutIter>
where
    _InIter: UnwrapRange<T>,
    __move_impl: CallWithFirstMut<T, U>,
    V: Unwrap<_OutIter, U> + Rewrap<_OutIter, U>,
    W: Rewrap<_InIter, T>,
{
    __copy_move_unwrap_iters_classic_alg_policy_move_impl_2::<_InIter, _OutIter, T, U, V, W>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_pair<T: Copy, U: Copy, V: Copy>(
    __first: reverse_iterator<Ptr<pair<T, U>>>,
    __last: reverse_iterator<Ptr<pair<T, U>>>,
    __result: reverse_iterator<V>,
) -> __in_out_result<reverse_iterator<Ptr<pair<T, U>>>, reverse_iterator<V>>
where
    reverse_iterator<V>: Deref<pair<T, U>> + Inc,
    pair<T, U>: maglev_kna_map::AssignMove,
{
    __copy_move_unwrap_iters_reverse_iterator(__first, __last, __result)
}

#[inline]
pub unsafe fn move_ptr<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __result: Ptr<T>) -> Ptr<T>
where
    __move_impl: CallWithFirstMut<Ptr<T>, Ptr<T>>,
{
    __move_ptr::<T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __result: Ptr<T>) -> Ptr<T> {
    __move(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_ptr_ptr<T: Copy>(__first: Ptr<Ptr<T>>, __last: Ptr<Ptr<T>>, __result: Ptr<Ptr<T>>) -> Ptr<Ptr<T>> {
    __move_ptr_ptr(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_ptr_2<T: Copy, const N: usize>(__first: Ptr<T>, __last: Ptr<T>, __result: Ptr<T>) -> Ptr<T> {
    __move_ptr_2::<_, N>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_deque_iterator<T: Copy, const N: usize>(
    __first: __deque_iterator<T>,
    __last: __deque_iterator<T>,
    __result: __deque_iterator<T>,
) -> __deque_iterator<T>
where
    __move_impl: CallWithFirstFormatterState_2<Ptr<T>, __deque_iterator<T>, Ptr<T>, __deque_iterator<T>, 0>,
{
    __move_2::<
        __deque_iterator<T>,
        __deque_iterator<T>,
        __deque_iterator<T>,
        __deque_iterator<T>,
        __deque_iterator<T>,
        __deque_iterator<T>,
        UnwrapIterImplFalse<__deque_iterator<T>>,
        UnwrapIterImplFalse<__deque_iterator<T>>,
        N,
    >(__first, __last, __result)
    .__out
}

#[inline]
pub unsafe fn move_string<T: Copy, U: Copy>(
    __first: __wrap_iter<Ptr<string>>,
    __last: __wrap_iter<Ptr<string>>,
    __result: insert_iterator<T, U>,
) -> insert_iterator<T, U>
where
    insert_iterator<T, U>: AssignWithValueString,
{
    __move_3::<
        __wrap_iter<Ptr<string>>,
        insert_iterator<T, U>,
        Ptr<string>,
        insert_iterator<T, U>,
        UnwrapIterImplFalse<insert_iterator<T, U>>,
        __unwrap_iter_impl<__wrap_iter<Ptr<string>>>,
    >(__first, __last, __result)
    .__out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_backward_impl {
    pub _empty: u8,
}

impl __move_backward_impl {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<T: Copy>(
        self,
        __first: Ptr<DictionaryEntry<T>>,
        __last: Ptr<DictionaryEntry<T>>,
        mut __result: Ptr<DictionaryEntry<T>>,
    ) -> __in_out_result<Ptr<DictionaryEntry<T>>, Ptr<DictionaryEntry<T>>>
    where
        DictionaryEntry<T>: AssignMove,
    {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            <DictionaryEntry<T> as AssignMove>::assign_move(&__result, a);
        }
        __in_out_result::<Ptr<DictionaryEntry<T>>, Ptr<DictionaryEntry<T>>> {
            __in: original_last_iter,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_pair<T: Copy, U: Copy>(
        self,
        __first: Ptr<pair<T, U>>,
        __last: Ptr<pair<T, U>>,
        mut __result: Ptr<pair<T, U>>,
    ) -> __in_out_result<Ptr<pair<T, U>>, Ptr<pair<T, U>>>
    where
        pair<T, U>: maglev_kna_map::AssignMove,
    {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            <pair<T, U> as maglev_kna_map::AssignMove>::assign_move(&__result, a);
        }
        __in_out_result::<Ptr<pair<T, U>>, Ptr<pair<T, U>>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_unique_ptr<T: Copy>(
        self,
        __first: Ptr<unique_ptr<T, default_delete<T>>>,
        __last: Ptr<unique_ptr<T, default_delete<T>>>,
        mut __result: Ptr<unique_ptr<T, default_delete<T>>>,
    ) -> __in_out_result<Ptr<unique_ptr<T, default_delete<T>>>, Ptr<unique_ptr<T, default_delete<T>>>>
    where
        default_delete<T>: memory::Call<T, (), (), ()>,
    {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move::<(), (), ()>(a);
        }
        __in_out_result::<Ptr<unique_ptr<T, default_delete<T>>>, Ptr<unique_ptr<T, default_delete<T>>>> {
            __in: original_last_iter,
            __out: __result,
        }
    }

    #[inline]
    pub unsafe fn call_deque_iterator<T: Copy, const N: usize>(
        self,
        __first: __deque_iterator<T>,
        __last: __deque_iterator<T>,
        mut __result: __deque_iterator<T>,
    ) -> __in_out_result<__deque_iterator<T>, __deque_iterator<T>>
    where
        Self: CallWithFirstFormatterState<Ptr<T>, __deque_iterator<T>, Ptr<T>, __deque_iterator<T>, 0>,
    {
        __for_each_segment_backward::<_, N>(__first, __last, {
            let __result = __result.p();
            move |__lfirst: Ptr<T>, __llast: Ptr<T>| {
                *__result.m() = __move_backward_2::<
                    Ptr<T>,
                    __deque_iterator<T>,
                    Ptr<T>,
                    __deque_iterator<T>,
                    Ptr<T>,
                    __deque_iterator<T>,
                    UnwrapIterImplFalse<__deque_iterator<T>>,
                    __unwrap_iter_impl<Ptr<T>>,
                    0,
                >(__lfirst, __llast, *__result)
                .__out;
            }
        });
        __in_out_result::<__deque_iterator<T>, __deque_iterator<T>> { __in: __last, __out: __result }
    }

    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_0<_In: Copy>(
        self,
        __first: Ptr<_In>,
        __last: Ptr<_In>,
        __result: Ptr<_In>,
    ) -> __in_out_result<Ptr<_In>, Ptr<_In>> {
        __copy_backward_trivial_impl(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_0_2<_In: Copy, const N: usize>(
        self,
        __first: Ptr<_In>,
        __last: Ptr<_In>,
        __result: Ptr<_In>,
    ) -> __in_out_result<Ptr<_In>, Ptr<_In>> {
        __copy_backward_trivial_impl_2::<_, N>(__first, __last, __result)
    }
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>;
}

#[cfg(feature = "unittests")]
rt::forward!(__move_backward_impl as CallWithFirstString<Value, Ptr<Value>>: call(self, __first: Ptr<Value>, __last: Ptr<Value>, __result: Ptr<Value>) -> __in_out_result<Ptr<Value>, Ptr<Value>> = Self::call_value);
#[cfg(feature = "benchmarks")]
rt::forward!(__move_backward_impl as CallWithFirstString<BenchmarkReporterRun, Ptr<BenchmarkReporterRun>>: call(self, __first: Ptr<BenchmarkReporterRun>, __last: Ptr<BenchmarkReporterRun>, __result: Ptr<BenchmarkReporterRun>) -> __in_out_result<Ptr<BenchmarkReporterRun>, Ptr<BenchmarkReporterRun>> = Self::call_benchmark_reporter_run);
#[cfg(feature = "unittests")]
rt::forward!(__move_backward_impl as CallWithFirstString<CopyableAny, Ptr<CopyableAny>>: call(self, __first: Ptr<CopyableAny>, __last: Ptr<CopyableAny>, __result: Ptr<CopyableAny>) -> __in_out_result<Ptr<CopyableAny>, Ptr<CopyableAny>> = Self::call_copyable_any);

#[cfg(feature = "unittests")]
impl<T: Copy> CallWithFirstString<DictionaryEntry<T>, Ptr<DictionaryEntry<T>>> for __move_backward_impl
where
    DictionaryEntry<T>: AssignMove,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<DictionaryEntry<T>>,
        __last: Ptr<DictionaryEntry<T>>,
        __result: Ptr<DictionaryEntry<T>>,
    ) -> __in_out_result<Ptr<DictionaryEntry<T>>, Ptr<DictionaryEntry<T>>> {
        __move_backward_impl::call::<T>(*self, __first, __last, __result)
    }
}

impl<T: Copy, U: Copy> CallWithFirstString<pair<T, U>, Ptr<pair<T, U>>> for __move_backward_impl
where
    pair<T, U>: maglev_kna_map::AssignMove,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<pair<T, U>>,
        __last: Ptr<pair<T, U>>,
        __result: Ptr<pair<T, U>>,
    ) -> __in_out_result<Ptr<pair<T, U>>, Ptr<pair<T, U>>> {
        __move_backward_impl::call_pair::<T, U>(*self, __first, __last, __result)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__move_backward_impl as CallWithFirstString<string, Ptr<string>>: call(self, __first: Ptr<string>, __last: Ptr<string>, __result: Ptr<string>) -> __in_out_result<Ptr<string>, Ptr<string>> = Self::call_string_2);
#[cfg(feature = "torque_base")]
rt::forward!(__move_backward_impl as CallWithFirstStringPtr<string, Ptr<string>>: call(self, __first: Ptr<string>, __last: Ptr<string>, __result: Ptr<string>) -> __in_out_result<Ptr<string>, Ptr<string>> = Self::call_string);

impl<T: Copy> CallWithFirstString<unique_ptr<T, default_delete<T>>, Ptr<unique_ptr<T, default_delete<T>>>>
    for __move_backward_impl
where
    default_delete<T>: memory::Call<T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<unique_ptr<T, default_delete<T>>>,
        __last: Ptr<unique_ptr<T, default_delete<T>>>,
        __result: Ptr<unique_ptr<T, default_delete<T>>>,
    ) -> __in_out_result<Ptr<unique_ptr<T, default_delete<T>>>, Ptr<unique_ptr<T, default_delete<T>>>> {
        __move_backward_impl::call_unique_ptr::<T>(*self, __first, __last, __result)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__move_backward_impl as CallWithFirstString<SourceModuleSpec, Ptr<SourceModuleSpec>>: call(self, __first: Ptr<SourceModuleSpec>, __last: Ptr<SourceModuleSpec>, __result: Ptr<SourceModuleSpec>) -> __in_out_result<Ptr<SourceModuleSpec>, Ptr<SourceModuleSpec>> = Self::call_source_module_spec);
#[cfg(feature = "unittests")]
rt::forward!(__move_backward_impl as CallWithFirstString<NonTrivial, Ptr<NonTrivial>>: call(self, __first: Ptr<NonTrivial>, __last: Ptr<NonTrivial>, __result: Ptr<NonTrivial>) -> __in_out_result<Ptr<NonTrivial>, Ptr<NonTrivial>> = Self::call_i32);
#[cfg(feature = "v8")]
rt::forward!(__move_backward_impl as CallWithFirstString<PooledVirtualMemory, Ptr<PooledVirtualMemory>>: call(self, __first: Ptr<PooledVirtualMemory>, __last: Ptr<PooledVirtualMemory>, __result: Ptr<PooledVirtualMemory>) -> __in_out_result<Ptr<PooledVirtualMemory>, Ptr<PooledVirtualMemory>> = Self::call_pooled_virtual_memory);
#[cfg(feature = "v8")]
rt::forward!(__move_backward_impl as CallWithFirstString<PooledPage, Ptr<PooledPage>>: call(self, __first: Ptr<PooledPage>, __last: Ptr<PooledPage>, __result: Ptr<PooledPage>) -> __in_out_result<Ptr<PooledPage>, Ptr<PooledPage>> = Self::call_pooled_page);
#[cfg(feature = "torque_base")]
rt::forward!(__move_backward_impl as CallWithFirstStringPtr<Field, Ptr<Field>>: call(self, __first: Ptr<Field>, __last: Ptr<Field>, __result: Ptr<Field>) -> __in_out_result<Ptr<Field>, Ptr<Field>> = Self::call_field);
#[cfg(feature = "torque_base")]
rt::forward!(__move_backward_impl as CallWithFirstStringPtr<Instruction, Ptr<Instruction>>: call(self, __first: Ptr<Instruction>, __last: Ptr<Instruction>, __result: Ptr<Instruction>) -> __in_out_result<Ptr<Instruction>, Ptr<Instruction>> = Self::call_instruction);
#[cfg(feature = "torque_base")]
rt::forward!(__move_backward_impl as CallWithFirstStringPtr<TypeChecker, Ptr<TypeChecker>>: call(self, __first: Ptr<TypeChecker>, __last: Ptr<TypeChecker>, __result: Ptr<TypeChecker>) -> __in_out_result<Ptr<TypeChecker>, Ptr<TypeChecker>> = Self::call_type_checker);
#[cfg(feature = "torque_base")]
rt::forward!(__move_backward_impl as CallWithFirstStringPtr<VisitResult, Ptr<VisitResult>>: call(self, __first: Ptr<VisitResult>, __last: Ptr<VisitResult>, __result: Ptr<VisitResult>) -> __in_out_result<Ptr<VisitResult>, Ptr<VisitResult>> = Self::call_visit_result);
#[cfg(feature = "v8")]
rt::forward!(__move_backward_impl as CallWithFirstString<CachedDebuggingCode, Ptr<CachedDebuggingCode>>: call(self, __first: Ptr<CachedDebuggingCode>, __last: Ptr<CachedDebuggingCode>, __result: Ptr<CachedDebuggingCode>) -> __in_out_result<Ptr<CachedDebuggingCode>, Ptr<CachedDebuggingCode>> = Self::call_cached_debugging_code);
#[cfg(feature = "v8")]
rt::forward!(__move_backward_impl as CallWithFirstString<DeserializationUnit, Ptr<DeserializationUnit>>: call(self, __first: Ptr<DeserializationUnit>, __last: Ptr<DeserializationUnit>, __result: Ptr<DeserializationUnit>) -> __in_out_result<Ptr<DeserializationUnit>, Ptr<DeserializationUnit>> = Self::call_deserialization_unit);
#[cfg(feature = "v8")]
rt::forward!(__move_backward_impl as CallWithFirstString<UnpublishedWasmCode, Ptr<UnpublishedWasmCode>>: call(self, __first: Ptr<UnpublishedWasmCode>, __last: Ptr<UnpublishedWasmCode>, __result: Ptr<UnpublishedWasmCode>) -> __in_out_result<Ptr<UnpublishedWasmCode>, Ptr<UnpublishedWasmCode>> = Self::call_unpublished_wasm_code);
#[cfg(feature = "unittests")]
rt::forward!(__move_backward_impl as CallWithFirstString<Module, Ptr<Module>>: call(self, __first: Ptr<Module>, __last: Ptr<Module>, __result: Ptr<Module>) -> __in_out_result<Ptr<Module>, Ptr<Module>> = Self::call_module);
#[cfg(feature = "unittests")]
rt::forward!(__move_backward_impl as CallWithFirstString<RecursionGroup, Ptr<RecursionGroup>>: call(self, __first: Ptr<RecursionGroup>, __last: Ptr<RecursionGroup>, __result: Ptr<RecursionGroup>) -> __in_out_result<Ptr<RecursionGroup>, Ptr<RecursionGroup>> = Self::call_recursion_group);
#[cfg(feature = "unittests")]
rt::forward!(__move_backward_impl as CallWithFirstString<SubType, Ptr<SubType>>: call(self, __first: Ptr<SubType>, __last: Ptr<SubType>, __result: Ptr<SubType>) -> __in_out_result<Ptr<SubType>, Ptr<SubType>> = Self::call_sub_type);

impl<T: Copy, const N: usize>
    CallWithFirstFormatterState<__deque_iterator<T>, __deque_iterator<T>, __deque_iterator<T>, __deque_iterator<T>, N>
    for __move_backward_impl
where
    Self: CallWithFirstFormatterState<Ptr<T>, __deque_iterator<T>, Ptr<T>, __deque_iterator<T>, 0>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: __deque_iterator<T>,
        __last: __deque_iterator<T>,
        __result: __deque_iterator<T>,
    ) -> __in_out_result<__deque_iterator<T>, __deque_iterator<T>> {
        __move_backward_impl::call_deque_iterator::<T, N>(*self, __first, __last, __result)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__move_backward_impl as CallWithFirstFormatterState<Ptr<PairDefaultForegroundTaskRunnerNestability>, __deque_iterator<PairDefaultForegroundTaskRunnerNestability>, Ptr<PairDefaultForegroundTaskRunnerNestability>, __deque_iterator<PairDefaultForegroundTaskRunnerNestability>, 0>: call(self, __first: Ptr<PairDefaultForegroundTaskRunnerNestability>, __last: Ptr<PairDefaultForegroundTaskRunnerNestability>, __result: __deque_iterator<PairDefaultForegroundTaskRunnerNestability>) -> __in_out_result<Ptr<PairDefaultForegroundTaskRunnerNestability>, __deque_iterator<PairDefaultForegroundTaskRunnerNestability>> = Self::call_deque_iterator_ptr_default_foreground_task_runner_nestability);
#[cfg(feature = "v8")]
rt::forward!(__move_backward_impl as CallWithFirstFormatterState<Ptr<Ptr<TurbofanCompilationJob>>, __deque_iterator<Ptr<TurbofanCompilationJob>>, Ptr<Ptr<TurbofanCompilationJob>>, __deque_iterator<Ptr<TurbofanCompilationJob>>, 0>: call(self, __first: Ptr<Ptr<TurbofanCompilationJob>>, __last: Ptr<Ptr<TurbofanCompilationJob>>, __result: __deque_iterator<Ptr<TurbofanCompilationJob>>) -> __in_out_result<Ptr<Ptr<TurbofanCompilationJob>>, __deque_iterator<Ptr<TurbofanCompilationJob>>> = Self::call_deque_iterator_ptr_turbofan_compilation_job);

impl<_In: Copy> CallWithFirstFormatterState<Ptr<_In>, Ptr<_In>, _In, _In, 0> for __move_backward_impl {
    #[inline(always)]
    unsafe fn call(
        &self,
        __first: Ptr<_In>,
        __last: Ptr<_In>,
        __result: Ptr<_In>,
    ) -> __in_out_result<Ptr<_In>, Ptr<_In>> {
        __move_backward_impl::call_0::<_In>(*self, __first, __last, __result)
    }
}

pub trait CopyMoveUnwrapItersFormatterState_2: Sized {
    unsafe fn __copy_move_unwrap_iters(__first: Self, __last: Self, __out_first: Self) -> __in_out_result<Self, Self>;
}

#[inline]
pub unsafe fn __move_backward_3<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __result: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>>
where
    __move_backward_impl: CallWithFirstString<T, Ptr<T>>,
{
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_2::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward<_BidirectionalIterator1: Copy>(
    __first: _BidirectionalIterator1,
    __last: _BidirectionalIterator1,
    __result: _BidirectionalIterator1,
) -> __in_out_result<_BidirectionalIterator1, _BidirectionalIterator1>
where
    _BidirectionalIterator1: CopyMoveUnwrapItersFormatterState_2,
{
    <_BidirectionalIterator1 as CopyMoveUnwrapItersFormatterState_2>::__copy_move_unwrap_iters(
        __first, __last, __result,
    )
}

#[inline]
pub unsafe fn __move_backward_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __result: Ptr<Ptr<T>>,
) -> __in_out_result<Ptr<Ptr<T>>, Ptr<Ptr<T>>> {
    __copy_move_unwrap_iters_ptr_move_backward_impl(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_5<T: Copy, const N: usize>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __result: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>> {
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_4::<_, N>(__first, __last, __result)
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
    const N: usize,
>(
    __first: _BidirectionalIterator1,
    __last: _BidirectionalIterator1,
    __result: _BidirectionalIterator2,
) -> __in_out_result<_BidirectionalIterator1, _BidirectionalIterator2>
where
    _BidirectionalIterator1: UnwrapRange<T>,
    __move_backward_impl: CallWithFirstFormatterState<T, U, V, W, N>,
    X: Unwrap<_BidirectionalIterator2, U> + Rewrap<_BidirectionalIterator2, U>,
    Y: Rewrap<_BidirectionalIterator1, T>,
{
    __copy_move_unwrap_iters_classic_alg_policy_move_backward_impl::<_, _, T, U, V, W, X, Y, N>(
        __first, __last, __result,
    )
}

#[inline]
pub unsafe fn __move_backward_4<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __result: Ptr<T>,
) -> __in_out_result<Ptr<T>, Ptr<T>>
where
    __move_backward_impl: CallWithFirstStringPtr<T, Ptr<T>>,
{
    __copy_move_unwrap_iters_ptr_classic_alg_policy_move_backward_impl_3(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward_ptr<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __result: Ptr<T>) -> Ptr<T>
where
    __move_backward_impl: CallWithFirstString<T, Ptr<T>>,
{
    __move_backward_3::<T>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __result: Ptr<T>) -> Ptr<T> {
    __move_backward(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward_ptr_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __result: Ptr<Ptr<T>>,
) -> Ptr<Ptr<T>> {
    __move_backward_ptr(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward_ptr_2<T: Copy, const N: usize>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __result: Ptr<T>,
) -> Ptr<T> {
    __move_backward_5::<_, N>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn move_backward_deque_iterator<T: Copy, const N: usize>(
    __first: __deque_iterator<T>,
    __last: __deque_iterator<T>,
    __result: __deque_iterator<T>,
) -> __deque_iterator<T>
where
    __move_backward_impl: CallWithFirstFormatterState<Ptr<T>, __deque_iterator<T>, Ptr<T>, __deque_iterator<T>, 0>,
{
    __move_backward_2::<
        __deque_iterator<T>,
        __deque_iterator<T>,
        __deque_iterator<T>,
        __deque_iterator<T>,
        __deque_iterator<T>,
        __deque_iterator<T>,
        UnwrapIterImplFalse<__deque_iterator<T>>,
        UnwrapIterImplFalse<__deque_iterator<T>>,
        N,
    >(__first, __last, __result)
    .__out
}

#[inline]
pub unsafe fn move_backward_ptr_3<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __result: Ptr<T>) -> Ptr<T>
where
    __move_backward_impl: CallWithFirstStringPtr<T, Ptr<T>>,
{
    __move_backward_4(__first, __last, __result).__out
}

impl<T: Copy> MoveBackward for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn move_backward(__first: Self, __last: Self, __result: Self) -> Self {
        move_backward::<Ptr<T>>(__first, __last, __result)
    }
}

rt::forward!(Ptr<i8> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<i8>);

impl MoveBackward for Ptr<u16> {
    #[inline(always)]
    unsafe fn move_backward(__first: Self, __last: Self, __result: Self) -> Self {
        move_backward::<u16>(__first, __last, __result)
    }
}

rt::forward!(Ptr<f64> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<f64>);
rt::forward!(Ptr<f32> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<f32>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RegexpDFAEdge> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<RegexpDFAEdge>);
rt::forward!(Ptr<i32> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<i32>);

impl MoveBackward for Ptr<u8> {
    #[inline(always)]
    unsafe fn move_backward(__first: Self, __last: Self, __result: Self) -> Self {
        move_backward::<u8>(__first, __last, __result)
    }
}

rt::forward!(Ptr<i16> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<i16>);
rt::forward!(Ptr<string_view> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<string_view>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<VariantStatsCounterUpdate> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<VariantStatsCounterUpdate>);
rt::forward!(Ptr<u32> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<u32>);
rt::forward!(Ptr<usize> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<usize>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DriverActionSpec> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<DriverActionSpec>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<EdgeSpec> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<EdgeSpec>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<StmtSpec> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<StmtSpec>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SyntheticModuleKind> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<SyntheticModuleKind>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<UseCounterFeature> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<UseCounterFeature>);
rt::forward!(Ptr<AddressRegion> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<AddressRegion>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Vector<u8>> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<Vector<u8>>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Handle_2<FixedArray>> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<Handle_2<FixedArray>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<TaggedHeapObject> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<TaggedHeapObject>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<OpIndex> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<OpIndex>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Interval> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<Interval>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<FuzzBinopOp> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<FuzzBinopOp>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ValueType> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<ValueType>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValType> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward::<ValType>);
#[cfg(feature = "redline")]
rt::forward!(Ptr<builder::Variable> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward_ptr_2::<builder::Variable, 33>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<WasmCompilationUnit> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward_ptr_2::<WasmCompilationUnit, 7>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<FieldType> as MoveBackward: move_backward(__first: Self, __last: Self, __result: Self) -> Self = move_backward_ptr_2::<FieldType, 29>);

#[inline]
pub unsafe fn none_of_2<_Predicate: Copy, T: Copy, U: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    mut __pred: _Predicate,
) -> bool
where
    __wrap_iter<Ptr<T>>: FindIfUsize<_Predicate, __identity, Ptr<_Predicate>, Ptr<__identity>, U>,
{
    let proj = rt::room!(__identity);
    !__any_of_2::<_, _, _, _, U>(__first, __last, __pred.p(), proj)
}

#[inline]
pub unsafe fn none_of<T: Copy, U: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(U) -> bool + Copy,
) -> bool
where
    __wrap_iter<Ptr<T>>: AnyOf<U, __identity, __identity>,
{
    let proj = rt::room!(__identity);
    !<__wrap_iter<Ptr<T>> as AnyOf<U, __identity, __identity>>::__any_of(__first, __last, __pred, proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn none_of_ptr<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __pred: impl Fn(T) -> bool + Copy) -> bool
where
    T: Invoke<T, Ptr<T>>,
{
    let proj = rt::room!(__identity);
    !__any_of_ptr_identity(__first, __last, __pred, proj)
}

pub trait CallWithLhsUsedNode<T, _T1>: Sized {
    unsafe fn call(&self, __lhs: _T1, __rhs: _T1) -> bool;
}

#[inline]
pub unsafe fn __partial_sort_impl_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __middle: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> Ptr<Ptr<T>> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_ptr(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __middle: __deque_iterator<Ptr<T>>,
    __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> __deque_iterator<Ptr<T>> {
    if deque::eq(__first, __middle) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ptr_deque_iterator(__first, __middle, __comp);
    let len = deque::sub::<_, 64>(__middle, __first);
    let i = __middle;
    while !deque::eq(i, __last) {
        if __comp(*i.deref(), *__first.deref()) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_deque_iterator(__first, __comp, len, 0);
        }
        i.inc::<64>();
    }
    __sort_heap_ptr_deque_iterator(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_2<T: Copy>(
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> Ptr<T>
where
    Ptr<T>: SiftDownTunable<Ptr<T>> + IterSwap + PopHeapTunable<Ptr<T>>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(i, __first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            <Ptr<T> as SiftDownTunable<Ptr<T>>>::__sift_down(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_fn_ptr<T: Copy>(
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) -> Ptr<T>
where
    Ptr<T>: SiftDown<Option<unsafe fn(*const T, *const T) -> bool>>
        + IterSwap
        + PopHeap<Option<unsafe fn(*const T, *const T) -> bool>>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(i.raw(), __first.raw()) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            <Ptr<T> as SiftDown<Option<unsafe fn(*const T, *const T) -> bool>>>::__sift_down(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_fn_ptr_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __middle: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) -> Ptr<Ptr<T>> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)((*i).raw(), (*__first).raw()) {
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
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
) -> Ptr<T>
where
    Ptr<T>: SiftDownF64<Option<unsafe fn(T, T) -> bool>>
        + SiftUp<Option<unsafe fn(T, T) -> bool>>
        + IterSwap
        + PopHeap<Option<unsafe fn(T, T) -> bool>>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref(__first, __middle, __comp);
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
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
) -> UnalignedSlot<T>
where
    UnalignedSlot<T>: Sub,
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
{
    if __first.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref_classic_alg_policy::<_, _, N>(__first, __middle, __comp);
    let len = <UnalignedSlot<T> as Sub>::sub(__middle, __first);
    let mut i = __middle;
    while i.ne(__last.base) {
        if rt::known(*__comp)(i.deref().to_value(), __first.deref().to_value()) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_fn_unaligned_slot_no_assume_both_children(__first, __comp, len, 0);
        }
        i.inc::<N>();
    }
    __sort_heap_ref::<_, _, N>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_void_ptr_2<T: Copy>(
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<LessVoid>,
) -> Ptr<T>
where
    Ptr<T>: SiftDown<LessVoid> + IterSwap + PopHeap<LessVoid>,
    LessVoid: CallWithLhs<Ptr<T>, T>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if <LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__comp, i, __first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            <Ptr<T> as SiftDown<LessVoid>>::__sift_down(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_void_ptr<T: Copy>(
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<LessVoid>,
) -> Ptr<T>
where
    Ptr<T>: SiftDown<LessVoid> + IterSwap + PopHeap<LessVoid>,
    LessVoid: CallWithLhs<T, T>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            <Ptr<T> as SiftDown<LessVoid>>::__sift_down(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_impl_void_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __middle: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: Ptr<LessVoid>,
) -> UnalignedSlot<T>
where
    UnalignedSlot<T>: Sub,
    UnalignedSlotReference<T>: Lt,
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    if __first.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_ref_classic_alg_policy::<_, _, N>(__first, __middle, __comp);
    let len = <UnalignedSlot<T> as Sub>::sub(__middle, __first);
    let mut i = __middle;
    while i.ne(__last.base) {
        if __comp.call_unaligned_slot_reference_unaligned_slot_reference(i.deref(), __first.deref()) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_void_no_assume_both_children_unaligned_slot(__first, __comp, len, 0);
        }
        i.inc::<N>();
    }
    __sort_heap_ref::<_, _, N>(__first, __middle, __comp);
    i
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_impl_ref<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
) -> AtomicSlot
where
    Dictionary<T, U>: DetailsAt,
{
    if __first.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap_enum_index_comparator::<_, U>(__first, __middle, __comp);
    let len = slots_atomic::sub(__middle, __first);
    let mut i = __middle;
    while i.ne(__last.base) {
        if __comp.call::<U>(i.deref().to_u32(), __first.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down_ref_no___assume_both_children::<_, U>(__first, __comp, len, 0);
        }
        i.inc::<{ SLOT_DATA_SIZE_U32 }>();
    }
    __sort_heap_enum_index_comparator::<_, U>(__first, __middle, __comp);
    i
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_impl_projected_pred<T: Copy, U: Copy, V: Copy>(
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<ProjectedPred<U, V>>,
) -> Ptr<T>
where
    Ptr<T>: SiftDown<ProjectedPred<U, V>> + PopHeap<ProjectedPred<U, V>>,
    ProjectedPred<U, V>: CallWithLhsUsedNode<T, Ptr<T>>,
    concepts::__fn: iterator::CallWithValue<T>,
{
    if __first == __middle {
        return IterOpsRangeAlgPolicy::NEXT.call(__middle, __last);
    }
    __make_heap(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if <ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__comp, i, __first) {
            IterOpsRangeAlgPolicy::ITER_SWAP.call(i, __first);
            <Ptr<T> as SiftDown<ProjectedPred<U, V>>>::__sift_down(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

impl<T: Copy> PartialSortImplTunable<Ptr<T>> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __partial_sort_impl(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
    ) -> Self {
        __partial_sort_impl_ptr::<T>(__first, __middle, __last, __comp)
    }
}

#[cfg(feature = "redline")]
rt::forward!(Ptr<vector<usize, allocator<usize>>> as PartialSortImpl<DataflowReducerReduceClosure>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<DataflowReducerReduceClosure>) -> Self = algorithm::__partial_sort_impl);
#[cfg(feature = "v8")]
rt::forward!(Ptr<FastIterateArrayEntry> as PartialSortImplTunable<FastIterateArrayEntry>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy) -> Self = __partial_sort_impl_fast_iterate_array_entry);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as PartialSortImplTunable<usize>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(usize, usize) -> bool + Copy) -> Self = __partial_sort_impl_i32_i32_ptr);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, u32>> as PartialSortImplTunable<pair<usize, u32>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy) -> Self = __partial_sort_impl_usize_pair);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>> as PartialSortImpl<GetNodeBoundsClosure>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<GetNodeBoundsClosure>) -> Self = __partial_sort_impl_void);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, Ptr<NormalPage>>> as PartialSortImplTunable<pair<usize, Ptr<NormalPage>>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy) -> Self = __partial_sort_impl_usize_pair_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Handle_2<String>> as PartialSortImplTunable<Handle_2<String>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy) -> Self = __partial_sort_impl_string);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BuiltinDensitySlot> as PartialSortImplTunable<BuiltinDensitySlot>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy) -> Self = __partial_sort_impl_builtin_density_slot);
#[cfg(feature = "v8")]
rt::forward!(Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>> as PartialSortImplTunable<unique_ptr<WasmCode, default_delete<WasmCode>>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool + Copy) -> Self = __partial_sort_impl_wasm_code);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as PartialSortImplTunable<u32>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(u32, u32) -> bool + Copy) -> Self = __partial_sort_impl_u32_u32);
#[cfg(feature = "testing")]
rt::forward!(Ptr<InstructionStatisticsEntry> as PartialSortImplTunable<InstructionStatisticsEntry>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy) -> Self = __partial_sort_impl_instruction_statistics_entry);
#[cfg(feature = "testing")]
rt::forward!(Ptr<pair<i32, i32>> as PartialSortImplTunable<pair<i32, u32>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy) -> Self = __partial_sort_impl_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IndexValue<i32>> as PartialSortImpl<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>) -> Self = __partial_sort_impl_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BreakLocation> as PartialSortImpl<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>) -> Self = __partial_sort_impl_fn_ptr::<BreakLocation>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CoverageBlock> as PartialSortImpl<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>) -> Self = __partial_sort_impl_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NumberFormatSpan> as PartialSortImpl<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>) -> Self = __partial_sort_impl_fn_ptr::<NumberFormatSpan>);

impl<T: Copy> PartialSortImpl<Option<unsafe fn(*const T, *const T) -> bool>> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __partial_sort_impl(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
    ) -> Self {
        __partial_sort_impl_fn_ptr_ptr::<T>(__first, __middle, __last, __comp)
    }
}

rt::forward!(Ptr<f64> as PartialSortImpl<Option<unsafe fn(f64, f64) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(f64, f64) -> bool>>) -> Self = __partial_sort_impl::<f64>);
rt::forward!(Ptr<f32> as PartialSortImpl<Option<unsafe fn(f32, f32) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(f32, f32) -> bool>>) -> Self = __partial_sort_impl::<f32>);
rt::forward!(Ptr<i32> as PartialSortImpl<Option<unsafe fn(i32, i32) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(i32, i32) -> bool>>) -> Self = __partial_sort_impl::<i32>);
rt::forward!(Ptr<isize> as PartialSortImpl<Option<unsafe fn(isize, isize) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(isize, isize) -> bool>>) -> Self = __partial_sort_impl::<isize>);
rt::forward!(Ptr<i16> as PartialSortImpl<Option<unsafe fn(i16, i16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(i16, i16) -> bool>>) -> Self = __partial_sort_impl::<i16>);
rt::forward!(Ptr<i8> as PartialSortImpl<Option<unsafe fn(i8, i8) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(i8, i8) -> bool>>) -> Self = __partial_sort_impl::<i8>);
rt::forward!(Ptr<u8> as PartialSortImpl<Option<unsafe fn(u8, u8) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u8, u8) -> bool>>) -> Self = __partial_sort_impl::<u8>);
rt::forward!(Ptr<u32> as PartialSortImpl<Option<unsafe fn(u32, u32) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u32, u32) -> bool>>) -> Self = __partial_sort_impl::<u32>);
rt::forward!(Ptr<usize> as PartialSortImpl<Option<unsafe fn(usize, usize) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(usize, usize) -> bool>>) -> Self = __partial_sort_impl::<usize>);
rt::forward!(Ptr<u16> as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>) -> Self = __partial_sort_impl::<u16>);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> PartialSortImplUnalignedSlot<Option<unsafe fn(T, T) -> bool>, N> for UnalignedSlot<T>
where
    Self: Sub,
    SlotBase<Self, T, 1>: Add<Self>,
{
    #[inline(always)]
    unsafe fn __partial_sort_impl(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
    ) -> Self {
        __partial_sort_impl_fn_unaligned_slot::<T, N>(__first, __middle, __last, __comp)
    }
}

#[cfg(feature = "testing")]
rt::forward!(Ptr<pair<u32, u32>> as PartialSortImpl<Option<unsafe fn(usize, usize) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(usize, usize) -> bool>>) -> Self = __partial_sort_impl_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<f64> as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>) -> Self = __partial_sort_impl_f64);
#[cfg(feature = "v8")]
rt::forward!(Ptr<f32> as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>) -> Self = __partial_sort_impl_f32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>) -> Self = __partial_sort_impl_i32_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<isize> as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>) -> Self = __partial_sort_impl_isize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i16> as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>) -> Self = __partial_sort_impl_i16);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>) -> Self = __partial_sort_impl_i8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u8> as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>) -> Self = __partial_sort_impl_u8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>) -> Self = __partial_sort_impl_u32_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<usize> as PartialSortImpl<Option<unsafe fn(u16, u16) -> bool>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>) -> Self = __partial_sort_impl_usize_ptr);
#[cfg(feature = "shell")]
rt::forward!(Ptr<pair<string, Ptr<Counter>>> as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partial_sort_impl_void_ptr_2::<pair<string, Ptr<Counter>>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SharedFunctionInfoAndCount> as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partial_sort_impl_void_ptr_2::<SharedFunctionInfoAndCount>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, usize>> as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partial_sort_impl_void_ptr::<pair<usize, usize>>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SnapshotScopeId> as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partial_sort_impl_void_ptr::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TaggedObject> as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partial_sort_impl_void_ptr::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<ObjectData>> as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partial_sort_impl_void_ptr::<Ptr<ObjectData>>);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ObjectSlotKind> as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partial_sort_impl_void_ptr::<ObjectSlotKind>);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<string> as PartialSortImpl<LessVoid>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = crate::src::torque::copies::lib::algorithm::__partial_sort_impl);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> PartialSortImplUnalignedSlot<LessVoid, N> for UnalignedSlot<T>
where
    Self: Sub,
    UnalignedSlotReference<T>: Lt,
    SlotBase<Self, T, 1>: Add<Self>,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    #[inline(always)]
    unsafe fn __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self {
        __partial_sort_impl_void_unaligned_slot::<T, N>(__first, __middle, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<Capture>> as PartialSortImpl<CaptureIndexLess>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<CaptureIndexLess>) -> Self = __partial_sort_impl_capture);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<TopLevelLiveRange>> as PartialSortImpl<LiveRangeOrdering>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LiveRangeOrdering>) -> Self = __partial_sort_impl_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Variable> as PartialSortImpl<IterationOrder<Variable, Ptr<Node>>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>) -> Self = __partial_sort_impl_variable);

#[cfg(feature = "v8")]
impl<U: Copy, V: Copy, T: Copy> PartialSortImplUsedNode<ProjectedPred<U, V>> for Ptr<T>
where
    Self: SiftDown<ProjectedPred<U, V>> + PopHeap<ProjectedPred<U, V>>,
    ProjectedPred<U, V>: CallWithLhsUsedNode<T, Self>,
    concepts::__fn: iterator::CallWithValue<T>,
{
    #[inline(always)]
    unsafe fn __partial_sort_impl(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: Ptr<ProjectedPred<U, V>>,
    ) -> Self {
        __partial_sort_impl_projected_pred::<T, U, V>(__first, __middle, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as PartialSortImplUsedNode<greater<i32>>: __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<greater<i32>>) -> Self = __partial_sort_impl_i32_i32_greater);

pub trait PartialSortImplTunable<T>: Sized {
    unsafe fn __partial_sort_impl(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: impl Fn(T, T) -> bool + Copy,
    ) -> Self;
}

pub trait PartialSortImpl<T>: Sized {
    unsafe fn __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<T>) -> Self;
}

pub trait PartialSortImplUnalignedSlot<T, const N: usize>: Sized {
    unsafe fn __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<T>) -> Self;
}

pub trait PartialSortImplUsedNode<T>: Sized {
    unsafe fn __partial_sort_impl(__first: Self, __middle: Self, __last: Self, __comp: Ptr<T>) -> Self;
}

#[inline]
pub unsafe fn __partial_sort_ptr<T: Copy, U: Copy>(
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    __comp: impl Fn(U, U) -> bool + Copy,
) -> Ptr<T>
where
    Ptr<T>: PartialSortImplTunable<U>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter = <Ptr<T> as PartialSortImplTunable<U>>::__partial_sort_impl(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort<T: Copy, U: Copy>(
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<U>,
) -> Ptr<T>
where
    Ptr<T>: PartialSortImpl<U>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter = <Ptr<T> as PartialSortImpl<U>>::__partial_sort_impl(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ptr_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __middle: __deque_iterator<Ptr<T>>,
    __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> __deque_iterator<Ptr<T>> {
    if deque::eq(__first, __middle) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter = __partial_sort_impl_deque_iterator(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ptr_2<T: Copy>(
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> Ptr<T>
where
    Ptr<T>: SiftDownTunable<Ptr<T>> + IterSwap + PopHeapTunable<Ptr<T>>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter = __partial_sort_impl_2(__first, __middle, __last, __comp);
    last_iter
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_ref_classic_alg_policy<T: Copy, U: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __middle: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: Ptr<U>,
) -> UnalignedSlot<T>
where
    UnalignedSlot<T>: PartialSortImplUnalignedSlot<U, N>,
{
    if __first.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter = <UnalignedSlot<T> as PartialSortImplUnalignedSlot<U, N>>::__partial_sort_impl(
        __first, __middle, __last, __comp,
    );
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_void<T: Copy>(
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<LessVoid>,
) -> Ptr<T>
where
    Ptr<T>: PartialSortImpl<LessVoid>,
{
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter: Ptr<T> =
        <Ptr<T> as PartialSortImpl<LessVoid>>::__partial_sort_impl(__first, __middle, __last, __comp);
    last_iter
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partial_sort_enum_index_comparator<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
) -> AtomicSlot
where
    Dictionary<T, U>: DetailsAt,
{
    if __first.eq(__middle.base) {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    let last_iter = __partial_sort_impl_ref::<_, U>(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ref_range_alg_policy<T: Copy, U: Copy>(
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<U>,
) -> Ptr<T>
where
    Ptr<T>: PartialSortImplUsedNode<U>,
{
    if __first == __middle {
        return IterOpsRangeAlgPolicy::NEXT.call(__middle, __last);
    }
    let last_iter = <Ptr<T> as PartialSortImplUsedNode<U>>::__partial_sort_impl(__first, __middle, __last, __comp);
    last_iter
}

#[cfg(feature = "redline")]
rt::forward!(Ptr<vector<usize, allocator<usize>>> as PartialSort<DataflowReducerReduceClosure>: __partial_sort(__first: Self, __middle: Self, __last: Self, __comp: Ptr<DataflowReducerReduceClosure>) -> Self = __partial_sort::<vector<usize, allocator<usize>>, DataflowReducerReduceClosure>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>> as PartialSort<GetNodeBoundsClosure>: __partial_sort(__first: Self, __middle: Self, __last: Self, __comp: Ptr<GetNodeBoundsClosure>) -> Self = __partial_sort::<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>, GetNodeBoundsClosure>);

impl<T: Copy, U: Copy> PartialSort<Option<unsafe fn(T, T) -> bool>> for Ptr<U>
where
    Self: PartialSortImpl<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __partial_sort(
        __first: Self,
        __middle: Self,
        __last: Self,
        __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
    ) -> Self {
        __partial_sort::<U, Option<unsafe fn(T, T) -> bool>>(__first, __middle, __last, __comp)
    }
}

impl<T: Copy, U: Copy> PartialSort<LessVoid> for Ptr<pair<T, U>>
where
    Self: PartialSortImpl<LessVoid>,
{
    #[inline(always)]
    unsafe fn __partial_sort(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self {
        __partial_sort::<pair<T, U>, LessVoid>(__first, __middle, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<SharedFunctionInfoAndCount> as PartialSort<LessVoid>: __partial_sort(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partial_sort::<SharedFunctionInfoAndCount, LessVoid>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SnapshotScopeId> as PartialSort<LessVoid>: __partial_sort(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partial_sort::<SnapshotScopeId, LessVoid>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TaggedObject> as PartialSort<LessVoid>: __partial_sort(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partial_sort::<TaggedObject, LessVoid>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<ObjectData>> as PartialSort<LessVoid>: __partial_sort(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partial_sort::<Ptr<ObjectData>, LessVoid>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<Capture>> as PartialSort<CaptureIndexLess>: __partial_sort(__first: Self, __middle: Self, __last: Self, __comp: Ptr<CaptureIndexLess>) -> Self = __partial_sort::<Ptr<Capture>, CaptureIndexLess>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<TopLevelLiveRange>> as PartialSort<LiveRangeOrdering>: __partial_sort(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LiveRangeOrdering>) -> Self = __partial_sort::<Ptr<TopLevelLiveRange>, LiveRangeOrdering>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Variable> as PartialSort<IterationOrder<Variable, Ptr<Node>>>: __partial_sort(__first: Self, __middle: Self, __last: Self, __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>) -> Self = __partial_sort::<Variable, IterationOrder<Variable, Ptr<Node>>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<string> as PartialSort<LessVoid>: __partial_sort(__first: Self, __middle: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = crate::src::copies::lib::algorithm::__partial_sort_void);

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __partition_impl(
    mut __first: Ptr<Ptr<ScheduleGraphNode>>,
    __sentinel: Ptr<Ptr<ScheduleGraphNode>>,
    __pred: impl Fn(Ptr<ScheduleGraphNode>) -> bool + Copy,
    p4: bidirectional_iterator_tag,
) -> pair<Ptr<Ptr<ScheduleGraphNode>>, Ptr<Ptr<ScheduleGraphNode>>> {
    let original_last = IterOpsClassicAlgPolicy::next(__first, __sentinel);
    let mut last = original_last;
    loop {
        loop {
            if __first == last {
                return make_pair::<Ptr<Ptr<ScheduleGraphNode>>, Ptr<Ptr<ScheduleGraphNode>>, _, _, _, _>(
                    __first,
                    original_last,
                );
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
                return make_pair::<Ptr<Ptr<ScheduleGraphNode>>, Ptr<Ptr<ScheduleGraphNode>>, _, _, _, _>(
                    __first,
                    original_last,
                );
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
    __first: Ptr<Ptr<ScheduleGraphNode>>,
    __last: Ptr<Ptr<ScheduleGraphNode>>,
    __pred: impl Fn(Ptr<ScheduleGraphNode>) -> bool + Copy,
    __iter_category: random_access_iterator_tag,
) -> pair<Ptr<Ptr<ScheduleGraphNode>>, Ptr<Ptr<ScheduleGraphNode>>> {
    __partition_impl(__first, __last, __pred, bidirectional_iterator_tag { _empty: 0 })
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn partition(
    __first: Ptr<Ptr<ScheduleGraphNode>>,
    __last: Ptr<Ptr<ScheduleGraphNode>>,
    __pred: impl Fn(Ptr<ScheduleGraphNode>) -> bool + Copy,
) -> Ptr<Ptr<ScheduleGraphNode>> {
    let result = __partition(__first, __last, __pred, rt::zeroed!(random_access_iterator_tag));
    result.first
}

#[inline]
pub unsafe fn __pop_heap_ptr_classic_alg_policy<T: Copy, U: Copy>(
    __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: impl Fn(U, U) -> bool + Copy,
    __len: isize,
) where
    Ptr<T>: FloydSiftDownTunable<U> + SiftUpTunable<U>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let __comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move(__first); // create a hole at __first
        let mut hole = <Ptr<T> as FloydSiftDownTunable<U>>::__floyd_sift_down(__first, __comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole.m() = top;
        } else {
            *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(__last);
            hole = hole.add(1);
            *__last.m() = top;
            <Ptr<T> as SiftUpTunable<U>>::__sift_up(__first, hole, __comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let __comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move_3(__first); // create a hole at __first
        let hole = __floyd_sift_down_deque_iterator(__first, __comp_ref, __len);
        __last.dec::<64>();
        if deque::eq(hole, __last) {
            *hole.deref().m() = top;
        } else {
            *hole.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_3(__last);
            hole.inc::<64>();
            *__last.deref().m() = top;
            __sift_up_deque_iterator(__first, hole, __comp_ref, deque::sub::<_, 64>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_ptr_pair_ptr<T: Copy, U: Copy, V: Copy>(
    __first: Ptr<pair<T, U>>,
    mut __last: Ptr<pair<T, U>>,
    __comp: impl Fn(pair<T, V>, pair<T, V>) -> bool + Copy,
    __len: isize,
) where
    Ptr<pair<T, U>>: FloydSiftDownUsize<T, V> + SiftUpUsize<T, V>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let __comp_ref = __comp;
    if __len > 1 {
        let mut top = *IterOpsClassicAlgPolicy::__iter_move(__first); // create a hole at __first
        let mut hole = <Ptr<pair<T, U>> as FloydSiftDownUsize<T, V>>::__floyd_sift_down(__first, __comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            hole.assign_move(top.p());
        } else {
            hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            __last.assign_move(top.p());
            <Ptr<pair<T, U>> as SiftUpUsize<T, V>>::__sift_up(__first, hole, __comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_ptr<_Compare: Copy, T: Copy>(
    __first: Ptr<pair<T, T>>,
    mut __last: Ptr<pair<T, T>>,
    __comp: Ptr<_Compare>,
    __len: isize,
) where
    Ptr<pair<T, T>>: FloydSiftDownVoid<_Compare> + SiftUpVoid<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = *IterOpsClassicAlgPolicy::__iter_move(__first); // create a hole at __first
        let mut hole = <Ptr<pair<T, T>> as FloydSiftDownVoid<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            hole.assign_move(top.p());
        } else {
            hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            __last.assign_move(top.p());
            <Ptr<pair<T, T>> as SiftUpVoid<_Compare>>::__sift_up(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap<_Compare: Copy, T: Copy>(
    __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<_Compare>,
    __len: isize,
) where
    Ptr<T>: FloydSiftDown<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move(__first); // create a hole at __first
        let mut hole = <Ptr<T> as FloydSiftDown<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole.m() = top;
        } else {
            *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(__last);
            hole = hole.add(1);
            *__last.m() = top;
            <Ptr<T> as SiftUp<_Compare>>::__sift_up(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_unaligned_slot<_Compare: Copy, T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: Ptr<_Compare>,
    __len: i32,
) where
    UnalignedSlot<T>: FloydSiftDownUnalignedSlot<_Compare, N> + SiftUpUnalignedSlot<_Compare, N> + Sub,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_5(__first).to_value(); // create a hole at __first
        let mut hole =
            <UnalignedSlot<T> as FloydSiftDownUnalignedSlot<_Compare, N>>::__floyd_sift_down(__first, comp_ref, __len);
        __last.dec::<N>();
        if hole.eq(__last.base) {
            Ptr::to(&mut hole.deref()).assign_value(top);
        } else {
            Ptr::to(&mut hole.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(__last));
            hole.inc::<N>();
            Ptr::to(&mut __last.deref()).assign_value(top);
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
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __comp: Ptr<_Compare>,
    __len: isize,
) where
    __wrap_iter<Ptr<T>>: FloydSiftDownRarityStateEntry<_Compare> + SiftUpRarityStateEntry<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move_2(__first); // create a hole at __first
        let hole = <__wrap_iter<Ptr<T>> as FloydSiftDownRarityStateEntry<_Compare>>::__floyd_sift_down(
            __first, comp_ref, __len,
        );
        __last.dec();
        if eq_wrap_iter(hole, __last) {
            *hole.deref().m() = top;
        } else {
            *hole.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(__last);
            hole.inc();
            *__last.deref().m() = top;
            <__wrap_iter<Ptr<T>> as SiftUpRarityStateEntry<_Compare>>::__sift_up(
                __first,
                hole,
                comp_ref,
                sub_wrap_iter(hole, __first),
            );
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __pop_heap_atomic_slot<T: Copy, U: Copy>(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
    __len: i32,
) where
    Dictionary<T, U>: DetailsAt,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        let top = IterOpsClassicAlgPolicy::__iter_move_4(__first).to_u32(); // create a hole at __first
        let mut hole = __floyd_sift_down_ref_enum_index_comparator::<_, U>(__first, comp_ref, __len);
        __last.dec::<{ SLOT_DATA_SIZE_U32 }>();
        if hole.eq(__last.base) {
            Ptr::to(&mut hole.deref()).assign_u32(top);
        } else {
            Ptr::to(&mut hole.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(__last));
            hole.inc::<{ SLOT_DATA_SIZE_U32 }>();
            Ptr::to(&mut __last.deref()).assign_u32(top);
            __sift_up_ref_enum_index_comparator::<_, U>(__first, hole, comp_ref, slots_atomic::sub(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_ptr_range_alg_policy<_Compare: Copy, T: Copy>(
    __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<_Compare>,
    __len: isize,
) where
    Ptr<T>: FloydSiftDownUsedNode<_Compare> + SiftUp<_Compare>,
{
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__first); // create a hole at __first
        let mut hole = <Ptr<T> as FloydSiftDownUsedNode<_Compare>>::__floyd_sift_down(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole.m() = top;
        } else {
            *hole.m() = *IterOpsRangeAlgPolicy::ITER_MOVE.call(__last);
            hole = hole.add(1);
            *__last.m() = top;
            <Ptr<T> as SiftUp<_Compare>>::__sift_up(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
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
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: Ptr<T>, __len: isize);
}

pub trait SiftUpRarityStateEntry<T>: Sized {
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: Ptr<T>, __len: isize);
}

pub trait FloydSiftDownTunable<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: impl Fn(T, T) -> bool + Copy, __len: isize) -> Self;
}

pub trait FloydSiftDownUsize<T, U>: Sized {
    unsafe fn __floyd_sift_down(
        __first: Self,
        __comp: impl Fn(pair<T, U>, pair<T, U>) -> bool + Copy,
        __len: isize,
    ) -> Self;
}

pub trait FloydSiftDownVoid<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: Ptr<T>, __len: isize) -> Self;
}

pub trait FloydSiftDown<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: Ptr<T>, __len: isize) -> Self;
}

pub trait FloydSiftDownUnalignedSlot<T, const N: usize>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: Ptr<T>, __len: i32) -> Self;
}

pub trait FloydSiftDownRarityStateEntry<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: Ptr<T>, __len: isize) -> Self;
}

pub trait FloydSiftDownUsedNode<T>: Sized {
    unsafe fn __floyd_sift_down(__first: Self, __comp: Ptr<T>, __len: isize) -> Self;
}

impl<T: Copy> PopHeapTunable<Ptr<T>> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy, __len: isize) {
        __pop_heap_ptr_classic_alg_policy::<Ptr<T>, Ptr<T>>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<FastIterateArrayEntry> as PopHeapTunable<FastIterateArrayEntry>: __pop_heap(__first: Self, __last: Self, __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy, __len: isize) = __pop_heap_ptr_classic_alg_policy::<FastIterateArrayEntry, FastIterateArrayEntry>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as PopHeapTunable<usize>: __pop_heap(__first: Self, __last: Self, __comp: impl Fn(usize, usize) -> bool + Copy, __len: isize) = __pop_heap_ptr_classic_alg_policy::<i32, usize>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ObjectStatsObjectData> as PopHeapTunable<Ptr<ObjectStatsObjectData>>: __pop_heap(__first: Self, __last: Self, __comp: impl Fn(Ptr<ObjectStatsObjectData>, Ptr<ObjectStatsObjectData>) -> bool + Copy, __len: isize) = __pop_heap_ptr_classic_alg_policy::<ObjectStatsObjectData, Ptr<ObjectStatsObjectData>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Handle_2<String>> as PopHeapTunable<Handle_2<String>>: __pop_heap(__first: Self, __last: Self, __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy, __len: isize) = __pop_heap_ptr_classic_alg_policy::<Handle_2<String>, Handle_2<String>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BuiltinDensitySlot> as PopHeapTunable<BuiltinDensitySlot>: __pop_heap(__first: Self, __last: Self, __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy, __len: isize) = __pop_heap_ptr_classic_alg_policy::<BuiltinDensitySlot, BuiltinDensitySlot>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LiftoffStackSlotsSlot> as PopHeapTunable<Ptr<LiftoffStackSlotsSlot>>: __pop_heap(__first: Self, __last: Self, __comp: impl Fn(Ptr<LiftoffStackSlotsSlot>, Ptr<LiftoffStackSlotsSlot>) -> bool + Copy, __len: isize) = __pop_heap_ptr_classic_alg_policy::<LiftoffStackSlotsSlot, Ptr<LiftoffStackSlotsSlot>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as PopHeapTunable<u32>: __pop_heap(__first: Self, __last: Self, __comp: impl Fn(u32, u32) -> bool + Copy, __len: isize) = __pop_heap_ptr_classic_alg_policy::<u32, u32>);
#[cfg(feature = "testing")]
rt::forward!(Ptr<InstructionStatisticsEntry> as PopHeapTunable<InstructionStatisticsEntry>: __pop_heap(__first: Self, __last: Self, __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy, __len: isize) = __pop_heap_ptr_classic_alg_policy::<InstructionStatisticsEntry, InstructionStatisticsEntry>);
#[cfg(feature = "redline")]
rt::forward!(Ptr<vector<usize, allocator<usize>>> as PopHeap<DataflowReducerReduceClosure>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<DataflowReducerReduceClosure>, __len: isize) = algorithm::__pop_heap);

impl<T: Copy, V: Copy, U: Copy> PopHeapTunable<pair<T, V>> for Ptr<pair<T, U>>
where
    Self: FloydSiftDownUsize<T, V> + SiftUpUsize<T, V>,
{
    #[inline(always)]
    unsafe fn __pop_heap(
        __first: Self,
        __last: Self,
        __comp: impl Fn(pair<T, V>, pair<T, V>) -> bool + Copy,
        __len: isize,
    ) {
        __pop_heap_ptr_pair_ptr::<T, U, V>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>> as PopHeap<GetNodeBoundsClosure>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<GetNodeBoundsClosure>, __len: isize) = __pop_heap_ptr::<GetNodeBoundsClosure, Ptr<rt::c_void>>);
#[cfg(feature = "testing")]
rt::forward!(Ptr<pair<u32, u32>> as PopHeap<Option<unsafe fn(usize, usize) -> bool>>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(usize, usize) -> bool>>, __len: isize) = __pop_heap_ptr::<Option<unsafe fn(usize, usize) -> bool>, u32>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, usize>> as PopHeap<LessVoid>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __len: isize) = __pop_heap_ptr::<LessVoid, usize>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>> as PopHeapTunable<unique_ptr<WasmCode, default_delete<WasmCode>>>: __pop_heap(__first: Self, __last: Self, __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool + Copy, __len: isize) = __pop_heap_wasm_code);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<StateTransition> as PopHeapTunable<Ptr<StateTransition>>: __pop_heap(__first: Self, __last: Self, __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy, __len: isize) = __pop_heap_state_transition);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<string, Ptr<Regexp>>> as PopHeapTunable<Ptr<pair<string, Ptr<Regexp>>>>: __pop_heap(__first: Self, __last: Self, __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy, __len: isize) = __pop_heap_string);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IndexValue<i32>> as PopHeap<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>, __len: isize) = __pop_heap::<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>, IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CoverageBlock> as PopHeap<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>, __len: isize) = __pop_heap::<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>, CoverageBlock>);

impl<T: Copy, U: Copy> PopHeap<T> for Ptr<Ptr<U>>
where
    Self: FloydSiftDown<T> + SiftUp<T>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<T>, __len: isize) {
        __pop_heap::<T, Ptr<U>>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<NumberFormatSpan> as PopHeap<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>, __len: isize) = __pop_heap::<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>, NumberFormatSpan>);

impl<T: Copy> PopHeap<Option<unsafe fn(T, T) -> bool>> for Ptr<f64>
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(T, T) -> bool>>, __len: isize) {
        __pop_heap::<Option<unsafe fn(T, T) -> bool>, f64>(__first, __last, __comp, __len)
    }
}

impl<T: Copy> PopHeap<Option<unsafe fn(T, T) -> bool>> for Ptr<f32>
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(T, T) -> bool>>, __len: isize) {
        __pop_heap::<Option<unsafe fn(T, T) -> bool>, f32>(__first, __last, __comp, __len)
    }
}

impl<T: Copy> PopHeap<Option<unsafe fn(T, T) -> bool>> for Ptr<i32>
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(T, T) -> bool>>, __len: isize) {
        __pop_heap::<Option<unsafe fn(T, T) -> bool>, i32>(__first, __last, __comp, __len)
    }
}

impl<T: Copy> PopHeap<Option<unsafe fn(T, T) -> bool>> for Ptr<isize>
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(T, T) -> bool>>, __len: isize) {
        __pop_heap::<Option<unsafe fn(T, T) -> bool>, isize>(__first, __last, __comp, __len)
    }
}

impl<T: Copy> PopHeap<Option<unsafe fn(T, T) -> bool>> for Ptr<i16>
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(T, T) -> bool>>, __len: isize) {
        __pop_heap::<Option<unsafe fn(T, T) -> bool>, i16>(__first, __last, __comp, __len)
    }
}

impl<T: Copy> PopHeap<Option<unsafe fn(T, T) -> bool>> for Ptr<i8>
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(T, T) -> bool>>, __len: isize) {
        __pop_heap::<Option<unsafe fn(T, T) -> bool>, i8>(__first, __last, __comp, __len)
    }
}

impl<T: Copy> PopHeap<Option<unsafe fn(T, T) -> bool>> for Ptr<u8>
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(T, T) -> bool>>, __len: isize) {
        __pop_heap::<Option<unsafe fn(T, T) -> bool>, u8>(__first, __last, __comp, __len)
    }
}

impl<T: Copy> PopHeap<Option<unsafe fn(T, T) -> bool>> for Ptr<u32>
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(T, T) -> bool>>, __len: isize) {
        __pop_heap::<Option<unsafe fn(T, T) -> bool>, u32>(__first, __last, __comp, __len)
    }
}

impl<T: Copy> PopHeap<Option<unsafe fn(T, T) -> bool>> for Ptr<usize>
where
    Self: FloydSiftDown<Option<unsafe fn(T, T) -> bool>> + SiftUp<Option<unsafe fn(T, T) -> bool>>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(T, T) -> bool>>, __len: isize) {
        __pop_heap::<Option<unsafe fn(T, T) -> bool>, usize>(__first, __last, __comp, __len)
    }
}

rt::forward!(Ptr<u16> as PopHeap<Option<unsafe fn(u16, u16) -> bool>>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) = __pop_heap::<Option<unsafe fn(u16, u16) -> bool>, u16>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SnapshotScopeId> as PopHeap<LessVoid>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __len: isize) = __pop_heap::<LessVoid, SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TaggedObject> as PopHeap<LessVoid>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __len: isize) = __pop_heap::<LessVoid, TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Variable> as PopHeap<IterationOrder<Variable, Ptr<Node>>>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>, __len: isize) = __pop_heap::<IterationOrder<Variable, Ptr<Node>>, Variable>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BreakLocation> as PopHeap<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>, __len: isize) = __pop_heap_break_location);
#[cfg(feature = "shell")]
rt::forward!(Ptr<pair<string, Ptr<Counter>>> as PopHeap<LessVoid>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __len: isize) = crate::src::d8::copies::lib::algorithm::__pop_heap);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<string> as PopHeap<LessVoid>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __len: isize) = crate::src::torque::copies::lib::algorithm::__pop_heap_string);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SharedFunctionInfoAndCount> as PopHeap<LessVoid>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __len: isize) = __pop_heap_shared_function_info_and_count);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ObjectSlotKind> as PopHeap<LessVoid>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __len: isize) = __pop_heap_object_slot_kind);

impl<T: Copy> PopHeapRarityStateEntry<less<T>> for __wrap_iter<Ptr<T>>
where
    less<T>: CallWithValueRarityStateEntry<T>,
{
    #[inline(always)]
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<less<T>>, __len: isize) {
        __pop_heap_wrap_iter::<less<T>, T>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<Ptr<InliningTree>>> as PopHeapRarityStateEntry<TreeNodeOrdering>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<TreeNodeOrdering>, __len: isize) = __pop_heap_wrap_iter::<TreeNodeOrdering, Ptr<InliningTree>>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<DelayedEntry>> as PopHeapRarityStateEntry<DelayedEntryCompare>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<DelayedEntryCompare>, __len: isize) = __pop_heap_delayed_entry);
#[cfg(feature = "v8")]
rt::forward!(Ptr<UsedNode> as PopHeap<ProjectedPred<less<Ptr<ValueNode>>, isize>>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>, __len: isize) = __pop_heap_ptr_range_alg_policy::<ProjectedPred<less<Ptr<ValueNode>>, isize>, UsedNode>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as PopHeap<greater<i32>>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<greater<i32>>, __len: isize) = __pop_heap_ptr_range_alg_policy::<greater<i32>, i32>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LoopInfo> as PopHeap<ProjectedPred<RangesLess, rt::MemberFn>>: __pop_heap(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>, __len: isize) = __pop_heap_loop_info);

pub trait PopHeapRarityStateEntry<_Compare>: Sized {
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<_Compare>, __len: isize);
}

#[inline]
pub unsafe fn pop_heap<_Compare: Copy, T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    mut __comp: _Compare,
) where
    __wrap_iter<Ptr<T>>: PopHeapRarityStateEntry<_Compare>,
{
    let len = sub_wrap_iter(__last, __first);
    <__wrap_iter<Ptr<T>> as PopHeapRarityStateEntry<_Compare>>::__pop_heap(__first, __last, __comp.p(), len);
}

pub trait Add<Subclass>: Sized {
    unsafe fn add(&self, i: u32) -> Subclass;
}

pub trait CallWithLhsUnalignedSlotReference<_Up, _Tp>: Sized {
    unsafe fn call(&self, __lhs: _Tp, __rhs: _Up) -> bool;
}

#[inline]
pub unsafe fn __sift_up_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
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
pub unsafe fn __sift_up_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    mut __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.add::<64>(__len);
        if __comp(*ptr.deref(), *(*__last.dec::<64>()).deref()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_3(__last);
            loop {
                *__last.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_3(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.add::<64>(__len);
                if !__comp(*ptr.deref(), t) {
                    break;
                }
            }
            *__last.deref().m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_2<T: Copy>(
    __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp(ptr, {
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
                if !__comp(ptr, t.p()) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_fn_ptr<T: Copy>(
    __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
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
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_fn_ptr_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(
            (*ptr).raw(),
            (*{
                __last = __last.sub(1);
                __last
            })
            .raw(),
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
                if !rt::known(*__comp)((*ptr).raw(), t.raw()) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up<T: Copy>(
    __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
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
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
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
            *__last.m() = t;
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_up_fn_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
    mut __len: i32,
) where
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
{
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, __len as u32);
        if rt::known(*__comp)(ptr.deref().to_value(), (*__last.dec::<N>()).deref().to_value()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_5(__last).to_value();
            loop {
                Ptr::to(&mut __last.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, __len as u32);
                if !rt::known(*__comp)(ptr.deref().to_value(), t) {
                    break;
                }
            }
            Ptr::to(&mut __last.deref()).assign_value(t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_void_ptr<T: Copy>(__first: Ptr<T>, mut __last: Ptr<T>, __comp: Ptr<LessVoid>, mut __len: isize)
where
    LessVoid: CallWithLhs<T, T>,
{
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr;
        __last = __last.sub(1);
        let p_2 = __last;
        if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *p, *p_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(__last);
            loop {
                *__last.m() = *IterOpsClassicAlgPolicy::__iter_move(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !<LessVoid as CallWithLhs<T, T>>::call(&__comp, *ptr, t) {
                    break;
                }
            }
            *__last.m() = t;
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_up_void_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: Ptr<LessVoid>,
    mut __len: i32,
) where
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, __len as u32);
        let a = ptr.deref();
        let a_2 = (*__last.dec::<N>()).deref();
        if __comp.call_unaligned_slot_reference_unaligned_slot_reference(a, a_2) {
            let t = IterOpsClassicAlgPolicy::__iter_move_5(__last).to_value();
            loop {
                Ptr::to(&mut __last.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, __len as u32);
                if !<LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
                    &__comp,
                    ptr.deref(),
                    t,
                ) {
                    break;
                }
            }
            Ptr::to(&mut __last.deref()).assign_value(t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_ref_less<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    mut __last: __wrap_iter<Ptr<T>>,
    __comp: Ptr<less<T>>,
    mut __len: isize,
) where
    less<T>: CallWithValueRarityStateEntry<T>,
{
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.add(__len);
        let p = ptr.deref();
        let p_2 = (*__last.dec()).deref();
        if <less<T> as CallWithValueRarityStateEntry<T>>::call(&__comp, *p, *p_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_2(__last);
            loop {
                *__last.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.add(__len);
                if !<less<T> as CallWithValueRarityStateEntry<T>>::call(&__comp, *ptr.deref(), t) {
                    break;
                }
            }
            *__last.deref().m() = t;
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_up_ref_enum_index_comparator<T: Copy, U: Copy>(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
    mut __len: i32,
) where
    Dictionary<T, U>: DetailsAt,
{
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.add(__len as u32);
        if __comp.call::<U>(ptr.deref().to_u32(), (*__last.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_4(__last).to_u32();
            loop {
                Ptr::to(&mut __last.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.add(__len as u32);
                if !__comp.call::<U>(ptr.deref().to_u32(), t) {
                    break;
                }
            }
            Ptr::to(&mut __last.deref()).assign_u32(t);
        }
    }
}

pub trait CallWithValueRarityStateEntry<_Tp>: Sized {
    unsafe fn call(&self, __x: _Tp, __y: _Tp) -> bool;
}

impl<T: Copy> SiftUpTunable<Ptr<T>> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy, __len: isize) {
        __sift_up_ptr::<T>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<FastIterateArrayEntry> as SiftUpTunable<FastIterateArrayEntry>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy, __len: isize) = __sift_up_fast_iterate_array_entry);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as SiftUpTunable<usize>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(usize, usize) -> bool + Copy, __len: isize) = __sift_up_i32_i32_ptr);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, u32>> as SiftUpUsize<usize, u32>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy, __len: isize) = __sift_up_usize_pair_usize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>> as SiftUpVoid<GetNodeBoundsClosure>: __sift_up(__first: Self, __last: Self, __comp: Ptr<GetNodeBoundsClosure>, __len: isize) = __sift_up_void);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, Ptr<NormalPage>>> as SiftUpUsize<usize, Ptr<NormalPage>>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy, __len: isize) = __sift_up_usize_pair_usize_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ObjectStatsObjectData> as SiftUpTunable<Ptr<ObjectStatsObjectData>>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(Ptr<ObjectStatsObjectData>, Ptr<ObjectStatsObjectData>) -> bool + Copy, __len: isize) = __sift_up_2::<ObjectStatsObjectData>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LiftoffStackSlotsSlot> as SiftUpTunable<Ptr<LiftoffStackSlotsSlot>>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(Ptr<LiftoffStackSlotsSlot>, Ptr<LiftoffStackSlotsSlot>) -> bool + Copy, __len: isize) = __sift_up_2::<LiftoffStackSlotsSlot>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Handle_2<String>> as SiftUpTunable<Handle_2<String>>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy, __len: isize) = __sift_up_string);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BuiltinDensitySlot> as SiftUpTunable<BuiltinDensitySlot>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy, __len: isize) = __sift_up_builtin_density_slot);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as SiftUpTunable<u32>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(u32, u32) -> bool + Copy, __len: isize) = __sift_up_u32_u32);
#[cfg(feature = "testing")]
rt::forward!(Ptr<InstructionStatisticsEntry> as SiftUpTunable<InstructionStatisticsEntry>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy, __len: isize) = __sift_up_instruction_statistics_entry);
#[cfg(feature = "testing")]
rt::forward!(Ptr<pair<i32, i32>> as SiftUpUsize<i32, u32>: __sift_up(__first: Self, __last: Self, __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy, __len: isize) = __sift_up_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IndexValue<i32>> as SiftUp<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>, __len: isize) = __sift_up_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CoverageBlock> as SiftUp<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>, __len: isize) = __sift_up_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NumberFormatSpan> as SiftUp<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>, __len: isize) = __sift_up_fn_ptr::<NumberFormatSpan>);

impl<T: Copy> SiftUp<Option<unsafe fn(*const T, *const T) -> bool>> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __sift_up(
        __first: Self,
        __last: Self,
        __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
        __len: isize,
    ) {
        __sift_up_fn_ptr_ptr::<T>(__first, __last, __comp, __len)
    }
}

rt::forward!(Ptr<f64> as SiftUp<Option<unsafe fn(f64, f64) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(f64, f64) -> bool>>, __len: isize) = __sift_up::<f64>);
rt::forward!(Ptr<f32> as SiftUp<Option<unsafe fn(f32, f32) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(f32, f32) -> bool>>, __len: isize) = __sift_up::<f32>);
rt::forward!(Ptr<i32> as SiftUp<Option<unsafe fn(i32, i32) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(i32, i32) -> bool>>, __len: isize) = __sift_up::<i32>);
rt::forward!(Ptr<isize> as SiftUp<Option<unsafe fn(isize, isize) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(isize, isize) -> bool>>, __len: isize) = __sift_up::<isize>);
rt::forward!(Ptr<i16> as SiftUp<Option<unsafe fn(i16, i16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(i16, i16) -> bool>>, __len: isize) = __sift_up::<i16>);
rt::forward!(Ptr<i8> as SiftUp<Option<unsafe fn(i8, i8) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(i8, i8) -> bool>>, __len: isize) = __sift_up::<i8>);
rt::forward!(Ptr<u8> as SiftUp<Option<unsafe fn(u8, u8) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u8, u8) -> bool>>, __len: isize) = __sift_up::<u8>);
rt::forward!(Ptr<u32> as SiftUp<Option<unsafe fn(u32, u32) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u32, u32) -> bool>>, __len: isize) = __sift_up::<u32>);
rt::forward!(Ptr<usize> as SiftUp<Option<unsafe fn(usize, usize) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(usize, usize) -> bool>>, __len: isize) = __sift_up::<usize>);
rt::forward!(Ptr<u16> as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) = __sift_up::<u16>);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> SiftUpUnalignedSlot<Option<unsafe fn(T, T) -> bool>, N> for UnalignedSlot<T>
where
    SlotBase<Self, T, 1>: Add<Self>,
{
    #[inline(always)]
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(T, T) -> bool>>, __len: i32) {
        __sift_up_fn_unaligned_slot::<T, N>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "testing")]
rt::forward!(Ptr<pair<u32, u32>> as SiftUpVoid<Option<unsafe fn(usize, usize) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(usize, usize) -> bool>>, __len: isize) = __sift_up_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<f64> as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) = __sift_up_f64);
#[cfg(feature = "v8")]
rt::forward!(Ptr<f32> as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) = __sift_up_f32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) = __sift_up_i32_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<isize> as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) = __sift_up_isize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i16> as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) = __sift_up_i16);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) = __sift_up_i8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u8> as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) = __sift_up_u8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) = __sift_up_u32_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<usize> as SiftUp<Option<unsafe fn(u16, u16) -> bool>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) = __sift_up_usize_ptr);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, usize>> as SiftUpVoid<LessVoid>: __sift_up(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __len: isize) = __sift_up_usize_pair_void);

impl<T: Copy> SiftUp<LessVoid> for Ptr<T>
where
    LessVoid: CallWithLhs<T, T>,
{
    #[inline(always)]
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __len: isize) {
        __sift_up_void_ptr::<T>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> SiftUpUnalignedSlot<LessVoid, N> for UnalignedSlot<T>
where
    SlotBase<Self, T, 1>: Add<Self>,
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    #[inline(always)]
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __len: i32) {
        __sift_up_void_unaligned_slot::<T, N>(__first, __last, __comp, __len)
    }
}

impl<T: Copy> SiftUpRarityStateEntry<less<T>> for __wrap_iter<Ptr<T>>
where
    less<T>: CallWithValueRarityStateEntry<T>,
{
    #[inline(always)]
    unsafe fn __sift_up(__first: Self, __last: Self, __comp: Ptr<less<T>>, __len: isize) {
        __sift_up_ref_less::<T>(__first, __last, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<Capture>> as SiftUp<CaptureIndexLess>: __sift_up(__first: Self, __last: Self, __comp: Ptr<CaptureIndexLess>, __len: isize) = __sift_up_capture);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<TopLevelLiveRange>> as SiftUp<LiveRangeOrdering>: __sift_up(__first: Self, __last: Self, __comp: Ptr<LiveRangeOrdering>, __len: isize) = __sift_up_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Variable> as SiftUp<IterationOrder<Variable, Ptr<Node>>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>, __len: isize) = __sift_up_variable);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<MaglevCallSiteInfo>> as SiftUp<MaglevCallSiteInfoCompare>: __sift_up(__first: Self, __last: Self, __comp: Ptr<MaglevCallSiteInfoCompare>, __len: isize) = __sift_up_maglev_call_site_info);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<Ptr<InliningTree>>> as SiftUpRarityStateEntry<TreeNodeOrdering>: __sift_up(__first: Self, __last: Self, __comp: Ptr<TreeNodeOrdering>, __len: isize) = __sift_up_inlining_tree);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<DelayedEntry>> as SiftUpRarityStateEntry<DelayedEntryCompare>: __sift_up(__first: Self, __last: Self, __comp: Ptr<DelayedEntryCompare>, __len: isize) = __sift_up_delayed_entry);
#[cfg(feature = "v8")]
rt::forward!(Ptr<UsedNode> as SiftUp<ProjectedPred<less<Ptr<ValueNode>>, isize>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>, __len: isize) = __sift_up_used_node);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as SiftUp<greater<i32>>: __sift_up(__first: Self, __last: Self, __comp: Ptr<greater<i32>>, __len: isize) = __sift_up_i32_i32_greater);

#[inline]
pub unsafe fn __push_heap<_Compare: Copy, T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __comp: Ptr<_Compare>,
) where
    __wrap_iter<Ptr<T>>: SiftUpRarityStateEntry<_Compare>,
{
    let len = sub_wrap_iter(__last, __first);
    <__wrap_iter<Ptr<T>> as SiftUpRarityStateEntry<_Compare>>::__sift_up(__first, __last, __comp, len);
}

impl<_Compare: Copy, T: Copy> PushHeap<_Compare> for __wrap_iter<Ptr<T>>
where
    Self: SiftUpRarityStateEntry<_Compare>,
{
    #[inline(always)]
    unsafe fn __push_heap(__first: Self, __last: Self, __comp: Ptr<_Compare>) {
        __push_heap::<_Compare, T>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<MaglevCallSiteInfo>> as PushHeap<MaglevCallSiteInfoCompare>: __push_heap(__first: Self, __last: Self, __comp: Ptr<MaglevCallSiteInfoCompare>) = crate::src::copies::lib::algorithm::__push_heap);

pub trait PushHeap<_Compare>: Sized {
    unsafe fn __push_heap(__first: Self, __last: Self, __comp: Ptr<_Compare>);
}

#[inline]
pub unsafe fn push_heap<_RandomAccessIterator: Copy, _Compare: Copy>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
    mut __comp: _Compare,
) where
    _RandomAccessIterator: PushHeap<_Compare>,
{
    <_RandomAccessIterator as PushHeap<_Compare>>::__push_heap(__first, __last, __comp.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of {
    pub _empty: u8,
}

pub const ALL_OF: __all_of = __all_of { _empty: 0 };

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
    pub unsafe fn __sort_fn_impl<_Comp: Copy, _Proj: Copy, T: Copy>(
        __first: Ptr<T>,
        __last: Ptr<T>,
        __comp: Ptr<_Comp>,
        __proj: Ptr<_Proj>,
    ) -> Ptr<T>
    where
        ProjectedPred<_Comp, _Proj>: CallWithLhsUsedNode<T, Ptr<T>>,
        concepts::__fn: iterator::CallWithValue<T>,
        Ptr<T>: InsertionSortUsedNode<_Comp, _Proj>
            + InsertionSortUnguardedUsedNode<_Comp, _Proj>
            + SiftDown<ProjectedPred<_Comp, _Proj>>
            + PopHeap<ProjectedPred<_Comp, _Proj>>
            + PartitionWithEqualsOnLeftLoopInfo<_Comp, _Proj>
            + PartitionWithEqualsOnRightLoopInfo<_Comp, _Proj>
            + InsertionSortIncompleteUsedNode<_Comp, _Proj>,
    {
        let last_iter = NEXT.call(__first, __last);
        let mut projected_comp = __make_projected(__comp, __proj);
        __sort_impl(__first, last_iter, projected_comp.p());
        last_iter
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call<_Comp: Copy, _Proj: Copy, T: Copy, U: Copy, V: Copy>(
        self,
        __r: T,
        mut __comp: _Comp,
        mut __proj: _Proj,
    ) -> Ptr<U>
    where
        ProjectedPred<_Comp, _Proj>: CallWithLhsUsedNode<U, Ptr<U>>,
        concepts::__fn: iterator::CallWithValue<U>,
        Ptr<U>: InsertionSortUsedNode<_Comp, _Proj>
            + InsertionSortUnguardedUsedNode<_Comp, _Proj>
            + SiftDown<ProjectedPred<_Comp, _Proj>>
            + PopHeap<ProjectedPred<_Comp, _Proj>>
            + PartitionWithEqualsOnLeftLoopInfo<_Comp, _Proj>
            + PartitionWithEqualsOnRightLoopInfo<_Comp, _Proj>
            + InsertionSortIncompleteUsedNode<_Comp, _Proj>,
        ranges::__fn: Call<T, U, Ptr<V>>,
        EndFn: Call_2<T, U, Ptr<V>>,
    {
        Self::__sort_fn_impl(
            <ranges::__fn as Call<T, U, Ptr<V>>>::call(&BEGIN, __r),
            <EndFn as Call_2<T, U, Ptr<V>>>::call(&END, __r),
            __comp.p(),
            __proj.p(),
        )
    }
}

pub trait Call<T, U, _Tp>: Sized {
    unsafe fn call(&self, __t: T) -> Ptr<U>;
}

pub trait Call_2<T, U, _Tp>: Sized {
    unsafe fn call(&self, __t: T) -> Ptr<U>;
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

pub const UPPER_BOUND: __upper_bound = __upper_bound { _empty: 0 };

#[inline]
pub unsafe fn remove<T: Copy>(
    mut __first: __wrap_iter<Ptr<Ptr<T>>>,
    __last: __wrap_iter<Ptr<Ptr<T>>>,
    __value: Ptr<Ptr<T>>,
) -> __wrap_iter<Ptr<Ptr<T>>> {
    __first = find_wrap_iter::<_, _, *mut T>(__first, __last, __value);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if *i.deref() != *__value {
                *__first.deref().m() = *i.deref();
                __first.inc();
            }
        }
    }
    __first
}

#[cfg(feature = "testing")]
rt::forward!(__wrap_iter<Ptr<Global<Context>>> as Remove<Local<Context>>: remove(__first: Self, __last: Self, __value: Ptr<Local<Context>>) -> Self = crate::test_::common::copies::lib::algorithm::remove);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<String16>> as Remove<String16>: remove(__first: Self, __last: Self, __value: Ptr<String16>) -> Self = remove_string16);

#[inline]
pub unsafe fn remove_if_f64(
    mut __first: __wrap_iter<Ptr<f64>>,
    __last: __wrap_iter<Ptr<f64>>,
    __pred: impl Fn(f64) -> bool + Copy,
) -> __wrap_iter<Ptr<f64>> {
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
pub unsafe fn remove_if_f32(
    mut __first: __wrap_iter<Ptr<f32>>,
    __last: __wrap_iter<Ptr<f32>>,
    __pred: impl Fn(f32) -> bool + Copy,
) -> __wrap_iter<Ptr<f32>> {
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
pub unsafe fn remove_if_wrap_iter<T: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
) -> __wrap_iter<Ptr<T>> {
    __first = find_if_wrap_iter_wrap_iter(__first, __last, __pred);
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred(i.deref()) {
                *__first.deref().m() = *i.deref();
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if<T: Copy>(
    mut __first: __wrap_iter<Ptr<Ptr<T>>>,
    __last: __wrap_iter<Ptr<Ptr<T>>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
) -> __wrap_iter<Ptr<Ptr<T>>> {
    __first = find_if_wrap_iter_ptr_closure(__first, __last, __pred);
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
pub unsafe fn remove_if_ptr_wrap_iter<T: Copy>(
    mut __first: __wrap_iter<Ptr<Ptr<T>>>,
    __last: __wrap_iter<Ptr<Ptr<T>>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
) -> __wrap_iter<Ptr<Ptr<T>>> {
    __first = find_if_wrap_iter_ptr(__first, __last, __pred);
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
pub unsafe fn remove_if_ptr<T: Copy>(
    mut __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __pred: impl Fn(Ptr<T>) -> bool + Copy,
) -> Ptr<Ptr<T>> {
    __first = find_if_ptr_ptr(__first, __last, __pred);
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

#[cfg(feature = "v8")]
impl RemoveIf<f64> for __wrap_iter<Ptr<f64>> {
    #[inline(always)]
    unsafe fn remove_if(__first: Self, __last: Self, __pred: impl Fn(f64) -> bool + Copy) -> Self {
        remove_if_f64(__first, __last, __pred)
    }
}

#[cfg(feature = "v8")]
impl RemoveIf<f32> for __wrap_iter<Ptr<f32>> {
    #[inline(always)]
    unsafe fn remove_if(__first: Self, __last: Self, __pred: impl Fn(f32) -> bool + Copy) -> Self {
        remove_if_f32(__first, __last, __pred)
    }
}

#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<Ptr<BuiltinFunction>> as crate::lib::vector::RemoveIf<BuiltinFunction>: remove_if(__first: Self, __last: Self, __pred: impl Fn(Ptr<BuiltinFunction>) -> bool + Copy) -> Self = remove_if_wrap_iter::<BuiltinFunction>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<AllocationObserverCounter>> as crate::lib::vector::RemoveIf<AllocationObserverCounter>: remove_if(__first: Self, __last: Self, __pred: impl Fn(Ptr<AllocationObserverCounter>) -> bool + Copy) -> Self = remove_if_wrap_iter::<AllocationObserverCounter>);

impl<T: Copy> crate::lib::vector::RemoveIf<T> for __wrap_iter<Ptr<Ptr<T>>> {
    #[inline(always)]
    unsafe fn remove_if(__first: Self, __last: Self, __pred: impl Fn(Ptr<T>) -> bool + Copy) -> Self {
        remove_if_ptr_wrap_iter::<T>(__first, __last, __pred)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<PooledVirtualMemory>> as RemoveIfPooledVirtualMemory<PooledVirtualMemory>: remove_if(__first: Self, __last: Self, __pred: impl Fn(Ptr<PooledVirtualMemory>) -> bool + Copy) -> Self = remove_if_pooled_virtual_memory);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<PooledPage>> as RemoveIfPooledVirtualMemory<PooledPage>: remove_if(__first: Self, __last: Self, __pred: impl Fn(Ptr<PooledPage>) -> bool + Copy) -> Self = remove_if_pooled_page);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<WeakScriptHandle>> as RemoveIfPooledVirtualMemory<WeakScriptHandle>: remove_if(__first: Self, __last: Self, __pred: impl Fn(Ptr<WeakScriptHandle>) -> bool + Copy) -> Self = remove_if_weak_script_handle);

#[inline]
pub unsafe fn replace(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __old_value: Ptr<i8>,
    __new_value: Ptr<i8>,
) {
    while !eq_wrap_iter(__first, __last) {
        if *__first.deref() == *__old_value {
            *__first.deref().m() = *__new_value;
        }
        __first.inc();
    }
}

#[inline]
pub unsafe fn __reverse_impl<T: Copy>(mut __first: Ptr<T>, mut __last: Ptr<T>, p3: random_access_iterator_tag)
where
    Ptr<T>: IterSwap,
{
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_ptr_2<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    p3: random_access_iterator_tag,
) where
    __wrap_iter<Ptr<T>>: IterSwap,
{
    if !eq_wrap_iter(__first, __last) {
        while lt_strong_ordering(
            {
                let p = __last.dec();
                cmp(__first, *p)
            },
            CmpUnspecifiedParam { _empty: 0 },
        ) {
            IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            __first.inc();
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_ptr<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    p3: random_access_iterator_tag,
) where
    __wrap_iter<Ptr<T>>: IterSwap,
{
    if !eq_wrap_iter(__first, __last) {
        while lt_strong_ordering_2(
            {
                let p = __last.dec();
                cmp(__first, *p)
            },
            CmpUnspecifiedParam { _empty: 0 },
        ) {
            IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            __first.inc();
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
    if __first.ne(__last.base) {
        while {
            let a = __last.dec::<N>().base;
            __first.lt(a)
        } {
            IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            __first.inc::<N>();
        }
    }
}

impl<T: Copy> ReverseImpl<0> for Ptr<T>
where
    Self: IterSwap,
{
    #[inline(always)]
    unsafe fn __reverse_impl(__first: Self, __last: Self, p3: random_access_iterator_tag) {
        __reverse_impl::<T>(__first, __last, p3)
    }
}

impl<T: Copy> ReverseImpl<0> for __wrap_iter<Ptr<T>>
where
    Self: IterSwap,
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
pub unsafe fn __reverse_ptr___wrap_iter<T: Copy>(__first: __wrap_iter<Ptr<T>>, __last: __wrap_iter<Ptr<T>>)
where
    __wrap_iter<Ptr<T>>: IterSwap,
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
pub unsafe fn reverse_ptr___wrap_iter<T: Copy>(__first: __wrap_iter<Ptr<T>>, __last: __wrap_iter<Ptr<T>>)
where
    __wrap_iter<Ptr<T>>: IterSwap,
{
    __reverse_ptr___wrap_iter(__first, __last);
}

#[inline]
pub unsafe fn __rotate_left<T: Copy>(__first: Ptr<T>, __last: Ptr<T>) -> Ptr<T> {
    let tmp = *IterOpsClassicAlgPolicy::__iter_move(__first);
    let lm1 = __move(IterOpsClassicAlgPolicy::next_mut(__first, 1), __last, __first).__out;
    *lm1.m() = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_left_ptr___wrap_iter<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
) -> __wrap_iter<Ptr<T>> {
    let tmp = *IterOpsClassicAlgPolicy::__iter_move_2(__first);
    let lm1 = __move_2::<
        _,
        _,
        _,
        _,
        _,
        _,
        __unwrap_iter_impl<__wrap_iter<Ptr<T>>>,
        __unwrap_iter_impl<__wrap_iter<Ptr<T>>>,
        _,
    >(IterOpsClassicAlgPolicy::next_mut(__first, 1), __last, __first)
    .__out;
    *lm1.deref().m() = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_right<T: Copy>(__first: Ptr<T>, __last: Ptr<T>) -> Ptr<T> {
    let lm1 = IterOpsClassicAlgPolicy::prev(__last, 1);
    let tmp = *IterOpsClassicAlgPolicy::__iter_move(lm1);
    let fp1 = __move_backward(__first, lm1, __last).__out;
    *__first.m() = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_right_ptr___wrap_iter<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
) -> __wrap_iter<Ptr<T>> {
    let lm1 = IterOpsClassicAlgPolicy::prev(__last, 1);
    let tmp = *IterOpsClassicAlgPolicy::__iter_move_2(lm1);
    let fp1 = __move_backward_2::<
        _,
        _,
        _,
        _,
        _,
        _,
        __unwrap_iter_impl<__wrap_iter<Ptr<T>>>,
        __unwrap_iter_impl<__wrap_iter<Ptr<T>>>,
        _,
    >(__first, lm1, __last)
    .__out;
    *__first.deref().m() = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_forward<T: Copy, U: Copy>(
    __first: __wrap_iter<Ptr<pair<T, U>>>,
    mut __middle: __wrap_iter<Ptr<pair<T, U>>>,
    __last: __wrap_iter<Ptr<pair<T, U>>>,
) -> __wrap_iter<Ptr<pair<T, U>>>
where
    __wrap_iter<Ptr<pair<T, U>>>: IterSwap,
{
    let mut i = __middle;
    loop {
        IterOpsClassicAlgPolicy::iter_swap(__first, i);
        __first.inc();
        if eq_wrap_iter(*i.inc(), __last) {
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
            IterOpsClassicAlgPolicy::iter_swap(__first, i);
            __first.inc();
            if eq_wrap_iter(*i.inc(), __last) {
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

impl<T: Copy, U: Copy> RotateForward for __wrap_iter<Ptr<pair<T, U>>>
where
    Self: IterSwap,
{
    #[inline(always)]
    unsafe fn __rotate_forward(__first: Self, __middle: Self, __last: Self) -> Self {
        __rotate_forward::<T, U>(__first, __middle, __last)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<i32, Ptr<maglev_ir::Node>>> as RotateForward: __rotate_forward(__first: Self, __middle: Self, __last: Self) -> Self = crate::src::copies::lib::algorithm::__rotate_forward);

#[inline]
pub unsafe fn __rotate_random_access<T: Copy>(mut __first: Ptr<T>, __middle: Ptr<T>, __sent: Ptr<T>) -> Ptr<T>
where
    Ptr<T>: IterSwap,
{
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
    __first: __wrap_iter<Ptr<T>>,
    __middle: __wrap_iter<Ptr<T>>,
    __sent: __wrap_iter<Ptr<T>>,
) -> __wrap_iter<Ptr<T>>
where
    __wrap_iter<Ptr<T>>: IterSwap,
{
    let mut left = IterOpsClassicAlgPolicy::distance(__first, __middle);
    let mut right = IterOpsClassicAlgPolicy::distance(__middle, __sent);
    let last = __first.add(right);
    let mut min_len = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges(__first, __first.add(left), __first.add(left));
                __first.add_assign(left);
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
    __first: Ptr<T>,
    __middle: Ptr<T>,
    __last: Ptr<T>,
    p4: random_access_iterator_tag,
) -> Ptr<T>
where
    Ptr<T>: IterSwap,
{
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
    __first: __wrap_iter<Ptr<T>>,
    __middle: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    p4: random_access_iterator_tag,
) -> __wrap_iter<Ptr<T>>
where
    __wrap_iter<Ptr<T>>: IterSwap,
{
    if eq_wrap_iter(IterOpsClassicAlgPolicy::next_mut(__first, 1), __middle) {
        return __rotate_left_ptr___wrap_iter(__first, __last);
    }
    if eq_wrap_iter(IterOpsClassicAlgPolicy::next_mut(__middle, 1), __last) {
        return __rotate_right_ptr___wrap_iter(__first, __last);
    }
    __rotate_random_access_ptr___wrap_iter(__first, __middle, __last)
}

rt::forward!(Ptr<i8> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl_ptr::<i8>);

impl<T: Copy> RotateImpl for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self {
        __rotate_impl_ptr::<Ptr<T>>(__first, __middle, __last, p4)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<SwitchOpCase> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl_ptr::<SwitchOpCase>);

impl<T: Copy, U: Copy> RotateImpl for __wrap_iter<Ptr<pair<T, U>>>
where
    Self: IterSwap,
{
    #[inline(always)]
    unsafe fn __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self {
        __rotate_impl_2::<__wrap_iter<Ptr<pair<T, U>>>>(__first, __middle, __last, p4)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<i32, Ptr<maglev_ir::Node>>> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl_2::<Ptr<pair<i32, Ptr<maglev_ir::Node>>>>);
#[cfg(feature = "testing")]
rt::forward!(__wrap_iter<Ptr<Ptr<TestInfo>>> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl::<Ptr<TestInfo>>);
rt::forward!(__wrap_iter<Ptr<u32>> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl::<u32>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<CaseInfo>> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl::<CaseInfo>);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<WasmExport>> as RotateImpl: __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self = __rotate_impl::<WasmExport>);

pub trait RotateImpl: Sized {
    unsafe fn __rotate_impl(__first: Self, __middle: Self, __last: Self, p4: random_access_iterator_tag) -> Self;
}

#[inline]
pub unsafe fn __rotate_ptr<T: Copy>(__first: Ptr<T>, __middle: Ptr<T>, __last: Ptr<T>) -> pair<Ptr<T>, Ptr<T>>
where
    Ptr<T>: RotateImpl,
{
    let last_iter = IterOpsClassicAlgPolicy::next(__middle, __last);
    if __first == __middle {
        return pair::with_u1(last_iter, last_iter);
    }
    if __middle == __last {
        return pair::with_u1(__first, last_iter);
    }
    let result =
        <Ptr<T> as RotateImpl>::__rotate_impl(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair::with_u1(result, last_iter)
}

#[inline]
pub unsafe fn __rotate<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __middle: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
) -> pair<__wrap_iter<Ptr<T>>, __wrap_iter<Ptr<T>>>
where
    __wrap_iter<Ptr<T>>: RotateImpl,
{
    let last_iter = IterOpsClassicAlgPolicy::next(__middle, __last);
    if eq_wrap_iter(__first, __middle) {
        return pair::with_u1(last_iter, last_iter);
    }
    if eq_wrap_iter(__middle, __last) {
        return pair::with_u1(__first, last_iter);
    }
    let result = <__wrap_iter<Ptr<T>> as RotateImpl>::__rotate_impl(
        __first,
        __middle,
        last_iter,
        rt::zeroed!(random_access_iterator_tag),
    );
    pair::with_u1(result, last_iter)
}

#[inline]
pub unsafe fn rotate<T: Copy>(__first: Ptr<T>, __middle: Ptr<T>, __last: Ptr<T>) -> Ptr<T>
where
    Ptr<T>: RotateImpl,
{
    __rotate_ptr(__first, __middle, __last).first
}

#[inline]
pub unsafe fn __search_random_access_impl<T: Copy>(
    mut __first1: __wrap_iter<Ptr<T>>,
    __last1: __wrap_iter<Ptr<T>>,
    __first2: Ptr<T>,
    __last2: Ptr<T>,
    __pred: Ptr<__equal_to>,
    __proj1: Ptr<__identity>,
    __proj2: Ptr<__identity>,
    __size1: isize,
    __size2: isize,
) -> pair<__wrap_iter<Ptr<T>>, __wrap_iter<Ptr<T>>>
where
    __equal_to: CallWithValue<T, T, T, T>,
{
    let s = __first1.add(__size1).sub(__size2.wrapping_sub(1)); // Start of pattern match can't go beyond here
    loop {
        loop {
            if eq_wrap_iter(__first1, s) {
                IterOpsClassicAlgPolicy::__advance_to(__first1.p(), __last1);
                return make_pair::<Ptr<__wrap_iter<Ptr<T>>>, Ptr<__wrap_iter<Ptr<T>>>, _, _, _, _>(__first1, __first1);
            }
            if __invoke_equal_to::<_, _, T, T>(
                *__pred,
                *__invoke_identity(*__proj1, __first1.deref()),
                *__invoke_identity(*__proj2, __first2),
            ) {
                break;
            }
            __first1.inc();
        }
        let m1 = __first1;
        let mut m2 = __first2;
        loop {
            m2 = m2.add(1);
            if m2 == __last2 {
                return make_pair::<Ptr<__wrap_iter<Ptr<T>>>, __wrap_iter<Ptr<T>>, _, _, _, _>(
                    __first1,
                    __first1.add(__size2),
                );
            }
            m1.inc(); // no need to check range on __m1 because __s guarantees we have enough source
            if !__invoke_equal_to::<_, _, T, T>(
                *__pred,
                *__invoke_identity(*__proj1, m1.deref()),
                *__invoke_identity(*__proj2, m2),
            ) {
                __first1.inc();
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_impl<T: Copy>(
    __first1: __wrap_iter<Ptr<T>>,
    __last1: __wrap_iter<Ptr<T>>,
    __first2: Ptr<T>,
    __last2: Ptr<T>,
    __pred: Ptr<__equal_to>,
    __proj1: Ptr<__identity>,
    __proj2: Ptr<__identity>,
) -> pair<__wrap_iter<Ptr<T>>, __wrap_iter<Ptr<T>>>
where
    __equal_to: CallWithValue<T, T, T, T>,
{
    let size2: isize = rt::ptr_diff(__last2, __first2);
    if size2 == 0 {
        return make_pair::<Ptr<__wrap_iter<Ptr<T>>>, Ptr<__wrap_iter<Ptr<T>>>, _, _, _, _>(__first1, __first1);
    }
    let size1 = sub_wrap_iter(__last1, __first1);
    if size1 < size2 {
        return make_pair::<Ptr<__wrap_iter<Ptr<T>>>, Ptr<__wrap_iter<Ptr<T>>>, _, _, _, _>(__last1, __last1);
    }
    __search_random_access_impl(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as SearchImpl<Ptr<i8>>: __search_impl(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __pred: Ptr<__equal_to>, __proj1: Ptr<__identity>, __proj2: Ptr<__identity>) -> pair<Ptr<i8>, Ptr<i8>> = crate::src::copies::lib::algorithm::__search_impl);

impl<T: Copy> SearchImpl<Ptr<T>> for __wrap_iter<Ptr<T>>
where
    __equal_to: CallWithValue<T, T, T, T>,
{
    #[inline(always)]
    unsafe fn __search_impl(
        __first1: Self,
        __last1: Self,
        __first2: Ptr<T>,
        __last2: Ptr<T>,
        __pred: Ptr<__equal_to>,
        __proj1: Ptr<__identity>,
        __proj2: Ptr<__identity>,
    ) -> pair<__wrap_iter<Ptr<T>>, __wrap_iter<Ptr<T>>> {
        __search_impl::<T>(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<u8>> as SearchImpl<__wrap_iter<Ptr<u8>>>: __search_impl(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __pred: Ptr<__equal_to>, __proj1: Ptr<__identity>, __proj2: Ptr<__identity>) -> pair<__wrap_iter<Ptr<u8>>, __wrap_iter<Ptr<u8>>> = crate::test_::unittests::copies::lib::algorithm::__search_impl);

pub trait SearchImpl<_Iter2>: Sized {
    unsafe fn __search_impl(
        __first1: Self,
        __last1: Self,
        __first2: _Iter2,
        __last2: _Iter2,
        __pred: Ptr<__equal_to>,
        __proj1: Ptr<__identity>,
        __proj2: Ptr<__identity>,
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
        __pred.p(),
        proj.p(),
        proj.p(),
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
    __tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>,
    back_insert_iterator<vector<usize, allocator<usize>>>,
>;

pub type SetIntersectionResultU32 =
    __set_intersection_result<__wrap_iter<Ptr<u32>>, back_insert_iterator<vector<u32, allocator<u32>>>>;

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
rt::forward!(__tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>> as SetIntersection<usize>: __set_intersection(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __result: back_insert_iterator<vector<usize, allocator<usize>>>, __comp: Ptr<LessVoid>, p7: forward_iterator_tag, p8: forward_iterator_tag) -> SetIntersectionResultUsize = crate::test_::unittests::copies::lib::algorithm::__set_intersection);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<Ptr<u32>> as SetIntersection<u32>: __set_intersection(__first1: Self, __last1: Self, __first2: Self, __last2: Self, __result: back_insert_iterator<vector<u32, allocator<u32>>>, __comp: Ptr<LessVoid>, p7: forward_iterator_tag, p8: forward_iterator_tag) -> SetIntersectionResultU32 = algorithm::__set_intersection);

pub trait SetIntersection<T>: Sized {
    unsafe fn __set_intersection(
        __first1: Self,
        __last1: Self,
        __first2: Self,
        __last2: Self,
        __result: back_insert_iterator<vector<T, allocator<T>>>,
        __comp: Ptr<LessVoid>,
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
    __comp: Ptr<LessVoid>,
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
    __set_intersection(__first1, __last1, __first2, __last2, __result, Ptr::to(&mut rt::zeroed!(LessVoid))).__out
}

#[cfg(feature = "v8")]
pub unsafe fn __shuffle<T: Copy, U: Copy, V: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __last_sentinel: __wrap_iter<Ptr<T>>,
    __g: Ptr<U>,
) -> __wrap_iter<Ptr<T>>
where
    __independent_bits_engine<U, usize, V>: Construct<U> + Eval<usize>,
    __wrap_iter<Ptr<T>>: IterSwap,
{
    let original_last = IterOpsClassicAlgPolicy::next(__first, __last_sentinel);
    let last = original_last;
    let mut d = sub_wrap_iter(last, __first);
    if d > 1 {
        let uid = uniform_int_distribution::<isize>::new();
        last.dec();
        d = d.wrapping_sub(1);
        while lt_strong_ordering_2(cmp(__first, last), CmpUnspecifiedParam { _empty: 0 }) {
            let i = uid.call_value::<_, V>(__g, Ptr::to(&mut uniform_int_distribution_param_type::new(0, d)));
            if i != 0 {
                IterOpsClassicAlgPolicy::iter_swap(__first, __first.add(i));
            }
            __first.inc();
            d = d.wrapping_sub(1);
        }
    }
    original_last
}

#[cfg(feature = "v8")]
pub unsafe fn shuffle<T: Copy, U: Copy, V: Copy>(__first: __wrap_iter<Ptr<T>>, __last: __wrap_iter<Ptr<T>>, __g: Ptr<U>)
where
    __independent_bits_engine<U, usize, V>: Construct<U> + Eval<usize>,
    __wrap_iter<Ptr<T>>: IterSwap,
{
    __shuffle::<_, _, V>(__first, __last, __g);
}

#[inline]
pub unsafe fn __sift_down_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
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
pub unsafe fn __sift_down_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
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
    let top = *IterOpsClassicAlgPolicy::__iter_move_3(__first.add::<64>(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.index(__start).m() = *IterOpsClassicAlgPolicy::__iter_move_3(__first.add::<64>(child));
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
pub unsafe fn __sift_down_2<T: Copy>(
    __first: Ptr<T>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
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
    if child.wrapping_add(1) < __len && __comp(__first.offset(child), __first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(__first.offset(child), __first.offset(__start)) {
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
        if child.wrapping_add(1) < __len && __comp(__first.offset(child), __first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(__first.offset(child), top.p()) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_fn_ptr<T: Copy>(
    __first: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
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
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_fn_ptr_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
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
        && rt::known(*__comp)((*__first.offset(child)).raw(), (*__first.offset(child.wrapping_add(1))).raw())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)((*__first.offset(child)).raw(), (*__first.offset(__start)).raw()) {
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
            && rt::known(*__comp)((*__first.offset(child)).raw(), (*__first.offset(child.wrapping_add(1))).raw())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)((*__first.offset(child)).raw(), top.raw()) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[inline]
pub unsafe fn __sift_down_fn_ptr_2<T: Copy>(
    __first: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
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
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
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
    *__first.offset(__start).m() = top;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_fn_unaligned_slot_no_assume_both_children<T: Copy>(
    __first: UnalignedSlot<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
    __len: i32,
    mut __start: i32,
) where
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
{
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
    let top = IterOpsClassicAlgPolicy::__iter_move_5(<SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(
        &__first,
        __start as u32,
    ))
    .to_value();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        Ptr::to(&mut __first.index(__start)).assign(IterOpsClassicAlgPolicy::__iter_move_5(<SlotBase<
            UnalignedSlot<T>,
            T,
            1,
        > as Add<UnalignedSlot<T>>>::add(
            &__first, child as u32
        )));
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
    Ptr::to(&mut __first.index(__start)).assign_value(top);
}

#[inline]
pub unsafe fn __sift_down_void_no___assume_both_children_ptr<T: Copy>(
    __first: Ptr<T>,
    __comp: Ptr<LessVoid>,
    __len: isize,
    mut __start: isize,
) where
    LessVoid: CallWithLhs<T, T>,
{
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && <LessVoid as CallWithLhs<T, T>>::call(
            &__comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *__first.offset(child), *__first.offset(__start)) {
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
            && <LessVoid as CallWithLhs<T, T>>::call(
                &__comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start).m() = top;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_void_no_assume_both_children_unaligned_slot<T: Copy>(
    __first: UnalignedSlot<T>,
    __comp: Ptr<LessVoid>,
    __len: i32,
    mut __start: i32,
) where
    UnalignedSlotReference<T>: Lt,
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && __comp.call_unaligned_slot_reference_unaligned_slot_reference(
            __first.index(child),
            __first.index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call_unaligned_slot_reference_unaligned_slot_reference(__first.index(child), __first.index(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = IterOpsClassicAlgPolicy::__iter_move_5(<SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(
        &__first,
        __start as u32,
    ))
    .to_value();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        Ptr::to(&mut __first.index(__start)).assign(IterOpsClassicAlgPolicy::__iter_move_5(<SlotBase<
            UnalignedSlot<T>,
            T,
            1,
        > as Add<UnalignedSlot<T>>>::add(
            &__first, child as u32
        )));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && __comp.call_unaligned_slot_reference_unaligned_slot_reference(
                __first.index(child),
                __first.index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if <LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
            &__comp,
            __first.index(child),
            top,
        ) {
            break;
        }
    }
    Ptr::to(&mut __first.index(__start)).assign_value(top);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_ref_no___assume_both_children<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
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
        && __comp.call::<U>(__first.index(child).to_u32(), __first.index(child.wrapping_add(1)).to_u32())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call::<U>(__first.index(child).to_u32(), __first.index(__start).to_u32()) {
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
            && __comp.call::<U>(__first.index(child).to_u32(), __first.index(child.wrapping_add(1)).to_u32())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call::<U>(__first.index(child).to_u32(), top) {
            break;
        }
    }
    Ptr::to(&mut __first.index(__start)).assign_u32(top);
}

#[inline]
pub unsafe fn __sift_down<T: Copy>(
    __first: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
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
        *__first.offset(__start).m() = *IterOpsClassicAlgPolicy::__iter_move(__first.offset(child));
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
    *__first.offset(__start).m() = top;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_fn_unaligned_slot_assume_both_children<T: Copy>(
    __first: UnalignedSlot<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
    __len: i32,
    mut __start: i32,
) where
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
{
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
    let top = IterOpsClassicAlgPolicy::__iter_move_5(<SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(
        &__first,
        __start as u32,
    ))
    .to_value();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        Ptr::to(&mut __first.index(__start)).assign(IterOpsClassicAlgPolicy::__iter_move_5(<SlotBase<
            UnalignedSlot<T>,
            T,
            1,
        > as Add<UnalignedSlot<T>>>::add(
            &__first, child as u32
        )));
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
    Ptr::to(&mut __first.index(__start)).assign_value(top);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_void_assume_both_children<T: Copy>(
    __first: UnalignedSlot<T>,
    __comp: Ptr<LessVoid>,
    __len: i32,
    mut __start: i32,
) where
    UnalignedSlotReference<T>: Lt,
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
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
    child = child.wrapping_add(__comp.call_unaligned_slot_reference_unaligned_slot_reference(
        __first.index(child),
        __first.index(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if __comp.call_unaligned_slot_reference_unaligned_slot_reference(__first.index(child), __first.index(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = IterOpsClassicAlgPolicy::__iter_move_5(<SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(
        &__first,
        __start as u32,
    ))
    .to_value();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        Ptr::to(&mut __first.index(__start)).assign(IterOpsClassicAlgPolicy::__iter_move_5(<SlotBase<
            UnalignedSlot<T>,
            T,
            1,
        > as Add<UnalignedSlot<T>>>::add(
            &__first, child as u32
        )));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(__comp.call_unaligned_slot_reference_unaligned_slot_reference(
            __first.index(child),
            __first.index(child.wrapping_add(1)),
        ) as i32);
        // check if we are in heap-order
        if <LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
            &__comp,
            __first.index(child),
            top,
        ) {
            break;
        }
    }
    Ptr::to(&mut __first.index(__start)).assign_value(top);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sift_down_ref_assume_both_children<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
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
    child = child.wrapping_add(
        __comp.call::<U>(__first.index(child).to_u32(), __first.index(child.wrapping_add(1)).to_u32()) as i32,
    );
    // check if we are in heap-order
    if __comp.call::<U>(__first.index(child).to_u32(), __first.index(__start).to_u32()) {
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
        child = child.wrapping_add(
            __comp.call::<U>(__first.index(child).to_u32(), __first.index(child.wrapping_add(1)).to_u32()) as i32,
        );
        // check if we are in heap-order
        if __comp.call::<U>(__first.index(child).to_u32(), top) {
            break;
        }
    }
    Ptr::to(&mut __first.index(__start)).assign_u32(top);
}

impl<T: Copy> SiftDownTunable<Ptr<T>> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __sift_down(__first: Self, __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy, __len: isize, __start: isize) {
        __sift_down_ptr::<T>(__first, __comp, __len, __start)
    }
}

#[cfg(feature = "redline")]
rt::forward!(Ptr<vector<usize, allocator<usize>>> as SiftDown<DataflowReducerReduceClosure>: __sift_down(__first: Self, __comp: Ptr<DataflowReducerReduceClosure>, __len: isize, __start: isize) = algorithm::__sift_down);
#[cfg(feature = "v8")]
rt::forward!(Ptr<FastIterateArrayEntry> as SiftDownTunable<FastIterateArrayEntry>: __sift_down(__first: Self, __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy, __len: isize, __start: isize) = __sift_down_fast_iterate_array_entry);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, u32>> as SiftDownTunable<pair<usize, u32>>: __sift_down(__first: Self, __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy, __len: isize, __start: isize) = __sift_down_usize_pair_usize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>> as SiftDown<GetNodeBoundsClosure>: __sift_down(__first: Self, __comp: Ptr<GetNodeBoundsClosure>, __len: isize, __start: isize) = __sift_down_void);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, Ptr<NormalPage>>> as SiftDownTunable<pair<usize, Ptr<NormalPage>>>: __sift_down(__first: Self, __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy, __len: isize, __start: isize) = __sift_down_usize_pair_usize_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ObjectStatsObjectData> as SiftDownTunable<Ptr<ObjectStatsObjectData>>: __sift_down(__first: Self, __comp: impl Fn(Ptr<ObjectStatsObjectData>, Ptr<ObjectStatsObjectData>) -> bool + Copy, __len: isize, __start: isize) = __sift_down_2::<ObjectStatsObjectData>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LiftoffStackSlotsSlot> as SiftDownTunable<Ptr<LiftoffStackSlotsSlot>>: __sift_down(__first: Self, __comp: impl Fn(Ptr<LiftoffStackSlotsSlot>, Ptr<LiftoffStackSlotsSlot>) -> bool + Copy, __len: isize, __start: isize) = __sift_down_2::<LiftoffStackSlotsSlot>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Handle_2<String>> as SiftDownTunable<Handle_2<String>>: __sift_down(__first: Self, __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy, __len: isize, __start: isize) = __sift_down_string);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BuiltinDensitySlot> as SiftDownTunable<BuiltinDensitySlot>: __sift_down(__first: Self, __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy, __len: isize, __start: isize) = __sift_down_builtin_density_slot);
#[cfg(feature = "v8")]
rt::forward!(Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>> as SiftDownTunable<unique_ptr<WasmCode, default_delete<WasmCode>>>: __sift_down(__first: Self, __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool + Copy, __len: isize, __start: isize) = __sift_down_wasm_code);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<StateTransition> as SiftDownTunable<Ptr<StateTransition>>: __sift_down(__first: Self, __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy, __len: isize, __start: isize) = __sift_down_state_transition);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<string, Ptr<Regexp>>> as SiftDownTunable<Ptr<pair<string, Ptr<Regexp>>>>: __sift_down(__first: Self, __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy, __len: isize, __start: isize) = crate::test_::unittests::copies::lib::algorithm::__sift_down_string);
#[cfg(feature = "testing")]
rt::forward!(Ptr<InstructionStatisticsEntry> as SiftDownTunable<InstructionStatisticsEntry>: __sift_down(__first: Self, __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy, __len: isize, __start: isize) = __sift_down_instruction_statistics_entry);
#[cfg(feature = "testing")]
rt::forward!(Ptr<pair<i32, i32>> as SiftDownTunable<pair<i32, u32>>: __sift_down(__first: Self, __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy, __len: isize, __start: isize) = __sift_down_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IndexValue<i32>> as SiftDown<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>, __len: isize, __start: isize) = __sift_down_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CoverageBlock> as SiftDown<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>, __len: isize, __start: isize) = __sift_down_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NumberFormatSpan> as SiftDown<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>, __len: isize, __start: isize) = __sift_down_fn_ptr::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BreakLocation> as SiftDown<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>, __len: isize, __start: isize) = __sift_down_break_location);

impl<T: Copy> SiftDown<Option<unsafe fn(*const T, *const T) -> bool>> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __sift_down(
        __first: Self,
        __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
        __len: isize,
        __start: isize,
    ) {
        __sift_down_fn_ptr_ptr::<T>(__first, __comp, __len, __start)
    }
}

#[cfg(feature = "testing")]
rt::forward!(Ptr<pair<u32, u32>> as SiftDown<Option<unsafe fn(usize, usize) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(usize, usize) -> bool>>, __len: isize, __start: isize) = __sift_down_fn);
#[cfg(feature = "shell")]
rt::forward!(Ptr<pair<string, Ptr<Counter>>> as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: Ptr<LessVoid>, __len: isize, __start: isize) = crate::src::d8::copies::lib::algorithm::__sift_down);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, usize>> as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: Ptr<LessVoid>, __len: isize, __start: isize) = __sift_down_usize_pair_void);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<string> as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: Ptr<LessVoid>, __len: isize, __start: isize) = crate::src::torque::copies::lib::algorithm::__sift_down);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SharedFunctionInfoAndCount> as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: Ptr<LessVoid>, __len: isize, __start: isize) = __sift_down_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SnapshotScopeId> as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: Ptr<LessVoid>, __len: isize, __start: isize) = __sift_down_void_no___assume_both_children_ptr::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TaggedObject> as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: Ptr<LessVoid>, __len: isize, __start: isize) = __sift_down_void_no___assume_both_children_ptr::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<ObjectData>> as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: Ptr<LessVoid>, __len: isize, __start: isize) = __sift_down_void_no___assume_both_children_ptr::<Ptr<ObjectData>>);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ObjectSlotKind> as SiftDown<LessVoid>: __sift_down(__first: Self, __comp: Ptr<LessVoid>, __len: isize, __start: isize) = __sift_down_void_no___assume_both_children_ptr::<ObjectSlotKind>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<Capture>> as SiftDown<CaptureIndexLess>: __sift_down(__first: Self, __comp: Ptr<CaptureIndexLess>, __len: isize, __start: isize) = __sift_down_capture);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<TopLevelLiveRange>> as SiftDown<LiveRangeOrdering>: __sift_down(__first: Self, __comp: Ptr<LiveRangeOrdering>, __len: isize, __start: isize) = __sift_down_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Variable> as SiftDown<IterationOrder<Variable, Ptr<Node>>>: __sift_down(__first: Self, __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>, __len: isize, __start: isize) = __sift_down_variable);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<MaglevCallSiteInfo>> as SiftDown<MaglevCallSiteInfoCompare>: __sift_down(__first: Self, __comp: Ptr<MaglevCallSiteInfoCompare>, __len: isize, __start: isize) = __sift_down_maglev_call_site_info);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as SiftDownI32<usize>: __sift_down(__first: Self, __comp: impl Fn(usize, usize) -> bool + Copy, __len: isize, __start: isize) = __sift_down_i32_i32_ptr_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as SiftDownI32<u32>: __sift_down(__first: Self, __comp: impl Fn(u32, u32) -> bool + Copy, __len: isize, __start: isize) = __sift_down_u32_assume_both_children_u32);
rt::forward!(Ptr<f64> as SiftDownF64<Option<unsafe fn(f64, f64) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(f64, f64) -> bool>>, __len: isize, __start: isize) = __sift_down::<f64>);
rt::forward!(Ptr<f32> as SiftDownF64<Option<unsafe fn(f32, f32) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(f32, f32) -> bool>>, __len: isize, __start: isize) = __sift_down::<f32>);
rt::forward!(Ptr<i32> as SiftDownF64<Option<unsafe fn(i32, i32) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(i32, i32) -> bool>>, __len: isize, __start: isize) = __sift_down::<i32>);
rt::forward!(Ptr<isize> as SiftDownF64<Option<unsafe fn(isize, isize) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(isize, isize) -> bool>>, __len: isize, __start: isize) = __sift_down::<isize>);
rt::forward!(Ptr<i16> as SiftDownF64<Option<unsafe fn(i16, i16) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(i16, i16) -> bool>>, __len: isize, __start: isize) = __sift_down::<i16>);
rt::forward!(Ptr<i8> as SiftDownF64<Option<unsafe fn(i8, i8) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(i8, i8) -> bool>>, __len: isize, __start: isize) = __sift_down::<i8>);
rt::forward!(Ptr<u8> as SiftDownF64<Option<unsafe fn(u8, u8) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u8, u8) -> bool>>, __len: isize, __start: isize) = __sift_down::<u8>);
rt::forward!(Ptr<u32> as SiftDownF64<Option<unsafe fn(u32, u32) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u32, u32) -> bool>>, __len: isize, __start: isize) = __sift_down::<u32>);
rt::forward!(Ptr<usize> as SiftDownF64<Option<unsafe fn(usize, usize) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(usize, usize) -> bool>>, __len: isize, __start: isize) = __sift_down::<usize>);
rt::forward!(Ptr<u16> as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize, __start: isize) = __sift_down::<u16>);

#[cfg(feature = "v8")]
impl<T: Copy> SiftDownF64UnalignedSlot<Option<unsafe fn(T, T) -> bool>> for UnalignedSlot<T>
where
    SlotBase<Self, T, 1>: Add<Self>,
{
    #[inline(always)]
    unsafe fn __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(T, T) -> bool>>, __len: i32, __start: i32) {
        __sift_down_fn_unaligned_slot_assume_both_children::<T>(__first, __comp, __len, __start)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<f64> as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize, __start: isize) = __sift_down_f64_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(Ptr<f32> as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize, __start: isize) = __sift_down_f32_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize, __start: isize) = __sift_down_i32_fn_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(Ptr<isize> as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize, __start: isize) = __sift_down_isize_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i16> as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize, __start: isize) = __sift_down_i16_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize, __start: isize) = __sift_down_i8_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u8> as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize, __start: isize) = __sift_down_u8_assume_both_children);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize, __start: isize) = __sift_down_u32_assume_both_children_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<usize> as SiftDownF64<Option<unsafe fn(u16, u16) -> bool>>: __sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize, __start: isize) = __sift_down_usize_ptr_assume_both_children);

#[cfg(feature = "v8")]
impl<T: Copy> SiftDownF64UnalignedSlot<LessVoid> for UnalignedSlot<T>
where
    UnalignedSlotReference<T>: Lt,
    SlotBase<Self, T, 1>: Add<Self>,
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    #[inline(always)]
    unsafe fn __sift_down(__first: Self, __comp: Ptr<LessVoid>, __len: i32, __start: i32) {
        __sift_down_void_assume_both_children::<T>(__first, __comp, __len, __start)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<UsedNode> as SiftDown<ProjectedPred<less<Ptr<ValueNode>>, isize>>: __sift_down(__first: Self, __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>, __len: isize, __start: isize) = __sift_down_used_node);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LoopInfo> as SiftDown<ProjectedPred<RangesLess, rt::MemberFn>>: __sift_down(__first: Self, __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>, __len: isize, __start: isize) = __sift_down_loop_info);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as SiftDownF64<greater<i32>>: __sift_down(__first: Self, __comp: Ptr<greater<i32>>, __len: isize, __start: isize) = __sift_down_i32_i32_greater_assume_both_children);

#[inline]
pub unsafe fn __floyd_sift_down_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
    __len: isize,
) -> Ptr<Ptr<T>> {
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
pub unsafe fn __floyd_sift_down_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
    __len: isize,
) -> __deque_iterator<Ptr<T>> {
    let mut hole = __first;
    let child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i.add_assign::<64>(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(*child_i.deref(), *child_i.add::<64>(1).deref()) {
            // right-child exists and is greater than left-child
            child_i.inc::<64>();
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_3(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_2<T: Copy>(
    __first: Ptr<T>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
    __len: isize,
) -> Ptr<T> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(child_i, child_i.add(1)) {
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
pub unsafe fn __floyd_sift_down_fn_ptr<T: Copy>(
    __first: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
    __len: isize,
) -> Ptr<T> {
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
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_fn_ptr_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
    __len: isize,
) -> Ptr<Ptr<T>> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)((*child_i).raw(), (*child_i.add(1)).raw()) {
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
pub unsafe fn __floyd_sift_down<T: Copy>(
    __first: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
    __len: isize,
) -> Ptr<T> {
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
        *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(child_i);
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
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
    __len: i32,
) -> UnalignedSlot<T>
where
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
{
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        child_i.add_assign::<N>(child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                child_i.deref().to_value(),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&child_i, 1).deref().to_value(),
            )
        {
            // right-child exists and is greater than left-child
            child_i.inc::<N>();
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        Ptr::to(&mut hole.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_void_ptr<T: Copy>(__first: Ptr<T>, __comp: Ptr<LessVoid>, __len: isize) -> Ptr<T>
where
    LessVoid: CallWithLhs<T, T>,
{
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && <LessVoid as CallWithLhs<T, T>>::call(&__comp, *child_i, *child_i.add(1)) {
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

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __floyd_sift_down_void_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __comp: Ptr<LessVoid>,
    __len: i32,
) -> UnalignedSlot<T>
where
    UnalignedSlotReference<T>: Lt,
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
{
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        child_i.add_assign::<N>(child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && __comp.call_unaligned_slot_reference_unaligned_slot_reference(
                child_i.deref(),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&child_i, 1).deref(),
            )
        {
            // right-child exists and is greater than left-child
            child_i.inc::<N>();
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        Ptr::to(&mut hole.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_ref_less<T: Copy>(
    __first: __wrap_iter<Ptr<T>>,
    __comp: Ptr<less<T>>,
    __len: isize,
) -> __wrap_iter<Ptr<T>>
where
    less<T>: CallWithValueRarityStateEntry<T>,
{
    let mut hole = __first;
    let child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i.add_assign(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && <less<T> as CallWithValueRarityStateEntry<T>>::call(&__comp, *child_i.deref(), *child_i.add(1).deref())
        {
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

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __floyd_sift_down_ref_enum_index_comparator<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
    __len: i32,
) -> AtomicSlot
where
    Dictionary<T, U>: DetailsAt,
{
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        child_i.add_assign::<{ SLOT_DATA_SIZE_U32 }>(child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call::<U>(child_i.deref().to_u32(), child_i.add(1).deref().to_u32())
        {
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

impl<T: Copy> FloydSiftDownTunable<Ptr<T>> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __floyd_sift_down(__first: Self, __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy, __len: isize) -> Self {
        __floyd_sift_down_ptr::<T>(__first, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<FastIterateArrayEntry> as FloydSiftDownTunable<FastIterateArrayEntry>: __floyd_sift_down(__first: Self, __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_fast_iterate_array_entry);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as FloydSiftDownTunable<usize>: __floyd_sift_down(__first: Self, __comp: impl Fn(usize, usize) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_i32_i32_ptr);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, u32>> as FloydSiftDownUsize<usize, u32>: __floyd_sift_down(__first: Self, __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_usize_pair_usize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>> as FloydSiftDownVoid<GetNodeBoundsClosure>: __floyd_sift_down(__first: Self, __comp: Ptr<GetNodeBoundsClosure>, __len: isize) -> Self = __floyd_sift_down_void);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, Ptr<NormalPage>>> as FloydSiftDownUsize<usize, Ptr<NormalPage>>: __floyd_sift_down(__first: Self, __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_usize_pair_usize_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ObjectStatsObjectData> as FloydSiftDownTunable<Ptr<ObjectStatsObjectData>>: __floyd_sift_down(__first: Self, __comp: impl Fn(Ptr<ObjectStatsObjectData>, Ptr<ObjectStatsObjectData>) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_2::<ObjectStatsObjectData>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LiftoffStackSlotsSlot> as FloydSiftDownTunable<Ptr<LiftoffStackSlotsSlot>>: __floyd_sift_down(__first: Self, __comp: impl Fn(Ptr<LiftoffStackSlotsSlot>, Ptr<LiftoffStackSlotsSlot>) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_2::<LiftoffStackSlotsSlot>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Handle_2<String>> as FloydSiftDownTunable<Handle_2<String>>: __floyd_sift_down(__first: Self, __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_string);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BuiltinDensitySlot> as FloydSiftDownTunable<BuiltinDensitySlot>: __floyd_sift_down(__first: Self, __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_builtin_density_slot);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as FloydSiftDownTunable<u32>: __floyd_sift_down(__first: Self, __comp: impl Fn(u32, u32) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_u32_u32);
#[cfg(feature = "testing")]
rt::forward!(Ptr<InstructionStatisticsEntry> as FloydSiftDownTunable<InstructionStatisticsEntry>: __floyd_sift_down(__first: Self, __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_instruction_statistics_entry);
#[cfg(feature = "testing")]
rt::forward!(Ptr<pair<i32, i32>> as FloydSiftDownUsize<i32, u32>: __floyd_sift_down(__first: Self, __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy, __len: isize) -> Self = __floyd_sift_down_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IndexValue<i32>> as FloydSiftDown<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>, __len: isize) -> Self = __floyd_sift_down_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CoverageBlock> as FloydSiftDown<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>, __len: isize) -> Self = __floyd_sift_down_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NumberFormatSpan> as FloydSiftDown<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>, __len: isize) -> Self = __floyd_sift_down_fn_ptr::<NumberFormatSpan>);

impl<T: Copy> FloydSiftDown<Option<unsafe fn(*const T, *const T) -> bool>> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __floyd_sift_down(
        __first: Self,
        __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
        __len: isize,
    ) -> Self {
        __floyd_sift_down_fn_ptr_ptr::<T>(__first, __comp, __len)
    }
}

rt::forward!(Ptr<f64> as FloydSiftDown<Option<unsafe fn(f64, f64) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(f64, f64) -> bool>>, __len: isize) -> Self = __floyd_sift_down::<f64>);
rt::forward!(Ptr<f32> as FloydSiftDown<Option<unsafe fn(f32, f32) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(f32, f32) -> bool>>, __len: isize) -> Self = __floyd_sift_down::<f32>);
rt::forward!(Ptr<i32> as FloydSiftDown<Option<unsafe fn(i32, i32) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(i32, i32) -> bool>>, __len: isize) -> Self = __floyd_sift_down::<i32>);
rt::forward!(Ptr<isize> as FloydSiftDown<Option<unsafe fn(isize, isize) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(isize, isize) -> bool>>, __len: isize) -> Self = __floyd_sift_down::<isize>);
rt::forward!(Ptr<i16> as FloydSiftDown<Option<unsafe fn(i16, i16) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(i16, i16) -> bool>>, __len: isize) -> Self = __floyd_sift_down::<i16>);
rt::forward!(Ptr<i8> as FloydSiftDown<Option<unsafe fn(i8, i8) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(i8, i8) -> bool>>, __len: isize) -> Self = __floyd_sift_down::<i8>);
rt::forward!(Ptr<u8> as FloydSiftDown<Option<unsafe fn(u8, u8) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u8, u8) -> bool>>, __len: isize) -> Self = __floyd_sift_down::<u8>);
rt::forward!(Ptr<u32> as FloydSiftDown<Option<unsafe fn(u32, u32) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u32, u32) -> bool>>, __len: isize) -> Self = __floyd_sift_down::<u32>);
rt::forward!(Ptr<usize> as FloydSiftDown<Option<unsafe fn(usize, usize) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(usize, usize) -> bool>>, __len: isize) -> Self = __floyd_sift_down::<usize>);
rt::forward!(Ptr<u16> as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) -> Self = __floyd_sift_down::<u16>);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> FloydSiftDownUnalignedSlot<Option<unsafe fn(T, T) -> bool>, N> for UnalignedSlot<T>
where
    SlotBase<Self, T, 1>: Add<Self>,
{
    #[inline(always)]
    unsafe fn __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(T, T) -> bool>>, __len: i32) -> Self {
        __floyd_sift_down_fn_unaligned_slot::<T, N>(__first, __comp, __len)
    }
}

#[cfg(feature = "testing")]
rt::forward!(Ptr<pair<u32, u32>> as FloydSiftDownVoid<Option<unsafe fn(usize, usize) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(usize, usize) -> bool>>, __len: isize) -> Self = __floyd_sift_down_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<f64> as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) -> Self = __floyd_sift_down_f64);
#[cfg(feature = "v8")]
rt::forward!(Ptr<f32> as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) -> Self = __floyd_sift_down_f32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) -> Self = __floyd_sift_down_i32_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<isize> as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) -> Self = __floyd_sift_down_isize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i16> as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) -> Self = __floyd_sift_down_i16);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) -> Self = __floyd_sift_down_i8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u8> as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) -> Self = __floyd_sift_down_u8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) -> Self = __floyd_sift_down_u32_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<usize> as FloydSiftDown<Option<unsafe fn(u16, u16) -> bool>>: __floyd_sift_down(__first: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __len: isize) -> Self = __floyd_sift_down_usize_ptr);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, usize>> as FloydSiftDownVoid<LessVoid>: __floyd_sift_down(__first: Self, __comp: Ptr<LessVoid>, __len: isize) -> Self = __floyd_sift_down_usize_pair_void);

impl<T: Copy> FloydSiftDown<LessVoid> for Ptr<T>
where
    LessVoid: CallWithLhs<T, T>,
{
    #[inline(always)]
    unsafe fn __floyd_sift_down(__first: Self, __comp: Ptr<LessVoid>, __len: isize) -> Self {
        __floyd_sift_down_void_ptr::<T>(__first, __comp, __len)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> FloydSiftDownUnalignedSlot<LessVoid, N> for UnalignedSlot<T>
where
    UnalignedSlotReference<T>: Lt,
    SlotBase<Self, T, 1>: Add<Self>,
{
    #[inline(always)]
    unsafe fn __floyd_sift_down(__first: Self, __comp: Ptr<LessVoid>, __len: i32) -> Self {
        __floyd_sift_down_void_unaligned_slot::<T, N>(__first, __comp, __len)
    }
}

impl<T: Copy> FloydSiftDownRarityStateEntry<less<T>> for __wrap_iter<Ptr<T>>
where
    less<T>: CallWithValueRarityStateEntry<T>,
{
    #[inline(always)]
    unsafe fn __floyd_sift_down(__first: Self, __comp: Ptr<less<T>>, __len: isize) -> Self {
        __floyd_sift_down_ref_less::<T>(__first, __comp, __len)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<Capture>> as FloydSiftDown<CaptureIndexLess>: __floyd_sift_down(__first: Self, __comp: Ptr<CaptureIndexLess>, __len: isize) -> Self = __floyd_sift_down_capture);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<TopLevelLiveRange>> as FloydSiftDown<LiveRangeOrdering>: __floyd_sift_down(__first: Self, __comp: Ptr<LiveRangeOrdering>, __len: isize) -> Self = __floyd_sift_down_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Variable> as FloydSiftDown<IterationOrder<Variable, Ptr<Node>>>: __floyd_sift_down(__first: Self, __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>, __len: isize) -> Self = __floyd_sift_down_variable);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<MaglevCallSiteInfo>> as FloydSiftDown<MaglevCallSiteInfoCompare>: __floyd_sift_down(__first: Self, __comp: Ptr<MaglevCallSiteInfoCompare>, __len: isize) -> Self = __floyd_sift_down_maglev_call_site_info);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<Ptr<InliningTree>>> as FloydSiftDownRarityStateEntry<TreeNodeOrdering>: __floyd_sift_down(__first: Self, __comp: Ptr<TreeNodeOrdering>, __len: isize) -> Self = __floyd_sift_down_inlining_tree);
#[cfg(feature = "v8")]
rt::forward!(Ptr<UsedNode> as FloydSiftDownUsedNode<ProjectedPred<less<Ptr<ValueNode>>, isize>>: __floyd_sift_down(__first: Self, __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>, __len: isize) -> Self = __floyd_sift_down_used_node);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as FloydSiftDownUsedNode<greater<i32>>: __floyd_sift_down(__first: Self, __comp: Ptr<greater<i32>>, __len: isize) -> Self = __floyd_sift_down_i32_i32_greater);

/// This isn't inlined without always_inline when loading chars.
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn __load_vector_i8x32(__iter: Ptr<i8>) -> rt::Vector<i8, 32> {
    LoadVectorClosure::<rt::Vector<i8, 32>, Ptr<i8>> { __iter, _of: PhantomData }
        .call(integer_sequence_32 { _empty: 0 })
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn __load_vector(__iter: Ptr<u16>) -> rt::Vector<u16, 16> {
    LoadVectorClosure::<rt::Vector<u16, 16>, Ptr<u16>> { __iter, _of: PhantomData }
        .call(integer_sequence_16 { _empty: 0 })
}

#[inline(always)]
pub unsafe fn __load_vector_usizex4(__iter: Ptr<usize>) -> rt::Vector<u64, 4> {
    LoadVectorClosure::<rt::Vector<u64, 4>, Ptr<usize>> { __iter, _of: PhantomData }
        .call(integer_sequence_4::<usize> { _empty: 0, _of: PhantomData })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadVectorClosure<_VecT, _Iter> {
    pub __iter: _Iter,
    pub _of: PhantomData<_VecT>,
}

impl LoadVectorClosure<rt::Vector<i8, 32>, Ptr<i8>> {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call(&self, p1: integer_sequence_32) -> rt::Vector<i8, 32> {
        rt::vector::of([
            *self.__iter.add(0),
            *self.__iter.add(1),
            *self.__iter.add(2),
            *self.__iter.add(3),
            *self.__iter.add(4),
            *self.__iter.add(5),
            *self.__iter.add(6),
            *self.__iter.add(7),
            *self.__iter.add(8),
            *self.__iter.add(9),
            *self.__iter.add(10),
            *self.__iter.add(11),
            *self.__iter.add(12),
            *self.__iter.add(13),
            *self.__iter.add(14),
            *self.__iter.add(15),
            *self.__iter.add(16),
            *self.__iter.add(17),
            *self.__iter.add(18),
            *self.__iter.add(19),
            *self.__iter.add(20),
            *self.__iter.add(21),
            *self.__iter.add(22),
            *self.__iter.add(23),
            *self.__iter.add(24),
            *self.__iter.add(25),
            *self.__iter.add(26),
            *self.__iter.add(27),
            *self.__iter.add(28),
            *self.__iter.add(29),
            *self.__iter.add(30),
            *self.__iter.add(31),
        ])
    }
}

impl LoadVectorClosure<rt::Vector<u16, 16>, Ptr<u16>> {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn call(&self, p1: integer_sequence_16) -> rt::Vector<u16, 16> {
        rt::vector::of([
            *self.__iter.add(0),
            *self.__iter.add(1),
            *self.__iter.add(2),
            *self.__iter.add(3),
            *self.__iter.add(4),
            *self.__iter.add(5),
            *self.__iter.add(6),
            *self.__iter.add(7),
            *self.__iter.add(8),
            *self.__iter.add(9),
            *self.__iter.add(10),
            *self.__iter.add(11),
            *self.__iter.add(12),
            *self.__iter.add(13),
            *self.__iter.add(14),
            *self.__iter.add(15),
        ])
    }
}

impl LoadVectorClosure<rt::Vector<u64, 4>, Ptr<usize>> {
    #[inline(always)]
    pub unsafe fn call(&self, p1: integer_sequence_4<usize>) -> rt::Vector<u64, 4> {
        rt::vector::of([
            *self.__iter.add(0) as u64,
            *self.__iter.add(1) as u64,
            *self.__iter.add(2) as u64,
            *self.__iter.add(3) as u64,
        ])
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindFirstSetClosure<_Tp, const NP: usize, T = rt::Vector<i16, 16>> {
    pub __vec: Ptr<T>,
    pub _of: PhantomData<_Tp>,
}

/// Size in bits for the bitset in use.
pub type Enum = u32;
pub const BLOCK_SIZE: Enum = (size_of::<usize>() * 8) as u32;

#[cfg(feature = "benchmarks")]
rt::forward!(__wrap_iter<Ptr<f64>> as CondSwap<LessVoid, Ptr<LessVoid>>: __cond_swap(__x: Self, __y: Self, __c: LessVoid) -> bool = __cond_swap);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as CondSwap<greater<i32>, Ptr<greater<i32>>>: __cond_swap(__x: Self, __y: Self, __c: greater<i32>) -> bool = crate::src::copies::lib::algorithm::__cond_swap);
#[cfg(feature = "benchmarks")]
rt::forward!(__wrap_iter<Ptr<f64>> as PartiallySortedSwap<LessVoid, Ptr<LessVoid>>: __partially_sorted_swap(__x: Self, __y: Self, __z: Self, __c: Ptr<LessVoid>) -> bool = __partially_sorted_swap);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as PartiallySortedSwap<greater<i32>, Ptr<greater<i32>>>: __partially_sorted_swap(__x: Self, __y: Self, __z: Self, __c: Ptr<greater<i32>>) -> bool = crate::src::copies::lib::algorithm::__partially_sorted_swap);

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
    __c: Ptr<T>,
) -> bool
where
    _RandomAccessIterator: CondSwap<T, Ptr<T>> + PartiallySortedSwap<T, Ptr<T>>,
{
    let swapped1 = <_RandomAccessIterator as CondSwap<T, Ptr<T>>>::__cond_swap(__x2, __x3, *__c);
    let swapped2 =
        <_RandomAccessIterator as PartiallySortedSwap<T, Ptr<T>>>::__partially_sorted_swap(__x1, __x2, __x3, __c);
    swapped1 || swapped2
}

/// x <= y && y <= z
#[inline]
pub unsafe fn __sort3_ptr<T: Copy>(
    __x: Ptr<Ptr<T>>,
    __y: Ptr<Ptr<T>>,
    __z: Ptr<Ptr<T>>,
    __c: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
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
pub unsafe fn __sort3_deque_iterator<T: Copy>(
    __x: __deque_iterator<Ptr<T>>,
    __y: __deque_iterator<Ptr<T>>,
    __z: __deque_iterator<Ptr<T>>,
    __c: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(*__y.deref(), *__x.deref()) {
        // if y <= z
        if !__c(*__z.deref(), *__y.deref()) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c(*__y.deref(), *__x.deref()) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(*__z.deref(), *__y.deref()) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(*__z.deref(), *__y.deref()) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_3<T: Copy>(
    __x: Ptr<T>,
    __y: Ptr<T>,
    __z: Ptr<T>,
    __c: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> bool
where
    Ptr<T>: IterSwap,
{
    // if x <= y
    if !__c(__y, __x) {
        // if y <= z
        if !__c(__z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c(__y, __x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_fn_ptr<T: Copy>(
    __x: Ptr<T>,
    __y: Ptr<T>,
    __z: Ptr<T>,
    __c: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) -> bool
where
    Ptr<T>: IterSwap,
{
    // if x <= y
    if !rt::known(*__c)(__y.raw(), __x.raw()) {
        // if y <= z
        if !rt::known(*__c)(__z.raw(), __y.raw()) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(__y.raw(), __x.raw()) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(__z.raw(), __y.raw()) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(__z.raw(), __y.raw()) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_fn_ptr_ptr<T: Copy>(
    __x: Ptr<Ptr<T>>,
    __y: Ptr<Ptr<T>>,
    __z: Ptr<Ptr<T>>,
    __c: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)((*__y).raw(), (*__x).raw()) {
        // if y <= z
        if !rt::known(*__c)((*__z).raw(), (*__y).raw()) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)((*__y).raw(), (*__x).raw()) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)((*__z).raw(), (*__y).raw()) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)((*__z).raw(), (*__y).raw()) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_fn_ptr_2<T: Copy>(
    __x: Ptr<T>,
    __y: Ptr<T>,
    __z: Ptr<T>,
    __c: Ptr<Option<unsafe fn(T, T) -> bool>>,
) -> bool
where
    Ptr<T>: IterSwap,
{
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
pub unsafe fn __sort3_fn_unaligned_slot<T: Copy>(
    __x: UnalignedSlot<T>,
    __y: UnalignedSlot<T>,
    __z: UnalignedSlot<T>,
    __c: Ptr<Option<unsafe fn(T, T) -> bool>>,
) -> bool {
    // if x <= y
    if !rt::known(*__c)(__y.deref().to_value(), __x.deref().to_value()) {
        // if y <= z
        if !rt::known(*__c)(__z.deref().to_value(), __y.deref().to_value()) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if rt::known(*__c)(__y.deref().to_value(), __x.deref().to_value()) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if rt::known(*__c)(__z.deref().to_value(), __y.deref().to_value()) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if rt::known(*__c)(__z.deref().to_value(), __y.deref().to_value()) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_void_ptr<T: Copy>(__x: Ptr<T>, __y: Ptr<T>, __z: Ptr<T>, __c: Ptr<LessVoid>) -> bool
where
    LessVoid: CallWithLhs<Ptr<T>, T>,
    Ptr<T>: IterSwap,
{
    // if x <= y
    if !<LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__c, __y, __x) {
        // if y <= z
        if !<LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__c, __z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if <LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__c, __y, __x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if <LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__c, __z, __y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if <LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__c, __z, __y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_2<T: Copy>(__x: Ptr<T>, __y: Ptr<T>, __z: Ptr<T>, __c: Ptr<LessVoid>) -> bool
where
    LessVoid: CallWithLhs<T, T>,
    Ptr<T>: IterSwap,
{
    // if x <= y
    if !<LessVoid as CallWithLhs<T, T>>::call(&__c, *__y, *__x) {
        // if y <= z
        if !<LessVoid as CallWithLhs<T, T>>::call(&__c, *__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if <LessVoid as CallWithLhs<T, T>>::call(&__c, *__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if <LessVoid as CallWithLhs<T, T>>::call(&__c, *__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if <LessVoid as CallWithLhs<T, T>>::call(&__c, *__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort3_void_unaligned_slot<T: Copy>(
    __x: UnalignedSlot<T>,
    __y: UnalignedSlot<T>,
    __z: UnalignedSlot<T>,
    __c: Ptr<LessVoid>,
) -> bool
where
    UnalignedSlotReference<T>: Lt,
{
    // if x <= y
    if !__c.call_unaligned_slot_reference_unaligned_slot_reference(__y.deref(), __x.deref()) {
        // if y <= z
        if !__c.call_unaligned_slot_reference_unaligned_slot_reference(__z.deref(), __y.deref()) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c.call_unaligned_slot_reference_unaligned_slot_reference(__y.deref(), __x.deref()) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c.call_unaligned_slot_reference_unaligned_slot_reference(__z.deref(), __y.deref()) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c.call_unaligned_slot_reference_unaligned_slot_reference(__z.deref(), __y.deref()) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort3_ref<T: Copy, U: Copy>(
    __x: AtomicSlot,
    __y: AtomicSlot,
    __z: AtomicSlot,
    __c: Ptr<EnumIndexComparator<T>>,
) -> bool
where
    Dictionary<T, U>: DetailsAt,
{
    // if x <= y
    if !__c.call::<U>(__y.deref().to_u32(), __x.deref().to_u32()) {
        // if y <= z
        if !__c.call::<U>(__z.deref().to_u32(), __y.deref().to_u32()) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c.call::<U>(__y.deref().to_u32(), __x.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c.call::<U>(__z.deref().to_u32(), __y.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c.call::<U>(__z.deref().to_u32(), __y.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort3_projected_pred<T: Copy, U: Copy, V: Copy>(
    __x: Ptr<T>,
    __y: Ptr<T>,
    __z: Ptr<T>,
    __c: Ptr<ProjectedPred<U, V>>,
) -> bool
where
    ProjectedPred<U, V>: CallWithLhsUsedNode<T, Ptr<T>>,
    concepts::__fn: iterator::CallWithValue<T>,
{
    // if x <= y
    if !<ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__c, __y, __x) {
        // if y <= z
        if !<ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__c, __z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsRangeAlgPolicy::ITER_SWAP.call(__y, __z); // x <= z && y < z
        // if x > y
        if <ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__c, __y, __x) {
            IterOpsRangeAlgPolicy::ITER_SWAP.call(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if <ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__c, __z, __y) {
        IterOpsRangeAlgPolicy::ITER_SWAP.call(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsRangeAlgPolicy::ITER_SWAP.call(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if <ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__c, __z, __y) {
        IterOpsRangeAlgPolicy::ITER_SWAP.call(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort4_ptr<T: Copy>(
    __x1: Ptr<Ptr<T>>,
    __x2: Ptr<Ptr<T>>,
    __x3: Ptr<Ptr<T>>,
    __x4: Ptr<Ptr<T>>,
    __c: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) {
    __sort3_ptr(__x1, __x2, __x3, __c);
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
pub unsafe fn __sort4_deque_iterator<T: Copy>(
    __x1: __deque_iterator<Ptr<T>>,
    __x2: __deque_iterator<Ptr<T>>,
    __x3: __deque_iterator<Ptr<T>>,
    __x4: __deque_iterator<Ptr<T>>,
    __c: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) {
    __sort3_deque_iterator(__x1, __x2, __x3, __c);
    if __c(*__x4.deref(), *__x3.deref()) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c(*__x3.deref(), *__x2.deref()) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c(*__x2.deref(), *__x1.deref()) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_2<T: Copy>(
    __x1: Ptr<T>,
    __x2: Ptr<T>,
    __x3: Ptr<T>,
    __x4: Ptr<T>,
    __c: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) where
    Ptr<T>: IterSwap,
{
    __sort3_3(__x1, __x2, __x3, __c);
    if __c(__x4, __x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c(__x3, __x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c(__x2, __x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_fn_ptr<T: Copy>(
    __x1: Ptr<T>,
    __x2: Ptr<T>,
    __x3: Ptr<T>,
    __x4: Ptr<T>,
    __c: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) where
    Ptr<T>: IterSwap,
{
    __sort3_fn_ptr(__x1, __x2, __x3, __c);
    if rt::known(*__c)(__x4.raw(), __x3.raw()) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(__x3.raw(), __x2.raw()) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(__x2.raw(), __x1.raw()) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_fn_ptr_ptr<T: Copy>(
    __x1: Ptr<Ptr<T>>,
    __x2: Ptr<Ptr<T>>,
    __x3: Ptr<Ptr<T>>,
    __x4: Ptr<Ptr<T>>,
    __c: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) {
    __sort3_fn_ptr_ptr(__x1, __x2, __x3, __c);
    if rt::known(*__c)((*__x4).raw(), (*__x3).raw()) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)((*__x3).raw(), (*__x2).raw()) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)((*__x2).raw(), (*__x1).raw()) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_fn_ptr_2<T: Copy>(
    __x1: Ptr<T>,
    __x2: Ptr<T>,
    __x3: Ptr<T>,
    __x4: Ptr<T>,
    __c: Ptr<Option<unsafe fn(T, T) -> bool>>,
) where
    Ptr<T>: IterSwap,
{
    __sort3_fn_ptr_2(__x1, __x2, __x3, __c);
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
    __c: Ptr<Option<unsafe fn(T, T) -> bool>>,
) {
    __sort3_fn_unaligned_slot(__x1, __x2, __x3, __c);
    if rt::known(*__c)(__x4.deref().to_value(), __x3.deref().to_value()) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if rt::known(*__c)(__x3.deref().to_value(), __x2.deref().to_value()) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if rt::known(*__c)(__x2.deref().to_value(), __x1.deref().to_value()) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_void_ptr<T: Copy>(__x1: Ptr<T>, __x2: Ptr<T>, __x3: Ptr<T>, __x4: Ptr<T>, __c: Ptr<LessVoid>)
where
    LessVoid: CallWithLhs<Ptr<T>, T>,
    Ptr<T>: IterSwap,
{
    __sort3_void_ptr(__x1, __x2, __x3, __c);
    if <LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__c, __x4, __x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if <LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__c, __x3, __x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if <LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__c, __x2, __x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4<T: Copy>(__x1: Ptr<T>, __x2: Ptr<T>, __x3: Ptr<T>, __x4: Ptr<T>, __c: Ptr<LessVoid>)
where
    LessVoid: CallWithLhs<T, T>,
    Ptr<T>: IterSwap,
{
    __sort3_2(__x1, __x2, __x3, __c);
    if <LessVoid as CallWithLhs<T, T>>::call(&__c, *__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if <LessVoid as CallWithLhs<T, T>>::call(&__c, *__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if <LessVoid as CallWithLhs<T, T>>::call(&__c, *__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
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
    __c: Ptr<LessVoid>,
) where
    UnalignedSlotReference<T>: Lt,
{
    __sort3_void_unaligned_slot(__x1, __x2, __x3, __c);
    if __c.call_unaligned_slot_reference_unaligned_slot_reference(__x4.deref(), __x3.deref()) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c.call_unaligned_slot_reference_unaligned_slot_reference(__x3.deref(), __x2.deref()) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c.call_unaligned_slot_reference_unaligned_slot_reference(__x2.deref(), __x1.deref()) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort4_ref<T: Copy, U: Copy>(
    __x1: AtomicSlot,
    __x2: AtomicSlot,
    __x3: AtomicSlot,
    __x4: AtomicSlot,
    __c: Ptr<EnumIndexComparator<T>>,
) where
    Dictionary<T, U>: DetailsAt,
{
    __sort3_ref::<_, U>(__x1, __x2, __x3, __c);
    if __c.call::<U>(__x4.deref().to_u32(), __x3.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c.call::<U>(__x3.deref().to_u32(), __x2.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c.call::<U>(__x2.deref().to_u32(), __x1.deref().to_u32()) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort4_projected_pred<T: Copy, U: Copy, V: Copy>(
    __x1: Ptr<T>,
    __x2: Ptr<T>,
    __x3: Ptr<T>,
    __x4: Ptr<T>,
    __c: Ptr<ProjectedPred<U, V>>,
) where
    ProjectedPred<U, V>: CallWithLhsUsedNode<T, Ptr<T>>,
    concepts::__fn: iterator::CallWithValue<T>,
{
    __sort3_projected_pred(__x1, __x2, __x3, __c);
    if <ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__c, __x4, __x3) {
        IterOpsRangeAlgPolicy::ITER_SWAP.call(__x3, __x4);
        if <ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__c, __x3, __x2) {
            IterOpsRangeAlgPolicy::ITER_SWAP.call(__x2, __x3);
            if <ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__c, __x2, __x1) {
                IterOpsRangeAlgPolicy::ITER_SWAP.call(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_ptr<T: Copy>(
    __x1: Ptr<Ptr<T>>,
    __x2: Ptr<Ptr<T>>,
    __x3: Ptr<Ptr<T>>,
    __x4: Ptr<Ptr<T>>,
    __x5: Ptr<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) {
    __sort4_ptr(__x1, __x2, __x3, __x4, __comp);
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
pub unsafe fn __sort5_deque_iterator<T: Copy>(
    __x1: __deque_iterator<Ptr<T>>,
    __x2: __deque_iterator<Ptr<T>>,
    __x3: __deque_iterator<Ptr<T>>,
    __x4: __deque_iterator<Ptr<T>>,
    __x5: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) {
    __sort4_deque_iterator(__x1, __x2, __x3, __x4, __comp);
    if __comp(*__x5.deref(), *__x4.deref()) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp(*__x4.deref(), *__x3.deref()) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp(*__x3.deref(), *__x2.deref()) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp(*__x2.deref(), *__x1.deref()) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_2<T: Copy>(
    __x1: Ptr<T>,
    __x2: Ptr<T>,
    __x3: Ptr<T>,
    __x4: Ptr<T>,
    __x5: Ptr<T>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) where
    Ptr<T>: IterSwap,
{
    __sort4_2(__x1, __x2, __x3, __x4, __comp);
    if __comp(__x5, __x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp(__x4, __x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp(__x3, __x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp(__x2, __x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_fn_ptr<T: Copy>(
    __x1: Ptr<T>,
    __x2: Ptr<T>,
    __x3: Ptr<T>,
    __x4: Ptr<T>,
    __x5: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) where
    Ptr<T>: IterSwap,
{
    __sort4_fn_ptr(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(__x5.raw(), __x4.raw()) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(__x4.raw(), __x3.raw()) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(__x3.raw(), __x2.raw()) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(__x2.raw(), __x1.raw()) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_fn_ptr_ptr<T: Copy>(
    __x1: Ptr<Ptr<T>>,
    __x2: Ptr<Ptr<T>>,
    __x3: Ptr<Ptr<T>>,
    __x4: Ptr<Ptr<T>>,
    __x5: Ptr<Ptr<T>>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) {
    __sort4_fn_ptr_ptr(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)((*__x5).raw(), (*__x4).raw()) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)((*__x4).raw(), (*__x3).raw()) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)((*__x3).raw(), (*__x2).raw()) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)((*__x2).raw(), (*__x1).raw()) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_fn_ptr_2<T: Copy>(
    __x1: Ptr<T>,
    __x2: Ptr<T>,
    __x3: Ptr<T>,
    __x4: Ptr<T>,
    __x5: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
) where
    Ptr<T>: IterSwap,
{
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
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
) {
    __sort4_fn_unaligned_slot(__x1, __x2, __x3, __x4, __comp);
    if rt::known(*__comp)(__x5.deref().to_value(), __x4.deref().to_value()) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if rt::known(*__comp)(__x4.deref().to_value(), __x3.deref().to_value()) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if rt::known(*__comp)(__x3.deref().to_value(), __x2.deref().to_value()) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if rt::known(*__comp)(__x2.deref().to_value(), __x1.deref().to_value()) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_void_ptr<T: Copy>(
    __x1: Ptr<T>,
    __x2: Ptr<T>,
    __x3: Ptr<T>,
    __x4: Ptr<T>,
    __x5: Ptr<T>,
    __comp: Ptr<LessVoid>,
) where
    LessVoid: CallWithLhs<Ptr<T>, T>,
    Ptr<T>: IterSwap,
{
    __sort4_void_ptr(__x1, __x2, __x3, __x4, __comp);
    if <LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__comp, __x5, __x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if <LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__comp, __x4, __x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if <LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__comp, __x3, __x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if <LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__comp, __x2, __x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5<T: Copy>(
    __x1: Ptr<T>,
    __x2: Ptr<T>,
    __x3: Ptr<T>,
    __x4: Ptr<T>,
    __x5: Ptr<T>,
    __comp: Ptr<LessVoid>,
) where
    LessVoid: CallWithLhs<T, T>,
    Ptr<T>: IterSwap,
{
    __sort4(__x1, __x2, __x3, __x4, __comp);
    if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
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
    __comp: Ptr<LessVoid>,
) where
    UnalignedSlotReference<T>: Lt,
{
    __sort4_void_unaligned_slot(__x1, __x2, __x3, __x4, __comp);
    if __comp.call_unaligned_slot_reference_unaligned_slot_reference(__x5.deref(), __x4.deref()) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp.call_unaligned_slot_reference_unaligned_slot_reference(__x4.deref(), __x3.deref()) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp.call_unaligned_slot_reference_unaligned_slot_reference(__x3.deref(), __x2.deref()) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp.call_unaligned_slot_reference_unaligned_slot_reference(__x2.deref(), __x1.deref()) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort5_ref<T: Copy, U: Copy>(
    __x1: AtomicSlot,
    __x2: AtomicSlot,
    __x3: AtomicSlot,
    __x4: AtomicSlot,
    __x5: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
) where
    Dictionary<T, U>: DetailsAt,
{
    __sort4_ref::<_, U>(__x1, __x2, __x3, __x4, __comp);
    if __comp.call::<U>(__x5.deref().to_u32(), __x4.deref().to_u32()) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp.call::<U>(__x4.deref().to_u32(), __x3.deref().to_u32()) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp.call::<U>(__x3.deref().to_u32(), __x2.deref().to_u32()) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp.call::<U>(__x2.deref().to_u32(), __x1.deref().to_u32()) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort5_projected_pred<T: Copy, U: Copy, V: Copy>(
    __x1: Ptr<T>,
    __x2: Ptr<T>,
    __x3: Ptr<T>,
    __x4: Ptr<T>,
    __x5: Ptr<T>,
    __comp: Ptr<ProjectedPred<U, V>>,
) where
    ProjectedPred<U, V>: CallWithLhsUsedNode<T, Ptr<T>>,
    concepts::__fn: iterator::CallWithValue<T>,
{
    __sort4_projected_pred(__x1, __x2, __x3, __x4, __comp);
    if <ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__comp, __x5, __x4) {
        IterOpsRangeAlgPolicy::ITER_SWAP.call(__x4, __x5);
        if <ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__comp, __x4, __x3) {
            IterOpsRangeAlgPolicy::ITER_SWAP.call(__x3, __x4);
            if <ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__comp, __x3, __x2) {
                IterOpsRangeAlgPolicy::ITER_SWAP.call(__x2, __x3);
                if <ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__comp, __x2, __x1) {
                    IterOpsRangeAlgPolicy::ITER_SWAP.call(__x1, __x2);
                }
            }
        }
    }
}

pub trait CallWithLhsF64<_Tp, _Up>: Sized {
    unsafe fn call(&self, __lhs: _Tp, __rhs: _Up) -> bool;
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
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

pub unsafe fn __insertion_sort_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) {
    if deque::eq(__first, __last) {
        return;
    }
    let i = __first;
    i.inc::<64>();
    while !deque::eq(i, __last) {
        let mut j = i;
        j.dec::<64>();
        if __comp(*i.deref(), *j.deref()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_3(i);
            let k = j;
            j = i;
            loop {
                *j.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_3(k);
                j = k;
                if !(!deque::eq(j, __first) && __comp(t, *(*k.dec::<64>()).deref())) {
                    break;
                }
            }
            *j.deref().m() = t;
        }
        i.inc::<64>();
    }
}

pub unsafe fn __insertion_sort_2<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(i, j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && __comp(t.p(), {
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

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_flush_nodes_to_block_closure<T: Copy>(
    __first: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __last: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __comp: Ptr<FlushNodesToBlockClosure<T>>,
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

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_stable_sort_closure<T: Copy>(
    __first: Ptr<Ptr<Tree>>,
    __last: Ptr<Ptr<Tree>>,
    __comp: Ptr<StableSortClosure<T>>,
) where
    StableSortClosure<T>: CallWithValueAndValue,
{
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if <StableSortClosure<T> as CallWithValueAndValue>::call(&__comp, i, j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && <StableSortClosure<T> as CallWithValueAndValue>::call(&__comp, t.p(), {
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

pub unsafe fn __insertion_sort_fn_ptr<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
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
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_fn_ptr_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if rt::known(*__comp)((*i).raw(), (*j).raw()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(
                        t.raw(),
                        (*{
                            k = k.sub(1);
                            k
                        })
                        .raw(),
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

pub unsafe fn __insertion_sort_fn_ptr_2<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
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
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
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
            *j.m() = t;
        }
        i = i.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_fn_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
) {
    if __first.eq(__last.base) {
        return;
    }
    let mut i = __first;
    i.inc::<N>();
    while i.ne(__last.base) {
        let mut j = i;
        j.dec::<N>();
        if rt::known(*__comp)(i.deref().to_value(), j.deref().to_value()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_5(i).to_value();
            let mut k = j;
            j = i;
            loop {
                Ptr::to(&mut j.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(k));
                j = k;
                if !(j.ne(__first.base) && rt::known(*__comp)(t, (*k.dec::<N>()).deref().to_value())) {
                    break;
                }
            }
            Ptr::to(&mut j.deref()).assign_value(t);
        }
        i.inc::<N>();
    }
}

pub unsafe fn __insertion_sort<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __comp: Ptr<LessVoid>)
where
    LessVoid: CallWithLhs<T, T>,
{
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    <LessVoid as CallWithLhs<T, T>>::call(&__comp, t, *p)
                }) {
                    break;
                }
            }
            *j.m() = t;
        }
        i = i.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_void<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: Ptr<LessVoid>,
) where
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsF64<T, UnalignedSlotReference<T>>,
{
    if __first.eq(__last.base) {
        return;
    }
    let mut i = __first;
    i.inc::<N>();
    while i.ne(__last.base) {
        let mut j = i;
        j.dec::<N>();
        if __comp.call_unaligned_slot_reference_unaligned_slot_reference(i.deref(), j.deref()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_5(i).to_value();
            let mut k = j;
            j = i;
            loop {
                Ptr::to(&mut j.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(k));
                j = k;
                if !(j.ne(__first.base) && {
                    let a = (*k.dec::<N>()).deref();
                    <LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(&__comp, t, a)
                }) {
                    break;
                }
            }
            Ptr::to(&mut j.deref()).assign_value(t);
        }
        i.inc::<N>();
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_ref<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
) where
    Dictionary<T, U>: DetailsAt,
{
    if __first.eq(__last.base) {
        return;
    }
    let mut i = __first;
    i.inc::<{ SLOT_DATA_SIZE_U32 }>();
    while i.ne(__last.base) {
        let mut j = i;
        j.dec::<{ SLOT_DATA_SIZE_U32 }>();
        if __comp.call::<U>(i.deref().to_u32(), j.deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_4(i).to_u32();
            let mut k = j;
            j = i;
            loop {
                Ptr::to(&mut j.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(k));
                j = k;
                if !(j.ne(__first.base) && __comp.call::<U>(t, (*k.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32())) {
                    break;
                }
            }
            Ptr::to(&mut j.deref()).assign_u32(t);
        }
        i.inc::<{ SLOT_DATA_SIZE_U32 }>();
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<ObjectStatsObjectData> as InsertionSortObjectData: __insertion_sort(__first: Self, __last: Self, __comp: impl Fn(Ptr<ObjectStatsObjectData>, Ptr<ObjectStatsObjectData>) -> bool + Copy) = __insertion_sort_2::<ObjectStatsObjectData>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LiftoffStackSlotsSlot> as InsertionSortObjectData: __insertion_sort(__first: Self, __last: Self, __comp: impl Fn(Ptr<LiftoffStackSlotsSlot>, Ptr<LiftoffStackSlotsSlot>) -> bool + Copy) = __insertion_sort_2::<LiftoffStackSlotsSlot>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<StateTransition> as InsertionSortObjectData: __insertion_sort(__first: Self, __last: Self, __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy) = __insertion_sort_state_transition);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<string, Ptr<Regexp>>> as InsertionSortObjectData: __insertion_sort(__first: Self, __last: Self, __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy) = __insertion_sort_string);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IndexValue<i32>> as InsertionSortIndexValue<IndexValue<i32>>: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>) = __insertion_sort_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CoverageBlock> as InsertionSortIndexValue<CoverageBlock>: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>) = __insertion_sort_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NumberFormatSpan> as InsertionSortIndexValue<NumberFormatSpan>: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>) = __insertion_sort_fn_ptr::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BreakLocation> as InsertionSortIndexValue<BreakLocation>: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>) = __insertion_sort_break_location);
#[cfg(feature = "shell")]
rt::forward!(Ptr<pair<string, Ptr<Counter>>> as InsertionSortString: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = crate::src::d8::copies::lib::algorithm::__insertion_sort);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, usize>> as InsertionSort: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(Ptr<string> as InsertionSortString: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort_string_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SharedFunctionInfoAndCount> as InsertionSortString: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SnapshotScopeId> as InsertionSort: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TaggedObject> as InsertionSort: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<ObjectData>> as InsertionSort: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort::<Ptr<ObjectData>>);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ObjectSlotKind> as InsertionSort: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort::<ObjectSlotKind>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<UsedNode> as InsertionSortUsedNode<less<Ptr<ValueNode>>, isize>: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>) = __insertion_sort_used_node);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LoopInfo> as InsertionSortUsedNode<RangesLess, rt::MemberFn>: __insertion_sort(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>) = __insertion_sort_loop_info);

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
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

pub unsafe fn __insertion_sort_unguarded_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) {
    if deque::eq(__first, __last) {
        return;
    }
    let leftmost = __first.sub(1);
    let i = __first.add::<64>(1);
    while !deque::eq(i, __last) {
        let mut j = i.sub(1);
        if __comp(*i.deref(), *j.deref()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_3(i);
            let k = j;
            j = i;
            loop {
                *j.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_3(k);
                j = k;
                rt::check!(!deque::eq(k, leftmost), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !__comp(t, *(*k.dec::<64>()).deref()) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.deref().m() = t;
        }
        i.inc::<64>();
    }
}

pub unsafe fn __insertion_sort_unguarded_2<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(i, j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                if !__comp(t.p(), k) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_fn_ptr<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)(i.raw(), j.raw()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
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
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_fn_ptr_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    __last: Ptr<Ptr<T>>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if rt::known(*__comp)((*i).raw(), (*j).raw()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(
                    t.raw(),
                    (*{
                        k = k.sub(1);
                        k
                    })
                    .raw(),
                ) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_fn_ptr_2<T: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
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
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(t, *{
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

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_unguarded_fn_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
) where
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
{
    if __first.eq(__last.base) {
        return;
    }
    let leftmost = __first.sub_u32::<N>(1);
    let mut i = <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1);
    while i.ne(__last.base) {
        let mut j = i.sub_u32_mut::<N>(1);
        if rt::known(*__comp)(i.deref().to_value(), j.deref().to_value()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_5(i).to_value();
            let mut k = j;
            j = i;
            loop {
                Ptr::to(&mut j.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(k));
                j = k;
                rt::check!(k.ne(leftmost.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !rt::known(*__comp)(t, (*k.dec::<N>()).deref().to_value()) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            Ptr::to(&mut j.deref()).assign_value(t);
        }
        i.inc::<N>();
    }
}

pub unsafe fn __insertion_sort_unguarded<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __comp: Ptr<LessVoid>)
where
    LessVoid: CallWithLhs<T, T>,
{
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                let p = k;
                if !<LessVoid as CallWithLhs<T, T>>::call(&__comp, t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j.m() = t;
        }
        i = i.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_unguarded_void<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: Ptr<LessVoid>,
) where
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
    UnalignedSlotReference<T>: Lt,
    LessVoid: CallWithLhsF64<T, UnalignedSlotReference<T>>,
{
    if __first.eq(__last.base) {
        return;
    }
    let leftmost = __first.sub_u32::<N>(1);
    let mut i = <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1);
    while i.ne(__last.base) {
        let mut j = i.sub_u32_mut::<N>(1);
        if __comp.call_unaligned_slot_reference_unaligned_slot_reference(i.deref(), j.deref()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_5(i).to_value();
            let mut k = j;
            j = i;
            loop {
                Ptr::to(&mut j.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(k));
                j = k;
                rt::check!(k.ne(leftmost.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                let a = (*k.dec::<N>()).deref();
                if !<LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(&__comp, t, a) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            Ptr::to(&mut j.deref()).assign_value(t);
        }
        i.inc::<N>();
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_unguarded_ref<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
) where
    Dictionary<T, U>: DetailsAt,
{
    if __first.eq(__last.base) {
        return;
    }
    let leftmost = __first.sub_u32::<{ SLOT_DATA_SIZE_U32 }>(1);
    let mut i = __first.add(1);
    while i.ne(__last.base) {
        let mut j = i.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1);
        if __comp.call::<U>(i.deref().to_u32(), j.deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_4(i).to_u32();
            let mut k = j;
            j = i;
            loop {
                Ptr::to(&mut j.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(k));
                j = k;
                rt::check!(k.ne(leftmost.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                if !__comp.call::<U>(t, (*k.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32()) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            Ptr::to(&mut j.deref()).assign_u32(t);
        }
        i.inc::<{ SLOT_DATA_SIZE_U32 }>();
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<ObjectStatsObjectData> as InsertionSortUnguardedObjectData: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: impl Fn(Ptr<ObjectStatsObjectData>, Ptr<ObjectStatsObjectData>) -> bool + Copy) = __insertion_sort_unguarded_2::<ObjectStatsObjectData>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LiftoffStackSlotsSlot> as InsertionSortUnguardedObjectData: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: impl Fn(Ptr<LiftoffStackSlotsSlot>, Ptr<LiftoffStackSlotsSlot>) -> bool + Copy) = __insertion_sort_unguarded_2::<LiftoffStackSlotsSlot>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<StateTransition> as InsertionSortUnguardedObjectData: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy) = __insertion_sort_unguarded_state_transition);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<string, Ptr<Regexp>>> as InsertionSortUnguardedObjectData: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy) = __insertion_sort_unguarded_string);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IndexValue<i32>> as InsertionSortUnguardedIndexValue<IndexValue<i32>>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>) = __insertion_sort_unguarded_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CoverageBlock> as InsertionSortUnguardedIndexValue<CoverageBlock>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>) = __insertion_sort_unguarded_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NumberFormatSpan> as InsertionSortUnguardedIndexValue<NumberFormatSpan>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>) = __insertion_sort_unguarded_fn_ptr::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BreakLocation> as InsertionSortUnguardedIndexValue<BreakLocation>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>) = __insertion_sort_unguarded_break_location);
#[cfg(feature = "shell")]
rt::forward!(Ptr<pair<string, Ptr<Counter>>> as InsertionSortUnguardedString: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = crate::src::d8::copies::lib::algorithm::__insertion_sort_unguarded);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, usize>> as InsertionSortUnguarded: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort_unguarded_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(Ptr<string> as InsertionSortUnguardedString: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort_unguarded_string_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SharedFunctionInfoAndCount> as InsertionSortUnguardedString: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort_unguarded_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SnapshotScopeId> as InsertionSortUnguarded: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort_unguarded::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TaggedObject> as InsertionSortUnguarded: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort_unguarded::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<ObjectData>> as InsertionSortUnguarded: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort_unguarded::<Ptr<ObjectData>>);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ObjectSlotKind> as InsertionSortUnguarded: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<LessVoid>) = __insertion_sort_unguarded::<ObjectSlotKind>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<UsedNode> as InsertionSortUnguardedUsedNode<less<Ptr<ValueNode>>, isize>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>) = __insertion_sort_unguarded_used_node);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LoopInfo> as InsertionSortUnguardedUsedNode<RangesLess, rt::MemberFn>: __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>) = __insertion_sort_unguarded_loop_info);

pub unsafe fn __insertion_sort_incomplete_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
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
            __sort3_ptr(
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
            __sort4_ptr(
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
            __sort5_ptr(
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
    __sort3_ptr(__first, __first.add(1), j, __comp);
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

pub unsafe fn __insertion_sort_incomplete_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> bool {
    match deque::sub::<_, 64>(__last, __first) {
        0 | 1 => return true,
        2 => {
            if __comp(*(*__last.dec::<64>()).deref(), *__first.deref()) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_deque_iterator(__first, __first.add::<64>(1), *__last.dec::<64>(), __comp);
            return true;
        }
        4 => {
            __sort4_deque_iterator(__first, __first.add::<64>(1), __first.add::<64>(2), *__last.dec::<64>(), __comp);
            return true;
        }
        5 => {
            __sort5_deque_iterator(
                __first,
                __first.add::<64>(1),
                __first.add::<64>(2),
                __first.add::<64>(3),
                *__last.dec::<64>(),
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add::<64>(2);
    __sort3_deque_iterator(__first, __first.add::<64>(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let i = j.add::<64>(1);
    while !deque::eq(i, __last) {
        if __comp(*i.deref(), *j.deref()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move_3(i);
            let k = j;
            j = i;
            loop {
                *j.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_3(k);
                j = k;
                if !(!deque::eq(j, __first) && __comp(t, *(*k.dec::<64>()).deref())) {
                    break;
                }
            }
            *j.deref().m() = t;
            count = count.wrapping_add(1);
            if count == limit {
                return deque::eq(*i.inc::<64>(), __last);
            }
        }
        j = i;
        i.inc::<64>();
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_2<T: Copy>(
    __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> bool
where
    Ptr<T>: IterSwap,
{
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(__last, __first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_3(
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
            __sort4_2(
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
            __sort5_2(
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
    __sort3_3(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(i, j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && __comp(t.p(), {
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

pub unsafe fn __insertion_sort_incomplete_fn_ptr<T: Copy>(
    __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) -> bool
where
    Ptr<T>: IterSwap,
{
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
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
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

pub unsafe fn __insertion_sort_incomplete_fn_ptr_ptr<T: Copy>(
    __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)(
                (*{
                    __last = __last.sub(1);
                    __last
                })
                .raw(),
                (*__first).raw(),
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_fn_ptr_ptr(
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
    __sort3_fn_ptr_ptr(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)((*i).raw(), (*j).raw()) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first
                    && rt::known(*__comp)(
                        t.raw(),
                        (*{
                            k = k.sub(1);
                            k
                        })
                        .raw(),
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

pub unsafe fn __insertion_sort_incomplete_fn_ptr_2<T: Copy>(
    __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
) -> bool
where
    Ptr<T>: IterSwap,
{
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
            __sort3_fn_ptr_2(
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
    __sort3_fn_ptr_2(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if rt::known(*__comp)(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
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

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_incomplete_fn_unaligned_slot<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
) -> bool
where
    UnalignedSlot<T>: Sub,
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
{
    match <UnalignedSlot<T> as Sub>::sub(__last, __first) {
        0 | 1 => return true,
        2 => {
            if rt::known(*__comp)((*__last.dec::<N>()).deref().to_value(), __first.deref().to_value()) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_fn_unaligned_slot(
                __first,
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                *__last.dec::<N>(),
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_fn_unaligned_slot(
                __first,
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 2),
                *__last.dec::<N>(),
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_fn_unaligned_slot(
                __first,
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 2),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 3),
                *__last.dec::<N>(),
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 2);
    __sort3_fn_unaligned_slot(
        __first,
        <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
        j,
        __comp,
    );
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&j, 1);
    while i.ne(__last.base) {
        if rt::known(*__comp)(i.deref().to_value(), j.deref().to_value()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_5(i).to_value();
            let mut k = j;
            j = i;
            loop {
                Ptr::to(&mut j.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(k));
                j = k;
                if !(j.ne(__first.base) && rt::known(*__comp)(t, (*k.dec::<N>()).deref().to_value())) {
                    break;
                }
            }
            Ptr::to(&mut j.deref()).assign_value(t);
            count = count.wrapping_add(1);
            if count == limit {
                return (*i.inc::<N>()).eq(__last.base);
            }
        }
        j = i;
        i.inc::<N>();
    }
    true
}

pub unsafe fn __insertion_sort_incomplete<T: Copy>(__first: Ptr<T>, mut __last: Ptr<T>, __comp: Ptr<LessVoid>) -> bool
where
    LessVoid: CallWithLhs<T, T>,
    Ptr<T>: IterSwap,
{
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p = __last;
            if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *p, *__first) {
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
    __sort3_2(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move(i);
            let mut k = j;
            j = i;
            loop {
                *j.m() = *IterOpsClassicAlgPolicy::__iter_move(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k;
                    <LessVoid as CallWithLhs<T, T>>::call(&__comp, t, *p)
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

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_incomplete_void<T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: Ptr<LessVoid>,
) -> bool
where
    UnalignedSlot<T>: Sub,
    UnalignedSlotReference<T>: Lt,
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
    LessVoid: CallWithLhsF64<T, UnalignedSlotReference<T>>,
{
    match <UnalignedSlot<T> as Sub>::sub(__last, __first) {
        0 | 1 => return true,
        2 => {
            let a = (*__last.dec::<N>()).deref();
            if __comp.call_unaligned_slot_reference_unaligned_slot_reference(a, __first.deref()) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_void_unaligned_slot(
                __first,
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                *__last.dec::<N>(),
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_void_unaligned_slot(
                __first,
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 2),
                *__last.dec::<N>(),
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_void_unaligned_slot(
                __first,
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 2),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 3),
                *__last.dec::<N>(),
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 2);
    __sort3_void_unaligned_slot(
        __first,
        <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
        j,
        __comp,
    );
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&j, 1);
    while i.ne(__last.base) {
        if __comp.call_unaligned_slot_reference_unaligned_slot_reference(i.deref(), j.deref()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_5(i).to_value();
            let mut k = j;
            j = i;
            loop {
                Ptr::to(&mut j.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(k));
                j = k;
                if !(j.ne(__first.base) && {
                    let a = (*k.dec::<N>()).deref();
                    <LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(&__comp, t, a)
                }) {
                    break;
                }
            }
            Ptr::to(&mut j.deref()).assign_value(t);
            count = count.wrapping_add(1);
            if count == limit {
                return (*i.inc::<N>()).eq(__last.base);
            }
        }
        j = i;
        i.inc::<N>();
    }
    true
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_incomplete_ref<T: Copy, U: Copy>(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
) -> bool
where
    Dictionary<T, U>: DetailsAt,
{
    match slots_atomic::sub(__last, __first) {
        0 | 1 => return true,
        2 => {
            if __comp.call::<U>((*__last.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32(), __first.deref().to_u32()) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_ref::<_, U>(__first, __first.add(1), *__last.dec::<{ SLOT_DATA_SIZE_U32 }>(), __comp);
            return true;
        }
        4 => {
            __sort4_ref::<_, U>(
                __first,
                __first.add(1),
                __first.add(2),
                *__last.dec::<{ SLOT_DATA_SIZE_U32 }>(),
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_ref::<_, U>(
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
    __sort3_ref::<_, U>(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i.ne(__last.base) {
        if __comp.call::<U>(i.deref().to_u32(), j.deref().to_u32()) {
            let t = IterOpsClassicAlgPolicy::__iter_move_4(i).to_u32();
            let mut k = j;
            j = i;
            loop {
                Ptr::to(&mut j.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_4(k));
                j = k;
                if !(j.ne(__first.base) && __comp.call::<U>(t, (*k.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32())) {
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

#[cfg(feature = "v8")]
rt::forward!(Ptr<ObjectStatsObjectData> as InsertionSortIncompleteObjectData: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: impl Fn(Ptr<ObjectStatsObjectData>, Ptr<ObjectStatsObjectData>) -> bool + Copy) -> bool = __insertion_sort_incomplete_2::<ObjectStatsObjectData>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LiftoffStackSlotsSlot> as InsertionSortIncompleteObjectData: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: impl Fn(Ptr<LiftoffStackSlotsSlot>, Ptr<LiftoffStackSlotsSlot>) -> bool + Copy) -> bool = __insertion_sort_incomplete_2::<LiftoffStackSlotsSlot>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<StateTransition> as InsertionSortIncompleteObjectData: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy) -> bool = __insertion_sort_incomplete_state_transition);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<string, Ptr<Regexp>>> as InsertionSortIncompleteObjectData: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy) -> bool = __insertion_sort_incomplete_string);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IndexValue<i32>> as InsertionSortIncompleteIndexValue<IndexValue<i32>>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>) -> bool = __insertion_sort_incomplete_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CoverageBlock> as InsertionSortIncompleteIndexValue<CoverageBlock>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>) -> bool = __insertion_sort_incomplete_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NumberFormatSpan> as InsertionSortIncompleteIndexValue<NumberFormatSpan>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>) -> bool = __insertion_sort_incomplete_fn_ptr::<NumberFormatSpan>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BreakLocation> as InsertionSortIncompleteIndexValue<BreakLocation>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>) -> bool = __insertion_sort_incomplete_break_location);
#[cfg(feature = "shell")]
rt::forward!(Ptr<pair<string, Ptr<Counter>>> as InsertionSortIncompleteString: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> bool = crate::src::d8::copies::lib::algorithm::__insertion_sort_incomplete);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, usize>> as InsertionSortIncomplete: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> bool = __insertion_sort_incomplete_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(Ptr<string> as InsertionSortIncompleteString: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> bool = __insertion_sort_incomplete_string_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SharedFunctionInfoAndCount> as InsertionSortIncompleteString: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> bool = __insertion_sort_incomplete_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SnapshotScopeId> as InsertionSortIncomplete: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> bool = __insertion_sort_incomplete::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TaggedObject> as InsertionSortIncomplete: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> bool = __insertion_sort_incomplete::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<ObjectData>> as InsertionSortIncomplete: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> bool = __insertion_sort_incomplete::<Ptr<ObjectData>>);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ObjectSlotKind> as InsertionSortIncomplete: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> bool = __insertion_sort_incomplete::<ObjectSlotKind>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<UsedNode> as InsertionSortIncompleteUsedNode<less<Ptr<ValueNode>>, isize>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>) -> bool = __insertion_sort_incomplete_used_node);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LoopInfo> as InsertionSortIncompleteUsedNode<RangesLess, rt::MemberFn>: __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>) -> bool = __insertion_sort_incomplete_loop_info);

/// Partition [__first, __last) using the comparator __comp.  *__first has the
/// chosen pivot.  Elements that are equivalent are kept to the right of the
/// pivot.  Returns the iterator for the pivot and a bool value which is true if
/// the provided range is already sorted, false otherwise.  We assume that the
/// length of the range is at least three elements.
pub unsafe fn __partition_with_equals_on_right_ptr<T: Copy>(
    mut __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> pair<Ptr<Ptr<T>>, bool> {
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
    make_pair::<Ptr<Ptr<Ptr<T>>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_fn_ptr_2<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
) -> pair<Ptr<T>, bool>
where
    Ptr<T>: IterSwap,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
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
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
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
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !rt::known(*__comp)(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)(*__last, pivot) {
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
    make_pair::<Ptr<Ptr<T>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_fn_ptr<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) -> pair<Ptr<T>, bool>
where
    Ptr<T>: IterSwap,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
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
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    make_pair::<Ptr<Ptr<T>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> pair<__deque_iterator<Ptr<T>>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move_3(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first.inc::<64>();
        rt::check!(!deque::eq(__first, end), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(*__first.deref(), pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if deque::eq(begin, __first.sub(1)) {
        while lt_strong_ordering_2(deque::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 })
            && !__comp(*(*__last.dec::<64>()).deref(), pivot)
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(!deque::eq(__last, begin), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<64>();
            if __comp(*__last.deref(), pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = ge(deque::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 });
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while lt_strong_ordering_2(deque::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }) {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first.inc::<64>();
            rt::check!(!deque::eq(__first, end), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp(*__first.deref(), pivot) {
                break;
            }
        }
        loop {
            rt::check!(!deque::eq(__last, begin), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<64>();
            if __comp(*__last.deref(), pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if !deque::eq(begin, pivot_pos) {
        *begin.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_3(pivot_pos);
    }
    *pivot_pos.deref().m() = pivot;
    make_pair::<Ptr<__deque_iterator<Ptr<T>>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<LessVoid>,
) -> pair<Ptr<T>, bool>
where
    LessVoid: CallWithLhs<T, T>,
    Ptr<T>: IterSwap,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !<LessVoid as CallWithLhs<T, T>>::call(&__comp, *__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let p = __last;
                <LessVoid as CallWithLhs<T, T>>::call(&__comp, *p, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *__last, pivot) {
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
            if !<LessVoid as CallWithLhs<T, T>>::call(&__comp, *__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *__last, pivot) {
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
    make_pair::<Ptr<Ptr<T>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_right_ref<T: Copy, U: Copy>(
    mut __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
) -> pair<AtomicSlot, bool>
where
    Dictionary<T, U>: DetailsAt,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_4(__first).to_u32();
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first.inc::<{ SLOT_DATA_SIZE_U32 }>();
        rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp.call::<U>(__first.deref().to_u32(), pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin.eq(__first.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1).base) {
        while __first.lt(__last.base)
            && !__comp.call::<U>((*__last.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32(), pivot)
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<{ SLOT_DATA_SIZE_U32 }>();
            if __comp.call::<U>(__last.deref().to_u32(), pivot) {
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
            if !__comp.call::<U>(__first.deref().to_u32(), pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<{ SLOT_DATA_SIZE_U32 }>();
            if __comp.call::<U>(__last.deref().to_u32(), pivot) {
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

pub unsafe fn __partition_with_equals_on_right_fn_ptr_ptr<T: Copy>(
    mut __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) -> pair<Ptr<Ptr<T>>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !rt::known(*__comp)((*__first).raw(), pivot.raw()) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !rt::known(*__comp)(
                (*{
                    __last = __last.sub(1);
                    __last
                })
                .raw(),
                pivot.raw(),
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)((*__last).raw(), pivot.raw()) {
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
            if !rt::known(*__comp)((*__first).raw(), pivot.raw()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if rt::known(*__comp)((*__last).raw(), pivot.raw()) {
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
    make_pair::<Ptr<Ptr<Ptr<T>>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_2<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> pair<Ptr<T>, bool>
where
    Ptr<T>: IterSwap,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(__first, pivot.p()) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !__comp(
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
            if __comp(__last, pivot.p()) {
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
            if !__comp(__first, pivot.p()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(__last, pivot.p()) {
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
    make_pair::<Ptr<Ptr<T>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_right_fn_unaligned_slot<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
) -> pair<UnalignedSlot<T>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_5(__first).to_value();
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first.inc::<N>();
        rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !rt::known(*__comp)(__first.deref().to_value(), pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin.eq(__first.sub_u32_mut::<N>(1).base) {
        while __first.lt(__last.base) && !rt::known(*__comp)((*__last.dec::<N>()).deref().to_value(), pivot) {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<N>();
            if rt::known(*__comp)(__last.deref().to_value(), pivot) {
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
            __first.inc::<N>();
            rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !rt::known(*__comp)(__first.deref().to_value(), pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<N>();
            if rt::known(*__comp)(__last.deref().to_value(), pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub_u32_mut::<N>(1);
    if begin.ne(pivot_pos.base) {
        Ptr::to(&mut begin.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(pivot_pos));
    }
    Ptr::to(&mut pivot_pos.deref()).assign_value(pivot);
    make_pair::<Ptr<UnalignedSlot<T>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_right_void<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: Ptr<LessVoid>,
) -> pair<UnalignedSlot<T>, bool>
where
    LessVoid: CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_5(__first).to_value();
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first.inc::<N>();
        rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !<LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
            &__comp,
            __first.deref(),
            pivot,
        ) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin.eq(__first.sub_u32_mut::<N>(1).base) {
        while __first.lt(__last.base)
            && !{
                let a = (*__last.dec::<N>()).deref();
                <LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(&__comp, a, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<N>();
            if <LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
                &__comp,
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
    let already_partitioned = __first.ge(__last.base);
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first.lt(__last.base) {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first.inc::<N>();
            rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !<LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
                &__comp,
                __first.deref(),
                pivot,
            ) {
                break;
            }
        }
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<N>();
            if <LessVoid as CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>>::call(
                &__comp,
                __last.deref(),
                pivot,
            ) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub_u32_mut::<N>(1);
    if begin.ne(pivot_pos.base) {
        Ptr::to(&mut begin.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(pivot_pos));
    }
    Ptr::to(&mut pivot_pos.deref()).assign_value(pivot);
    make_pair::<Ptr<UnalignedSlot<T>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<StateTransition> as PartitionWithEqualsOnRightObjectData: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy) -> pair<Ptr<StateTransition>, bool> = __partition_with_equals_on_right_state_transition);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IndexValue<i32>> as PartitionWithEqualsOnRightIndexValue<IndexValue<i32>>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>) -> pair<Ptr<IndexValue<i32>>, bool> = __partition_with_equals_on_right_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CoverageBlock> as PartitionWithEqualsOnRightIndexValue<CoverageBlock>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>) -> pair<Ptr<CoverageBlock>, bool> = __partition_with_equals_on_right_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NumberFormatSpan> as PartitionWithEqualsOnRightIndexValue<NumberFormatSpan>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>) -> pair<Ptr<NumberFormatSpan>, bool> = __partition_with_equals_on_right_fn_ptr::<NumberFormatSpan>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<string, Ptr<Regexp>>> as PartitionWithEqualsOnRightObjectData: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy) -> pair<Ptr<pair<string, Ptr<Regexp>>>, bool> = __partition_with_equals_on_right_string);
#[cfg(feature = "shell")]
rt::forward!(Ptr<pair<string, Ptr<Counter>>> as PartitionWithEqualsOnRightString: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> pair<Ptr<pair<string, Ptr<Counter>>>, bool> = crate::src::d8::copies::lib::algorithm::__partition_with_equals_on_right);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, usize>> as PartitionWithEqualsOnRight: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> pair<Ptr<pair<usize, usize>>, bool> = __partition_with_equals_on_right_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(Ptr<string> as PartitionWithEqualsOnRightString: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> pair<Ptr<string>, bool> = __partition_with_equals_on_right_string_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SharedFunctionInfoAndCount> as PartitionWithEqualsOnRightString: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> pair<Ptr<SharedFunctionInfoAndCount>, bool> = __partition_with_equals_on_right_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SnapshotScopeId> as PartitionWithEqualsOnRight: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> pair<Ptr<SnapshotScopeId>, bool> = __partition_with_equals_on_right::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TaggedObject> as PartitionWithEqualsOnRight: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> pair<Ptr<TaggedObject>, bool> = __partition_with_equals_on_right::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<ObjectData>> as PartitionWithEqualsOnRight: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> pair<Ptr<Ptr<ObjectData>>, bool> = __partition_with_equals_on_right::<Ptr<ObjectData>>);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ObjectSlotKind> as PartitionWithEqualsOnRight: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> pair<Ptr<ObjectSlotKind>, bool> = __partition_with_equals_on_right::<ObjectSlotKind>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BreakLocation> as PartitionWithEqualsOnRightIndexValue<BreakLocation>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>) -> pair<Ptr<BreakLocation>, bool> = __partition_with_equals_on_right_break_location);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ObjectStatsObjectData> as PartitionWithEqualsOnRightObjectData: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: impl Fn(Ptr<ObjectStatsObjectData>, Ptr<ObjectStatsObjectData>) -> bool + Copy) -> pair<Ptr<ObjectStatsObjectData>, bool> = __partition_with_equals_on_right_2::<ObjectStatsObjectData>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LiftoffStackSlotsSlot> as PartitionWithEqualsOnRightObjectData: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: impl Fn(Ptr<LiftoffStackSlotsSlot>, Ptr<LiftoffStackSlotsSlot>) -> bool + Copy) -> pair<Ptr<LiftoffStackSlotsSlot>, bool> = __partition_with_equals_on_right_2::<LiftoffStackSlotsSlot>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LoopInfo> as PartitionWithEqualsOnRightLoopInfo<RangesLess, rt::MemberFn>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>) -> pair<Ptr<LoopInfo>, bool> = __partition_with_equals_on_right_loop_info);
#[cfg(feature = "v8")]
rt::forward!(Ptr<UsedNode> as PartitionWithEqualsOnRightLoopInfo<less<Ptr<ValueNode>>, isize>: __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>) -> pair<Ptr<UsedNode>, bool> = __partition_with_equals_on_right_used_node);

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left_ptr<T: Copy>(
    mut __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> Ptr<Ptr<T>> {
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

pub unsafe fn __partition_with_equals_on_left_fn_ptr_2<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
) -> Ptr<T>
where
    Ptr<T>: IterSwap,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if rt::known(*__comp)(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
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
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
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
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot, *__last) {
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

pub unsafe fn __partition_with_equals_on_left_fn_ptr<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) -> Ptr<T>
where
    Ptr<T>: IterSwap,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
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
        *begin.m() = *IterOpsClassicAlgPolicy::__iter_move(pivot_pos);
    }
    *pivot_pos.m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> __deque_iterator<Ptr<T>> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move_3(__first);
    if __comp(pivot, *__last.sub(1).deref()) {
        // Guarded.
        loop {
            __first.inc::<64>();
            rt::check!(!deque::eq(__first, end), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first.deref()) {
                break;
            }
        }
    } else {
        while lt_strong_ordering_2(deque::cmp(*__first.inc::<64>(), __last), CmpUnspecifiedParam { _empty: 0 })
            && !__comp(pivot, *__first.deref())
        {}
    }
    if lt_strong_ordering_2(deque::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }) {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(!deque::eq(__last, begin), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<64>();
            if !__comp(pivot, *__last.deref()) {
                break;
            }
        }
    }
    while lt_strong_ordering_2(deque::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }) {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first.inc::<64>();
            rt::check!(!deque::eq(__first, end), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot, *__first.deref()) {
                break;
            }
        }
        loop {
            rt::check!(!deque::eq(__last, begin), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<64>();
            if !__comp(pivot, *__last.deref()) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if !deque::eq(begin, pivot_pos) {
        *begin.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_3(pivot_pos);
    }
    *pivot_pos.deref().m() = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<LessVoid>,
) -> Ptr<T>
where
    LessVoid: CallWithLhs<T, T>,
    Ptr<T>: IterSwap,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if <LessVoid as CallWithLhs<T, T>>::call(&__comp, pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if <LessVoid as CallWithLhs<T, T>>::call(&__comp, pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !<LessVoid as CallWithLhs<T, T>>::call(&__comp, pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !<LessVoid as CallWithLhs<T, T>>::call(&__comp, pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if <LessVoid as CallWithLhs<T, T>>::call(&__comp, pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !<LessVoid as CallWithLhs<T, T>>::call(&__comp, pivot, *__last) {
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

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_left_ref<T: Copy, U: Copy>(
    mut __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
) -> AtomicSlot
where
    Dictionary<T, U>: DetailsAt,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_4(__first).to_u32();
    if __comp.call::<U>(pivot, __last.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1).deref().to_u32()) {
        // Guarded.
        loop {
            __first.inc::<{ SLOT_DATA_SIZE_U32 }>();
            rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call::<U>(pivot, __first.deref().to_u32()) {
                break;
            }
        }
    } else {
        while (*__first.inc::<{ SLOT_DATA_SIZE_U32 }>()).lt(__last.base)
            && !__comp.call::<U>(pivot, __first.deref().to_u32())
        {}
    }
    if __first.lt(__last.base) {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<{ SLOT_DATA_SIZE_U32 }>();
            if !__comp.call::<U>(pivot, __last.deref().to_u32()) {
                break;
            }
        }
    }
    while __first.lt(__last.base) {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first.inc::<{ SLOT_DATA_SIZE_U32 }>();
            rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call::<U>(pivot, __first.deref().to_u32()) {
                break;
            }
        }
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<{ SLOT_DATA_SIZE_U32 }>();
            if !__comp.call::<U>(pivot, __last.deref().to_u32()) {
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

pub unsafe fn __partition_with_equals_on_left_fn_ptr_ptr<T: Copy>(
    mut __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
) -> Ptr<Ptr<T>> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if rt::known(*__comp)(pivot.raw(), (*__last.sub(1)).raw()) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot.raw(), (*__first).raw()) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !rt::known(*__comp)(pivot.raw(), (*__first).raw())
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot.raw(), (*__last).raw()) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot.raw(), (*__first).raw()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !rt::known(*__comp)(pivot.raw(), (*__last).raw()) {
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

pub unsafe fn __partition_with_equals_on_left_2<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) -> Ptr<T>
where
    Ptr<T>: IterSwap,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move(__first);
    if __comp(pivot.p(), __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot.p(), __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pivot.p(), __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot.p(), __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot.p(), __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot.p(), __last) {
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

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_left_fn_unaligned_slot<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
) -> UnalignedSlot<T> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_5(__first).to_value();
    if rt::known(*__comp)(pivot, __last.sub_u32_mut::<N>(1).deref().to_value()) {
        // Guarded.
        loop {
            __first.inc::<N>();
            rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot, __first.deref().to_value()) {
                break;
            }
        }
    } else {
        while (*__first.inc::<N>()).lt(__last.base) && !rt::known(*__comp)(pivot, __first.deref().to_value()) {}
    }
    if __first.lt(__last.base) {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<N>();
            if !rt::known(*__comp)(pivot, __last.deref().to_value()) {
                break;
            }
        }
    }
    while __first.lt(__last.base) {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first.inc::<N>();
            rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if rt::known(*__comp)(pivot, __first.deref().to_value()) {
                break;
            }
        }
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<N>();
            if !rt::known(*__comp)(pivot, __last.deref().to_value()) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub_u32_mut::<N>(1);
    if begin.ne(pivot_pos.base) {
        Ptr::to(&mut begin.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(pivot_pos));
    }
    Ptr::to(&mut pivot_pos.deref()).assign_value(pivot);
    __first
}

#[cfg(feature = "v8")]
pub unsafe fn __partition_with_equals_on_left_void<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: Ptr<LessVoid>,
) -> UnalignedSlot<T>
where
    LessVoid: CallWithLhsF64<T, UnalignedSlotReference<T>>,
{
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = IterOpsClassicAlgPolicy::__iter_move_5(__first).to_value();
    if <LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(
        &__comp,
        pivot,
        __last.sub_u32_mut::<N>(1).deref(),
    ) {
        // Guarded.
        loop {
            __first.inc::<N>();
            rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if <LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(&__comp, pivot, __first.deref()) {
                break;
            }
        }
    } else {
        while (*__first.inc::<N>()).lt(__last.base)
            && !<LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(&__comp, pivot, __first.deref())
        {
        }
    }
    if __first.lt(__last.base) {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<N>();
            if !<LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(&__comp, pivot, __last.deref()) {
                break;
            }
        }
    }
    while __first.lt(__last.base) {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first.inc::<N>();
            rt::check!(__first.ne(end.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if <LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(&__comp, pivot, __first.deref()) {
                break;
            }
        }
        loop {
            rt::check!(__last.ne(begin.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last.dec::<N>();
            if !<LessVoid as CallWithLhsF64<T, UnalignedSlotReference<T>>>::call(&__comp, pivot, __last.deref()) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub_u32_mut::<N>(1);
    if begin.ne(pivot_pos.base) {
        Ptr::to(&mut begin.deref()).assign(IterOpsClassicAlgPolicy::__iter_move_5(pivot_pos));
    }
    Ptr::to(&mut pivot_pos.deref()).assign_value(pivot);
    __first
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<StateTransition> as PartitionWithEqualsOnLeftObjectData: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy) -> Self = __partition_with_equals_on_left_state_transition);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IndexValue<i32>> as PartitionWithEqualsOnLeftIndexValue<IndexValue<i32>>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>) -> Self = __partition_with_equals_on_left_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CoverageBlock> as PartitionWithEqualsOnLeftIndexValue<CoverageBlock>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>) -> Self = __partition_with_equals_on_left_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NumberFormatSpan> as PartitionWithEqualsOnLeftIndexValue<NumberFormatSpan>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>) -> Self = __partition_with_equals_on_left_fn_ptr::<NumberFormatSpan>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<string, Ptr<Regexp>>> as PartitionWithEqualsOnLeftObjectData: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy) -> Self = __partition_with_equals_on_left_string);
#[cfg(feature = "shell")]
rt::forward!(Ptr<pair<string, Ptr<Counter>>> as PartitionWithEqualsOnLeftString: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = crate::src::d8::copies::lib::algorithm::__partition_with_equals_on_left);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, usize>> as PartitionWithEqualsOnLeft: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partition_with_equals_on_left_usize_pair_void);
#[cfg(feature = "v8")]
rt::forward!(Ptr<string> as PartitionWithEqualsOnLeftString: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partition_with_equals_on_left_string_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SharedFunctionInfoAndCount> as PartitionWithEqualsOnLeftString: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partition_with_equals_on_left_shared_function_info_and_count);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SnapshotScopeId> as PartitionWithEqualsOnLeft: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partition_with_equals_on_left::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TaggedObject> as PartitionWithEqualsOnLeft: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partition_with_equals_on_left::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<ObjectData>> as PartitionWithEqualsOnLeft: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partition_with_equals_on_left::<Ptr<ObjectData>>);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ObjectSlotKind> as PartitionWithEqualsOnLeft: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self = __partition_with_equals_on_left::<ObjectSlotKind>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BreakLocation> as PartitionWithEqualsOnLeftIndexValue<BreakLocation>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>) -> Self = __partition_with_equals_on_left_break_location);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ObjectStatsObjectData> as PartitionWithEqualsOnLeftObjectData: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: impl Fn(Ptr<ObjectStatsObjectData>, Ptr<ObjectStatsObjectData>) -> bool + Copy) -> Self = __partition_with_equals_on_left_2::<ObjectStatsObjectData>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LiftoffStackSlotsSlot> as PartitionWithEqualsOnLeftObjectData: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: impl Fn(Ptr<LiftoffStackSlotsSlot>, Ptr<LiftoffStackSlotsSlot>) -> bool + Copy) -> Self = __partition_with_equals_on_left_2::<LiftoffStackSlotsSlot>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LoopInfo> as PartitionWithEqualsOnLeftLoopInfo<RangesLess, rt::MemberFn>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<RangesLess, rt::MemberFn>>) -> Self = __partition_with_equals_on_left_loop_info);
#[cfg(feature = "v8")]
rt::forward!(Ptr<UsedNode> as PartitionWithEqualsOnLeftLoopInfo<less<Ptr<ValueNode>>, isize>: __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<less<Ptr<ValueNode>>, isize>>) -> Self = __partition_with_equals_on_left_used_node);

pub trait PartialSort<T>: Sized {
    unsafe fn __partial_sort(__first: Self, __middle: Self, __last: Self, __comp: Ptr<T>) -> Self;
}

pub trait InsertionSortObjectData: Sized {
    unsafe fn __insertion_sort(__first: Self, __last: Self, __comp: impl Fn(Self, Self) -> bool + Copy);
}

pub trait InsertionSortIndexValue<T>: Sized {
    unsafe fn __insertion_sort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>);
}

pub trait InsertionSortString: Sized {
    unsafe fn __insertion_sort(__first: Self, __last: Self, __comp: Ptr<LessVoid>);
}

pub trait InsertionSort: Sized {
    unsafe fn __insertion_sort(__first: Self, __last: Self, __comp: Ptr<LessVoid>);
}

pub trait InsertionSortUsedNode<T, U>: Sized {
    unsafe fn __insertion_sort(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<T, U>>);
}

pub trait InsertionSortUnguardedObjectData: Sized {
    unsafe fn __insertion_sort_unguarded(__first: Self, __last: Self, __comp: impl Fn(Self, Self) -> bool + Copy);
}

pub trait InsertionSortUnguardedIndexValue<T>: Sized {
    unsafe fn __insertion_sort_unguarded(
        __first: Self,
        __last: Self,
        __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
    );
}

pub trait InsertionSortUnguardedString: Sized {
    unsafe fn __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<LessVoid>);
}

pub trait InsertionSortUnguarded: Sized {
    unsafe fn __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<LessVoid>);
}

pub trait InsertionSortUnguardedUsedNode<T, U>: Sized {
    unsafe fn __insertion_sort_unguarded(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<T, U>>);
}

pub trait InsertionSortIncompleteObjectData: Sized {
    unsafe fn __insertion_sort_incomplete(
        __first: Self,
        __last: Self,
        __comp: impl Fn(Self, Self) -> bool + Copy,
    ) -> bool;
}

pub trait InsertionSortIncompleteIndexValue<T>: Sized {
    unsafe fn __insertion_sort_incomplete(
        __first: Self,
        __last: Self,
        __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
    ) -> bool;
}

pub trait InsertionSortIncompleteString: Sized {
    unsafe fn __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> bool;
}

pub trait InsertionSortIncomplete: Sized {
    unsafe fn __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> bool;
}

pub trait InsertionSortIncompleteUsedNode<T, U>: Sized {
    unsafe fn __insertion_sort_incomplete(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<T, U>>) -> bool;
}

pub trait PartitionWithEqualsOnRightObjectData: Sized {
    unsafe fn __partition_with_equals_on_right(
        __first: Self,
        __last: Self,
        __comp: impl Fn(Self, Self) -> bool + Copy,
    ) -> pair<Self, bool>;
}

pub trait PartitionWithEqualsOnRightIndexValue<T>: Sized {
    unsafe fn __partition_with_equals_on_right(
        __first: Self,
        __last: Self,
        __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
    ) -> pair<Self, bool>;
}

pub trait PartitionWithEqualsOnRightString: Sized {
    unsafe fn __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> pair<Self, bool>;
}

pub trait PartitionWithEqualsOnRight: Sized {
    unsafe fn __partition_with_equals_on_right(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> pair<Self, bool>;
}

pub trait PartitionWithEqualsOnRightLoopInfo<T, U>: Sized {
    unsafe fn __partition_with_equals_on_right(
        __first: Self,
        __last: Self,
        __comp: Ptr<ProjectedPred<T, U>>,
    ) -> pair<Self, bool>;
}

pub trait PartitionWithEqualsOnLeftObjectData: Sized {
    unsafe fn __partition_with_equals_on_left(
        __first: Self,
        __last: Self,
        __comp: impl Fn(Self, Self) -> bool + Copy,
    ) -> Self;
}

pub trait PartitionWithEqualsOnLeftIndexValue<T>: Sized {
    unsafe fn __partition_with_equals_on_left(
        __first: Self,
        __last: Self,
        __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
    ) -> Self;
}

pub trait PartitionWithEqualsOnLeftString: Sized {
    unsafe fn __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self;
}

pub trait PartitionWithEqualsOnLeft: Sized {
    unsafe fn __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<LessVoid>) -> Self;
}

pub trait PartitionWithEqualsOnLeftLoopInfo<T, U>: Sized {
    unsafe fn __partition_with_equals_on_left(__first: Self, __last: Self, __comp: Ptr<ProjectedPred<T, U>>) -> Self;
}

/// The main sorting function.  Implements introsort combined with other ideas:
///  - option of using block quick sort for partitioning,
///  - guarded and unguarded insertion sort for small lengths,
///  - Tuckey's ninther technique for computing the pivot,
///  - check on whether partition was not required.
/// The implementation is partly based on Orson Peters' pattern-defeating
/// quicksort, published at: <https://github.com/orlp/pdqsort>.
pub unsafe fn __introsort_ptr<T: Copy>(
    mut __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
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
                __sort3_ptr(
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
                __sort4_ptr(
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
                __sort5_ptr(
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
                __insertion_sort_ptr(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_ptr(__first, __last, __comp);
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
            __sort3_ptr(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_ptr(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_ptr(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_ptr(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_ptr(__first.offset(half_len), __first, __last.sub(1), __comp);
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
            __first = __partition_with_equals_on_left_ptr(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_ptr(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_ptr(__first, i, __comp);
            if __insertion_sort_incomplete_ptr(i.add(1), __last, __comp) {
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
        __introsort_ptr(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_deque_iterator<T: Copy>(
    mut __first: __deque_iterator<Ptr<T>>,
    mut __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len = deque::sub::<_, 64>(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                if __comp(*(*__last.dec::<64>()).deref(), *__first.deref()) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_deque_iterator(__first, __first.add::<64>(1), *__last.dec::<64>(), __comp);
                return;
            }
            4 => {
                __sort4_deque_iterator(
                    __first,
                    __first.add::<64>(1),
                    __first.add::<64>(2),
                    *__last.dec::<64>(),
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_deque_iterator(
                    __first,
                    __first.add::<64>(1),
                    __first.add::<64>(2),
                    __first.add::<64>(3),
                    *__last.dec::<64>(),
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_deque_iterator(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_deque_iterator(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ptr_deque_iterator(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_deque_iterator(__first, __first.add::<64>(half_len), __last.sub(1), __comp);
            __sort3_deque_iterator(__first.add::<64>(1), __first.add::<64>(half_len - 1), __last.sub(2), __comp);
            __sort3_deque_iterator(__first.add::<64>(2), __first.add::<64>(half_len + 1), __last.sub(3), __comp);
            __sort3_deque_iterator(
                __first.add::<64>(half_len - 1),
                __first.add::<64>(half_len),
                __first.add::<64>(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.add::<64>(half_len));
        } else {
            __sort3_deque_iterator(__first.add::<64>(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(*__first.sub(1).deref(), *__first.deref()) {
            __first = __partition_with_equals_on_left_deque_iterator(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_deque_iterator(__first, __last, __comp);
        let i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_deque_iterator(__first, i, __comp);
            if __insertion_sort_incomplete_deque_iterator(i.add::<64>(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                __first = *i.inc::<64>();
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_deque_iterator(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        __first = *i.inc::<64>();
    }
}

pub unsafe fn __introsort_2<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
    mut __depth: isize,
    mut __leftmost: bool,
) where
    Ptr<T>: IterSwap
        + InsertionSortObjectData
        + InsertionSortUnguardedObjectData
        + SiftDownTunable<Ptr<T>>
        + PopHeapTunable<Ptr<T>>
        + PartitionWithEqualsOnLeftObjectData
        + PartitionWithEqualsOnRightObjectData
        + InsertionSortIncompleteObjectData,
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
                if __comp(__last, __first) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_3(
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
                __sort4_2(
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
                __sort5_2(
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
                <Ptr<T> as InsertionSortObjectData>::__insertion_sort(__first, __last, __comp);
            } else {
                <Ptr<T> as InsertionSortUnguardedObjectData>::__insertion_sort_unguarded(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ptr_2(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_3(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_3(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_3(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_3(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_3(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(__first.sub(1), __first) {
            __first = <Ptr<T> as PartitionWithEqualsOnLeftObjectData>::__partition_with_equals_on_left(
                __first, __last, __comp,
            );
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ =
            <Ptr<T> as PartitionWithEqualsOnRightObjectData>::__partition_with_equals_on_right(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = <Ptr<T> as InsertionSortIncompleteObjectData>::__insertion_sort_incomplete(__first, i, __comp);
            if <Ptr<T> as InsertionSortIncompleteObjectData>::__insertion_sort_incomplete(i.add(1), __last, __comp) {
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
        __introsort_2(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_fn_ptr<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
    mut __depth: isize,
    mut __leftmost: bool,
) where
    Ptr<T>: IterSwap
        + InsertionSortIndexValue<T>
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
                    ({
                        __last = __last.sub(1);
                        __last
                    })
                    .raw(),
                    __first.raw(),
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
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
                <Ptr<T> as InsertionSortIndexValue<T>>::__insertion_sort(__first, __last, __comp);
            } else {
                <Ptr<T> as InsertionSortUnguardedIndexValue<T>>::__insertion_sort_unguarded(__first, __last, __comp);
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
            __sort3_fn_ptr(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_fn_ptr(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_fn_ptr(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_fn_ptr(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_fn_ptr(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)(__first.sub(1).raw(), __first.raw()) {
            __first = <Ptr<T> as PartitionWithEqualsOnLeftIndexValue<T>>::__partition_with_equals_on_left(
                __first, __last, __comp,
            );
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = <Ptr<T> as PartitionWithEqualsOnRightIndexValue<T>>::__partition_with_equals_on_right(
            __first, __last, __comp,
        );
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = <Ptr<T> as InsertionSortIncompleteIndexValue<T>>::__insertion_sort_incomplete(__first, i, __comp);
            if <Ptr<T> as InsertionSortIncompleteIndexValue<T>>::__insertion_sort_incomplete(i.add(1), __last, __comp) {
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
    mut __first: Ptr<Ptr<T>>,
    mut __last: Ptr<Ptr<T>>,
    __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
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
                    (*{
                        __last = __last.sub(1);
                        __last
                    })
                    .raw(),
                    (*__first).raw(),
                ) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_fn_ptr_ptr(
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
                __insertion_sort_fn_ptr_ptr(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_fn_ptr_ptr(__first, __last, __comp);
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
            __sort3_fn_ptr_ptr(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_fn_ptr_ptr(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_fn_ptr_ptr(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_fn_ptr_ptr(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_fn_ptr_ptr(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !rt::known(*__comp)((*__first.sub(1)).raw(), (*__first).raw()) {
            __first = __partition_with_equals_on_left_fn_ptr_ptr(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_fn_ptr_ptr(__first, __last, __comp);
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
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
    mut __depth: isize,
    mut __leftmost: bool,
) where
    Ptr<T>: IterSwap + PartialSortImpl<Option<unsafe fn(T, T) -> bool>>,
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
                __sort3_fn_ptr_2(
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
                __insertion_sort_fn_ptr_2(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_fn_ptr_2(__first, __last, __comp);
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
            __sort3_fn_ptr_2(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_fn_ptr_2(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_fn_ptr_2(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_fn_ptr_2(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_fn_ptr_2(__first.offset(half_len), __first, __last.sub(1), __comp);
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
            __first = __partition_with_equals_on_left_fn_ptr_2(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_fn_ptr_2(__first, __last, __comp);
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
    __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
    mut __depth: i32,
    mut __leftmost: bool,
) where
    UnalignedSlot<T>: Sub,
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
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
                if rt::known(*__comp)((*__last.dec::<N>()).deref().to_value(), __first.deref().to_value()) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_fn_unaligned_slot(
                    __first,
                    <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                    *__last.dec::<N>(),
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_fn_unaligned_slot(
                    __first,
                    <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                    <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 2),
                    *__last.dec::<N>(),
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_fn_unaligned_slot(
                    __first,
                    <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                    <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 2),
                    <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 3),
                    *__last.dec::<N>(),
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_fn_unaligned_slot::<_, N>(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_fn_unaligned_slot::<_, N>(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ref_classic_alg_policy::<_, _, N>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_fn_unaligned_slot(
                __first,
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, half_len as u32),
                __last.sub_u32_mut::<N>(1),
                __comp,
            );
            __sort3_fn_unaligned_slot(
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, (half_len - 1) as u32),
                __last.sub_u32_mut::<N>(2),
                __comp,
            );
            __sort3_fn_unaligned_slot(
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 2),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, (half_len + 1) as u32),
                __last.sub_u32_mut::<N>(3),
                __comp,
            );
            __sort3_fn_unaligned_slot(
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, (half_len - 1) as u32),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, half_len as u32),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, (half_len + 1) as u32),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(
                __first,
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, half_len as u32),
            );
        } else {
            __sort3_fn_unaligned_slot(
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, half_len as u32),
                __first,
                __last.sub_u32_mut::<N>(1),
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
            && !rt::known(*__comp)(__first.sub_u32_mut::<N>(1).deref().to_value(), __first.deref().to_value())
        {
            __first = __partition_with_equals_on_left_fn_unaligned_slot::<_, N>(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_fn_unaligned_slot::<_, N>(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_fn_unaligned_slot::<_, N>(__first, i, __comp);
            if __insertion_sort_incomplete_fn_unaligned_slot::<_, N>(
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&i, 1),
                __last,
                __comp,
            ) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                __first = *i.inc::<N>();
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_fn_unaligned_slot::<_, N>(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        __first = *i.inc::<N>();
    }
}

pub unsafe fn __introsort_void_ptr_2<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<LessVoid>,
    mut __depth: isize,
    mut __leftmost: bool,
) where
    LessVoid: CallWithLhs<Ptr<T>, T>,
    Ptr<T>: IterSwap
        + InsertionSortString
        + InsertionSortUnguardedString
        + PartialSort<LessVoid>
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
                let a = __last;
                if <LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__comp, a, __first) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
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
                <Ptr<T> as InsertionSortString>::__insertion_sort(__first, __last, __comp);
            } else {
                <Ptr<T> as InsertionSortUnguardedString>::__insertion_sort_unguarded(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            <Ptr<T> as PartialSort<LessVoid>>::__partial_sort(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_void_ptr(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_void_ptr(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_void_ptr(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_void_ptr(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_void_ptr(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !<LessVoid as CallWithLhs<Ptr<T>, T>>::call(&__comp, __first.sub(1), __first) {
            __first =
                <Ptr<T> as PartitionWithEqualsOnLeftString>::__partition_with_equals_on_left(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ =
            <Ptr<T> as PartitionWithEqualsOnRightString>::__partition_with_equals_on_right(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = <Ptr<T> as InsertionSortIncompleteString>::__insertion_sort_incomplete(__first, i, __comp);
            if <Ptr<T> as InsertionSortIncompleteString>::__insertion_sort_incomplete(i.add(1), __last, __comp) {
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

pub unsafe fn __introsort_void_ptr<T: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<LessVoid>,
    mut __depth: isize,
    mut __leftmost: bool,
) where
    LessVoid: CallWithLhs<T, T>,
    Ptr<T>: IterSwap
        + InsertionSort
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
                let p = __last;
                let p_2 = __first;
                if <LessVoid as CallWithLhs<T, T>>::call(&__comp, *p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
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
                <Ptr<T> as InsertionSort>::__insertion_sort(__first, __last, __comp);
            } else {
                <Ptr<T> as InsertionSortUnguarded>::__insertion_sort_unguarded(__first, __last, __comp);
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
            __sort3_2(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_2(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_2(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_2(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_2(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !<LessVoid as CallWithLhs<T, T>>::call(&__comp, *__first.sub(1), *__first) {
            __first = <Ptr<T> as PartitionWithEqualsOnLeft>::__partition_with_equals_on_left(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = <Ptr<T> as PartitionWithEqualsOnRight>::__partition_with_equals_on_right(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = <Ptr<T> as InsertionSortIncomplete>::__insertion_sort_incomplete(__first, i, __comp);
            if <Ptr<T> as InsertionSortIncomplete>::__insertion_sort_incomplete(i.add(1), __last, __comp) {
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

#[cfg(feature = "v8")]
pub unsafe fn __introsort_void_unaligned_slot<T: Copy, const N: usize>(
    mut __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: Ptr<LessVoid>,
    mut __depth: i32,
    mut __leftmost: bool,
) where
    UnalignedSlot<T>: Sub,
    UnalignedSlotReference<T>: Lt,
    SlotBase<UnalignedSlot<T>, T, 1>: Add<UnalignedSlot<T>>,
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
                let a = (*__last.dec::<N>()).deref();
                if __comp.call_unaligned_slot_reference_unaligned_slot_reference(a, __first.deref()) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_void_unaligned_slot(
                    __first,
                    <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                    *__last.dec::<N>(),
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_void_unaligned_slot(
                    __first,
                    <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                    <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 2),
                    *__last.dec::<N>(),
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_void_unaligned_slot(
                    __first,
                    <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                    <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 2),
                    <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 3),
                    *__last.dec::<N>(),
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_void::<_, N>(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_void::<_, N>(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_ref_classic_alg_policy::<_, _, N>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_void_unaligned_slot(
                __first,
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, half_len as u32),
                __last.sub_u32_mut::<N>(1),
                __comp,
            );
            __sort3_void_unaligned_slot(
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 1),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, (half_len - 1) as u32),
                __last.sub_u32_mut::<N>(2),
                __comp,
            );
            __sort3_void_unaligned_slot(
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, 2),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, (half_len + 1) as u32),
                __last.sub_u32_mut::<N>(3),
                __comp,
            );
            __sort3_void_unaligned_slot(
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, (half_len - 1) as u32),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, half_len as u32),
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, (half_len + 1) as u32),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(
                __first,
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, half_len as u32),
            );
        } else {
            __sort3_void_unaligned_slot(
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&__first, half_len as u32),
                __first,
                __last.sub_u32_mut::<N>(1),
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
            && !__comp.call_unaligned_slot_reference_unaligned_slot_reference(
                __first.sub_u32_mut::<N>(1).deref(),
                __first.deref(),
            )
        {
            __first = __partition_with_equals_on_left_void::<_, N>(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_void::<_, N>(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_void::<_, N>(__first, i, __comp);
            if __insertion_sort_incomplete_void::<_, N>(
                <SlotBase<UnalignedSlot<T>, T, 1> as Add<UnalignedSlot<T>>>::add(&i, 1),
                __last,
                __comp,
            ) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                __first = *i.inc::<N>();
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_void_unaligned_slot::<_, N>(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        __first = *i.inc::<N>();
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __introsort_ref<T: Copy, U: Copy>(
    mut __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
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
                if __comp
                    .call::<U>((*__last.dec::<{ SLOT_DATA_SIZE_U32 }>()).deref().to_u32(), __first.deref().to_u32())
                {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_ref::<_, U>(__first, __first.add(1), *__last.dec::<{ SLOT_DATA_SIZE_U32 }>(), __comp);
                return;
            }
            4 => {
                __sort4_ref::<_, U>(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    *__last.dec::<{ SLOT_DATA_SIZE_U32 }>(),
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_ref::<_, U>(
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
                __insertion_sort_ref::<_, U>(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_ref::<_, U>(__first, __last, __comp);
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
            __sort3_ref::<_, U>(
                __first,
                __first.add(half_len as u32),
                __last.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1),
                __comp,
            );
            __sort3_ref::<_, U>(
                __first.add(1),
                __first.add((half_len - 1) as u32),
                __last.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(2),
                __comp,
            );
            __sort3_ref::<_, U>(
                __first.add(2),
                __first.add((half_len + 1) as u32),
                __last.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(3),
                __comp,
            );
            __sort3_ref::<_, U>(
                __first.add((half_len - 1) as u32),
                __first.add(half_len as u32),
                __first.add((half_len + 1) as u32),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.add(half_len as u32));
        } else {
            __sort3_ref::<_, U>(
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
            && !__comp
                .call::<U>(__first.sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1).deref().to_u32(), __first.deref().to_u32())
        {
            __first = __partition_with_equals_on_left_ref::<_, U>(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_ref::<_, U>(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_ref::<_, U>(__first, i, __comp);
            if __insertion_sort_incomplete_ref::<_, U>(i.add(1), __last, __comp) {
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
        __introsort_ref::<_, U>(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        __first = *i.inc::<{ SLOT_DATA_SIZE_U32 }>();
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __introsort_projected_pred<T: Copy, U: Copy, V: Copy>(
    mut __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: Ptr<ProjectedPred<U, V>>,
    mut __depth: isize,
    mut __leftmost: bool,
) where
    ProjectedPred<U, V>: CallWithLhsUsedNode<T, Ptr<T>>,
    concepts::__fn: iterator::CallWithValue<T>,
    Ptr<T>: InsertionSortUsedNode<U, V>
        + InsertionSortUnguardedUsedNode<U, V>
        + SiftDown<ProjectedPred<U, V>>
        + PopHeap<ProjectedPred<U, V>>
        + PartitionWithEqualsOnLeftLoopInfo<U, V>
        + PartitionWithEqualsOnRightLoopInfo<U, V>
        + InsertionSortIncompleteUsedNode<U, V>,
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
                if <ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(
                    &__comp,
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __first,
                ) {
                    IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __last);
                }
                return;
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
                return;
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
                return;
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
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                <Ptr<T> as InsertionSortUsedNode<U, V>>::__insertion_sort(__first, __last, __comp);
            } else {
                <Ptr<T> as InsertionSortUnguardedUsedNode<U, V>>::__insertion_sort_unguarded(__first, __last, __comp);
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
            __sort3_projected_pred(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_projected_pred(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_projected_pred(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_projected_pred(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsRangeAlgPolicy::ITER_SWAP.call(__first, __first.offset(half_len));
        } else {
            __sort3_projected_pred(__first.offset(half_len), __first, __last.sub(1), __comp);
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
            && !<ProjectedPred<U, V> as CallWithLhsUsedNode<T, Ptr<T>>>::call(&__comp, __first.sub(1), __first)
        {
            __first = <Ptr<T> as PartitionWithEqualsOnLeftLoopInfo<U, V>>::__partition_with_equals_on_left(
                __first, __last, __comp,
            );
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = <Ptr<T> as PartitionWithEqualsOnRightLoopInfo<U, V>>::__partition_with_equals_on_right(
            __first, __last, __comp,
        );
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = <Ptr<T> as InsertionSortIncompleteUsedNode<U, V>>::__insertion_sort_incomplete(__first, i, __comp);
            if <Ptr<T> as InsertionSortIncompleteUsedNode<U, V>>::__insertion_sort_incomplete(i.add(1), __last, __comp)
            {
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
        __introsort_projected_pred(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

impl<T: Copy> IntrosortTunable<Ptr<T>> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __introsort(
        __first: Self,
        __last: Self,
        __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
        __depth: isize,
        __leftmost: bool,
    ) {
        __introsort_ptr::<T>(__first, __last, __comp, __depth, __leftmost)
    }
}

#[cfg(feature = "redline")]
rt::forward!(Ptr<vector<usize, allocator<usize>>> as Introsort<DataflowReducerReduceClosure>: __introsort(__first: Self, __last: Self, __comp: Ptr<DataflowReducerReduceClosure>, __depth: isize, __leftmost: bool) = algorithm::__introsort);
#[cfg(feature = "v8")]
rt::forward!(Ptr<FastIterateArrayEntry> as IntrosortTunable<FastIterateArrayEntry>: __introsort(__first: Self, __last: Self, __comp: impl Fn(FastIterateArrayEntry, FastIterateArrayEntry) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_fast_iterate_array_entry);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as IntrosortTunable<usize>: __introsort(__first: Self, __last: Self, __comp: impl Fn(usize, usize) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_i32_i32_ptr);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, u32>> as IntrosortTunable<pair<usize, u32>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(pair<usize, u32>, pair<usize, u32>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_usize_pair);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>> as Introsort<GetNodeBoundsClosure>: __introsort(__first: Self, __last: Self, __comp: Ptr<GetNodeBoundsClosure>, __depth: isize, __leftmost: bool) = __introsort_void);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, Ptr<NormalPage>>> as IntrosortTunable<pair<usize, Ptr<NormalPage>>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(pair<usize, Ptr<NormalPage>>, pair<usize, Ptr<NormalPage>>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_usize_pair_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ObjectStatsObjectData> as IntrosortTunable<Ptr<ObjectStatsObjectData>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(Ptr<ObjectStatsObjectData>, Ptr<ObjectStatsObjectData>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_2::<ObjectStatsObjectData>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LiftoffStackSlotsSlot> as IntrosortTunable<Ptr<LiftoffStackSlotsSlot>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(Ptr<LiftoffStackSlotsSlot>, Ptr<LiftoffStackSlotsSlot>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_2::<LiftoffStackSlotsSlot>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<StateTransition> as IntrosortTunable<Ptr<StateTransition>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_2::<StateTransition>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<pair<string, Ptr<Regexp>>> as IntrosortTunable<Ptr<pair<string, Ptr<Regexp>>>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_2::<pair<string, Ptr<Regexp>>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Handle_2<String>> as IntrosortTunable<Handle_2<String>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(Handle_2<String>, Handle_2<String>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_string);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BuiltinDensitySlot> as IntrosortTunable<BuiltinDensitySlot>: __introsort(__first: Self, __last: Self, __comp: impl Fn(BuiltinDensitySlot, BuiltinDensitySlot) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_builtin_density_slot);
#[cfg(feature = "v8")]
rt::forward!(Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>> as IntrosortTunable<unique_ptr<WasmCode, default_delete<WasmCode>>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_wasm_code);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as IntrosortTunable<u32>: __introsort(__first: Self, __last: Self, __comp: impl Fn(u32, u32) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_u32_u32);
#[cfg(feature = "testing")]
rt::forward!(Ptr<InstructionStatisticsEntry> as IntrosortTunable<InstructionStatisticsEntry>: __introsort(__first: Self, __last: Self, __comp: impl Fn(InstructionStatisticsEntry, InstructionStatisticsEntry) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_instruction_statistics_entry);
#[cfg(feature = "testing")]
rt::forward!(Ptr<pair<i32, i32>> as IntrosortTunable<pair<i32, u32>>: __introsort(__first: Self, __last: Self, __comp: impl Fn(pair<i32, u32>, pair<i32, u32>) -> bool + Copy, __depth: isize, __leftmost: bool) = __introsort_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IndexValue<i32>> as Introsort<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const IndexValue<i32>, *const IndexValue<i32>) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_fn_ptr::<IndexValue<i32>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BreakLocation> as Introsort<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_fn_ptr::<BreakLocation>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CoverageBlock> as Introsort<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_fn_ptr::<CoverageBlock>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NumberFormatSpan> as Introsort<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_fn_ptr::<NumberFormatSpan>);

impl<T: Copy> Introsort<Option<unsafe fn(*const T, *const T) -> bool>> for Ptr<Ptr<T>> {
    #[inline(always)]
    unsafe fn __introsort(
        __first: Self,
        __last: Self,
        __comp: Ptr<Option<unsafe fn(*const T, *const T) -> bool>>,
        __depth: isize,
        __leftmost: bool,
    ) {
        __introsort_fn_ptr_ptr::<T>(__first, __last, __comp, __depth, __leftmost)
    }
}

rt::forward!(Ptr<f64> as Introsort<Option<unsafe fn(f64, f64) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(f64, f64) -> bool>>, __depth: isize, __leftmost: bool) = __introsort::<f64>);
rt::forward!(Ptr<f32> as Introsort<Option<unsafe fn(f32, f32) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(f32, f32) -> bool>>, __depth: isize, __leftmost: bool) = __introsort::<f32>);
rt::forward!(Ptr<i32> as Introsort<Option<unsafe fn(i32, i32) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(i32, i32) -> bool>>, __depth: isize, __leftmost: bool) = __introsort::<i32>);
rt::forward!(Ptr<isize> as Introsort<Option<unsafe fn(isize, isize) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(isize, isize) -> bool>>, __depth: isize, __leftmost: bool) = __introsort::<isize>);
rt::forward!(Ptr<i16> as Introsort<Option<unsafe fn(i16, i16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(i16, i16) -> bool>>, __depth: isize, __leftmost: bool) = __introsort::<i16>);
rt::forward!(Ptr<i8> as Introsort<Option<unsafe fn(i8, i8) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(i8, i8) -> bool>>, __depth: isize, __leftmost: bool) = __introsort::<i8>);
rt::forward!(Ptr<u8> as Introsort<Option<unsafe fn(u8, u8) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u8, u8) -> bool>>, __depth: isize, __leftmost: bool) = __introsort::<u8>);
rt::forward!(Ptr<u32> as Introsort<Option<unsafe fn(u32, u32) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u32, u32) -> bool>>, __depth: isize, __leftmost: bool) = __introsort::<u32>);
rt::forward!(Ptr<usize> as Introsort<Option<unsafe fn(usize, usize) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(usize, usize) -> bool>>, __depth: isize, __leftmost: bool) = __introsort::<usize>);
rt::forward!(Ptr<u16> as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __depth: isize, __leftmost: bool) = __introsort::<u16>);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> IntrosortUnalignedSlot<Option<unsafe fn(T, T) -> bool>, N> for UnalignedSlot<T>
where
    Self: Sub,
    SlotBase<Self, T, 1>: Add<Self>,
{
    #[inline(always)]
    unsafe fn __introsort(
        __first: Self,
        __last: Self,
        __comp: Ptr<Option<unsafe fn(T, T) -> bool>>,
        __depth: i32,
        __leftmost: bool,
    ) {
        __introsort_fn_unaligned_slot::<T, N>(__first, __last, __comp, __depth, __leftmost)
    }
}

#[cfg(feature = "testing")]
rt::forward!(Ptr<pair<u32, u32>> as Introsort<Option<unsafe fn(usize, usize) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(usize, usize) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<f64> as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_f64);
#[cfg(feature = "v8")]
rt::forward!(Ptr<f32> as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_f32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_i32_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<isize> as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_isize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i16> as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_i16);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i8> as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_i8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u8> as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_u8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_u32_fn);
#[cfg(feature = "v8")]
rt::forward!(Ptr<usize> as Introsort<Option<unsafe fn(u16, u16) -> bool>>: __introsort(__first: Self, __last: Self, __comp: Ptr<Option<unsafe fn(u16, u16) -> bool>>, __depth: isize, __leftmost: bool) = __introsort_usize_ptr);
#[cfg(feature = "shell")]
rt::forward!(Ptr<pair<string, Ptr<Counter>>> as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __depth: isize, __leftmost: bool) = __introsort_void_ptr_2::<pair<string, Ptr<Counter>>>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<string> as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __depth: isize, __leftmost: bool) = __introsort_void_ptr_2::<string>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SharedFunctionInfoAndCount> as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __depth: isize, __leftmost: bool) = __introsort_void_ptr_2::<SharedFunctionInfoAndCount>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<pair<usize, usize>> as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __depth: isize, __leftmost: bool) = __introsort_void_ptr::<pair<usize, usize>>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SnapshotScopeId> as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __depth: isize, __leftmost: bool) = __introsort_void_ptr::<SnapshotScopeId>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TaggedObject> as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __depth: isize, __leftmost: bool) = __introsort_void_ptr::<TaggedObject>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<ObjectData>> as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __depth: isize, __leftmost: bool) = __introsort_void_ptr::<Ptr<ObjectData>>);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> IntrosortUnalignedSlot<LessVoid, N> for UnalignedSlot<T>
where
    Self: Sub,
    UnalignedSlotReference<T>: Lt,
    SlotBase<Self, T, 1>: Add<Self>,
    LessVoid:
        CallWithLhsF64<T, UnalignedSlotReference<T>> + CallWithLhsUnalignedSlotReference<T, UnalignedSlotReference<T>>,
{
    #[inline(always)]
    unsafe fn __introsort(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __depth: i32, __leftmost: bool) {
        __introsort_void_unaligned_slot::<T, N>(__first, __last, __comp, __depth, __leftmost)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ObjectSlotKind> as Introsort<LessVoid>: __introsort(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __depth: isize, __leftmost: bool) = __introsort_object_slot_kind);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<Capture>> as Introsort<CaptureIndexLess>: __introsort(__first: Self, __last: Self, __comp: Ptr<CaptureIndexLess>, __depth: isize, __leftmost: bool) = __introsort_capture);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Ptr<TopLevelLiveRange>> as Introsort<LiveRangeOrdering>: __introsort(__first: Self, __last: Self, __comp: Ptr<LiveRangeOrdering>, __depth: isize, __leftmost: bool) = __introsort_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(Ptr<Variable> as Introsort<IterationOrder<Variable, Ptr<Node>>>: __introsort(__first: Self, __last: Self, __comp: Ptr<IterationOrder<Variable, Ptr<Node>>>, __depth: isize, __leftmost: bool) = __introsort_variable);

#[cfg(feature = "v8")]
impl<U: Copy, V: Copy, T: Copy> Introsort<ProjectedPred<U, V>> for Ptr<T>
where
    ProjectedPred<U, V>: CallWithLhsUsedNode<T, Self>,
    concepts::__fn: iterator::CallWithValue<T>,
    Self: InsertionSortUsedNode<U, V>
        + InsertionSortUnguardedUsedNode<U, V>
        + SiftDown<ProjectedPred<U, V>>
        + PopHeap<ProjectedPred<U, V>>
        + PartitionWithEqualsOnLeftLoopInfo<U, V>
        + PartitionWithEqualsOnRightLoopInfo<U, V>
        + InsertionSortIncompleteUsedNode<U, V>,
{
    #[inline(always)]
    unsafe fn __introsort(
        __first: Self,
        __last: Self,
        __comp: Ptr<ProjectedPred<U, V>>,
        __depth: isize,
        __leftmost: bool,
    ) {
        __introsort_projected_pred::<T, U, V>(__first, __last, __comp, __depth, __leftmost)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as Introsort<greater<i32>>: __introsort(__first: Self, __last: Self, __comp: Ptr<greater<i32>>, __depth: isize, __leftmost: bool) = __introsort_i32_i32_greater);

pub trait IntrosortTunable<T>: Sized {
    unsafe fn __introsort(
        __first: Self,
        __last: Self,
        __comp: impl Fn(T, T) -> bool + Copy,
        __depth: isize,
        __leftmost: bool,
    );
}

pub trait Introsort<T>: Sized {
    unsafe fn __introsort(__first: Self, __last: Self, __comp: Ptr<T>, __depth: isize, __leftmost: bool);
}

pub trait IntrosortUnalignedSlot<T, const N: usize>: Sized {
    unsafe fn __introsort(__first: Self, __last: Self, __comp: Ptr<T>, __depth: i32, __leftmost: bool);
}

#[inline]
pub unsafe fn __sort_dispatch_ptr<T: Copy, U: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __comp: impl Fn(U, U) -> bool + Copy,
) where
    Ptr<T>: IntrosortTunable<U>,
{
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    <Ptr<T> as IntrosortTunable<U>>::__introsort(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_dispatch<_Comp: Copy, T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __comp: Ptr<_Comp>)
where
    Ptr<T>: Introsort<_Comp>,
{
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    <Ptr<T> as Introsort<_Comp>>::__introsort(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_dispatch_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) {
    // log(0) is undefined, so don't try computing the depth
    if deque::eq(__first, __last) {
        return;
    }
    let depth_limit =
        2usize.wrapping_mul(__bit_log2(__to_unsigned_like(deque::sub::<_, 64>(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_deque_iterator(__first, __last, __comp, depth_limit, true);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_dispatch_atomic_slot<T: Copy, U: Copy>(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
) where
    Dictionary<T, U>: DetailsAt,
{
    // log(0) is undefined, so don't try computing the depth
    if __first.eq(__last.base) {
        return;
    }
    let depth_limit =
        2u32.wrapping_mul(__bit_log2_u32(__to_unsigned_like_i32(slots_atomic::sub(__last, __first)))) as i32;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_ref::<_, U>(__first, __last, __comp, depth_limit, true);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_dispatch_unaligned_slot<_Comp: Copy, T: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    __last: UnalignedSlot<T>,
    __comp: Ptr<_Comp>,
) where
    UnalignedSlot<T>: Sub + IntrosortUnalignedSlot<_Comp, N>,
{
    // log(0) is undefined, so don't try computing the depth
    if __first.eq(__last.base) {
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

impl<U: Copy, T: Copy> SortDispatchFastIterateArrayEntry<U> for Ptr<T>
where
    Self: IntrosortTunable<U>,
{
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: impl Fn(U, U) -> bool + Copy) {
        __sort_dispatch_ptr::<T, U>(__first, __last, __comp)
    }
}

impl<_Comp: Copy, T: Copy> SortDispatchF64<_Comp, 0, ()> for Ptr<T>
where
    Self: Introsort<_Comp>,
{
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: Ptr<_Comp>) {
        __sort_dispatch::<_Comp, T>(__first, __last, __comp)
    }
}

impl<T: Copy> SortDispatchFastIterateArrayEntry<Ptr<T>> for __deque_iterator<Ptr<T>> {
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy) {
        __sort_dispatch_deque_iterator::<T>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
rt::forward!(AtomicSlot as SortDispatchFastIterateArrayEntry<u32>: __sort_dispatch(__first: Self, __last: Self, __comp: impl Fn(u32, u32) -> bool + Copy) = crate::src::copies::lib::algorithm::__sort_dispatch);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> SortDispatchF64<EnumIndexComparator<T>, 0, U> for AtomicSlot
where
    Dictionary<T, U>: DetailsAt,
{
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: Ptr<EnumIndexComparator<T>>) {
        __sort_dispatch_atomic_slot::<T, U>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
impl<_Comp: Copy, T: Copy, const N: usize> SortDispatchF64<_Comp, N, ()> for UnalignedSlot<T>
where
    Self: Sub + IntrosortUnalignedSlot<_Comp, N>,
{
    #[inline(always)]
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: Ptr<_Comp>) {
        __sort_dispatch_unaligned_slot::<_Comp, T, N>(__first, __last, __comp)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<i8> as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = crate::test_::unittests::copies::lib::algorithm::__sort_dispatch);
#[cfg(feature = "v8")]
rt::forward!(Ptr<f64> as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_f64);
#[cfg(feature = "v8")]
rt::forward!(Ptr<f32> as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_f32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_i32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<isize> as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_isize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<i16> as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_i16);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u8> as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_u8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u32> as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_u32);
#[cfg(feature = "v8")]
rt::forward!(Ptr<usize> as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_usize);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u16> as SortDispatch: __sort_dispatch(__first: Self, __last: Self, p3: LessVoid) = __sort_dispatch_ptr_u16);

pub trait SortDispatchFastIterateArrayEntry<T>: Sized {
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: impl Fn(T, T) -> bool + Copy);
}

pub trait SortDispatchF64<_Comp, const N: usize, T>: Sized {
    unsafe fn __sort_dispatch(__first: Self, __last: Self, __comp: Ptr<_Comp>);
}

pub trait SortDispatch: Sized {
    unsafe fn __sort_dispatch(__first: Self, __last: Self, p3: LessVoid);
}

#[inline]
pub unsafe fn __sort_impl_ptr<T: Copy, U: Copy>(__first: Ptr<T>, __last: Ptr<T>, __comp: impl Fn(U, U) -> bool + Copy)
where
    Ptr<T>: IntrosortTunable<U>,
{
    __sort_dispatch_ptr(__unwrap_iter(__first), __unwrap_iter(__last), __comp);
}

#[inline]
pub unsafe fn __sort_impl<_Comp: Copy, T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __comp: Ptr<_Comp>)
where
    Ptr<T>: Introsort<_Comp>,
{
    __sort_dispatch(__unwrap_iter(__first), __unwrap_iter(__last), __comp);
}

#[inline]
pub unsafe fn __sort_impl_void<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, __comp: Ptr<LessVoid>)
where
    Ptr<T>: SortDispatch,
{
    <Ptr<T> as SortDispatch>::__sort_dispatch(__unwrap_iter(__first), __unwrap_iter(__last), *__comp);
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
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __comp: Ptr<LessVoid>,
) where
    Ptr<T>: SortDispatch,
{
    <Ptr<T> as SortDispatch>::__sort_dispatch(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__first),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>, _>(__last),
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
    __comp: Ptr<_Comp>,
) where
    T: SortDispatchF64<_Comp, N, U>,
    V: Unwrap<_RandomAccessIterator, T>,
{
    <T as SortDispatchF64<_Comp, N, U>>::__sort_dispatch(
        __unwrap_iter_2::<_, V, T>(__first),
        __unwrap_iter_2::<_, V, T>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn sort_with_comp_ptr_2<T: Copy, U: Copy>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __comp: impl Fn(U, U) -> bool + Copy,
) where
    Ptr<T>: IntrosortTunable<U>,
{
    __sort_impl_ptr(__first, __last, __comp);
}

#[inline]
pub unsafe fn sort_with_comp_ptr<_Comp: Copy, T: Copy>(__first: Ptr<T>, __last: Ptr<T>, mut __comp: _Comp)
where
    Ptr<T>: Introsort<_Comp>,
{
    __sort_impl(__first, __last, __comp.p());
}

#[inline]
pub unsafe fn sort_with_comp_void<T: Copy>(__first: Ptr<T>, __last: Ptr<T>, mut __comp: LessVoid)
where
    Ptr<T>: SortDispatch,
{
    __sort_impl_void(__first, __last, __comp.p());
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
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    mut __comp: LessVoid,
) where
    Ptr<T>: SortDispatch,
{
    __sort_impl_void_wrap_iter(__first, __last, __comp.p());
}

#[inline]
pub unsafe fn sort_with_comp<_RandomAccessIterator: Copy, _Comp: Copy, T: Copy, const N: usize, U: Copy, V: Copy>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
    mut __comp: _Comp,
) where
    T: SortDispatchF64<_Comp, N, U>,
    V: Unwrap<_RandomAccessIterator, T>,
{
    __sort_impl_classic_alg_policy::<_, _, T, N, U, V>(__first, __last, __comp.p());
}

#[inline]
pub unsafe fn sort_2<T: Copy>(__first: Ptr<T>, __last: Ptr<T>)
where
    Ptr<T>: SortDispatch,
{
    sort_with_comp_void(__first, __last, rt::zeroed!(LessVoid));
}

#[inline]
pub unsafe fn sort_wrap_iter<T: Copy>(__first: __wrap_iter<Ptr<T>>, __last: __wrap_iter<Ptr<T>>)
where
    Ptr<T>: SortDispatch,
{
    sort_with_comp_void_wrap_iter(__first, __last, rt::zeroed!(LessVoid));
}

#[inline]
pub unsafe fn sort<_RandomAccessIterator: Copy, T: Copy, const N: usize, U: Copy>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
) where
    T: SortDispatchF64<LessVoid, N, ()>,
    U: Unwrap<_RandomAccessIterator, T>,
{
    sort_with_comp::<_, LessVoid, T, N, (), U>(__first, __last, rt::zeroed!(LessVoid));
}

#[cfg(feature = "v8")]
impl<T: Copy> Sort for Ptr<T>
where
    Self: SortDispatch,
{
    #[inline(always)]
    unsafe fn sort(__first: Self, __last: Self) { sort_2::<T>(__first, __last) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Sort for __wrap_iter<Ptr<T>>
where
    Ptr<T>: SortDispatch,
{
    #[inline(always)]
    unsafe fn sort(__first: Self, __last: Self) { sort_wrap_iter::<T>(__first, __last) }
}

pub trait PopHeapTunable<T>: Sized {
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: impl Fn(T, T) -> bool + Copy, __len: isize);
}

pub trait PopHeap<_Compare>: Sized {
    unsafe fn __pop_heap(__first: Self, __last: Self, __comp: Ptr<_Compare>, __len: isize);
}

#[inline]
pub unsafe fn __sort_heap_ptr<T: Copy, U: Copy>(
    __first: Ptr<T>,
    mut __last: Ptr<T>,
    __comp: impl Fn(U, U) -> bool + Copy,
) where
    Ptr<T>: PopHeapTunable<U>,
{
    let __comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        <Ptr<T> as PopHeapTunable<U>>::__pop_heap(__first, __last, __comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap<T: Copy, U: Copy>(__first: Ptr<T>, mut __last: Ptr<T>, __comp: Ptr<U>)
where
    Ptr<T>: PopHeap<U>,
{
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        <Ptr<T> as PopHeap<U>>::__pop_heap(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap_ptr_deque_iterator<T: Copy>(
    __first: __deque_iterator<Ptr<T>>,
    __last: __deque_iterator<Ptr<T>>,
    __comp: impl Fn(Ptr<T>, Ptr<T>) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let mut n = deque::sub::<_, 64>(__last, __first);
    while n > 1 {
        __pop_heap_deque_iterator(__first, __last, __comp_ref, n);
        __last.dec::<64>();
        n -= 1;
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_heap_ref<T: Copy, U: Copy, const N: usize>(
    __first: UnalignedSlot<T>,
    mut __last: UnalignedSlot<T>,
    __comp: Ptr<U>,
) where
    UnalignedSlot<T>: Sub + FloydSiftDownUnalignedSlot<U, N> + SiftUpUnalignedSlot<U, N>,
{
    let comp_ref = __comp;
    let mut n = <UnalignedSlot<T> as Sub>::sub(__last, __first);
    while n > 1 {
        __pop_heap_unaligned_slot::<_, _, N>(__first, __last, comp_ref, n);
        __last.dec::<N>();
        n -= 1;
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __sort_heap_enum_index_comparator<T: Copy, U: Copy>(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: Ptr<EnumIndexComparator<T>>,
) where
    Dictionary<T, U>: DetailsAt,
{
    let comp_ref = __comp;
    let mut n = slots_atomic::sub(__last, __first);
    while n > 1 {
        __pop_heap_atomic_slot::<_, U>(__first, __last, comp_ref, n);
        __last.dec::<{ SLOT_DATA_SIZE_U32 }>();
        n -= 1;
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_move<T: Copy>(
    mut __first1: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __last1: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __first2: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __comp: Ptr<FlushNodesToBlockClosure<T>>,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(
            unique_ptr_2<pair<i32, Ptr<maglev_ir::Node>>, Ptr<__destruct_n>>,
            h = unique_ptr_2::with_ptr(__first2, d.p())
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
            if __comp.call(*__first1, *i2) {
                __construct_at_with_arg(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && __comp.call(*__first1, *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    j2.assign_move(i2);
                    j2 = j2.sub(1);
                }
                j2.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
            } else {
                __construct_at_with_arg(j2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
            }
            last2 = last2.add(1);
        }
        h.release();
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __insertion_sort_move_stable_sort_closure<T: Copy>(
    mut __first1: Ptr<Ptr<Tree>>,
    __last1: Ptr<Ptr<Tree>>,
    __first2: Ptr<Ptr<Tree>>,
    __comp: Ptr<StableSortClosure<T>>,
) where
    StableSortClosure<T>: CallWithValueAndValue,
{
    if __first1 != __last1 {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(unique_ptr_2<Ptr<Tree>, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__first2, d.p()));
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
            if <StableSortClosure<T> as CallWithValueAndValue>::call(&__comp, __first1, i2) {
                __construct_at_with_arg(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && <StableSortClosure<T> as CallWithValueAndValue>::call(&__comp, __first1, {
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

#[cfg(feature = "v8")]
pub unsafe fn __merge_move_construct<T: Copy>(
    mut __first1: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __last1: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    mut __first2: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __last2: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    mut __result: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __comp: Ptr<FlushNodesToBlockClosure<T>>,
) {
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(
        unique_ptr_2<pair<i32, Ptr<maglev_ir::Node>>, Ptr<__destruct_n>>,
        h = unique_ptr_2::with_ptr(__result, d.p())
    );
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

#[cfg(feature = "v8")]
pub unsafe fn __merge_move_construct_stable_sort_closure<T: Copy>(
    mut __first1: Ptr<Ptr<Tree>>,
    __last1: Ptr<Ptr<Tree>>,
    mut __first2: Ptr<Ptr<Tree>>,
    __last2: Ptr<Ptr<Tree>>,
    mut __result: Ptr<Ptr<Tree>>,
    __comp: Ptr<StableSortClosure<T>>,
) where
    StableSortClosure<T>: CallWithValueAndValue,
{
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(unique_ptr_2<Ptr<Tree>, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__result, d.p()));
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
        if <StableSortClosure<T> as CallWithValueAndValue>::call(&__comp, __first2, __first1) {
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
pub unsafe fn __merge_move_assign<T: Copy>(
    mut __first1: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __last1: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    mut __first2: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __last2: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    mut __result: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __comp: Ptr<FlushNodesToBlockClosure<T>>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if __comp.call(*__first2, *__first1) {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first2));
            __first2 = __first2.add(1);
        } else {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first2));
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __merge_move_assign_stable_sort_closure<T: Copy>(
    mut __first1: Ptr<Ptr<Tree>>,
    __last1: Ptr<Ptr<Tree>>,
    mut __first2: Ptr<Ptr<Tree>>,
    __last2: Ptr<Ptr<Tree>>,
    mut __result: Ptr<Ptr<Tree>>,
    __comp: Ptr<StableSortClosure<T>>,
) where
    StableSortClosure<T>: CallWithValueAndValue,
{
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if <StableSortClosure<T> as CallWithValueAndValue>::call(&__comp, __first2, __first1) {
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

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_move<T: Copy>(
    __first1: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    mut __last1: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __comp: Ptr<FlushNodesToBlockClosure<T>>,
    __len: isize,
    mut __first2: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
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
                unique_ptr_2<pair<i32, Ptr<maglev_ir::Node>>, Ptr<__destruct_n>>,
                h2 = unique_ptr_2::with_ptr(__first2, d.p())
            );
            __last1 = __last1.sub(1);
            let p = __last1;
            if __comp.call(*p, *__first1) {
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
        __insertion_sort_move(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.offset(l2);
    __stable_sort(__first1, m, __comp, l2, __first2, l2);
    __stable_sort(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct(__first1, m, m, __last1, __first2, __comp);
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_move_stable_sort_closure<T: Copy>(
    __first1: Ptr<Ptr<Tree>>,
    mut __last1: Ptr<Ptr<Tree>>,
    __comp: Ptr<StableSortClosure<T>>,
    __len: isize,
    mut __first2: Ptr<Ptr<Tree>>,
) where
    StableSortClosure<T>: CallWithValueAndValue,
{
    match __len {
        0 => return,
        1 => {
            __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(unique_ptr_2<Ptr<Tree>, Ptr<__destruct_n>>, h2 = unique_ptr_2::with_ptr(__first2, d.p()));
            if <StableSortClosure<T> as CallWithValueAndValue>::call(
                &__comp,
                {
                    __last1 = __last1.sub(1);
                    __last1
                },
                __first1,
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
pub unsafe fn __stable_sort<T: Copy>(
    __first: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    mut __last: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __comp: Ptr<FlushNodesToBlockClosure<T>>,
    __len: isize,
    __buff: Ptr<pair<i32, Ptr<maglev_ir::Node>>>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            let p = __last;
            if __comp.call(*p, *__first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_flush_nodes_to_block_closure(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
        __stable_sort_move(__first, m, __comp, l2, __buff);
        __stable_sort_move(m, __last, __comp, __len - l2, __buff.offset(l2));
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

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_stable_sort_closure<T: Copy>(
    __first: Ptr<Ptr<Tree>>,
    mut __last: Ptr<Ptr<Tree>>,
    __comp: Ptr<StableSortClosure<T>>,
    __len: isize,
    __buff: Ptr<Ptr<Tree>>,
    __buff_size: isize,
) where
    StableSortClosure<T>: CallWithValueAndValue,
{
    match __len {
        0 | 1 => return,
        2 => {
            if <StableSortClosure<T> as CallWithValueAndValue>::call(
                &__comp,
                {
                    __last = __last.sub(1);
                    __last
                },
                __first,
            ) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_stable_sort_closure(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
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
rt::forward!(__wrap_iter<Ptr<u32>> as StableSort<OnAddedClosure, u32>: __stable_sort(__first: Self, __last: Self, __comp: Ptr<OnAddedClosure>, __len: isize, __buff: Ptr<u32>, __buff_size: isize) = __stable_sort_on_added_closure);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>> as StableSort<ExploreMutatorMutateClosure, pair<BuilderSlot, Ptr<Statement>>>: __stable_sort(__first: Self, __last: Self, __comp: Ptr<ExploreMutatorMutateClosure>, __len: isize, __buff: Ptr<pair<BuilderSlot, Ptr<Statement>>>, __buff_size: isize) = __stable_sort_mutate_closure);
#[cfg(feature = "redline")]
rt::forward!(__wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>> as StableSort<ProbingMutatorMutateClosure, pair<BuilderSlot, Ptr<Statement>>>: __stable_sort(__first: Self, __last: Self, __comp: Ptr<ProbingMutatorMutateClosure>, __len: isize, __buff: Ptr<pair<BuilderSlot, Ptr<Statement>>>, __buff_size: isize) = __stable_sort_mutate_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<CaseInfo>> as StableSort<CasesSortedByValueClosure, CaseInfo>: __stable_sort(__first: Self, __last: Self, __comp: Ptr<CasesSortedByValueClosure>, __len: isize, __buff: Ptr<CaseInfo>, __buff_size: isize) = __stable_sort_cases_sorted_by_value_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<SwitchOpCase> as StableSortI32<ReduceInputGraphBranchClosure>: __stable_sort(__first: Self, __last: Self, __comp: Ptr<ReduceInputGraphBranchClosure>, __len: isize, __buff: Self, __buff_size: isize) = __stable_sort_reduce_input_graph_branch_closure);

#[cfg(feature = "v8")]
impl<T: Copy> StableSortI32<FlushNodesToBlockClosure<T>> for Ptr<pair<i32, Ptr<maglev_ir::Node>>> {
    #[inline(always)]
    unsafe fn __stable_sort(
        __first: Self,
        __last: Self,
        __comp: Ptr<FlushNodesToBlockClosure<T>>,
        __len: isize,
        __buff: Self,
        __buff_size: isize,
    ) {
        __stable_sort::<T>(__first, __last, __comp, __len, __buff, __buff_size)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__wrap_iter<Ptr<WasmExport>> as StableSort<DecodeExportSectionClosure, WasmExport>: __stable_sort(__first: Self, __last: Self, __comp: Ptr<DecodeExportSectionClosure>, __len: isize, __buff: Ptr<WasmExport>, __buff_size: isize) = __stable_sort_decode_export_section_closure);

#[cfg(feature = "v8")]
impl<T: Copy> StableSortI32<StableSortClosure<T>> for Ptr<Ptr<Tree>>
where
    StableSortClosure<T>: CallWithValueAndValue,
{
    #[inline(always)]
    unsafe fn __stable_sort(
        __first: Self,
        __last: Self,
        __comp: Ptr<StableSortClosure<T>>,
        __len: isize,
        __buff: Self,
        __buff_size: isize,
    ) {
        __stable_sort_stable_sort_closure::<T>(__first, __last, __comp, __len, __buff, __buff_size)
    }
}

#[cfg(feature = "testing")]
rt::forward!(__wrap_iter<Ptr<Ptr<TestInfo>>> as StableSort<TestSuiteRunClosure, Ptr<TestInfo>>: __stable_sort(__first: Self, __last: Self, __comp: Ptr<TestSuiteRunClosure>, __len: isize, __buff: Ptr<Ptr<TestInfo>>, __buff_size: isize) = crate::test_::common::copies::lib::algorithm::__stable_sort);
#[cfg(feature = "unittests")]
rt::forward!(__wrap_iter<Ptr<pair<usize, i32>>> as StableSort<LessVoid, pair<usize, i32>>: __stable_sort(__first: Self, __last: Self, __comp: Ptr<LessVoid>, __len: isize, __buff: Ptr<pair<usize, i32>>, __buff_size: isize) = crate::test_::unittests::copies::lib::algorithm::__stable_sort);

pub trait StableSort<T, U>: Sized {
    unsafe fn __stable_sort(
        __first: Self,
        __last: Self,
        __comp: Ptr<T>,
        __len: isize,
        __buff: Ptr<U>,
        __buff_size: isize,
    );
}

pub trait StableSortI32<T>: Sized {
    unsafe fn __stable_sort(
        __first: Self,
        __last: Self,
        __comp: Ptr<T>,
        __len: isize,
        __buff: Self,
        __buff_size: isize,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_impl_ptr___wrap_iter<_Compare: Copy, T: Copy, const N: isize>(
    __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __comp: Ptr<_Compare>,
) where
    unique_ptr_2<T, __temporary_buffer_deleter<T>>: rt::Destroy,
    __temporary_buffer_deleter<T>: CallI32<T>,
    __wrap_iter<Ptr<T>>: StableSort<_Compare, T>,
{
    let len = sub_wrap_iter(__last, __first);
    rt::scoped!(unique_ptr_2<T, __temporary_buffer_deleter<T>>, unique_buf = <unique_ptr_2<T, __temporary_buffer_deleter<T>>>::new());
    let mut buf = pair::<Ptr<T>, isize>::with_t1(Ptr::null(), 0);
    if len > N {
        unique_buf.assign_move(Ptr::to(&mut rt::scoped(__allocate_unique_temporary_buffer::<T>(len)).0));
        buf.first = unique_buf.get_2();
        buf.second = unique_buf.get_deleter().__count;
    }
    <__wrap_iter<Ptr<T>> as StableSort<_Compare, T>>::__stable_sort(
        __first, __last, __comp, len, buf.first, buf.second,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn __stable_sort_impl<_Compare: Copy, T: Copy, const N: isize>(
    __first: Ptr<T>,
    __last: Ptr<T>,
    __comp: Ptr<_Compare>,
) where
    unique_ptr_2<T, __temporary_buffer_deleter<T>>: rt::Destroy,
    __temporary_buffer_deleter<T>: CallI32<T>,
    Ptr<T>: StableSortI32<_Compare>,
{
    let len: isize = rt::ptr_diff(__last, __first);
    rt::scoped!(unique_ptr_2<T, __temporary_buffer_deleter<T>>, unique_buf = <unique_ptr_2<T, __temporary_buffer_deleter<T>>>::new());
    let mut buf = pair::<Ptr<T>, isize>::with_t1(Ptr::null(), 0);
    if len > N {
        unique_buf.assign_move(Ptr::to(&mut rt::scoped(__allocate_unique_temporary_buffer::<T>(len)).0));
        buf.first = unique_buf.get_2();
        buf.second = unique_buf.get_deleter().__count;
    }
    <Ptr<T> as StableSortI32<_Compare>>::__stable_sort(__first, __last, __comp, len, buf.first, buf.second);
}

#[cfg(feature = "v8")]
impl<_Compare: Copy, T: Copy, const N: isize> StableSortImpl<_Compare, N> for __wrap_iter<Ptr<T>>
where
    unique_ptr_2<T, __temporary_buffer_deleter<T>>: rt::Destroy,
    __temporary_buffer_deleter<T>: CallI32<T>,
    Self: StableSort<_Compare, T>,
{
    #[inline(always)]
    unsafe fn __stable_sort_impl(__first: Self, __last: Self, __comp: Ptr<_Compare>) {
        __stable_sort_impl_ptr___wrap_iter::<_Compare, T, N>(__first, __last, __comp)
    }
}

#[cfg(feature = "v8")]
impl<_Compare: Copy, T: Copy, const N: isize> StableSortImpl<_Compare, N> for Ptr<T>
where
    unique_ptr_2<T, __temporary_buffer_deleter<T>>: rt::Destroy,
    __temporary_buffer_deleter<T>: CallI32<T>,
    Self: StableSortI32<_Compare>,
{
    #[inline(always)]
    unsafe fn __stable_sort_impl(__first: Self, __last: Self, __comp: Ptr<_Compare>) {
        __stable_sort_impl::<_Compare, T, N>(__first, __last, __comp)
    }
}

pub trait StableSortImpl<_Compare, const N: isize>: Sized {
    unsafe fn __stable_sort_impl(__first: Self, __last: Self, __comp: Ptr<_Compare>);
}

pub unsafe fn stable_sort<_RandomAccessIterator: Copy, _Compare: Copy, const N: isize>(
    __first: _RandomAccessIterator,
    __last: _RandomAccessIterator,
    mut __comp: _Compare,
) where
    _RandomAccessIterator: StableSortImpl<_Compare, N>,
{
    <_RandomAccessIterator as StableSortImpl<_Compare, N>>::__stable_sort_impl(__first, __last, __comp.p());
}

#[inline]
pub unsafe fn __swap_ranges_ptr<T: Copy>(
    mut __first1: Ptr<T>,
    __last1: Ptr<T>,
    mut __first2: Ptr<T>,
) -> pair<Ptr<T>, Ptr<T>>
where
    Ptr<T>: IterSwap,
{
    while __first1 != __last1 {
        IterOpsClassicAlgPolicy::iter_swap(__first1, __first2);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    pair::with_u1(__first1, __first2)
}

#[inline]
pub unsafe fn __swap_ranges<T: Copy>(
    __first1: __wrap_iter<Ptr<T>>,
    __last1: __wrap_iter<Ptr<T>>,
    __first2: __wrap_iter<Ptr<T>>,
) -> pair<__wrap_iter<Ptr<T>>, __wrap_iter<Ptr<T>>>
where
    __wrap_iter<Ptr<T>>: IterSwap,
{
    while !eq_wrap_iter(__first1, __last1) {
        IterOpsClassicAlgPolicy::iter_swap(__first1, __first2);
        __first1.inc();
        __first2.inc();
    }
    pair::with_u1(__first1, __first2)
}

#[inline]
pub unsafe fn transform_i8(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __result: __wrap_iter<Ptr<i8>>,
    __op: impl Fn(u8) -> i32 + Copy,
) -> __wrap_iter<Ptr<i8>> {
    while !eq_wrap_iter(__first, __last) {
        *__result.deref().m() = __op(*__first.deref() as u8) as i8;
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
    __op: impl Fn(u8) -> i8 + Copy,
) -> __wrap_iter<Ptr<i8>> {
    while !eq_wrap_iter(__first, __last) {
        *__result.deref().m() = __op(*__first.deref() as u8);
        __first.inc();
        __result.inc();
    }
    __result
}

#[inline]
pub unsafe fn transform(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __result: __wrap_iter<Ptr<i8>>,
    __op: Option<unsafe fn(i32) -> i32>,
) -> __wrap_iter<Ptr<i8>> {
    while !eq_wrap_iter(__first, __last) {
        *__result.deref().m() = rt::known(__op)(*__first.deref() as i32) as i8;
        __first.inc();
        __result.inc();
    }
    __result
}

pub trait CallWithValue<T, U, _T1, _T2>: Sized {
    unsafe fn call(&self, __x: T, __y: U) -> bool;
}

// unique

#[inline]
pub unsafe fn __unique_ptr<T: Copy>(
    mut __first: Ptr<T>,
    __last: Ptr<T>,
    __pred: Ptr<__equal_to>,
) -> pair<Ptr<T>, Ptr<T>>
where
    __equal_to: CallWithValue<T, T, T, T>,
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
            if !<__equal_to as CallWithValue<T, T, T, T>>::call(&__pred, *__first, *i) {
                *({
                    __first = __first.add(1);
                    __first
                })
                .m() = *IterOpsClassicAlgPolicy::__iter_move(i);
            }
        }
        __first = __first.add(1);
        return pair::with_u1(__first, i);
    }
    pair::with_u1(__first, __first)
}

#[inline]
pub unsafe fn __unique<T: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __pred: Ptr<__equal_to>,
) -> pair<__wrap_iter<Ptr<T>>, __wrap_iter<Ptr<T>>>
where
    __equal_to: CallWithValue<T, T, T, T>,
{
    let proj = rt::room!(__identity);
    __first = __adjacent_find(__first, __last, *__pred, proj);
    if !eq_wrap_iter(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let i = __first;
        i.inc();
        while !eq_wrap_iter(*i.inc(), __last) {
            if !<__equal_to as CallWithValue<T, T, T, T>>::call(&__pred, *__first.deref(), *i.deref()) {
                *(*__first.inc()).deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(i);
            }
        }
        __first.inc();
        return pair::with_u1(__first, i);
    }
    pair::with_u1(__first, __first)
}

impl<T: Copy> Unique for Ptr<T>
where
    __equal_to: CallWithValue<T, T, T, T>,
{
    #[inline(always)]
    unsafe fn __unique(__first: Self, __last: Self, __pred: Ptr<__equal_to>) -> pair<Ptr<T>, Ptr<T>> {
        __unique_ptr::<T>(__first, __last, __pred)
    }
}

impl<T: Copy> Unique for __wrap_iter<Ptr<T>>
where
    __equal_to: CallWithValue<T, T, T, T>,
{
    #[inline(always)]
    unsafe fn __unique(
        __first: Self,
        __last: Self,
        __pred: Ptr<__equal_to>,
    ) -> pair<__wrap_iter<Ptr<T>>, __wrap_iter<Ptr<T>>> {
        __unique::<T>(__first, __last, __pred)
    }
}

pub trait Unique: Sized {
    unsafe fn __unique(__first: Self, __last: Self, __pred: Ptr<__equal_to>) -> pair<Self, Self>;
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
    <_ForwardIterator as Unique>::__unique(__first, __last, __pred.p()).first
}

#[inline]
pub unsafe fn unique<_ForwardIterator: Copy>(__first: _ForwardIterator, __last: _ForwardIterator) -> _ForwardIterator
where
    _ForwardIterator: Unique,
{
    unique_with_pred(__first, __last, rt::zeroed!(__equal_to))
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
pub type UnwrapIterImplBitsetFalse = UnwrapIterImplFalse<__bit_iterator<__bitset<2, 128>, false>>;

#[cfg(feature = "v8")]
pub type UnwrapIterImplBitsetTrue = UnwrapIterImplFalse<__bit_iterator<__bitset<2, 128>, true>>;

#[cfg(feature = "torque_base")]
pub type UnwrapIterImplType =
    UnwrapIterImplFalse<__tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>>>;

pub type UnwrapIterImplUsizeTreeConstIterator =
    UnwrapIterImplFalse<__tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplNode =
    UnwrapIterImplFalse<__tree_const_iterator<Ptr<Node>, Ptr<__tree_node<Ptr<Node>, Ptr<Node>>>>>;

pub type UnwrapIterImplVoid =
    UnwrapIterImplFalse<__tree_const_iterator<Ptr<rt::c_void>, Ptr<__tree_node<Ptr<rt::c_void>, Ptr<rt::c_void>>>>>;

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
    UnwrapIterImplFalse<reverse_iterator<__wrap_iter<Ptr<pair<BuilderSlot, Ptr<Statement>>>>>>;

pub type UnwrapIterImplUsizePair = UnwrapIterImplFalse<reverse_iterator<__wrap_iter<Ptr<pair<usize, i32>>>>>;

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
pub type UnwrapIterImplI8 = __unwrap_iter_impl<Ptr<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeVariant =
    __unwrap_iter_impl<Ptr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeVariant_2 =
    __unwrap_iter_impl<Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplFlag =
    __unwrap_iter_impl<Ptr<variant_3<__traits_2<regexp_flags::Flag, regexp_flags::Flag>, UnionFlag>>>;

#[cfg(feature = "testing")]
pub type UnwrapIterImplWasmValue =
    __unwrap_iter_impl<Ptr<variant_3<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplI32DictionaryEntry = __unwrap_iter_impl<Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplU8DictionaryEntry = __unwrap_iter_impl<Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplU16DictionaryEntry = __unwrap_iter_impl<Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplGCed =
    __unwrap_iter_impl<__wrap_iter<Ptr<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type UnwrapIterImplFnWrapIter = __unwrap_iter_impl<
    __wrap_iter<Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>>,
>;

#[cfg(feature = "v8")]
pub type UnwrapIterImplWasmCode = __unwrap_iter_impl<__wrap_iter<Ptr<unique_ptr<WasmCode, default_delete<WasmCode>>>>>;

pub type UnwrapIterImplUsizeVector = __unwrap_iter_impl<__wrap_iter<Ptr<vector<usize, allocator<usize>>>>>;

pub type UnwrapIterImplU8Pair = __unwrap_iter_impl<Ptr<pair<span<u8>, span<u8>>>>;

#[cfg(feature = "v8")]
pub type UnwrapIterImplString = __unwrap_iter_impl<Ptr<pair<Handle_2<String>, Handle<Object>>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type UnwrapIterImplFn = __unwrap_iter_impl<
    Ptr<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, Ptr<rt::c_void>>>,
>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplCopyableAnyTuple =
    __unwrap_iter_impl<Ptr<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeTuplePtr =
    __unwrap_iter_impl<Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>>;

pub type UnwrapIterImplElementOfImplCorpusTypeTuplePtr_2 =
    __unwrap_iter_impl<Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplCopyableAnyList = __unwrap_iter_impl<Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>>;

pub type UnwrapIterImplI32Tuple = __unwrap_iter_impl<Ptr<TupleListList<list<i32, allocator<i32>>>>>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplStringTuple = __unwrap_iter_impl<
    Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>,
>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplElementOfImplCorpusTypeTupleVariant = __unwrap_iter_impl<
    Ptr<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>,
>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplVariant = __unwrap_iter_impl<
    Ptr<
        TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type UnwrapIterImplTuple = __unwrap_iter_impl<Ptr<TupleList<list<VariantVariant, allocator<VariantVariant>>>>>;

#[cfg(feature = "v8")]
pub type UnwrapIterImplSourceTextModule = __unwrap_iter_impl<
    Ptr<
        Ptr<
            Handle_2<
                InState2<
                    SourceTextModule,
                    { ModuleStatus::EvaluatingAsync as i32 },
                    { ModuleStatus::Evaluated as i32 },
                >,
            >,
        >,
    >,
>;

impl<T: Copy> __unwrap_iter_impl<Ptr<T>> {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: Ptr<T>, __unwrapped_iter: Ptr<T>) -> Ptr<T> {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __orig_iter))
    }
}

impl<T: Copy> __unwrap_iter_impl<__wrap_iter<Ptr<T>>> {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: __wrap_iter<Ptr<T>>, __unwrapped_iter: Ptr<T>) -> __wrap_iter<Ptr<T>> {
        __orig_iter.add(rt::ptr_diff(__unwrapped_iter, __to_address(__orig_iter)))
    }

    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter<Ptr<T>>) -> Ptr<T> { __to_address(__i) }
}

impl<T: Copy> Rewrap<Ptr<T>, Ptr<T>> for __unwrap_iter_impl<Ptr<T>> {
    #[inline(always)]
    unsafe fn __rewrap(__orig_iter: Ptr<T>, __unwrapped_iter: Ptr<T>) -> Ptr<T> {
        __unwrap_iter_impl::<Ptr<T>>::__rewrap(__orig_iter, __unwrapped_iter)
    }
}

impl<T: Copy> Rewrap<__wrap_iter<Ptr<T>>, Ptr<T>> for __unwrap_iter_impl<__wrap_iter<Ptr<T>>> {
    #[inline(always)]
    unsafe fn __rewrap(__orig_iter: __wrap_iter<Ptr<T>>, __unwrapped_iter: Ptr<T>) -> __wrap_iter<Ptr<T>> {
        __unwrap_iter_impl::<__wrap_iter<Ptr<T>>>::__rewrap(__orig_iter, __unwrapped_iter)
    }
}

impl<T: Copy> Unwrap<__wrap_iter<Ptr<T>>, Ptr<T>> for __unwrap_iter_impl<__wrap_iter<Ptr<T>>> {
    #[inline(always)]
    unsafe fn __unwrap(__i: __wrap_iter<Ptr<T>>) -> Ptr<T> { __unwrap_iter_impl::<__wrap_iter<Ptr<T>>>::__unwrap(__i) }
}

pub trait Unwrap<_Iter, T>: Sized {
    unsafe fn __unwrap(__i: _Iter) -> T;
}

#[inline]
pub unsafe fn __unwrap_iter<T: Copy>(__i: Ptr<T>) -> Ptr<T> {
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
pub unsafe fn __unwrap_range_2<T: Copy>(__first: Ptr<T>, __last: Ptr<T>) -> pair<Ptr<T>, Ptr<T>> {
    pair::<Ptr<T>, Ptr<T>>::with_u1(__unwrap_iter(__first), __unwrap_iter(__last))
}

#[inline]
pub unsafe fn __unwrap_range<_Iter: Copy, T: Copy, U: Copy>(__first: _Iter, __last: _Iter) -> pair<T, T>
where
    U: Unwrap<_Iter, T>,
{
    pair::<T, T>::with_u1(__unwrap_iter_2::<_, U, T>(__first), __unwrap_iter_2::<_, U, T>(__last))
}

impl<T: Copy> UnwrapRange<Ptr<T>> for Ptr<T> {
    #[inline(always)]
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<Ptr<T>, Ptr<T>> {
        __unwrap_range_2::<T>(__first, __last)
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
        __unwrap_range::<
            raw_hash_set_iterator<FlatHashSetPolicy<T>, T>,
            raw_hash_set_iterator<FlatHashSetPolicy<T>, T>,
            UnwrapIterImplFalse<raw_hash_set_iterator<FlatHashSetPolicy<T>, T>>,
        >(__first, __last)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: bool> UnwrapRange<__bit_iterator<T, N>> for __bit_iterator<T, N> {
    #[inline(always)]
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<__bit_iterator<T, N>, __bit_iterator<T, N>> {
        __unwrap_range::<__bit_iterator<T, N>, __bit_iterator<T, N>, UnwrapIterImplFalse<__bit_iterator<T, N>>>(
            __first, __last,
        )
    }
}

impl<T: Copy> UnwrapRange<__deque_iterator<T>> for __deque_iterator<T> {
    #[inline(always)]
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<__deque_iterator<T>, __deque_iterator<T>> {
        __unwrap_range::<__deque_iterator<T>, __deque_iterator<T>, UnwrapIterImplFalse<__deque_iterator<T>>>(
            __first, __last,
        )
    }
}

rt::forward!(__hash_const_iterator<Ptr<__hash_node<usize, usize>>> as UnwrapRange<__hash_const_iterator<Ptr<__hash_node<usize, usize>>>>: __unwrap_range(__first: Self, __last: Self) -> PairUsizeHashNodeHashConstIteratorUsize = __unwrap_range::<__hash_const_iterator<Ptr<__hash_node<usize, usize>>>, __hash_const_iterator<Ptr<__hash_node<usize, usize>>>, UnwrapIterImplFalse<__hash_const_iterator<Ptr<__hash_node<usize, usize>>>>>);
#[cfg(feature = "shell")]
rt::forward!(__hash_map_iterator<__hash_iterator<Ptr<HashNodeCounter>>> as UnwrapRange<__hash_map_iterator<__hash_iterator<Ptr<HashNodeCounter>>>>: __unwrap_range(__first: Self, __last: Self) -> PairStringHashValueTypeHashMapIteratorString = __unwrap_range::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeCounter>>>, __hash_map_iterator<__hash_iterator<Ptr<HashNodeCounter>>>, UnwrapIterImplFalse<__hash_map_iterator<__hash_iterator<Ptr<HashNodeCounter>>>>>);
rt::forward!(MapIteratorU32U32 as UnwrapRange<MapIteratorU32U32>: __unwrap_range(__first: Self, __last: Self) -> pair<MapIteratorU32U32, MapIteratorU32U32> = __unwrap_range::<MapIteratorU32U32, MapIteratorU32U32, UnwrapIterImplFalse<MapIteratorU32U32>>);
rt::forward!(__tree_const_iterator<i32, Ptr<__tree_node_2<i32>>> as UnwrapRange<__tree_const_iterator<i32, Ptr<__tree_node_2<i32>>>>: __unwrap_range(__first: Self, __last: Self) -> PairI32TreeConstIteratorI32 = __unwrap_range::<__tree_const_iterator<i32, Ptr<__tree_node_2<i32>>>, __tree_const_iterator<i32, Ptr<__tree_node_2<i32>>>, UnwrapIterImplFalse<__tree_const_iterator<i32, Ptr<__tree_node_2<i32>>>>>);

impl<T: Copy> UnwrapRange<Ptr<T>> for __wrap_iter<Ptr<T>> {
    #[inline(always)]
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<Ptr<T>, Ptr<T>> {
        __unwrap_range::<__wrap_iter<Ptr<T>>, Ptr<T>, __unwrap_iter_impl<__wrap_iter<Ptr<T>>>>(__first, __last)
    }
}

impl<T: Copy> UnwrapRange<move_iterator<__wrap_iter<Ptr<T>>>> for move_iterator<__wrap_iter<Ptr<T>>> {
    #[inline(always)]
    unsafe fn __unwrap_range(
        __first: Self,
        __last: Self,
    ) -> pair<move_iterator<__wrap_iter<Ptr<T>>>, move_iterator<__wrap_iter<Ptr<T>>>> {
        __unwrap_range::<
            move_iterator<__wrap_iter<Ptr<T>>>,
            move_iterator<__wrap_iter<Ptr<T>>>,
            UnwrapIterImplFalse<move_iterator<__wrap_iter<Ptr<T>>>>,
        >(__first, __last)
    }
}

impl<T: Copy> UnwrapRange<reverse_iterator<T>> for reverse_iterator<T> {
    #[inline(always)]
    unsafe fn __unwrap_range(__first: Self, __last: Self) -> pair<reverse_iterator<T>, reverse_iterator<T>> {
        __unwrap_range::<reverse_iterator<T>, reverse_iterator<T>, UnwrapIterImplFalse<reverse_iterator<T>>>(
            __first, __last,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SparseBitVectorIterator as UnwrapRange<SparseBitVectorIterator>: __unwrap_range(__first: Self, __last: Self) -> pair<SparseBitVectorIterator, SparseBitVectorIterator> = __unwrap_range::<SparseBitVectorIterator, SparseBitVectorIterator, UnwrapIterImplFalse<SparseBitVectorIterator>>);

#[inline]
pub unsafe fn __rewrap_range<_Sent: Copy, _Unwrapped: Copy, T: Copy>(__orig_iter: _Sent, __iter: _Unwrapped) -> _Sent
where
    T: Rewrap<_Sent, _Unwrapped>,
{
    __rewrap_iter::<_, _, T>(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __upper_bound<_Tp: Copy, T: Copy, U: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __value: Ptr<_Tp>,
    __comp: Ptr<U>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<T>>
where
    Ptr<U>: InvokeOnAddedClosure<_Tp, T, Ptr<_Tp>, Ptr<T>>,
{
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if <Ptr<U> as InvokeOnAddedClosure<_Tp, T, Ptr<_Tp>, Ptr<T>>>::__invoke(
            __comp,
            *__value,
            *__invoke_identity(*__proj, mid.deref()),
        ) {
            len = half_len;
        } else {
            __first = *mid.inc();
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_ref_pair<T: Copy, U: Copy, V: Copy>(
    mut __first: __wrap_iter<Ptr<pair<T, U>>>,
    __last: __wrap_iter<Ptr<pair<T, U>>>,
    __value: Ptr<pair<T, U>>,
    __comp: Ptr<V>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<pair<T, U>>>
where
    Ptr<V>: InvokeU8<pair<T, U>, pair<T, U>, Ptr<pair<T, U>>, Ptr<pair<T, U>>>,
{
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if <Ptr<V> as InvokeU8<pair<T, U>, pair<T, U>, Ptr<pair<T, U>>, Ptr<pair<T, U>>>>::__invoke(
            __comp,
            __value,
            __invoke_identity(*__proj, mid.deref()),
        ) {
            len = half_len;
        } else {
            __first = *mid.inc();
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_ptr<_Tp: Copy, T: Copy>(
    mut __first: Ptr<T>,
    __last: Ptr<T>,
    __value: Ptr<_Tp>,
    __comp: impl Fn(_Tp, T) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> Ptr<T>
where
    _Tp: InvokeTargetFlagEntry<T, Ptr<_Tp>, Ptr<T>>,
{
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if <_Tp as InvokeTargetFlagEntry<T, Ptr<_Tp>, Ptr<T>>>::__invoke(
            __comp,
            *__value,
            *__invoke_identity(*__proj, mid),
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

#[inline]
pub unsafe fn __upper_bound_ref_ptr<_Tp: Copy, T: Copy>(
    mut __first: Ptr<_Tp>,
    __last: Ptr<_Tp>,
    __value: Ptr<_Tp>,
    __comp: Ptr<T>,
    __proj: Ptr<__identity>,
) -> Ptr<_Tp>
where
    Ptr<T>: InvokeFlushNodesToBlockClosure<_Tp, Ptr<_Tp>>,
{
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if <Ptr<T> as InvokeFlushNodesToBlockClosure<_Tp, Ptr<_Tp>>>::__invoke(
            __comp,
            *__value,
            *__invoke_identity(*__proj, mid),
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

#[inline]
pub unsafe fn __upper_bound_wrap_iter_2<_Tp: Copy, T: Copy>(
    mut __first: __wrap_iter<Ptr<T>>,
    __last: __wrap_iter<Ptr<T>>,
    __value: Ptr<_Tp>,
    __comp: impl Fn(_Tp, T) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<T>>
where
    _Tp: InvokeTargetFlagEntry<T, Ptr<_Tp>, Ptr<T>>,
{
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if <_Tp as InvokeTargetFlagEntry<T, Ptr<_Tp>, Ptr<T>>>::__invoke(
            __comp,
            *__value,
            *__invoke_identity(*__proj, mid.deref()),
        ) {
            len = half_len;
        } else {
            __first = *mid.inc();
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __upper_bound_stable_sort_closure<T: Copy>(
    mut __first: Ptr<Ptr<Tree>>,
    __last: Ptr<Ptr<Tree>>,
    __value: Ptr<Ptr<Tree>>,
    __comp: Ptr<StableSortClosure<T>>,
    __proj: Ptr<__identity>,
) -> Ptr<Ptr<Tree>>
where
    StableSortClosure<T>: CallWithValueAndValue,
{
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if __invoke_stable_sort_closure(__comp, __value, __invoke_identity(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_wrap_iter<_Tp: Copy>(
    mut __first: __wrap_iter<Ptr<_Tp>>,
    __last: __wrap_iter<Ptr<_Tp>>,
    __value: Ptr<_Tp>,
    __comp: Ptr<LessVoid>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<_Tp>>
where
    LessVoid: CallWithLhs<_Tp, _Tp>,
{
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if __invoke_void(*__comp, *__value, *__invoke_identity(*__proj, mid.deref())) {
            len = half_len;
        } else {
            __first = *mid.inc();
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_2<_Compare: Copy, _Tp: Copy>(
    mut __first: Ptr<_Tp>,
    __last: Ptr<_Tp>,
    __value: Ptr<_Tp>,
    __comp: Ptr<_Compare>,
    __proj: Ptr<__identity>,
) -> Ptr<_Tp>
where
    _Compare:
        InvokeGetArgumentValuesAsTupleClosure<_Tp, _Tp, bool, Ptr<_Compare>, Ptr<_Tp>, Ptr<_Tp>, (), 0, 0, 0, 0, 0, 0>,
{
    let mut len = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if <_Compare as InvokeGetArgumentValuesAsTupleClosure<
            _Tp,
            _Tp,
            bool,
            Ptr<_Compare>,
            Ptr<_Tp>,
            Ptr<_Tp>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
        >>::__invoke(*__comp, *__value, *__invoke_identity(*__proj, mid))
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

impl<_Tp: Copy, U: Copy, T: Copy> UpperBound<_Tp, U> for __wrap_iter<Ptr<T>>
where
    Ptr<U>: InvokeOnAddedClosure<_Tp, T, Ptr<_Tp>, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __upper_bound(
        __first: Self,
        __last: Self,
        __value: Ptr<_Tp>,
        __comp: Ptr<U>,
        __proj: Ptr<__identity>,
    ) -> Self {
        __upper_bound::<_Tp, T, U>(__first, __last, __value, __comp, __proj)
    }
}

impl<_Tp: Copy, T: Copy> UpperBoundLiveRange<_Tp, T> for Ptr<T>
where
    _Tp: InvokeTargetFlagEntry<T, Ptr<_Tp>, Self>,
{
    #[inline(always)]
    unsafe fn __upper_bound(
        __first: Self,
        __last: Self,
        __value: Ptr<_Tp>,
        __comp: impl Fn(_Tp, T) -> bool + Copy,
        __proj: Ptr<__identity>,
    ) -> Self {
        __upper_bound_ptr::<_Tp, T>(__first, __last, __value, __comp, __proj)
    }
}

impl<_Tp: Copy, T: Copy> UpperBoundLiveRange<_Tp, T> for __wrap_iter<Ptr<T>>
where
    _Tp: InvokeTargetFlagEntry<T, Ptr<_Tp>, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __upper_bound(
        __first: Self,
        __last: Self,
        __value: Ptr<_Tp>,
        __comp: impl Fn(_Tp, T) -> bool + Copy,
        __proj: Ptr<__identity>,
    ) -> Self {
        __upper_bound_wrap_iter_2::<_Tp, T>(__first, __last, __value, __comp, __proj)
    }
}

impl<_Tp: Copy, _Compare: Copy> UpperBound<_Tp, _Compare> for Ptr<_Tp>
where
    _Compare: InvokeGetArgumentValuesAsTupleClosure<_Tp, _Tp, bool, Ptr<_Compare>, Self, Self, (), 0, 0, 0, 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn __upper_bound(
        __first: Self,
        __last: Self,
        __value: Self,
        __comp: Ptr<_Compare>,
        __proj: Ptr<__identity>,
    ) -> Self {
        __upper_bound_2::<_Compare, _Tp>(__first, __last, __value, __comp, __proj)
    }
}

pub trait UpperBound<_Tp, T>: Sized {
    unsafe fn __upper_bound(
        __first: Self,
        __last: Self,
        __value: Ptr<_Tp>,
        __comp: Ptr<T>,
        __proj: Ptr<__identity>,
    ) -> Self;
}

pub trait UpperBoundLiveRange<_Tp, T>: Sized {
    unsafe fn __upper_bound(
        __first: Self,
        __last: Self,
        __value: Ptr<_Tp>,
        __comp: impl Fn(_Tp, T) -> bool + Copy,
        __proj: Ptr<__identity>,
    ) -> Self;
}

#[inline]
pub unsafe fn upper_bound_2<_ForwardIterator: Copy, _Tp: Copy, _Compare: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: Ptr<_Tp>,
    mut __comp: _Compare,
) -> _ForwardIterator
where
    _ForwardIterator: UpperBound<_Tp, _Compare>,
{
    <_ForwardIterator as UpperBound<_Tp, _Compare>>::__upper_bound(
        __first,
        __last,
        __value,
        __comp.p(),
        Ptr::to(&mut rt::zeroed!(__identity)),
    )
}

#[inline]
pub unsafe fn upper_bound<_ForwardIterator: Copy, _Tp: Copy, T: Copy>(
    __first: _ForwardIterator,
    __last: _ForwardIterator,
    __value: Ptr<_Tp>,
    __comp: impl Fn(_Tp, T) -> bool + Copy,
) -> _ForwardIterator
where
    _ForwardIterator: UpperBoundLiveRange<_Tp, T>,
{
    <_ForwardIterator as UpperBoundLiveRange<_Tp, T>>::__upper_bound(
        __first,
        __last,
        __value,
        __comp,
        Ptr::to(&mut rt::zeroed!(__identity)),
    )
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/algorithm.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
