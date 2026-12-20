//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::include::v8_platform::TaskRunner;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, strong_ordering,
};
use crate::lib::__compare::synth_three_way::{Lambda, __synth_three_way_};
use crate::lib::__functional::hash::__Cr_hash_27b25;
use crate::lib::__functional::operations::{__Cr_equal_to_7c429, __Cr_less_755af};
use crate::lib::__hash_table::{
    __hash_const_iterator, __hash_iterator, __hash_iterator_0631, __hash_iterator_0c20, __hash_iterator_677f,
    __hash_iterator_8302, __hash_iterator_d41a, __hash_node, __hash_node_08ec, __hash_node_18d6, __hash_node_3a4c,
    __hash_node_425e, __hash_node_4e92, __hash_node_54df, __hash_node_5bed, __hash_node_5cec, __hash_node_6bfd,
    __hash_node_7511, __hash_node_7615, __hash_node_9506, __hash_node_9648, __hash_node_98e3, __hash_node_b13c,
    __hash_node_bd3b, __hash_node_c957, __hash_node_d24d, __hash_node_d669, __hash_node_e3c2, __hash_node_f514,
    __hash_node_string_void_ptr,
};
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_Task_abff1, unique_ptr_SyncPointState,
    unique_ptr_i8_array, unique_ptr_vector_i32,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_16ad7, __tree_const_iterator, __tree_iterator, __tree_iterator_0c80, __tree_iterator_21be,
    __tree_iterator_398c, __tree_iterator_470e, __tree_iterator_5588, __tree_iterator_730f, __tree_iterator_8063,
    __tree_iterator_846b, __tree_iterator_8c32, __tree_iterator_8f1b, __tree_iterator_988f, __tree_iterator_a414,
    __tree_iterator_a890, __tree_iterator_af2b, __tree_iterator_c9f6, __tree_iterator_ce59,
};
use crate::lib::__utility::integer_sequence::{
    __integer_sequence_usize, __integer_sequence_usize_0, __integer_sequence_usize_0_1,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType, vector__ConstructTransaction, vector_i32, vector_u16};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::{__Cr_map_a2b55, __map_const_iterator, __map_iterator, map_string_usize};
use crate::lib::set::set;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::{basic_string, swap_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_c4d50};
use crate::lib::unordered_map::{__Cr_unordered_map_1adad, __hash_map_iterator};
use crate::opaque::{
    ByteSizeTag, HeapObjectSizeTag, JSDispatchHandleAliasTag, SharedFlagTag, __hash_value_type, __value_type,
};
use crate::src::base::platform::time::TimeTicks;
use crate::src::common::globals::WasmCodePointer;
use crate::src::wasm::wasm_constants::SectionCode;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type, map_slot_type_string_pair_fn_fn,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::NonIterableBitMask;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    FindInfo, container_internal_raw_hash_set_iterator_4711d,
};
#[cfg(feature = "benchmarks")]
use crate::lib::__tree::{__tree_iterator_5fba, __tree_iterator_c21f};
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;
#[cfg(feature = "cctest")]
use crate::lib::__tree::{__tree_iterator_5673, __tree_iterator_72c6, __tree_iterator_7aa8};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::{CcTest, StreamerThread_StartThreadForTaskAndJoin_Lambda};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolInfo;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_sampler_api::SamplingTestHelper_CodeEventEntry;
#[cfg(feature = "debug_helper")]
use crate::lib::__vector::vector::vector_unique_ptr_ObjectProperty;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{BindingInfo, Builder_Slot};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::SelectorRegistry_Entry;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Expression, Node, Statement};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Scope;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::Generator;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generators::GenIntlOps_Enum;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::Action;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::lib::__hash_table::__hash_iterator_a5f8;
#[cfg(feature = "redline")]
use crate::lib::__tree::{__tree_iterator_25f7, __tree_iterator_3fdf, __tree_iterator_d14f};
#[cfg(feature = "redline")]
use crate::lib::__vector::vector::vector_Hit;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy_string_view_Binding_ptr;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_string_view_Binding_ptr;
#[cfg(feature = "shell")]
use crate::lib::__hash_table::{__hash_iterator_9f7a, __hash_iterator_d1f7, __hash_node_shared_ptr_Worker_void_ptr};
#[cfg(feature = "shell")]
use crate::lib::__tree::{__tree_iterator_3784, __tree_iterator_a665, __tree_iterator_c53f};
#[cfg(feature = "shell")]
use crate::src::d8::d8::Worker;
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTasksPlatform_DelayedTaskRunner;
#[cfg(feature = "testing")]
use crate::lib::__hash_table::{__hash_iterator_56b9, __hash_node_06fd};
#[cfg(feature = "testing")]
use crate::lib::__tree::__tree_iterator_eaa4;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "testing")]
use crate::test_::inspector::task_runner::TaskRunner_GetNext_Lambda;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestInfo, TestSuite};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, PolymorphicMatcher};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;
#[cfg(feature = "torque_base")]
use crate::lib::__hash_table::{
    __hash_node_0053, __hash_node_0906, __hash_node_0f90, __hash_node_2dd3, __hash_node_30c1, __hash_node_3120,
    __hash_node_57fd, __hash_node_f7c6,
};
#[cfg(feature = "torque_base")]
use crate::lib::__memory::unique_ptr::unique_ptr_InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::lib::__tree::{
    __Cr___tree_iterator_0cf1_e0cf1, __tree_iterator_1821, __tree_iterator_29fc, __tree_iterator_3813,
    __tree_iterator_9871, __tree_iterator_9fe8, __tree_iterator_bffd, __tree_iterator_e890, __tree_iterator_f613,
};
#[cfg(feature = "torque_base")]
use crate::lib::__vector::vector::{vector_Declarable_ptr, vector_const_ExternMacro_ptr, vector_const_Type_ptr};
#[cfg(feature = "torque_base")]
use crate::lib::map::{JsonObject, map_string_SourcePosition};
#[cfg(feature = "torque_base")]
use crate::lib::set::set_const_Item_ptr;
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{AnnotationParameter, BitFieldStructDeclaration};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{ExternMacro, GenericCallable};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Symbol;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::message::{PublishDiagnosticsParams, Request};
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{LineAndColumn, SourceId};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{AggregateType, ClassType, VisitResult};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphTest_ExportSnapshot;
#[cfg(feature = "unittests")]
use crate::imports::Json_dtor_2e845;
#[cfg(feature = "unittests")]
use crate::lib::__hash_table::__hash_iterator_17f6;
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_Entry, unique_ptr_GcHistogram, unique_ptr_MoveOnlyAny, unique_ptr_TestObject,
};
#[cfg(feature = "unittests")]
use crate::lib::__tree::{
    __tree_iterator_00d9, __tree_iterator_03f3, __tree_iterator_1ae8, __tree_iterator_35ef, __tree_iterator_5292,
    __tree_iterator_5447, __tree_iterator_7924, __tree_iterator_9bf2, __tree_iterator_a877, __tree_iterator_ae44,
    __tree_iterator_b035, __tree_iterator_b2cb, __tree_iterator_e4d2,
};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::{vector_1b15, vector_1f53, vector_ASTNode_ptr, vector_unique_ptr_InfiniteLooperThread};
#[cfg(feature = "unittests")]
use crate::lib::list::{list_CopyableAny, list_c801, list_tuple_string_CopyableAny};
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{tuple_f893, tuple_fff1, tuple_fn_ref_fn_ref};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CapturedOperation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData, SnapshotTableTest_KeyData_Test_TestBody_Data,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::list_24c3;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{get_0_fn_ref_fn_ref, get_1_fn_ref_fn_ref};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::variant_09ab;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher_string;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::concurrent_allocation_unittest::ConcurrentBlackAllocationThread_Run_Lambda;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::local_handles_unittest::LocalHandlesThread_Run_Lambda;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::persistent_handles_unittest::PersistentHandlesThread_Run_Lambda;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{MockAvailableExpression, MockNodeInfo};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy_FastTypeIdType_fn, FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny,
};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type_FastTypeIdType_fn, map_slot_type_string_unique_ptr_MoveOnlyAny,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFA_State;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter_Info;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::sparse_array::SparseArray_IndexValue;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
#[cfg(feature = "v8")]
use crate::include::cppgc::liveness_broker::LivenessBroker;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::cppgc::trace_trait::TraceDescriptor;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::BackingStore;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_function::Function;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::V8StackTraceId;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalUnchecked, LocalVector};
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::{Global, Persistent};
#[cfg(feature = "v8")]
use crate::include::v8_profiler::{EmbedderGraph, EmbedderGraph_Node_Detachedness};
#[cfg(feature = "v8")]
use crate::include::v8_promise::Promise;
#[cfg(feature = "v8")]
use crate::include::v8_script::Module;
#[cfg(feature = "v8")]
use crate::include::v8_template::ObjectTemplate;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::WasmStreaming;
#[cfg(feature = "v8")]
use crate::lib::__bit_reference::__bit_iterator;
#[cfg(feature = "v8")]
use crate::lib::__hash_table::{
    __hash_iterator_0910, __hash_iterator_0e43, __hash_iterator_1be2, __hash_iterator_2436, __hash_iterator_28a9,
    __hash_iterator_535a, __hash_iterator_621f, __hash_iterator_65d5, __hash_iterator_7535, __hash_iterator_846e,
    __hash_iterator_b055, __hash_iterator_b114, __hash_iterator_b36f, __hash_iterator_b9d3, __hash_iterator_ba9d,
    __hash_iterator_cd8d, __hash_iterator_d6f5, __hash_iterator_e3ed, __hash_iterator_ffdf, __hash_node_013d,
    __hash_node_057e, __hash_node_0605, __hash_node_0ddd, __hash_node_0e35, __hash_node_105c, __hash_node_1443,
    __hash_node_1ab5, __hash_node_29fa, __hash_node_2e31, __hash_node_2ed0, __hash_node_301c, __hash_node_3bf9,
    __hash_node_3fde, __hash_node_4254, __hash_node_4776, __hash_node_4798, __hash_node_4a64, __hash_node_4a94,
    __hash_node_4d2b, __hash_node_5227, __hash_node_54bb, __hash_node_5591, __hash_node_55d5, __hash_node_5af7,
    __hash_node_604b, __hash_node_6213, __hash_node_639c, __hash_node_63f1, __hash_node_63ff, __hash_node_65cb,
    __hash_node_67c9, __hash_node_6e32, __hash_node_6f99, __hash_node_7449, __hash_node_7906, __hash_node_7c43,
    __hash_node_7c4a, __hash_node_7fb2, __hash_node_8ab7, __hash_node_8afb, __hash_node_8ce2, __hash_node_8e58,
    __hash_node_9076, __hash_node_9117, __hash_node_911d, __hash_node_922c, __hash_node_92b2, __hash_node_9a30,
    __hash_node_9a32, __hash_node_9eb7, __hash_node_Handle_HeapObject_void_ptr, __hash_node_Handle_Module_void_ptr,
    __hash_node_Handle_String__void_ptr, __hash_node_Tagged_SourceTextModule_void_ptr, __hash_node_a67a,
    __hash_node_a6ad, __hash_node_a7c8, __hash_node_a7e2, __hash_node_aab3, __hash_node_ab28, __hash_node_ada3,
    __hash_node_b561, __hash_node_b5c9, __hash_node_b6b4, __hash_node_b983, __hash_node_baea, __hash_node_bd3e,
    __hash_node_be0e, __hash_node_c253, __hash_node_c54d, __hash_node_c5af, __hash_node_d457, __hash_node_d494,
    __hash_node_d8d5, __hash_node_d9d0, __hash_node_df8d, __hash_node_e118, __hash_node_e137, __hash_node_e151,
    __hash_node_e6c1, __hash_node_e6e8, __hash_node_eaaf, __hash_node_ebb4, __hash_node_f2e5, __hash_node_f43b,
    __hash_node_f869,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_BackingStore_43bf7, unique_ptr_Calendar, unique_ptr_DateTimePatternGenerator,
    unique_ptr_DomainDispatcher, unique_ptr_LogCodesTask, unique_ptr_NativeModuleInfo, unique_ptr_SimpleDateFormat,
    unique_ptr_TypedSlots, unique_ptr_V8ConsoleMessageStorage, unique_ptr_b4f2,
};
#[cfg(feature = "v8")]
use crate::lib::__optional::optional::__optional_move_base_4c2e;
#[cfg(feature = "v8")]
use crate::lib::__tree::{
    __tree_const_iterator_ff28, __tree_iterator_00b2, __tree_iterator_02cb, __tree_iterator_0811, __tree_iterator_0d40,
    __tree_iterator_145d, __tree_iterator_178d, __tree_iterator_1ac4, __tree_iterator_1b75, __tree_iterator_1fab,
    __tree_iterator_2192, __tree_iterator_26cf, __tree_iterator_2812, __tree_iterator_2d6a, __tree_iterator_2e03,
    __tree_iterator_2f82, __tree_iterator_2f8d, __tree_iterator_317c, __tree_iterator_3734, __tree_iterator_3dda,
    __tree_iterator_401f, __tree_iterator_41b7, __tree_iterator_423b, __tree_iterator_42b5, __tree_iterator_432a,
    __tree_iterator_4424, __tree_iterator_4a4b, __tree_iterator_4a96, __tree_iterator_4bc5, __tree_iterator_547e,
    __tree_iterator_58a7, __tree_iterator_5a2f, __tree_iterator_5bfd, __tree_iterator_5d2e, __tree_iterator_5d4c,
    __tree_iterator_5dd4, __tree_iterator_6757, __tree_iterator_678a, __tree_iterator_6932, __tree_iterator_6baa,
    __tree_iterator_6c58, __tree_iterator_7c45, __tree_iterator_7e95, __tree_iterator_7fcd, __tree_iterator_8364,
    __tree_iterator_85ef, __tree_iterator_8a06, __tree_iterator_8dfa, __tree_iterator_8fad, __tree_iterator_8fbc,
    __tree_iterator_914e, __tree_iterator_a274, __tree_iterator_a2d3, __tree_iterator_a3f4, __tree_iterator_a60a,
    __tree_iterator_a6cd, __tree_iterator_a7fc, __tree_iterator_a99e, __tree_iterator_acd4, __tree_iterator_aebf,
    __tree_iterator_b17b, __tree_iterator_bdb7, __tree_iterator_c475, __tree_iterator_cf5f, __tree_iterator_d05c,
    __tree_iterator_d060, __tree_iterator_d174, __tree_iterator_d404, __tree_iterator_d4f2, __tree_iterator_d7c6,
    __tree_iterator_d8a4, __tree_iterator_e0cb, __tree_iterator_e782, __tree_iterator_e799, __tree_iterator_e836,
    __tree_iterator_e863, __tree_iterator_e97e, __tree_iterator_f0f7, __tree_iterator_f541, __tree_iterator_f7aa,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{vector_Flag_ptr, vector_PooledPage, vector_PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector_bool::vector_bool;
#[cfg(feature = "v8")]
use crate::lib::regex::sub_match;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
#[cfg(feature = "v8")]
use crate::lib::variant::{variant_ExitCodeT_SignalT, variant_i8_ElementOfImplCorpusType};
#[cfg(feature = "v8")]
use crate::src::ast::ast::{ClassLiteralProperty, Literal, ObjectLiteralProperty};
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::AstNodeSourceRanges;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::{
    SmallVector_Tagged_HeapObject_1, SmallVector_u8_8, base_SmallVector_fb147, base_kInlineSize_ff5f3,
};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
#[cfg(feature = "v8")]
use crate::src::codegen::bailout_reason::BailoutReason;
#[cfg(feature = "v8")]
use crate::src::codegen::external_reference::ExternalReference;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::codegen::signature::Signature;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::{BoolT, Int32T, IntPtrT, RawPtrT, TNode, TNode_Number, Uint32T, UintPtrT};
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::common::message_template::MessageTemplate;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{Instruction, InstructionOperand, ParallelMove, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::jump_threading::GapJumpRecord_Record;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, PendingAssessment};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::simd_shuffle::SimdShuffle_CanonicalShuffle;
#[cfg(feature = "v8")]
use crate::src::compiler::branch_elimination::BranchCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssembler_CheckedNode;
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::compiler_PersistentMap_7e2e3;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, None_, OpIndex, V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    BaseData, KeyData, MapMaskAndOr, MemoryAddress, OffsetListTraits,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, EffectHandler, Operation, Simd128ShuffleOp, SwitchOp_Case, VariableData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable, SparseOpIndexSideTable};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, NoKeyData, SnapshotTableKey, SnapshotTableKey_0019, SnapshotTable_MaybeSnapshot, SnapshotTable_Snapshot,
    SnapshotTable_SnapshotData, turboshaft_SnapshotTableEntry_0c7b9, turboshaft_SnapshotTableEntry_13633,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::{
    StringEscapeAnalysisReducer_6c3f_Deduplicator, StringEscapeAnalysisReducer_6c3f_ElidedStringPart,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{PackNode, ShufflePackNode};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::DemandedBytes;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_compiler_definitions::BoundsCheckResult;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::diagnostics::compilation_statistics::{
    CompilationStatistics_OrderedStats, CompilationStatistics_PhaseStats,
};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::execution::local_isolate::LocalIsolate;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, DirectHandleVector, Handle};
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle};
#[cfg(feature = "v8")]
use crate::src::heap::collection_barrier::CollectionBarrier_AwaitCollectionBackground_Lambda;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_snapshot::CppGraphBuilderImpl_WrapperInfo;
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::{
    LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda, LocalHeap_ExecuteWhileParked_Lambda,
};
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::FieldStatsCollector_JSObjectFieldStats;
#[cfg(feature = "v8")]
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::heap::parked_scope::{
    ParkedMutexGuardIf_ctor_Lambda, ParkedMutexGuard_ctor_Lambda, ParkingSemaphore_ParkedWait_Lambda,
    ParkingThread_ParkedJoinAll_Lambda, ParkingThread_ParkedJoin_Lambda,
};
#[cfg(feature = "v8")]
use crate::src::heap::safepoint::{GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392, IsolateSafepoint_LockMutex_Lambda};
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::InjectedScript;
#[cfg(feature = "v8")]
use crate::src::inspector::inspected_context::InspectedContext;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger::V8Debugger_CachedStackFrameKey;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_flags_and_tokens::TestTypeOfFlags_LiteralFlag;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_generator::Accessors;
#[cfg(feature = "v8")]
use crate::src::interpreter::interpreter::InterpreterCompilationJob_ExecuteJobImpl_Lambda;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner, DefaultForegroundTaskRunner_Nestability,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevGraphBuilder_MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller_NodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertInt32, AssertPeeled,
    AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation, BigIntCompare, BigIntNegate,
    BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue,
    BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare,
    BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver, BranchIfReferenceEqual,
    BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds, BranchIfUint32Compare,
    BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt, Call, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
    CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike, CallWithSpread,
    ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64, ChangeIntPtrToFloat64,
    ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckCacheIndicesNotCleared, CheckConstructResult,
    CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi, CheckFloat64SameValue,
    CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined, CheckHomomorphicMap,
    CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi, CheckJSDataViewBounds,
    CheckJSReceiverOrNullOrUndefined, CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNotHole, CheckNotUndefined, CheckNumber, CheckSmi,
    CheckString, CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckTypedArrayBounds,
    CheckTypedArrayValid, CheckUint32IsSmi, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString,
    CheckedFloat64ToInt32, CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32, CheckedHoleyFloat64ToFloat64,
    CheckedHoleyFloat64ToInt32, CheckedHoleyFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32,
    CheckedIntPtrToInt32, CheckedIntPtrToUint32, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedObjectToIndex, CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32,
    CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, ConsStringMap, ConstantGapMove, Construct,
    ConstructForwardVarargs, ConstructWithSpread, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral,
    CreateClosure, CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral,
    CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric,
    DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame, EnsureWritableFastElements, ExtendPropertiesBackingStore,
    FastCreateClosure, Float64Abs, Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros,
    Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min,
    Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64SameValue,
    Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString,
    Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare, FulfillPromise, FunctionEntryStackCheck, GapMove,
    GeneratorRestoreRegister, GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr,
    GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan,
    GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus,
    GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual,
    GenericSubtract, GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue,
    GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr,
    Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow,
    Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow,
    Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft,
    Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber,
    Int32ToString, Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop,
    LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, NodeBase,
    NumberToString, ObjectIsArray, Phi, ProcessWasmArgument, PropertyKey, ReduceInterruptBudgetForLoop,
    ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return, ReturnedValue, RootConstant,
    SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric, SetPendingMessage, SetPrototypeHas,
    SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier, StoreDoubleConstantTypedArrayElement,
    StoreDoubleDataViewElement, StoreDoubleTypedArrayElement, StoreFixedArrayElementNoWriteBarrier,
    StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement, StoreFixedDoubleArrayHole,
    StoreFixedHoleyDoubleArrayElement, StoreFloat64, StoreFloat64ContextCell, StoreGlobal, StoreInArrayLiteralGeneric,
    StoreInt32, StoreInt32ContextCell, StoreInt32DataViewElement, StoreIntConstantTypedArrayElement,
    StoreIntTypedArrayElement, StoreMap, StoreSmiContextCell, StoreTaggedFieldNoWriteBarrier,
    StoreTaggedFieldWithWriteBarrier, StoreTrustedPointerFieldWithWriteBarrier, StringAt, StringConcat, StringEqual,
    StringIndexOf, StringLength, StringLocaleCompareIntl, StringSlice, StringSubstring, Switch,
    TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual, TestInstanceOf, TestTypeOf,
    TestUndetectable, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, ToName,
    ToNumberOrNumeric, ToObject, ToString, TransitionAndStoreArrayElement, TransitionElementsKind,
    TransitionElementsKindOrCheckMap, Trap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnsafeFloat64ToHoleyFloat64, UnsafeFloat64ToInt32,
    UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper,
    UpdateJSArrayLength, ValueNode, VirtualObject, WeakMapPrototypeGet,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_kna_map::{KnaMap_i32_i32_4, KnaMap_iterator, maglev_KnaMap_0a1cf};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects_AvailableExpression, NodeInfo};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{ReduceResult, SubgraphBase_Variable};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::RegallocBlockInfo_RegallocLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::cell::Cell;
#[cfg(feature = "v8")]
use crate::src::objects::code::{Code, GcSafeCode};
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array_base::FixedArrayBase;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
#[cfg(feature = "v8")]
use crate::src::objects::hash_table::{EphemeronHashTable, ObjectTwoHashTable};
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
#[cfg(feature = "v8")]
use crate::src::objects::js_function::JSFunction;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::{JSDate, JSMessageObject, JSObject};
#[cfg(feature = "v8")]
use crate::src::objects::js_regexp::{AtomRegExpData, IrRegExpData, JSRegExp};
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::microtask::Microtask;
#[cfg(feature = "v8")]
use crate::src::objects::module::Module_InState_SourceTextModule_5_6;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::{Boolean, Null, True, Undefined};
#[cfg(feature = "v8")]
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet};
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::slots::UnalignedSlot;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{SourceTextModule, UnorderedStringSet};
#[cfg(feature = "v8")]
use crate::src::objects::string::{ExternalOneByteString, ExternalTwoByteString, String_};
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_351e1, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
#[cfg(feature = "v8")]
use crate::src::objects::union::Union_JSObject_bc8a;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser_ParseOnBackground_Lambda;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner::Scanner_Location;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, CharacterRange, Tree};
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test::__RT_impl_Runtime_WaitUntilBlocked_Lambda;
#[cfg(feature = "v8")]
use crate::src::sandbox::compactible_external_entity_table::CompactibleExternalEntityTable_d881_CompactionResult;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::sandbox_malloc::SandboxFreeDeleter;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::{SegmentedTable_FreelistHead, SegmentedTable_Segment};
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::snapshot::deserializer::Deserializer_UnresolvedForwardRef;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::InliningTree;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::CompilationPhase;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_BlockPhis;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{
    NativeModule, NativeModule_JumpTablesRef, UnpublishedWasmCode, WasmCode, WasmCode_Kind,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{AdaptiveMap, WasmExport, WasmModuleSignatureStorage, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone::{Zone, ZoneObject};
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{
    ZoneVector, ZoneVector_pair_Phi_ptr_Key, ZoneVector_pair_Variable_OpIndex, internal_ZoneMap_b5bd3,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy_string_HeapEntry_ptr, FlatHashMapPolicy_string_pair_fn_fn, FlatHashMapPolicy_u32_Snapshot,
    FlatHashMapPolicy_usize_Handle_HeapNumber, container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4,
    container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    flat_hash_set_i32_Hash_i32_e113, flat_hash_set_string_view_8258,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    container_internal_map_slot_type_i32_GapMoveTargets_701de, map_slot_type_string_HeapEntry_ptr,
    map_slot_type_u32_Snapshot, map_slot_type_usize_Handle_HeapNumber,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair<_T1, _T2> {
    pub first: _T1,
    pub second: _T2,
}

#[cfg(feature = "benchmarks")]
pub type pair_6126 = pair<*mut WrapperTypeInfo, Global<ObjectTemplate>>;

#[cfg(feature = "v8")]
impl<_T1: Copy, T: Copy> pair<_T1, Global<T>> {
    #[inline]
    pub unsafe fn __Cr_dtor_b03bf(this: *mut Self) { Global::<T>::dtor(&raw mut (*this).second); }
}

#[cfg(feature = "unittests")]
pub type pair_FastTypeIdType_fn =
    pair<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>;

pub type pair_FindInfo_687e = pair<FindInfo, NonIterableBitMask<u32, 16>>;

#[cfg(feature = "v8")]
pub type pair_2de6 = pair<*mut map_slot_type<*const HeapObjectHeader, TraceDescriptor>, bool>;

#[cfg(feature = "v8")]
pub type pair_4044 = pair<*mut map_slot_type<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>, bool>;

#[cfg(feature = "v8")]
pub type pair_6be4 = pair<*mut map_slot_type<*const HeapObjectHeader, *mut HeapEntry>, bool>;

#[cfg(feature = "redline")]
pub type pair_9287 = pair<*mut map_slot_type<*const Node, *mut Node>, bool>;

#[cfg(feature = "v8")]
pub type pair_30bf = pair<*mut map_slot_type<*const AstRawString, i32>, bool>;

#[cfg(feature = "v8")]
pub type pair_21d0 = pair<*mut map_slot_type<*const Instruction, SourcePosition>, bool>;

#[cfg(feature = "v8")]
pub type pair_f170 = pair<*mut map_slot_type<*const AllocateOp, *const AllocateOp>, bool>;

#[cfg(feature = "v8")]
pub type pair_3ed8 = pair<*mut map_slot_type<*const AllocateOp, u32>, bool>;

#[cfg(feature = "v8")]
pub type pair_1a51 = pair<*mut map_slot_type<*const BasicBlock, *const BasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type pair_4de4 = pair<*mut map_slot_type<*const NodeBase, MaglevGraphLabeller_NodeInfo>, bool>;

#[cfg(feature = "v8")]
pub type pair_2a25 = pair<*mut map_slot_type<*mut BasePage, isize>, bool>;

pub type pair_map_slot_type_i32_i32_ptr_bool = pair<*mut map_slot_type<i32, i32>, bool>;

#[cfg(feature = "unittests")]
pub type pair_fec9 = pair<*mut map_slot_type<i32, vector_ASTNode_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_8bfa = pair<*mut map_slot_type<i32, *mut HeapEntry>, bool>;

#[cfg(feature = "v8")]
pub type pair_39f5 = pair<*mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>, bool>;

#[cfg(feature = "unittests")]
pub type pair_1434 = pair<*mut map_slot_type<*mut DFA_State, i32>, bool>;

#[cfg(feature = "unittests")]
pub type pair_f535 = pair<*mut map_slot_type<*mut Regexp, i32>, bool>;

#[cfg(feature = "redline")]
pub type pair_ebbf = pair<*mut map_slot_type<*mut Scope, flat_hash_set_string_view_8258>, bool>;

pub type pair_map_slot_type_u32_u32_ptr_bool = pair<*mut map_slot_type<u32, u32>, bool>;

#[cfg(feature = "v8")]
pub type pair_4ccb = pair<*mut map_slot_type<u32, *mut HeapEntry>, bool>;

#[cfg(feature = "v8")]
pub type pair_69f4 = pair<*mut map_slot_type<u32, RegallocBlockInfo_RegallocLoopInfo>, bool>;

pub type pair_map_slot_type_usize_i32_ptr_bool = pair<*mut map_slot_type<usize, i32>, bool>;

#[cfg(feature = "unittests")]
pub type pair_f942 = pair<*mut map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>, bool>;

#[cfg(feature = "v8")]
pub type pair_d775 = pair<*mut map_slot_type<*mut Isolate, vector_PooledVirtualMemory>, bool>;

#[cfg(feature = "v8")]
pub type pair_75ec = pair<*mut map_slot_type<*mut Isolate, vector_PooledPage>, bool>;

#[cfg(feature = "v8")]
pub type pair_1007 = pair<*mut map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>, bool>;

#[cfg(feature = "v8")]
pub type pair_9a22 = pair<*mut map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>, bool>;

pub type pair_4c73 = pair<*mut map_slot_type<WasmCodePointer, u32>, bool>;

#[cfg(feature = "v8")]
pub type pair_eee0 = pair<*mut map_slot_type<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>, bool>;

#[cfg(feature = "v8")]
pub type pair_6eba = pair<*mut map_slot_type<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>, bool>;

#[cfg(feature = "v8")]
pub type pair_8706 = pair<*mut map_slot_type<OpIndex, BaseData>, bool>;

#[cfg(feature = "v8")]
pub type pair_02e7 = pair<*mut map_slot_type<OpIndex, BlockIndex>, bool>;

#[cfg(feature = "v8")]
pub type pair_dd3f = pair<*mut map_slot_type<OpIndex, *mut StringEscapeAnalysisReducer_6c3f_Deduplicator>, bool>;

#[cfg(feature = "v8")]
pub type pair_f7ea = pair<*mut map_slot_type<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>, bool>;

#[cfg(feature = "v8")]
pub type pair_cdf9 = pair<*mut map_slot_type<*mut BasicBlock, *mut BasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type pair_e98c = pair<*mut map_slot_type<*mut InlinedAllocation, *mut BasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type pair_13cc = pair<*mut map_slot_type<*mut InlinedAllocation, CandidateStatus>, bool>;

#[cfg(feature = "v8")]
pub type pair_5d77 = pair<*mut map_slot_type<*mut LoadTaggedField, *mut ValueNode>, bool>;

#[cfg(feature = "v8")]
pub type pair_15e0 = pair<*mut map_slot_type<ObjectField, Key>, bool>;

#[cfg(feature = "v8")]
pub type pair_487c = pair<*mut map_slot_type<*mut Phi, *mut Phi>, bool>;

#[cfg(feature = "v8")]
pub type pair_25f7 = pair<*mut map_slot_type<*mut ValueNode, isize>, bool>;

#[cfg(feature = "v8")]
pub type pair_8e9a = pair<*mut map_slot_type<*mut ValueNode, *mut BasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type pair_4b34 = pair<*mut map_slot_type<*mut ValueNode, *mut ValueNode>, bool>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_iterator_bool_68a6c = pair<
    container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_FastTypeIdType_fn,
        map_slot_type_FastTypeIdType_fn,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type __Cr_pair_iterator_bool_b5084 = pair<
    container_internal_raw_hash_set_iterator_4711d<
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d,
        container_internal_map_slot_type_i32_GapMoveTargets_701de,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type __Cr_pair_iterator_bool_3d1f8 = pair<
    container_internal_raw_hash_set_iterator_4711d<
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4,
        container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    >,
    bool,
>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_iterator_bool_073cb = pair<
    container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_string_pair_fn_fn,
        map_slot_type_string_pair_fn_fn,
    >,
    bool,
>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_iterator_bool_d3967 = pair<
    container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny,
        map_slot_type_string_unique_ptr_MoveOnlyAny,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type __Cr_pair_iterator_bool_6f695 = pair<
    container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_string_HeapEntry_ptr,
        map_slot_type_string_HeapEntry_ptr,
    >,
    bool,
>;

#[cfg(feature = "redline")]
pub type __Cr_pair_iterator_bool_0bab1 = pair<
    container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_string_view_Binding_ptr,
        map_slot_type_string_view_Binding_ptr,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type __Cr_pair_iterator_bool_9debe = pair<
    container_internal_raw_hash_set_iterator_4711d<FlatHashMapPolicy_u32_Snapshot, map_slot_type_u32_Snapshot>,
    bool,
>;

#[cfg(feature = "v8")]
pub type __Cr_pair_iterator_bool_030b1 = pair<
    container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_usize_Handle_HeapNumber,
        map_slot_type_usize_Handle_HeapNumber,
    >,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type pair_const_fn_Symbol = pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>;

#[cfg(feature = "v8")]
pub type pair_bool_SharedFlag = pair<bool, StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "unittests")]
pub type pair_bool_V_BigInt = pair<bool, V<BigInt>>;

#[cfg(feature = "unittests")]
pub type pair_bool_V_Smi = pair<bool, V<Smi>>;

#[cfg(feature = "unittests")]
pub type pair_bool_V_String_ = pair<bool, V<String_>>;

#[cfg(feature = "unittests")]
pub type pair_bool_V_Undefined = pair<bool, V<Undefined>>;

#[cfg(feature = "unittests")]
pub type pair_const_i8_ptr_Handle_Boolean = pair<*const i8, Handle<Boolean>>;

#[cfg(feature = "unittests")]
pub type pair_const_i8_ptr_Handle_HeapNumber = pair<*const i8, Handle<HeapNumber>>;

#[cfg(feature = "unittests")]
pub type pair_const_i8_ptr_Handle_Null = pair<*const i8, Handle<Null>>;

#[cfg(feature = "unittests")]
pub type pair_const_i8_ptr_Handle_Object = pair<*const i8, Handle<Object>>;

#[cfg(feature = "unittests")]
pub type pair_const_i8_ptr_Handle_Smi = pair<*const i8, Handle<Smi>>;

#[cfg(feature = "unittests")]
pub type pair_const_i8_ptr_Handle_String_ = pair<*const i8, Handle<String_>>;

#[cfg(feature = "unittests")]
pub type pair_const_i8_ptr_Handle_True = pair<*const i8, Handle<True>>;

#[cfg(feature = "unittests")]
pub type pair_const_i8_ptr_Handle_Undefined = pair<*const i8, Handle<Undefined>>;

impl<_T1: Copy> pair<_T1, __Cr_unique_ptr_Task_abff1> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_dtor_23b77(this: *mut Self) {
        __Cr_unique_ptr_Task_abff1::__Cr_dtor_82e25(&raw mut (*this).second);
    }
}

#[cfg(feature = "unittests")]
pub type pair_9670 = pair<*const DictionaryEntry<basic_string<i8>>, *const DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type pair_f4b8 = pair<*const DictionaryEntry<vector_i32>, *const DictionaryEntry<vector_i32>>;

#[cfg(feature = "unittests")]
pub type pair_a87c = pair<*const DictionaryEntry<vector_JsType>, *const DictionaryEntry<vector_JsType>>;

#[cfg(feature = "unittests")]
pub type pair_8785 = pair<*const DictionaryEntry<vector_u16>, *const DictionaryEntry<vector_u16>>;

#[cfg(feature = "testing")]
pub type pair_const_i32_deb7 = pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type pair_const_i32_f71e = pair<i32, shared_ptr<WasmWrapperHandle>>;

impl<_T1: Copy, T: Copy> pair<_T1, shared_ptr<T>> {
    #[inline]
    pub unsafe fn __Cr_dtor_b382b(this: *mut Self) { <shared_ptr<T>>::dtor(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn __Cr_new_T_T_155_6645f(__u1: _T1, __u2: *mut shared_ptr<T>) -> Self {
        Self { first: __u1, second: <shared_ptr<T>>::__Cr_new_T_8c1f9(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_a8a3f(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_6ab1b(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_6ab1b(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const _T1>(__first_args), second: <shared_ptr<T>>::__Cr_new_2f63b() }
    }
}

#[cfg(feature = "v8")]
pub type pair_const_i32_3936 = pair<i32, shared_ptr<InjectedScript>>;

#[cfg(feature = "v8")]
pub type pair_const_i32_6dc7 = pair<i32, shared_ptr<InspectedContext>>;

pub type pair_const_i32_string = pair<i32, basic_string<i8>>;

impl<_T1: Copy> pair<_T1, basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_dtor_8fd1f(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn __Cr_ctor_T_3c9b1(this: *mut Self, p1: *const Self) {
        (*this).first = (*p1).first;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, &raw const (*p1).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_cb681(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_string_ref_155_39b8d(this: *mut Self, __u1: _T1, __u2: *mut basic_string<i8>) {
        (*this).first = __u1;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_string_ref_155_04ce5(this: *mut Self, __u1: _T1, __u2: *const basic_string<i8>) {
        (*this).first = __u1;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_T_tuple_213_a79d1(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_T_tuple_ref___integer_seq_e37e9(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_T_tuple_ref___integer_seq_e37e9(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const _T1>(__first_args);
        <basic_string<i8>>::ctor(&raw mut (*this).second);
    }
}

#[cfg(feature = "v8")]
impl pair<i32, unique_ptr_b4f2> {
    #[inline]
    pub unsafe fn __Cr_dtor_6d5fb(this: *mut Self) { unique_ptr_b4f2::__Cr_dtor_f5b5f(&raw mut (*this).second); }
}

#[cfg(feature = "torque_base")]
impl<_T1: Copy> pair<_T1, unique_ptr_InstanceTypeTree> {
    #[inline]
    pub unsafe fn __Cr_dtor_d1401(this: *mut Self) {
        unique_ptr_InstanceTypeTree::__Cr_dtor_4ced2(&raw mut (*this).second);
    }
}

#[cfg(feature = "v8")]
impl pair<i32, unique_ptr_V8ConsoleMessageStorage> {
    #[inline]
    pub unsafe fn __Cr_dtor_ff25d(this: *mut Self) {
        unique_ptr_V8ConsoleMessageStorage::__Cr_dtor_176c7(&raw mut (*this).second);
    }
}

impl<_T1: Copy, T: Copy> pair<_T1, __Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_8cf73(this: *mut Self) {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_new_T_3764b(p1: *mut Self) -> Self {
        Self {
            first: (*p1).first,
            second: __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(&raw mut (*p1).second),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_T_155_30545(__u1: _T1, __u2: *mut __Cr_vector_a38e9<T, allocator<T>>) -> Self {
        Self { first: __u1, second: __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_3d95d(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_5eb7b(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_ec685(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_b7f4d(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_5eb7b(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const _T1>(__first_args),
            second: __Cr_vector_a38e9::<T, allocator<T>>::new(),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_b7f4d(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut _T1>(__first_args),
            second: __Cr_vector_a38e9::<T, allocator<T>>::new(),
        }
    }
}

#[cfg(feature = "v8")]
pub type pair_const_i32_3b35 = pair<i32, weak_ptr<AsyncStackTrace>>;

impl<_T1: Copy, T: Copy> pair<_T1, weak_ptr<T>> {
    #[inline]
    pub unsafe fn __Cr_dtor_ed655(this: *mut Self) { weak_ptr::<T>::dtor(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn __Cr_new_T_5e9f3(p1: *mut Self) -> Self {
        Self { first: (*p1).first, second: weak_ptr::<T>::__Cr_new_T_c68df(&raw mut (*p1).second) }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_T_155_db26f(__u1: _T1, __u2: shared_ptr<T>) -> Self {
        Self { first: __u1, second: weak_ptr::<T>::new_T_1172(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_479bb(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_dcd89(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_dcd89(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const _T1>(__first_args), second: weak_ptr::<T>::new() }
    }
}

#[cfg(feature = "v8")]
pub type pair_const_i32_534b = pair<i32, weak_ptr<V8DebuggerBarrier>>;

#[cfg(feature = "v8")]
pub type pair_const_i32_Global_Value = pair<i32, Global<Value>>;

#[cfg(feature = "unittests")]
pub type pair_const_i32_MoveOnlyType_i32 = pair<i32, MoveOnlyType<i32>>;

#[cfg(feature = "v8")]
pub type pair_const_i32_9ae8 =
    pair<i32, DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>>;

#[cfg(feature = "v8")]
pub type pair_const_i32_71f1 = pair<
    i32,
    DoublyThreadedList<
        turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits,
    >,
>;

#[cfg(feature = "v8")]
impl<_T1: Copy, T: Copy, const N: usize, const M: usize> pair<_T1, base_SmallVector_fb147<T, N, M>> {
    #[inline]
    pub unsafe fn __Cr_dtor_2b49d(this: *mut Self) {
        base_SmallVector_fb147::<T, N, M>::base_dtor_3888b(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_f1053<const K: usize>(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        base_SmallVector_fb147::<T, N, M>::base_ctor_T_d3893::<K>(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_T_tuple_213_d34f5<const K: usize>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_T_tuple_ref___integer_seq_0c331::<K>(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_T_tuple_ref___integer_seq_0c331<const K: usize>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const _T1>(__first_args);
        (*this).second = rt::zeroed::<base_SmallVector_fb147<T, N, M>>();
        base_SmallVector_fb147::<T, N, M>::ctor::<K>(&raw mut (*this).second);
    }
}

#[cfg(feature = "v8")]
pub type pair_const_i32_Handle_Object = pair<i32, Handle<Object>>;

#[cfg(feature = "v8")]
pub type pair_const_i32_Handle_ScopeInfo = pair<i32, Handle<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type pair_const_i32_Handle_Script = pair<i32, Handle<Script>>;

#[cfg(feature = "v8")]
pub type pair_const_i32_Tagged_ScopeInfo = pair<i32, internal_Tagged_c3d49<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type pair_const_i32_5ad5 =
    pair<i32, *mut internal_ZoneMap_b5bd3<i32, *mut crate::src::compiler::schedule::BasicBlock>>;

#[cfg(feature = "v8")]
pub type pair_const_i32_cecd = pair<
    i32,
    compiler_PersistentMap_7e2e3<*mut crate::src::compiler::node::Node, WasmLoadElimination_FieldOrElementValue>,
>;

#[cfg(feature = "v8")]
pub type pair_const_i32_5d17 = pair<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_const_i32_GapMoveTargets_a75c9 = pair<i32, ParallelMoveResolver_GapMoveTargets<Register>>;

#[cfg(feature = "v8")]
impl<T: Copy> pair<i32, ParallelMoveResolver_GapMoveTargets<T>> {
    #[inline]
    pub unsafe fn __Cr_dtor_4ee1f(this: *mut Self) {
        ParallelMoveResolver_GapMoveTargets::<T>::dtor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_d5f8d(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        ParallelMoveResolver_GapMoveTargets::<T>::ctor_GapMoveTargets_ref(
            &raw mut (*this).second,
            &raw mut (*p1).second,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_i32_ref_tuple_213_21317(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_c8fd1(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_c8fd1(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const i32>(__first_args);
        ParallelMoveResolver_GapMoveTargets::<T>::ctor(&raw mut (*this).second);
    }
}

#[cfg(feature = "v8")]
impl pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets> {
    #[inline]
    pub unsafe fn __Cr_dtor_dea81(this: *mut Self) {
        ParallelMoveResolver_Register_1_GapMoveTargets::dtor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_46809(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        ParallelMoveResolver_Register_1_GapMoveTargets::ctor_GapMoveTargets_ref(
            &raw mut (*this).second,
            &raw mut (*p1).second,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_i32_ref_tuple_213_2b077(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_7c7f1(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_7c7f1(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const i32>(__first_args);
        ParallelMoveResolver_Register_1_GapMoveTargets::ctor(&raw mut (*this).second);
    }
}

#[cfg(feature = "v8")]
pub type __Cr_pair_const_i32_GapMoveTargets_11e30 = pair<i32, ParallelMoveResolver_GapMoveTargets<XMMRegister>>;

#[cfg(feature = "v8")]
impl pair<i32, String16> {
    #[inline]
    pub unsafe fn __Cr_dtor_547fd(this: *mut Self) { String16::dtor(&raw mut (*this).second); }
}

pub type pair_0268 = pair<*const __Cr_array_b7f31<f64, 8>, *const __Cr_array_b7f31<f64, 8>>;

pub type pair_bc7d = pair<*const __Cr_array_b7f31<f32, 16>, *const __Cr_array_b7f31<f32, 16>>;

pub type pair_8fdb = pair<*const __Cr_array_b7f31<f32, 8>, *const __Cr_array_b7f31<f32, 8>>;

pub type pair_03ab = pair<*const __Cr_array_b7f31<i32, 4>, *const __Cr_array_b7f31<i32, 4>>;

pub type pair_8887 = pair<*const __Cr_array_b7f31<i16, 16>, *const __Cr_array_b7f31<i16, 16>>;

pub type pair_6a65 = pair<*const __Cr_array_b7f31<i8, 32>, *const __Cr_array_b7f31<i8, 32>>;

pub type pair_6893 = pair<*const __Cr_array_b7f31<u8, 16>, *const __Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "v8")]
pub type pair_b633 = pair<__Cr_array_b7f31<u8, 16>, SimdShuffle_CanonicalShuffle>;

pub type __Cr_pair_e707_6e707 = pair<*const __Cr_array_b7f31<u8, 32>, *const __Cr_array_b7f31<u8, 32>>;

pub type pair_b459 = pair<*const __Cr_array_b7f31<usize, 12>, *const __Cr_array_b7f31<usize, 12>>;

pub type pair_7a4b = pair<*const __Cr_array_b7f31<usize, 4>, *const __Cr_array_b7f31<usize, 4>>;

pub type pair_0c0d = pair<*const __Cr_array_b7f31<usize, 8>, *const __Cr_array_b7f31<usize, 8>>;

pub type pair_feda = pair<*const __Cr_array_b7f31<u16, 16>, *const __Cr_array_b7f31<u16, 16>>;

#[cfg(feature = "v8")]
pub type pair_2b32 = pair<*const sub_match<*const i8>, *const sub_match<*const i8>>;

pub type pair_5a80 = pair<*const pair<*const i8, *const i8>, *const pair<*const i8, *const i8>>;

pub type pair_5f5e = pair<*const pair<*const i8, i32>, *const pair<*const i8, i32>>;

pub type pair_7e07 = pair<*const pair<u32, i32>, *const pair<u32, i32>>;

pub type pair_6c9b = pair<*const pair<f64, usize>, *const pair<f64, usize>>;

#[cfg(feature = "v8")]
pub type pair_const_pair_i32_i8_Node_ptr = pair<pair<i32, i8>, *mut crate::src::compiler::node::Node>;

pub type pair_8f0e = pair<*const pair<i32, i32>, *const pair<i32, i32>>;

pub type pair_const_pair_i32_i32_i32 = pair<pair<i32, i32>, i32>;

#[cfg(feature = "v8")]
pub type pair_const_pair_i32_String16_f64 = pair<pair<i32, String16>, f64>;

#[cfg(feature = "v8")]
impl<_T2: Copy> pair<pair<i32, String16>, _T2> {
    #[inline]
    pub unsafe fn __Cr_dtor_7f1ab(this: *mut Self) { pair::<i32, String16>::__Cr_dtor_547fd(&raw mut (*this).first); }
}

#[cfg(feature = "v8")]
pub type pair_const_pair_i32_String16_i32 = pair<pair<i32, String16>, i32>;

#[cfg(feature = "v8")]
pub type pair_const_pair_isize_i8_Node_ptr = pair<pair<isize, i8>, *mut crate::src::compiler::node::Node>;

pub type pair_const_pair_isize_isize_i32 = pair<pair<isize, isize>, i32>;

#[cfg(feature = "shell")]
pub type pair_9589 = pair<pair_const_string_i32, Global<Module>>;

#[cfg(feature = "v8")]
impl<T: Copy> pair<pair_const_string_i32, Global<T>> {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_dtor_1d89d(this: *mut Self) {
        Global::<T>::dtor(&raw mut (*this).second);
        pair_const_string_i32::__Cr_dtor_aa801(&raw mut (*this).first);
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn ctor_pair_string_ModuleType_ref(
        this: *mut Self,
        __u1: *mut pair_const_string_i32,
        __u2: *mut Global<T>,
    ) {
        pair_const_string_i32::__Cr_ctor_T_4273f(&raw mut (*this).first, __u1);
        Global::<T>::ctor(&raw mut (*this).second, __u2);
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_185_bded9(this: *mut Self, __p: *mut Self) {
        pair_const_string_i32::__Cr_ctor_T_4273f(&raw mut (*this).first, &raw mut (*__p).first);
        Global::<T>::ctor(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

#[cfg(feature = "shell")]
pub type pair_4c43 = pair<pair_const_string_i32, Global<crate::include::v8_object::Object>>;

pub type pair_11be = pair<*const pair<vector_i32, vector_i32>, *const pair<vector_i32, vector_i32>>;

pub type pair_56dc = pair<*const pair<u32, f64>, *const pair<u32, f64>>;

pub type pair_bd3e = pair<*const pair<u32, u32>, *const pair<u32, u32>>;

pub type pair_326f = pair<*const pair<usize, *const i8>, *const pair<usize, *const i8>>;

pub type pair_const_pair_usize_usize_bool = pair<pair<usize, usize>, bool>;

pub type pair_const_pair_usize_usize_u32 = pair<pair<usize, usize>, u32>;

#[cfg(feature = "torque_base")]
pub type pair_61bd = pair<pair<usize, *mut Symbol>, set_const_Item_ptr>;

#[cfg(feature = "v8")]
pub type pair_265f = pair<pair<*mut crate::src::compiler::node::Node, usize>, BranchCondition>;

#[cfg(feature = "v8")]
pub type pair_a2f2 = pair<pair<*mut crate::src::compiler::node::Node, usize>, NodeWithType>;

#[cfg(feature = "v8")]
pub type pair_fa6c = pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>;

#[cfg(feature = "v8")]
pub type pair_1028 = pair<pair<OpIndex, i32>, SnapshotTableKey_0019>;

#[cfg(feature = "testing")]
pub type pair_e6a7 = pair<*const pair<WasmValue, WasmValue>, *const pair<WasmValue, WasmValue>>;

#[cfg(feature = "redline")]
pub type pair_05a0 = pair<*const shared_ptr<Program, *const Program>, *const shared_ptr<Program, *const Program>>;

#[cfg(feature = "shell")]
pub type pair_933f = pair<*const shared_ptr<BackingStore>, *const shared_ptr<BackingStore>>;

#[cfg(feature = "v8")]
pub type pair_73eb = pair<*const shared_ptr<Global<Value>>, *const shared_ptr<Global<Value>>>;

#[cfg(feature = "shell")]
pub type pair_ef31 = pair<shared_ptr<Worker>, pair_Global_Context_Global_Function>;

#[cfg(feature = "v8")]
pub type pair_cff2 = pair<*const shared_ptr<StackFrame>, *const shared_ptr<StackFrame>>;

pub type pair_const_string_ptr_be35 = pair<*const basic_string<i8>, *const basic_string<i8>>;

#[cfg(feature = "cctest")]
pub type pair_const_string_CcTest_ptr = pair<basic_string<i8>, *mut CcTest>;

impl<_T2: Copy> pair<basic_string<i8>, _T2> {
    #[inline]
    pub unsafe fn __Cr_dtor_aa801(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first); }

    #[inline]
    pub unsafe fn __Cr_ctor_T_cebc9(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = (*p1).second;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_4c4c3(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = (*p1).second;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_4273f(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        (*this).second = (*p1).second;
    }

    #[inline]
    pub unsafe fn ctor_string_ref_T_141(this: *mut Self, __t1: *const basic_string<i8>, __t2: *const _T2) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __t1);
        (*this).second = *__t2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_T_155_c3e8b(this: *mut Self, __u1: *mut basic_string<i8>, __u2: *mut _T2) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_T_155_d60c1(this: *mut Self, __u1: *const basic_string<i8>, __u2: *mut _T2) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_T_155_d32c7(this: *mut Self, __u1: *mut basic_string<i8>, __u2: *mut _T2) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn ctor_i8_ptr_ref(this: *mut Self, __u1: *const i8, __u2: *mut _T2) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, __u1, rt::zeroed!(allocator<i8>));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn ctor_i8_array_ref_T_155<const N: usize>(this: *mut Self, __u1: *const [i8; N], __u2: *mut _T2) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator<i8>));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_185_daacb(this: *mut Self, __p: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = (*__p).second;
    }
}

#[cfg(feature = "benchmarks")]
pub type pair_const_string_CounterStat = pair<basic_string<i8>, ComputeStats_CounterStat>;

#[cfg(feature = "unittests")]
pub type pair_const_string_Value = pair<basic_string<i8>, crate::lib::json::value::Value>;

#[cfg(feature = "unittests")]
impl pair_const_string_Value {
    #[inline]
    pub unsafe fn __Cr_dtor_5a50b(this: *mut Self) {
        Json_dtor_2e845(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }
}

#[cfg(feature = "benchmarks")]
pub type pair_const_string_Counter = pair<basic_string<i8>, Counter>;

pub type pair_const_string_bool = pair<basic_string<i8>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_8989 = pair<basic_string<i8>, *const JsonObject>;

pub type pair_const_string_const_string = pair<basic_string<i8>, basic_string<i8>>;

impl pair_const_string_const_string {
    #[inline]
    pub unsafe fn __Cr_dtor_2e9b7(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_eb847(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, &raw const (*p1).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_1577b(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);

        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, &raw const (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_pair_string_string_ref(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_155_41d79<const N: usize, const M: usize>(
        this: *mut Self,
        __u1: *const [i8; N],
        __u2: *const [i8; M],
    ) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator<i8>));

        <basic_string<i8>>::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn ctor_string_ref_string_ref_155(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *mut basic_string<i8>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_155_d9dfb<const N: usize, const M: usize>(
        this: *mut Self,
        __u1: *const [i8; N],
        __u2: *const [i8; M],
    ) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn ctor_i8_array_ref_i8_ptr_ref_155<const N: usize>(
        this: *mut Self,
        __u1: *const [i8; N],
        __u2: *mut *const i8,
    ) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(&raw mut (*this).second, *__u2, rt::zeroed!(allocator<i8>));
    }
}

#[cfg(feature = "torque_base")]
pub type pair_const_string_61c3 = pair<basic_string<i8>, *const AggregateType>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_const_ClassType_ptr = pair<basic_string<i8>, *const ClassType>;

pub type pair_const_string_f64 = pair<basic_string<i8>, f64>;

#[cfg(feature = "v8")]
pub type pair_const_string_MeasureUnit = pair<basic_string<i8>, MeasureUnit>;

pub type pair_const_string_i32 = pair<basic_string<i8>, i32>;

#[cfg(feature = "redline")]
pub type pair_const_string_Action = pair<basic_string<i8>, Action>;

#[cfg(feature = "redline")]
pub type __Cr_pair_const_string_Entry_2a43b = pair<basic_string<i8>, SelectorRegistry_Entry<Program>>;

#[cfg(feature = "redline")]
impl<T: Copy> pair<basic_string<i8>, SelectorRegistry_Entry<T>> {
    #[inline]
    pub unsafe fn __Cr_dtor_cd9e1(this: *mut Self) {
        SelectorRegistry_Entry::<T>::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_string_ref_Entry_ref_155(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *mut SelectorRegistry_Entry<T>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        SelectorRegistry_Entry::<T>::ctor(&raw mut (*this).second, __u2);
    }
}

#[cfg(feature = "redline")]
pub type __Cr_pair_const_string_Entry_cdd78 = pair<basic_string<i8>, SelectorRegistry_Entry<Generator>>;

#[cfg(feature = "redline")]
pub type __Cr_pair_const_string_Entry_90ce0 = pair<basic_string<i8>, SelectorRegistry_Entry<Mutator>>;

pub type pair_const_string_map_string_usize = pair<basic_string<i8>, map_string_usize>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_2a2a = pair<basic_string<i8>, map_string_SourcePosition>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_5287 = pair<basic_string<i8>, __Cr_optional_15d95<*mut Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_0af9 = pair<basic_string<i8>, __Cr_optional_15d95<*mut Binding<LocalValue>>>;

pub type pair_const_string_pair_usize_usize = pair<basic_string<i8>, pair<usize, usize>>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_ab2a =
    pair<basic_string<i8>, pair<AnnotationParameter, crate::src::torque::source_positions::SourcePosition>>;

pub type pair_const_string_pair_fn_fn = pair<basic_string<i8>, pair<Option<unsafe fn()>, Option<unsafe fn()>>>;

impl rt::Destroy for pair_const_string_const_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_const_string) {
        pair_const_string_const_string::__Cr_dtor_2e9b7(this)
    }
}

#[cfg(feature = "unittests")]
pub type pair_const_string_f1fd = pair<basic_string<i8>, unique_ptr_MoveOnlyAny>;

#[cfg(feature = "unittests")]
impl pair_const_string_f1fd {
    #[inline]
    pub unsafe fn __Cr_dtor_acb0d(this: *mut Self) {
        unique_ptr_MoveOnlyAny::__Cr_dtor_c4ff3(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_piecewise_construct_t_tuple_string_view_ref_tup(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_view_ref_c4d50,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::ctor_piecewise_construct_t_tuple_string_view_ref_ref(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn ctor_piecewise_construct_t_tuple_string_view_ref_ref(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_view_ref_c4d50,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::ctor_string_view_0(
            &raw mut (*this).first,
            *__Cr_get_T_1086_dd313::<*mut basic_string_view<i8, char_traits_i8>>(__first_args),
            rt::zeroed!(allocator<i8>),
        );
        (*this).second = unique_ptr_MoveOnlyAny::new_157();
    }
}

#[cfg(feature = "v8")]
pub type pair_const_string_unique_ptr_Calendar = pair<basic_string<i8>, unique_ptr_Calendar>;

#[cfg(feature = "v8")]
pub type pair_const_string_d470 = pair<basic_string<i8>, unique_ptr_DateTimePatternGenerator>;

#[cfg(feature = "v8")]
pub type pair_const_string_efc8 = pair<basic_string<i8>, unique_ptr_SimpleDateFormat>;

pub type pair_const_string_9b1d = pair<basic_string<i8>, unique_ptr_vector_i32>;

pub type pair_const_string_4bbf = pair<basic_string<i8>, unique_ptr_SyncPointState>;

impl pair_const_string_4bbf {
    #[inline]
    pub unsafe fn __Cr_dtor_d8208(this: *mut Self) {
        unique_ptr_SyncPointState::__Cr_dtor_fac07(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }
}

#[cfg(feature = "unittests")]
pub type pair_const_string_unique_ptr_Entry = pair<basic_string<i8>, unique_ptr_Entry>;

#[cfg(feature = "unittests")]
pub type pair_const_string_5cdf = pair<basic_string<i8>, unique_ptr_GcHistogram>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_7ce9 = pair<basic_string<i8>, vector_const_ExternMacro_ptr>;

impl<T: Copy> pair<basic_string<i8>, __Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_55309(this: *mut Self) {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_29b11(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_45bbb(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_c7add(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_c7add(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );

        (*this).second = __Cr_vector_a38e9::<T, allocator<T>>::new();
    }
}

#[cfg(feature = "redline")]
pub type pair_const_string_vector_Hit = pair<basic_string<i8>, vector_Hit>;

#[cfg(feature = "v8")]
pub type pair_const_string_vector_Flag_ptr = pair<basic_string<i8>, vector_Flag_ptr>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_b4f6 = pair<basic_string<i8>, vector_Declarable_ptr>;

#[cfg(feature = "testing")]
pub type pair_const_string_TestSuite_ptr = pair<basic_string<i8>, *mut TestSuite>;

#[cfg(feature = "testing")]
pub type pair_const_string_fc4f =
    pair<basic_string<i8>, TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo>;

pub type pair_const_string_usize = pair<basic_string<i8>, usize>;

#[cfg(feature = "unittests")]
pub type pair_const_string_ExportSnapshot = pair<basic_string<i8>, ModuleGraphTest_ExportSnapshot>;

#[cfg(feature = "shell")]
pub type pair_const_string_Counter_ptr = pair<basic_string<i8>, *mut crate::src::d8::d8::Counter>;

#[cfg(feature = "unittests")]
pub type pair_const_string_Global_Module = pair<basic_string<i8>, Global<Module>>;

pub type pair_const_string_TimeTicks = pair<basic_string<i8>, TimeTicks>;

#[cfg(feature = "builtins")]
pub type pair_const_string_757d = pair<basic_string<i8>, ProfileDataFromFileInternal>;

#[cfg(feature = "v8")]
pub type pair_const_string_OrderedStats = pair<basic_string<i8>, CompilationStatistics_OrderedStats>;

#[cfg(feature = "v8")]
impl pair_const_string_OrderedStats {
    #[inline]
    pub unsafe fn __Cr_dtor_5e907(this: *mut Self) {
        CompilationStatistics_OrderedStats::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }
}

#[cfg(feature = "v8")]
pub type pair_const_string_PhaseStats = pair<basic_string<i8>, CompilationStatistics_PhaseStats>;

#[cfg(feature = "v8")]
impl pair_const_string_PhaseStats {
    #[inline]
    pub unsafe fn __Cr_dtor_94d25(this: *mut Self) {
        CompilationStatistics_PhaseStats::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }
}

#[cfg(feature = "v8")]
pub type pair_const_string_HeapEntry_ptr = pair<basic_string<i8>, *mut HeapEntry>;

#[cfg(feature = "v8")]
pub type pair_const_string_InstanceType = pair<basic_string<i8>, InstanceType>;

#[cfg(feature = "cctest")]
pub type pair_const_string_SymbolInfo = pair<basic_string<i8>, RegexParser_SymbolInfo>;

#[cfg(feature = "unittests")]
pub type pair_const_string_CapturedOperation = pair<basic_string<i8>, TestInstance_CapturedOperation>;

#[cfg(feature = "unittests")]
pub type pair_const_string_CachedKey = pair<basic_string<i8>, CachedKey>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_3e97 = pair<basic_string<i8>, *mut BitFieldStructDeclaration>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_LocalValue = pair<basic_string<i8>, LocalValue>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_SourceId = pair<basic_string<i8>, SourceId>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_SourcePosition =
    pair<basic_string<i8>, crate::src::torque::source_positions::SourcePosition>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_Symbol = pair<basic_string<i8>, Symbol>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_VisitResult = pair<basic_string<i8>, VisitResult>;

#[cfg(feature = "torque_base")]
pub type pair_const_string_JsonValue = pair<basic_string<i8>, JsonValue>;

#[cfg(feature = "torque_base")]
impl pair_const_string_JsonValue {
    #[inline]
    pub unsafe fn __Cr_dtor_3f12b(this: *mut Self) {
        JsonValue::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }
}

#[cfg(feature = "unittests")]
pub type pair_const_string_CanonicalTypeIndex = pair<basic_string<i8>, CanonicalTypeIndex>;

pub type pair_5f16 = pair<*const basic_string_view<i8, char_traits_i8>, *const basic_string_view<i8, char_traits_i8>>;

pub type pair_const_string_view_i32 = pair<basic_string_view<i8, char_traits_i8>, i32>;

#[cfg(feature = "redline")]
pub type pair_const_string_view_BindingInfo = pair<basic_string_view<i8, char_traits_i8>, BindingInfo>;

#[cfg(feature = "redline")]
pub type pair_const_string_view_Binding_ptr =
    pair<basic_string_view<i8, char_traits_i8>, *mut crate::experimental::redline::fast::scope::Binding>;

pub type pair_f9ca = pair<*const __Cr_tuple_39ed7<bool>, *const __Cr_tuple_39ed7<bool>>;

pub type pair_a1e7 = pair<*const __Cr_tuple_39ed7<i8>, *const __Cr_tuple_39ed7<i8>>;

pub type __Cr_pair_9fd5_a9fd5 = pair<*const __Cr_tuple_39ed7<f64>, *const __Cr_tuple_39ed7<f64>>;

#[cfg(feature = "unittests")]
pub type pair_0f44 = pair<*const __Cr_tuple_39ed7<CopyableAny>, *const __Cr_tuple_39ed7<CopyableAny>>;

pub type pair_24b0 = pair<*const __Cr_tuple_39ed7<usize>, *const __Cr_tuple_39ed7<usize>>;

pub type pair_c841 = pair<*const __Cr_tuple_39ed7<i32>, *const __Cr_tuple_39ed7<i32>>;

#[cfg(feature = "unittests")]
pub type pair_0efc = pair<*const __Cr_tuple_39ed7<list_CopyableAny>, *const __Cr_tuple_39ed7<list_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type pair_7185 = pair<
    *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type pair_f825 = pair<*const __Cr_tuple_39ed7<list_c801>, *const __Cr_tuple_39ed7<list_c801>>;

#[cfg(feature = "unittests")]
pub type pair_eafd = pair<*const __Cr_tuple_39ed7<list_24c3>, *const __Cr_tuple_39ed7<list_24c3>>;

pub type pair_5f55 = pair<*const __Cr_tuple_39ed7<basic_string<i8>>, *const __Cr_tuple_39ed7<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type pair_09f0 = pair<
    *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
>;

pub type pair_426e =
    pair<*const __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type pair_5f73 = pair<*const __Cr_tuple_39ed7<tuple_fff1>, *const __Cr_tuple_39ed7<tuple_fff1>>;

#[cfg(feature = "unittests")]
pub type pair_a128 = pair<*const __Cr_tuple_39ed7<tuple_f893>, *const __Cr_tuple_39ed7<tuple_f893>>;

#[cfg(feature = "unittests")]
pub type pair_4215 = pair<
    *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type pair_e84f = pair<*const __Cr_tuple_39ed7<variant_09ab>, *const __Cr_tuple_39ed7<variant_09ab>>;

#[cfg(feature = "unittests")]
pub type pair_a1ac =
    pair<*const __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>, *const __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>;

pub type pair_0152 = pair<*const __Cr_tuple_39ed7<u32>, *const __Cr_tuple_39ed7<u32>>;

#[cfg(feature = "torque_base")]
impl<_T2: Copy> pair<vector_const_Type_ptr, _T2> {
    #[inline]
    pub unsafe fn __Cr_dtor_d792f(this: *mut Self) { vector_const_Type_ptr::__Cr_dtor_29b11(&raw mut (*this).first); }
}

#[cfg(feature = "testing")]
pub type pair_const_vector_u16_Global_Module = pair<vector_u16, Global<Module>>;

#[cfg(feature = "unittests")]
pub type pair_862c =
    pair<*const Matcher<*mut crate::src::compiler::node::Node>, *const Matcher<*mut crate::src::compiler::node::Node>>;

pub type pair_const_u32_string = pair<u32, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type pair_const_u32_e47d = pair<u32, base_Vector_02473<*mut InliningTree>>;

#[cfg(feature = "v8")]
pub type pair_const_u32_acfb = pair<u32, *mut ZoneList<CharacterRange>>;

#[cfg(feature = "v8")]
pub type pair_const_u32_4915 =
    pair<u32, compiler_PersistentMap_7e2e3<*mut crate::src::compiler::node::Node, CsaLoadElimination_FieldInfo>>;

#[cfg(feature = "v8")]
pub type pair_const_u32_Snapshot = pair<u32, SnapshotTable_Snapshot<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type pair_const_u32_NameMap = pair<u32, AdaptiveMap<WireBytesRef>>;

#[cfg(feature = "v8")]
impl pair_const_u32_NameMap {
    #[inline]
    pub unsafe fn __Cr_dtor_90bcd(this: *mut Self) {
        AdaptiveMap::<WireBytesRef>::wasm_dtor_aa8c5(&raw mut (*this).second);
    }
}

#[cfg(feature = "v8")]
pub type pair_const_usize_0dee = pair<usize, pair<usize, *mut NativeModule>>;

pub type pair_const_usize_string = pair<usize, basic_string<i8>>;

impl pair<usize, unique_ptr_i8_array> {
    #[inline]
    pub unsafe fn __Cr_dtor_cea6d(this: *mut Self) { unique_ptr_i8_array::__Cr_dtor_1d923(&raw mut (*this).second); }
}

#[cfg(feature = "v8")]
pub type pair_const_usize_418c = pair<usize, weak_ptr<AsyncStackTrace>>;

#[cfg(feature = "v8")]
pub type pair_const_usize_Global_Context = pair<usize, Global<Context>>;

#[cfg(feature = "unittests")]
pub type pair_const_usize_MoveOnlyType_usize = pair<usize, MoveOnlyType<usize>>;

#[cfg(feature = "v8")]
pub type pair_const_usize_Handle_HeapNumber = pair<usize, Handle<HeapNumber>>;

#[cfg(feature = "shell")]
pub type pair_const_Global_Module_string = pair<Global<Module>, basic_string<i8>>;

#[cfg(feature = "shell")]
impl pair_const_Global_Module_string {
    #[inline]
    pub unsafe fn __Cr_dtor_75147(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).second);
        Global::<Module>::dtor(&raw mut (*this).first);
    }
}

#[cfg(feature = "unittests")]
pub type pair_a90b =
    pair<*const Local<crate::include::v8_primitive::String_>, *const Local<crate::include::v8_primitive::String_>>;

#[cfg(feature = "v8")]
pub type pair_const_JSDispatchHandle_u32 = pair<StrongAlias<JSDispatchHandleAliasTag, u32>, u32>;

#[cfg(feature = "unittests")]
pub type pair_8e02 = pair<*const StrongAlias<SharedFlagTag, bool>, *const StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type pair_const_Vector_const_u32_Tree_ptr = pair<base_Vector_d161b<u32>, *mut Tree>;

#[cfg(feature = "v8")]
pub type pair_e2bc = pair<*const AstRawString, pair<*const AstRawString, Scanner_Location>>;

#[cfg(feature = "v8")]
pub type pair_3567 = pair<*const DirectHandleUnchecked<JSMessageObject>, *const DirectHandleUnchecked<JSMessageObject>>;

#[cfg(feature = "v8")]
pub type pair_d93e =
    pair<*const DirectHandleUnchecked<SourceTextModule>, *const DirectHandleUnchecked<SourceTextModule>>;

#[cfg(feature = "v8")]
pub type pair_const_Handle_HeapObject_usize = pair<Handle<HeapObject>, usize>;

#[cfg(feature = "unittests")]
pub type pair_d53f = pair<*const Handle<JSArray>, *const Handle<JSArray>>;

#[cfg(feature = "v8")]
pub type pair_0776 = pair<Handle<crate::src::objects::module::Module>, *mut UnorderedStringSet>;

#[cfg(feature = "v8")]
pub type pair_1640 = pair<Handle<String_>, Handle<Object>>;

#[cfg(feature = "v8")]
pub type pair_0473 = pair<*const LocalUnchecked<Message>, *const LocalUnchecked<Message>>;

#[cfg(feature = "v8")]
pub type pair_64b9 = pair<*const LocalUnchecked<Module>, *const LocalUnchecked<Module>>;

#[cfg(feature = "v8")]
pub type pair_82de = pair<Signature<ValueType>, ModuleTypeIndex>;

#[cfg(feature = "v8")]
pub type pair_1a2e = pair<
    *const internal_Tagged_c3d49<crate::src::objects::contexts::Context>,
    *const internal_Tagged_c3d49<crate::src::objects::contexts::Context>,
>;

#[cfg(feature = "v8")]
pub type pair_0cf4 = pair<internal_Tagged_c3d49<EphemeronHashTable>, flat_hash_set_i32_Hash_i32_e113>;

#[cfg(feature = "v8")]
pub type pair_b12d = pair<Tagged_HeapObject, internal_Tagged_c3d49<Map>>;

#[cfg(feature = "v8")]
pub type pair_const_Tagged_Map_7408 = pair<internal_Tagged_c3d49<Map>, FieldStatsCollector_JSObjectFieldStats>;

#[cfg(feature = "v8")]
pub type pair_const_MapRef_ZoneVector_MapRef = pair<MapRef, ZoneVector<MapRef>>;

#[cfg(feature = "v8")]
pub type pair_const_RpoNumber_2ac4 = pair<RpoNumber, ZoneVector<GapJumpRecord_Record>>;

#[cfg(feature = "v8")]
pub type pair_const_BlockIndex_035c =
    pair<BlockIndex, __Cr_optional_695cf<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>>;

#[cfg(feature = "v8")]
impl pair_const_BlockIndex_035c {
    #[inline]
    pub unsafe fn __Cr_dtor_37511(this: *mut Self) {
        __Cr_optional_695cf::<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>::__Cr_dtor_c5995(
            &raw mut (*this).second,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_8f36f(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        __Cr_optional_695cf::<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>::ctor_optional_ZoneVector_pair_Variable_OpIndex_ref(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn new_piecewise_construct_t_tuple_BlockIndex_ref_tupl(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut BlockIndex>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::new_piecewise_construct_t_tuple_BlockIndex_ref_ref_(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn new_piecewise_construct_t_tuple_BlockIndex_ref_ref_(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut BlockIndex>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut BlockIndex>(__first_args),
            second: __Cr_optional_695cf::<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>::__Cr_new_5e35f(
            ),
        }
    }
}

#[cfg(feature = "unittests")]
pub type pair_b44c = pair<*const FloatType<32>, *const FloatType<32>>;

#[cfg(feature = "unittests")]
pub type pair_581e = pair<*const FloatType<64>, *const FloatType<64>>;

#[cfg(feature = "v8")]
pub type pair_const_OpIndex_ZoneVector_OpIndex = pair<OpIndex, ZoneVector<OpIndex>>;

#[cfg(feature = "v8")]
pub type pair_const_OpIndex_99ac = pair<OpIndex, ZoneVector<*mut PackNode>>;

#[cfg(feature = "v8")]
pub type pair_const_OpIndex_dd4e = pair<OpIndex, ZoneVector<*mut ShufflePackNode>>;

#[cfg(feature = "v8")]
pub type pair_const_OpIndex_22af = pair<OpIndex, SnapshotTableKey<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type pair_const_OpIndex_0ba2 = pair<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>;

#[cfg(feature = "v8")]
pub type pair_const_OpIndex_54da = pair<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>;

#[cfg(feature = "v8")]
pub type pair_const_V_String__c781 = pair<
    V<String_>,
    pair<StringEscapeAnalysisReducer_6c3f_ElidedStringPart, StringEscapeAnalysisReducer_6c3f_ElidedStringPart>,
>;

#[cfg(feature = "unittests")]
pub type pair_9fb8 = pair<*const WordType<32>, *const WordType<32>>;

#[cfg(feature = "unittests")]
pub type pair_f11b = pair<*const WordType<64>, *const WordType<64>>;

#[cfg(feature = "torque_base")]
pub type pair_const_DefinitionLocation_string = pair<DefinitionLocation, basic_string<i8>>;

#[cfg(feature = "torque_base")]
pub type pair_const_ExternMacro_ptr_string = pair<*const ExternMacro, basic_string<i8>>;

impl<_T1: Copy, T: Copy>
    pair<_T1, set<T, __Cr_less_755af<T>, allocator<T>, __Cr___tree_16ad7<T, __Cr_less_755af<T>, allocator<T>>>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_157a9(this: *mut Self) {
        set::<T, __Cr_less_755af<T>, allocator<T>, __Cr___tree_16ad7<T, __Cr_less_755af<T>, allocator<T>>>::__Cr_dtor_e3105(&raw mut (*this).second);
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_38f89(this: *mut Self) {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_29b11(&raw mut (*this).second);
    }
}

#[cfg(feature = "torque_base")]
pub type pair_const_SourceId_4ea1 = pair<SourceId, Request<PublishDiagnosticsParams>>;

#[cfg(feature = "v8")]
pub type pair_9265 = pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type pair_90cb = pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type pair_3afd = pair<*const WasmCode, UniqueArray<u8>>;

#[cfg(feature = "unittests")]
pub type pair_const_ShuffleKey_6bb4 = pair<ShuffleKey, __Cr_array_b7f31<i8, 16>>;

#[cfg(feature = "v8")]
pub type pair_const_String16_041c = pair<String16, shared_ptr<V8DebuggerScript>>;

#[cfg(feature = "v8")]
impl<T: Copy> pair<String16, __Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_a7c8d(this: *mut Self) {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(&raw mut (*this).second);
        String16::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_String16_ref_tuple__1e9f3(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const String16>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_tuple_String16_ref_ref_tu_94de1(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_String16_ref_ref_tu_94de1(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const String16>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        String16::v8_inspector_ctor_String16_ref_58ce5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const String16>(__first_args),
        );
        (*this).second = __Cr_vector_a38e9::<T, allocator<T>>::new();
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> pair<String16, *mut T> {
    #[inline]
    pub unsafe fn __Cr_dtor_eb9e7(this: *mut Self) { String16::dtor(&raw mut (*this).first); }
}

#[cfg(feature = "v8")]
pub type pair_d8d8 = pair<V8Debugger_CachedStackFrameKey, weak_ptr<StackFrame>>;

#[cfg(feature = "cctest")]
impl pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry> {
    #[inline]
    pub unsafe fn __Cr_dtor_40c4f(this: *mut Self) { SamplingTestHelper_CodeEventEntry::dtor(&raw mut (*this).second); }
}

#[cfg(feature = "v8")]
pub type pair_const_void_ptr_c98d = pair<*const rt::c_void, weak_ptr<crate::src::objects::backing_store::BackingStore>>;

#[cfg(feature = "v8")]
pub type pair_fe5a = pair<
    *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type pair_DictionaryEntry_string_ptr_bool = pair<*mut DictionaryEntry<basic_string<i8>>, bool>;

#[cfg(feature = "unittests")]
pub type pair_5aed = pair<*mut DictionaryEntry<basic_string<i8>>, *mut DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type pair_1e18 = pair<*mut DictionaryEntry<vector_i32>, bool>;

#[cfg(feature = "unittests")]
pub type pair_6313 = pair<*mut DictionaryEntry<vector_i32>, *mut DictionaryEntry<vector_i32>>;

#[cfg(feature = "unittests")]
pub type pair_1fdf = pair<*mut DictionaryEntry<vector_JsType>, bool>;

#[cfg(feature = "unittests")]
pub type pair_c465 = pair<*mut DictionaryEntry<vector_JsType>, *mut DictionaryEntry<vector_JsType>>;

#[cfg(feature = "unittests")]
pub type pair_601e = pair<*mut DictionaryEntry<vector_u16>, bool>;

#[cfg(feature = "unittests")]
pub type pair_7bf1 = pair<*mut DictionaryEntry<vector_u16>, *mut DictionaryEntry<vector_u16>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_i32_Lambda_ptr_54506 =
    pair<i32, *mut LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda<Parser_ParseOnBackground_Lambda>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_i32_Lambda_ptr_be2ca = pair<
    i32,
    *mut LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda<InterpreterCompilationJob_ExecuteJobImpl_Lambda>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_i32_Lambda_ptr_d3a69 =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<PersistentHandlesThread_Run_Lambda>>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_i32_Lambda_ptr_a5b87 =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1f53>>>;

#[cfg(feature = "cctest")]
pub type __Cr_pair_i32_Lambda_ptr_62c7c =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<StreamerThread_StartThreadForTaskAndJoin_Lambda>>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_i32_Lambda_ptr_4c677 =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoinAll_Lambda<vector_1b15>>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_i32_Lambda_ptr_b09d8 =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<IsolateSafepoint_LockMutex_Lambda>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_i32_Lambda_ptr_92a7f =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoin_Lambda>>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_i32_Lambda_ptr_54fa1 = pair<
    i32,
    *mut LocalHeap_ExecuteWhileParked_Lambda<
        ParkingThread_ParkedJoinAll_Lambda<vector_unique_ptr_InfiniteLooperThread>,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr_pair_i32_Lambda_ptr_da098 =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuardIf_ctor_Lambda>>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_i32_Lambda_ptr_cabd9 = pair<
    i32,
    *mut LocalHeap_ExecuteWhileParked_Lambda<TestWithHeapInternals_GarbageCollectionWithLocalHeap_Test_TestBody_Lambda>,
>;

#[cfg(feature = "testing")]
pub type __Cr_pair_i32_Lambda_ptr_cef56 =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<TaskRunner_GetNext_Lambda>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_i32_Lambda_ptr_1ad34 =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<CollectionBarrier_AwaitCollectionBackground_Lambda>>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_i32_Lambda_ptr_cfd65 =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<ConcurrentBlackAllocationThread_Run_Lambda>>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_i32_Lambda_ptr_5a888 =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<LocalHandlesThread_Run_Lambda>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_i32_Lambda_ptr_b7016 =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingSemaphore_ParkedWait_Lambda>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_i32_Lambda_ptr_02455 =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_i32_Lambda_ptr_5e741 =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuard_ctor_Lambda>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_i32_Lambda_ptr_ef97e =
    pair<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<__RT_impl_Runtime_WaitUntilBlocked_Lambda>>;

#[cfg(feature = "unittests")]
pub type pair_IndexValue_ptr_bool = pair<*mut SparseArray_IndexValue<i32>, bool>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_IndexValue_ptr_IndexValue_ptr_96169 =
    pair<*mut SparseArray_IndexValue<i32>, *mut SparseArray_IndexValue<i32>>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_IndexValue_ptr_IndexValue_ptr_32cb6 =
    pair<*mut SparseArray_IndexValue<*mut NFA_Thread>, *mut SparseArray_IndexValue<*mut NFA_Thread>>;

#[cfg(feature = "unittests")]
pub type pair_011c = pair<*mut *mut WalkState<bool>, *mut *mut WalkState<bool>>;

#[cfg(feature = "unittests")]
pub type pair_e47c = pair<*mut *mut WalkState<i32>, *mut *mut WalkState<i32>>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_af27_baf27 = pair<*mut *mut WalkState<Frag>, *mut *mut WalkState<Frag>>;

#[cfg(feature = "unittests")]
pub type pair_7e6b = pair<*mut *mut WalkState<*mut Prefilter_Info>, *mut *mut WalkState<*mut Prefilter_Info>>;

#[cfg(feature = "unittests")]
pub type pair_fed0 = pair<*mut *mut WalkState<*mut Regexp>, *mut *mut WalkState<*mut Regexp>>;

#[cfg(feature = "redline")]
impl pair<*mut Scope, flat_hash_set_string_view_8258> {
    #[inline]
    pub unsafe fn __Cr_dtor_c3893(this: *mut Self) {
        flat_hash_set_string_view_8258::absl_dtor_06353(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_new_T_ed393(p1: *mut Self) -> Self {
        Self {
            first: (*p1).first,
            second: flat_hash_set_string_view_8258::new_flat_hash_set_string_view_8258_ref(&raw mut (*p1).second),
        }
    }

    #[inline]
    pub unsafe fn new_piecewise_construct_t_tuple_Scope_ptr_ref_tuple(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *mut Scope>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::new_piecewise_construct_t_tuple_Scope_ptr_ref_ref_t(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn new_piecewise_construct_t_tuple_Scope_ptr_ref_ref_t(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *mut Scope>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const *mut Scope>(__first_args),
            second: flat_hash_set_string_view_8258::absl_new_4ccbb(),
        }
    }
}

#[cfg(feature = "unittests")]
pub type pair_6e40 = pair<__bit_iterator<vector_bool, true>, __bit_iterator<vector_bool, true>>;

#[cfg(feature = "shell")]
pub type pair_8543 = pair<__hash_const_iterator<*mut __hash_node_shared_ptr_Worker_void_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_8031 = pair<__hash_const_iterator<*mut __hash_node_29fa>, bool>;

#[cfg(feature = "v8")]
pub type pair_ed20 = pair<__hash_const_iterator<*mut __hash_node_ab28>, bool>;

pub type pair_9f05 = pair<__hash_const_iterator<*mut __hash_node_string_void_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_3045 = pair<__hash_const_iterator<*mut __hash_node_Handle_HeapObject_void_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_a9ec = pair<__hash_const_iterator<*mut __hash_node_Handle_Module_void_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_f591 = pair<__hash_const_iterator<*mut __hash_node_Handle_String__void_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_d5ad = pair<__hash_const_iterator<*mut __hash_node_Tagged_SourceTextModule_void_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_ea87 = pair<__hash_iterator<*mut __hash_node_c253>, bool>;

#[cfg(feature = "v8")]
pub type pair_000b = pair<__hash_iterator<*mut __hash_node_e6c1>, bool>;

#[cfg(feature = "v8")]
pub type pair_75ed = pair<__hash_iterator<*mut __hash_node_4d2b>, bool>;

#[cfg(feature = "v8")]
pub type pair_9f41 = pair<__hash_iterator<*mut __hash_node_8e58>, bool>;

#[cfg(feature = "v8")]
pub type pair_e6ea = pair<__hash_iterator<*mut __hash_node_a7e2>, bool>;

#[cfg(feature = "v8")]
pub type pair_ac77 = pair<__hash_iterator<*mut __hash_node_a67a>, bool>;

#[cfg(feature = "v8")]
pub type pair_126d = pair<__hash_iterator<*mut __hash_node_a7c8>, bool>;

#[cfg(feature = "v8")]
pub type pair_69f5 = pair<__hash_iterator<*mut __hash_node_9eb7>, bool>;

#[cfg(feature = "v8")]
pub type pair_bdea = pair<__hash_iterator<*mut __hash_node_639c>, bool>;

#[cfg(feature = "v8")]
pub type pair_6b73 = pair<__hash_iterator<*mut __hash_node_ada3>, bool>;

#[cfg(feature = "v8")]
pub type pair_5e52 = pair<__hash_iterator<*mut __hash_node_b561>, bool>;

#[cfg(feature = "v8")]
pub type pair_702a = pair<__hash_iterator<*mut __hash_node_aab3>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_2054 = pair<__hash_iterator<*mut __hash_node_2dd3>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_e2c0 = pair<__hash_iterator<*mut __hash_node_3120>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_d765 = pair<__hash_iterator<*mut __hash_node_f7c6>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_7c13 = pair<__hash_iterator<*mut __hash_node_0053>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_2f16 = pair<__hash_iterator<*mut __hash_node_0f90>, bool>;

#[cfg(feature = "v8")]
pub type pair_a097 = pair<__hash_iterator<*mut __hash_node_a6ad>, bool>;

pub type pair_ab32 = pair<__hash_iterator<*mut __hash_node_c957>, bool>;

pub type pair_2762 = pair<__hash_iterator<*mut __hash_node_9648>, bool>;

#[cfg(feature = "v8")]
pub type pair_dd52 = pair<__hash_iterator<*mut __hash_node_df8d>, bool>;

pub type pair_2ed6 = pair<__hash_iterator<*mut __hash_node_54df>, bool>;

#[cfg(feature = "v8")]
pub type pair_a31a = pair<__hash_iterator<*mut __hash_node_5227>, bool>;

pub type pair_117a = pair<__hash_iterator<*mut __hash_node_bd3b>, bool>;

#[cfg(feature = "v8")]
pub type pair_334e = pair<__hash_iterator<*mut __hash_node_6f99>, bool>;

#[cfg(feature = "v8")]
pub type pair_057c = pair<__hash_iterator<*mut __hash_node_2ed0>, bool>;

pub type pair_cf81 = pair<__hash_iterator<*mut __hash_node_5bed>, bool>;

#[cfg(feature = "v8")]
pub type pair_639f = pair<__hash_iterator<*mut __hash_node_e6e8>, bool>;

#[cfg(feature = "v8")]
pub type pair_0b09 = pair<__hash_iterator<*mut __hash_node_e118>, bool>;

pub type pair_b5d4 = pair<__hash_iterator<*mut __hash_node_3a4c>, bool>;

#[cfg(feature = "v8")]
pub type pair_7847 = pair<__hash_iterator<*mut __hash_node_8ab7>, bool>;

#[cfg(feature = "v8")]
pub type pair_1405 = pair<__hash_iterator<*mut __hash_node_0e35>, bool>;

#[cfg(feature = "v8")]
pub type pair_e15d = pair<__hash_iterator<*mut __hash_node_baea>, bool>;

#[cfg(feature = "v8")]
pub type pair_a2bc = pair<__hash_iterator<*mut __hash_node_9076>, bool>;

#[cfg(feature = "v8")]
pub type pair_1bf7 = pair<__hash_iterator<*mut __hash_node_7449>, bool>;

#[cfg(feature = "v8")]
pub type pair_1cc1 = pair<__hash_iterator<*mut __hash_node_d8d5>, bool>;

#[cfg(feature = "v8")]
pub type pair_545e = pair<__hash_iterator<*mut __hash_node_5591>, bool>;

#[cfg(feature = "v8")]
pub type pair_830a = pair<__hash_iterator<*mut __hash_node_4254>, bool>;

#[cfg(feature = "v8")]
pub type pair_7e48 = pair<__hash_iterator<*mut __hash_node_b983>, bool>;

#[cfg(feature = "v8")]
pub type pair_96c3 = pair<__hash_iterator<*mut __hash_node_4a64>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_d459 = pair<__hash_iterator<*mut __hash_node_57fd>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_2246 = pair<__hash_iterator<*mut __hash_node_0906>, bool>;

pub type pair_670a = pair<__hash_iterator<*mut __hash_node_425e>, bool>;

pub type pair_16bb = pair<__hash_iterator<*mut __hash_node_7615>, bool>;

pub type pair_1b66 = pair<__hash_iterator<*mut __hash_node_b13c>, bool>;

pub type pair_6d7b = pair<__hash_iterator<*mut __hash_node_6bfd>, bool>;

pub type pair_02e9 = pair<__hash_iterator<*mut __hash_node_4e92>, bool>;

pub type pair_4902 = pair<__hash_iterator<*mut __hash_node_18d6>, bool>;

#[cfg(feature = "v8")]
pub type pair_0056 = pair<__hash_iterator<*mut __hash_node_e137>, bool>;

#[cfg(feature = "v8")]
pub type pair_d50d = pair<__hash_iterator<*mut __hash_node_8ce2>, bool>;

#[cfg(feature = "v8")]
pub type pair_334a = pair<__hash_iterator<*mut __hash_node_922c>, bool>;

#[cfg(feature = "v8")]
pub type pair_2a48 = pair<__hash_iterator<*mut __hash_node_54bb>, bool>;

#[cfg(feature = "v8")]
pub type pair_6d4d = pair<__hash_iterator<*mut __hash_node_d494>, bool>;

pub type pair_4ce2 = pair<__hash_iterator<*mut __hash_node_5cec>, bool>;

pub type pair_6115 = pair<__hash_iterator<*mut __hash_node_d669>, bool>;

pub type pair_f0e0 = pair<__hash_iterator<*mut __hash_node_08ec>, bool>;

pub type pair_b7fa = pair<__hash_iterator<*mut __hash_node_7511>, bool>;

pub type pair_31c7 = pair<__hash_iterator<*mut __hash_node_e3c2>, bool>;

pub type pair_e9ac = pair<__hash_iterator<*mut __hash_node_9506>, bool>;

#[cfg(feature = "v8")]
pub type pair_f057 = pair<__hash_iterator<*mut __hash_node_6213>, bool>;

pub type pair_b117 = pair<__hash_iterator<*mut __hash_node_98e3>, bool>;

#[cfg(feature = "v8")]
pub type pair_37e1 = pair<__hash_iterator<*mut __hash_node_7fb2>, bool>;

#[cfg(feature = "v8")]
pub type pair_7737 = pair<__hash_iterator<*mut __hash_node_7c4a>, bool>;

#[cfg(feature = "v8")]
pub type pair_e2ef = pair<__hash_iterator<*mut __hash_node_c54d>, bool>;

#[cfg(feature = "v8")]
pub type pair_da69 = pair<__hash_iterator<*mut __hash_node_eaaf>, bool>;

#[cfg(feature = "v8")]
pub type pair_60c8 = pair<__hash_iterator<*mut __hash_node_301c>, bool>;

#[cfg(feature = "v8")]
pub type pair_132e = pair<__hash_iterator<*mut __hash_node_8afb>, bool>;

#[cfg(feature = "v8")]
pub type pair_9e45 = pair<__hash_iterator<*mut __hash_node_2e31>, bool>;

#[cfg(feature = "v8")]
pub type pair_927e = pair<__hash_iterator<*mut __hash_node_9a32>, bool>;

#[cfg(feature = "v8")]
pub type pair_4caf = pair<__hash_iterator<*mut __hash_node_55d5>, bool>;

#[cfg(feature = "v8")]
pub type pair_3e9f = pair<__hash_iterator<*mut __hash_node_d457>, bool>;

#[cfg(feature = "v8")]
pub type pair_807c = pair<__hash_iterator<*mut __hash_node_3fde>, __hash_iterator<*mut __hash_node_3fde>>;

#[cfg(feature = "v8")]
pub type pair_3b3d = pair<__hash_iterator<*mut __hash_node_63ff>, bool>;

#[cfg(feature = "v8")]
pub type pair_fd08 = pair<__hash_iterator<*mut __hash_node_ebb4>, bool>;

#[cfg(feature = "v8")]
pub type pair_6b87 = pair<__hash_iterator<*mut __hash_node_3bf9>, bool>;

#[cfg(feature = "v8")]
pub type pair_1cd4 = pair<__hash_iterator<*mut __hash_node_013d>, bool>;

#[cfg(feature = "v8")]
pub type pair_36b4 = pair<__hash_iterator<*mut __hash_node_6e32>, bool>;

#[cfg(feature = "v8")]
pub type pair_939f = pair<__hash_iterator<*mut __hash_node_0605>, bool>;

#[cfg(feature = "v8")]
pub type pair_80ff = pair<__hash_iterator<*mut __hash_node_4798>, bool>;

#[cfg(feature = "v8")]
pub type pair_c171 = pair<__hash_iterator<*mut __hash_node_105c>, bool>;

#[cfg(feature = "v8")]
pub type pair_2700 = pair<__hash_iterator<*mut __hash_node_0ddd>, bool>;

#[cfg(feature = "v8")]
pub type pair_1fb2 = pair<__hash_iterator<*mut __hash_node_be0e>, bool>;

#[cfg(feature = "v8")]
pub type pair_6ae5 = pair<__hash_iterator<*mut __hash_node_1ab5>, bool>;

#[cfg(feature = "v8")]
pub type pair_78d7 = pair<__hash_iterator<*mut __hash_node_e151>, bool>;

#[cfg(feature = "v8")]
pub type pair_9755 = pair<__hash_iterator<*mut __hash_node_f43b>, bool>;

#[cfg(feature = "v8")]
pub type pair_b398 = pair<__hash_iterator<*mut __hash_node_f869>, bool>;

#[cfg(feature = "v8")]
pub type pair_f2f5 = pair<__hash_iterator<*mut __hash_node_604b>, bool>;

#[cfg(feature = "v8")]
pub type pair_acab = pair<__hash_iterator<*mut __hash_node_63f1>, bool>;

#[cfg(feature = "v8")]
pub type pair_351e = pair<__hash_iterator<*mut __hash_node_4776>, bool>;

#[cfg(feature = "v8")]
pub type pair_0e86 = pair<__hash_iterator<*mut __hash_node_b6b4>, bool>;

#[cfg(feature = "v8")]
pub type pair_24d8 = pair<__hash_iterator<*mut __hash_node_7906>, bool>;

#[cfg(feature = "v8")]
pub type pair_40c7 = pair<__hash_iterator<*mut __hash_node_bd3e>, bool>;

#[cfg(feature = "v8")]
pub type pair_4620 = pair<__hash_iterator<*mut __hash_node_057e>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_00ca = pair<__hash_iterator<*mut __hash_node_30c1>, bool>;

#[cfg(feature = "v8")]
pub type pair_4e3e = pair<__hash_iterator<*mut __hash_node_5af7>, bool>;

#[cfg(feature = "v8")]
pub type pair_86aa = pair<__hash_iterator<*mut __hash_node_c5af>, bool>;

#[cfg(feature = "v8")]
pub type pair_3dfe = pair<__hash_iterator<*mut __hash_node_9a30>, bool>;

#[cfg(feature = "v8")]
pub type pair_b5c7 = pair<__hash_iterator<*mut __hash_node_65cb>, bool>;

#[cfg(feature = "v8")]
pub type pair_e17f = pair<__hash_iterator<*mut __hash_node_911d>, bool>;

#[cfg(feature = "testing")]
pub type pair_43f2 = pair<__hash_iterator<*mut __hash_node_06fd>, bool>;

#[cfg(feature = "v8")]
pub type pair_b979 = pair<__hash_iterator<*mut __hash_node_1443>, bool>;

#[cfg(feature = "v8")]
pub type pair_9fbc = pair<__hash_iterator<*mut __hash_node_f2e5>, bool>;

#[cfg(feature = "v8")]
pub type pair_5c4a = pair<__hash_iterator<*mut __hash_node_67c9>, bool>;

#[cfg(feature = "v8")]
pub type pair_30a8 = pair<__hash_iterator<*mut __hash_node_9117>, bool>;

#[cfg(feature = "v8")]
pub type pair_6cb2 = pair<__hash_iterator<*mut __hash_node_7c43>, bool>;

#[cfg(feature = "v8")]
pub type pair_928b = pair<__hash_iterator<*mut __hash_node_4a94>, bool>;

#[cfg(feature = "v8")]
pub type pair_3de9 = pair<__hash_iterator<*mut __hash_node_92b2>, bool>;

#[cfg(feature = "v8")]
pub type pair_e2ed = pair<__hash_iterator<*mut __hash_node_d9d0>, bool>;

pub type pair_1fef = pair<__hash_iterator<*mut __hash_node_d24d>, bool>;

#[cfg(feature = "v8")]
pub type pair_38a7 = pair<__hash_iterator<*mut __hash_node_b5c9>, bool>;

pub type pair_9cfd = pair<__hash_iterator<*mut __hash_node_f514>, bool>;

#[cfg(feature = "shell")]
pub type pair_4070 = pair<__hash_iterator<*mut __hash_node_shared_ptr_Worker_void_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_5edd = pair<__hash_iterator<*mut __hash_node_29fa>, bool>;

#[cfg(feature = "v8")]
pub type pair_acb1 = pair<__hash_iterator<*mut __hash_node_ab28>, bool>;

pub type pair_737e = pair<__hash_iterator<*mut __hash_node_string_void_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_ab7c = pair<__hash_iterator<*mut __hash_node_Handle_HeapObject_void_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_de84 = pair<__hash_iterator<*mut __hash_node_Handle_Module_void_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_e2f2 = pair<__hash_iterator<*mut __hash_node_Handle_String__void_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_b7e3 = pair<__hash_iterator<*mut __hash_node_Tagged_SourceTextModule_void_ptr>, bool>;

#[cfg(feature = "v8")]
pub type pair_c8a1 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_c253>>, bool>;

#[cfg(feature = "v8")]
pub type pair_0e2b = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_e6c1>>, bool>;

#[cfg(feature = "v8")]
pub type pair_7e8a = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_9eb7>>, bool>;

#[cfg(feature = "v8")]
pub type pair_2018 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_b561>>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_53d5 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_3120>>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_774d = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_0053>>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_ff8d = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_0f90>>, bool>;

#[cfg(feature = "v8")]
pub type pair_46cf = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_a6ad>>, bool>;

#[cfg(feature = "v8")]
pub type pair_eabb = pair<__hash_map_iterator<__hash_iterator_1be2>, bool>;

pub type pair_42ca = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_c957>>, bool>;

#[cfg(feature = "v8")]
pub type pair_b4d4 = pair<__hash_map_iterator<__hash_iterator_0910>, bool>;

pub type pair_2c12 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_9648>>, bool>;

#[cfg(feature = "v8")]
pub type pair_a167 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_df8d>>, bool>;

pub type pair_efae = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_54df>>, bool>;

pub type pair_0a11 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_bd3b>>, bool>;

#[cfg(feature = "v8")]
pub type pair_56cd = pair<__hash_map_iterator<__hash_iterator_28a9>, bool>;

#[cfg(feature = "v8")]
pub type pair_a81a = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_6f99>>, bool>;

#[cfg(feature = "v8")]
pub type pair_66e0 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_2ed0>>, bool>;

#[cfg(feature = "v8")]
pub type pair_5f31 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_e6e8>>, bool>;

#[cfg(feature = "v8")]
pub type pair_a286 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_e118>>, bool>;

#[cfg(feature = "v8")]
pub type pair_4263 = pair<__hash_map_iterator<__hash_iterator_0e43>, bool>;

pub type pair_214f = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_3a4c>>, bool>;

#[cfg(feature = "v8")]
pub type pair_694a = pair<__hash_map_iterator<__hash_iterator_b9d3>, bool>;

#[cfg(feature = "v8")]
pub type pair_2f1f = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_8ab7>>, bool>;

#[cfg(feature = "v8")]
pub type pair_d0f6 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_0e35>>, bool>;

#[cfg(feature = "v8")]
pub type pair_5493 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_baea>>, bool>;

#[cfg(feature = "v8")]
pub type pair_ced9 = pair<__hash_map_iterator<__hash_iterator_535a>, bool>;

#[cfg(feature = "v8")]
pub type pair_aba8 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_d8d5>>, bool>;

#[cfg(feature = "v8")]
pub type pair_2cea = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_4254>>, bool>;

pub type pair_310d = pair<__hash_map_iterator<__hash_iterator_8302>, bool>;

pub type pair_aed1 = pair<__hash_map_iterator<__hash_iterator_d41a>, bool>;

pub type pair_ebad = pair<__hash_map_iterator<__hash_iterator_0c20>, bool>;

#[cfg(feature = "unittests")]
pub type pair_a550 = pair<__hash_map_iterator<__hash_iterator_17f6>, bool>;

#[cfg(feature = "testing")]
pub type pair_a054 = pair<__hash_map_iterator<__hash_iterator_56b9>, bool>;

pub type pair_e3db = pair<__hash_map_iterator<__hash_iterator_0631>, bool>;

#[cfg(feature = "shell")]
pub type pair_e0f2 = pair<__hash_map_iterator<__hash_iterator_9f7a>, __hash_map_iterator<__hash_iterator_9f7a>>;

#[cfg(feature = "redline")]
pub type pair_3a57 = pair<__hash_map_iterator<__hash_iterator_a5f8>, bool>;

pub type pair_cd0e = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_7615>>, bool>;

pub type pair_4a63 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_6bfd>>, bool>;

pub type pair_d998 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_4e92>>, bool>;

pub type pair_4cb6 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_18d6>>, bool>;

#[cfg(feature = "v8")]
pub type pair_5d90 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_e137>>, bool>;

#[cfg(feature = "v8")]
pub type pair_58a8 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_8ce2>>, bool>;

#[cfg(feature = "v8")]
pub type pair_3228 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_922c>>, bool>;

#[cfg(feature = "v8")]
pub type pair_9e1e = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_54bb>>, bool>;

#[cfg(feature = "v8")]
pub type pair_54ef = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_d494>>, bool>;

pub type pair_f1e5 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_5cec>>, bool>;

pub type pair_010b = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_d669>>, bool>;

pub type pair_2ce3 = pair<__hash_map_iterator<__hash_iterator_677f>, bool>;

pub type pair_3543 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_08ec>>, bool>;

pub type pair_f592 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_e3c2>>, bool>;

pub type pair_c7ea = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_9506>>, bool>;

#[cfg(feature = "v8")]
pub type pair_a696 = pair<__hash_map_iterator<__hash_iterator_b055>, bool>;

pub type pair_7718 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_98e3>>, bool>;

#[cfg(feature = "shell")]
pub type pair_d90b = pair<__hash_map_iterator<__hash_iterator_d1f7>, bool>;

#[cfg(feature = "v8")]
pub type pair_4b6f = pair<__hash_map_iterator<__hash_iterator_ffdf>, bool>;

#[cfg(feature = "v8")]
pub type pair_b434 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_7fb2>>, bool>;

#[cfg(feature = "v8")]
pub type pair_e776 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_7c4a>>, bool>;

#[cfg(feature = "v8")]
pub type pair_ef73 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_c54d>>, bool>;

#[cfg(feature = "v8")]
pub type pair_753a = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_eaaf>>, bool>;

#[cfg(feature = "v8")]
pub type pair_3d0e = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_301c>>, bool>;

#[cfg(feature = "v8")]
pub type pair_52da = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_8afb>>, bool>;

#[cfg(feature = "v8")]
pub type pair_a0e8 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_2e31>>, bool>;

#[cfg(feature = "v8")]
pub type pair_c835 = pair<__hash_map_iterator<__hash_iterator_cd8d>, bool>;

#[cfg(feature = "v8")]
pub type pair_3c89 = pair<__hash_map_iterator<__hash_iterator_e3ed>, bool>;

#[cfg(feature = "v8")]
pub type pair_e380 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_d457>>, bool>;

#[cfg(feature = "v8")]
pub type pair_cad7 = pair<
    __hash_map_iterator<__hash_iterator<*mut __hash_node_3fde>>,
    __hash_map_iterator<__hash_iterator<*mut __hash_node_3fde>>,
>;

#[cfg(feature = "v8")]
pub type pair_c7e2 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_0605>>, bool>;

#[cfg(feature = "v8")]
pub type pair_e785 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_4798>>, bool>;

#[cfg(feature = "v8")]
pub type pair_da9b = pair<__hash_map_iterator<__hash_iterator_621f>, bool>;

#[cfg(feature = "v8")]
pub type pair_4701 = pair<__hash_map_iterator<__hash_iterator_7535>, bool>;

#[cfg(feature = "v8")]
pub type pair_404f = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_105c>>, bool>;

#[cfg(feature = "v8")]
pub type pair_3344 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_0ddd>>, bool>;

#[cfg(feature = "v8")]
pub type pair_d901 = pair<__hash_map_iterator<__hash_iterator_b36f>, bool>;

#[cfg(feature = "v8")]
pub type pair_8c02 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_be0e>>, bool>;

#[cfg(feature = "v8")]
pub type pair_4e26 = pair<__hash_map_iterator<__hash_iterator_d6f5>, bool>;

#[cfg(feature = "v8")]
pub type pair_1db8 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_1ab5>>, bool>;

#[cfg(feature = "v8")]
pub type pair_23c3 = pair<__hash_map_iterator<__hash_iterator_65d5>, bool>;

#[cfg(feature = "v8")]
pub type pair_90a3 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_f869>>, bool>;

#[cfg(feature = "v8")]
pub type pair_159c = pair<__hash_map_iterator<__hash_iterator_2436>, bool>;

#[cfg(feature = "v8")]
pub type pair_985d = pair<__hash_map_iterator<__hash_iterator_846e>, bool>;

#[cfg(feature = "v8")]
pub type pair_8165 = pair<__hash_map_iterator<__hash_iterator_ba9d>, bool>;

#[cfg(feature = "v8")]
pub type pair_6185 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_63f1>>, bool>;

#[cfg(feature = "v8")]
pub type pair_5c6c = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_b6b4>>, bool>;

#[cfg(feature = "v8")]
pub type pair_f726 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_7906>>, bool>;

#[cfg(feature = "v8")]
pub type pair_7f51 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_bd3e>>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_e235 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_30c1>>, bool>;

#[cfg(feature = "v8")]
pub type pair_8dfa = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_c5af>>, bool>;

#[cfg(feature = "v8")]
pub type pair_ea53 = pair<__hash_map_iterator<__hash_iterator_b114>, bool>;

pub type pair_4d9e = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_d24d>>, bool>;

#[cfg(feature = "v8")]
pub type pair_2390 = pair<__hash_map_iterator<__hash_iterator<*mut __hash_node_b5c9>>, bool>;

#[cfg(feature = "unittests")]
pub type pair_c1c7 =
    pair<__map_const_iterator<__tree_const_iterator_ff28>, __map_const_iterator<__tree_const_iterator_ff28>>;

#[cfg(feature = "benchmarks")]
pub type pair_52eb = pair<__map_iterator<__tree_iterator_5fba>, bool>;

pub type pair_b505 = pair<__map_iterator<__tree_iterator_af2b>, bool>;

#[cfg(feature = "v8")]
pub type pair_ee4d = pair<__map_iterator<__tree_iterator_6932>, bool>;

#[cfg(feature = "v8")]
pub type pair_af7f = pair<__map_iterator<__tree_iterator_f7aa>, bool>;

#[cfg(feature = "v8")]
pub type pair_242c = pair<__map_iterator<__tree_iterator_e799>, bool>;

#[cfg(feature = "v8")]
pub type pair_8664 = pair<__map_iterator<__tree_iterator_d174>, bool>;

pub type pair_36ac = pair<__map_iterator<__tree_iterator_5588>, bool>;

#[cfg(feature = "cctest")]
pub type pair_3665 = pair<__map_iterator<__tree_iterator_72c6>, bool>;

#[cfg(feature = "v8")]
pub type pair_7043 = pair<__map_iterator<__tree_iterator_f0f7>, bool>;

pub type pair_b5d2 = pair<__map_iterator<__tree_iterator_730f>, bool>;

pub type pair_b2ed = pair<__map_iterator<__tree_iterator_8063>, bool>;

pub type pair_91d8 = pair<__map_iterator<__tree_iterator_a890>, bool>;

#[cfg(feature = "unittests")]
pub type pair_4185 = pair<__map_iterator<__tree_iterator_5447>, bool>;

#[cfg(feature = "v8")]
pub type pair_5f05 = pair<__map_iterator<__tree_iterator_2f8d>, bool>;

#[cfg(feature = "v8")]
pub type pair_2a61 = pair<__map_iterator<__tree_iterator_423b>, bool>;

#[cfg(feature = "unittests")]
pub type pair_21b3 = pair<__map_iterator<__tree_iterator_e4d2>, bool>;

#[cfg(feature = "v8")]
pub type pair_82a9 = pair<__map_iterator<__tree_iterator_acd4>, bool>;

#[cfg(feature = "v8")]
pub type pair_f45c = pair<__map_iterator<__tree_iterator_4bc5>, bool>;

#[cfg(feature = "unittests")]
pub type pair_8ffd = pair<__map_iterator<__tree_iterator_00d9>, bool>;

#[cfg(feature = "v8")]
pub type pair_cc80 = pair<__map_iterator<__tree_iterator_a6cd>, bool>;

#[cfg(feature = "v8")]
pub type pair_569a = pair<__map_iterator<__tree_iterator_a60a>, bool>;

#[cfg(feature = "v8")]
pub type pair_ffa6 = pair<__map_iterator<__tree_iterator_5d2e>, bool>;

#[cfg(feature = "v8")]
pub type pair_b27f = pair<__map_iterator<__tree_iterator_547e>, bool>;

#[cfg(feature = "v8")]
pub type pair_d1c9 = pair<__map_iterator<__tree_iterator_a7fc>, bool>;

#[cfg(feature = "v8")]
pub type pair_e197 = pair<__map_iterator<__tree_iterator_4a4b>, bool>;

#[cfg(feature = "v8")]
pub type pair_8d4e = pair<__map_iterator<__tree_iterator_2192>, bool>;

pub type pair_537f = pair<__map_iterator<__tree_iterator_470e>, bool>;

#[cfg(feature = "shell")]
pub type pair_1397 = pair<__map_iterator<__tree_iterator_c53f>, bool>;

#[cfg(feature = "shell")]
pub type pair_0f4c = pair<__map_iterator<__tree_iterator_3784>, bool>;

pub type pair_0a8f = pair<__map_iterator<__tree_iterator_8f1b>, bool>;

#[cfg(feature = "v8")]
pub type pair_06ce = pair<__map_iterator<__tree_iterator_2d6a>, bool>;

#[cfg(feature = "v8")]
pub type pair_12de = pair<__map_iterator<__tree_iterator_e0cb>, bool>;

#[cfg(feature = "v8")]
pub type pair_64d8 = pair<__map_iterator<__tree_iterator_a2d3>, bool>;

#[cfg(feature = "shell")]
pub type pair_c261 = pair<__map_iterator<__tree_iterator_a665>, bool>;

#[cfg(feature = "cctest")]
pub type pair_fd39 = pair<__map_iterator<__tree_iterator_7aa8>, bool>;

#[cfg(feature = "benchmarks")]
pub type pair_ad47 = pair<__map_iterator<__tree_iterator_c21f>, bool>;

#[cfg(feature = "unittests")]
pub type pair_9053 = pair<__map_iterator<__tree_iterator_5292>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_99d0 = pair<__map_iterator<__tree_iterator_e890>, bool>;

pub type pair_a98b = pair<__map_iterator<__tree_iterator_988f>, bool>;

#[cfg(feature = "redline")]
pub type pair_9b51 = pair<__map_iterator<__tree_iterator_3fdf>, bool>;

#[cfg(feature = "redline")]
pub type pair_b8f6 = pair<__map_iterator<__tree_iterator_d14f>, bool>;

#[cfg(feature = "redline")]
pub type pair_eeb5 = pair<__map_iterator<__tree_iterator_25f7>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_ddf2 = pair<__map_iterator<__tree_iterator_29fc>, bool>;

#[cfg(feature = "v8")]
pub type pair_d545 = pair<__map_iterator<__tree_iterator_678a>, bool>;

#[cfg(feature = "v8")]
pub type pair_bb7b = pair<__map_iterator<__tree_iterator_f541>, bool>;

#[cfg(feature = "v8")]
pub type pair_7a94 = pair<__map_iterator<__tree_iterator_7c45>, bool>;

#[cfg(feature = "testing")]
pub type pair_de10 = pair<__map_iterator<__tree_iterator_eaa4>, bool>;

pub type pair_7d89 = pair<__map_iterator<__tree_iterator_846b>, bool>;

#[cfg(feature = "unittests")]
pub type pair_1a71 = pair<__map_iterator<__tree_iterator_7924>, bool>;

#[cfg(feature = "unittests")]
pub type pair_6dad = pair<__map_iterator<__tree_iterator_9bf2>, bool>;

pub type pair_f087 = pair<__map_iterator<__tree_iterator_a414>, bool>;

#[cfg(feature = "v8")]
pub type pair_3821 = pair<__map_iterator<__tree_iterator_d8a4>, bool>;

#[cfg(feature = "v8")]
pub type pair_d660 = pair<__map_iterator<__tree_iterator_e782>, bool>;

#[cfg(feature = "cctest")]
pub type pair_7df4 = pair<__map_iterator<__tree_iterator_5673>, bool>;

#[cfg(feature = "unittests")]
pub type pair_abeb = pair<__map_iterator<__tree_iterator_03f3>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_5042 = pair<__map_iterator<__tree_iterator_9871>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_fcb5 = pair<__map_iterator<__tree_iterator_9fe8>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_c128 = pair<__map_iterator<__tree_iterator_f613>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_26ba = pair<__map_iterator<__tree_iterator_bffd>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_d6d5 = pair<__map_iterator<__tree_iterator_1821>, bool>;

#[cfg(feature = "unittests")]
pub type pair_edce = pair<__map_iterator<__tree_iterator_1ae8>, bool>;

#[cfg(feature = "v8")]
pub type pair_d741 = pair<__map_iterator<__tree_iterator_432a>, bool>;

pub type pair_f75d = pair<__map_iterator<__tree_iterator_c9f6>, bool>;

pub type pair_b314 = pair<__map_iterator<__tree_iterator_398c>, bool>;

pub type pair_4d7e = pair<__map_iterator<__tree_iterator_0c80>, bool>;

#[cfg(feature = "v8")]
pub type pair_f4f5 = pair<__map_iterator<__tree_iterator_8dfa>, bool>;

pub type pair_d27b = pair<__map_iterator<__tree_iterator_ce59>, bool>;

pub type pair_1231 = pair<__map_iterator<__tree_iterator_ce59>, __map_iterator<__tree_iterator_ce59>>;

#[cfg(feature = "v8")]
pub type pair_d44d = pair<__map_iterator<__tree_iterator_5dd4>, bool>;

#[cfg(feature = "v8")]
pub type pair_f221 = pair<__map_iterator<__tree_iterator_d4f2>, bool>;

#[cfg(feature = "v8")]
pub type pair_bc55 = pair<__map_iterator<__tree_iterator_8364>, bool>;

#[cfg(feature = "v8")]
pub type pair_f590 = pair<__map_iterator<__tree_iterator_0d40>, bool>;

#[cfg(feature = "v8")]
pub type pair_1b37 = pair<__map_iterator<__tree_iterator_2812>, bool>;

#[cfg(feature = "v8")]
pub type pair_7e60 = pair<__map_iterator<__tree_iterator_e863>, bool>;

#[cfg(feature = "v8")]
pub type pair_b7a0 = pair<__map_iterator<__tree_iterator_0811>, bool>;

#[cfg(feature = "v8")]
pub type pair_7720 = pair<__map_iterator<__tree_iterator_2f82>, bool>;

#[cfg(feature = "v8")]
pub type pair_8881 = pair<__map_iterator<__tree_iterator_5a2f>, bool>;

pub type pair_5efe = pair<__map_iterator<__tree_iterator_8c32>, bool>;

#[cfg(feature = "unittests")]
pub type pair_391d = pair<__map_iterator<__tree_iterator_ae44>, bool>;

#[cfg(feature = "v8")]
pub type pair_c35d = pair<__map_iterator<__tree_iterator_401f>, bool>;

#[cfg(feature = "v8")]
pub type pair_897a = pair<__map_iterator<__tree_iterator_8a06>, __map_iterator<__tree_iterator_8a06>>;

#[cfg(feature = "v8")]
pub type pair_a1bc = pair<__map_iterator<__tree_iterator_a99e>, bool>;

#[cfg(feature = "v8")]
pub type pair_84d4 = pair<__map_iterator<__tree_iterator_1fab>, bool>;

pub type pair_7ec6 = pair<__map_iterator<__tree_iterator_21be>, bool>;

#[cfg(feature = "v8")]
pub type pair_1372 = pair<__map_iterator<__tree_iterator_d05c>, bool>;

#[cfg(feature = "v8")]
pub type pair_8f96 = pair<__map_iterator<__tree_iterator_a3f4>, bool>;

#[cfg(feature = "v8")]
pub type pair_e157 = pair<__map_iterator<__tree_iterator_4424>, bool>;

#[cfg(feature = "v8")]
pub type pair_0a1b = pair<__map_iterator<__tree_iterator_5bfd>, bool>;

#[cfg(feature = "v8")]
pub type pair_dea0 = pair<__map_iterator<__tree_iterator_8fad>, bool>;

#[cfg(feature = "v8")]
pub type pair_ff57 = pair<__map_iterator<__tree_iterator_317c>, bool>;

#[cfg(feature = "unittests")]
pub type pair_2a92 = pair<__map_iterator<__tree_iterator_a877>, bool>;

#[cfg(feature = "unittests")]
pub type pair_5efc = pair<__map_iterator<__tree_iterator_b035>, bool>;

#[cfg(feature = "unittests")]
pub type pair_7553 = pair<__map_iterator<__tree_iterator_35ef>, bool>;

#[cfg(feature = "v8")]
pub type pair_0e50 = pair<__map_iterator<__tree_iterator_7fcd>, bool>;

#[cfg(feature = "v8")]
pub type pair_d632 = pair<__map_iterator<__tree_iterator_26cf>, bool>;

#[cfg(feature = "v8")]
pub type pair_c26d = pair<__map_iterator<__tree_iterator_cf5f>, bool>;

#[cfg(feature = "v8")]
pub type pair_5e38 = pair<__map_iterator<__tree_iterator_914e>, bool>;

#[cfg(feature = "v8")]
pub type pair_298f = pair<__map_iterator<__tree_iterator_e836>, bool>;

#[cfg(feature = "v8")]
pub type pair_4c09 = pair<__map_iterator<__tree_iterator_2e03>, bool>;

#[cfg(feature = "v8")]
pub type pair_0161 = pair<__map_iterator<__tree_iterator_aebf>, bool>;

#[cfg(feature = "v8")]
pub type pair_f73c = pair<__map_iterator<__tree_iterator_58a7>, bool>;

#[cfg(feature = "v8")]
pub type pair_b376 = pair<__map_iterator<__tree_iterator_1b75>, bool>;

#[cfg(feature = "v8")]
pub type pair_49af = pair<__map_iterator<__tree_iterator_8fbc>, bool>;

#[cfg(feature = "unittests")]
pub type pair_81b1 = pair<__map_iterator<__tree_iterator_b2cb>, bool>;

#[cfg(feature = "v8")]
pub type pair_ffea = pair<__map_iterator<__tree_iterator_02cb>, bool>;

#[cfg(feature = "v8")]
pub type pair_f571 = pair<__map_iterator<__tree_iterator_41b7>, bool>;

#[cfg(feature = "v8")]
pub type pair_3357 = pair<__map_iterator<__tree_iterator_85ef>, bool>;

#[cfg(feature = "v8")]
pub type pair_1ffd = pair<__map_iterator<__tree_iterator_145d>, bool>;

#[cfg(feature = "v8")]
pub type pair_9ec6 = pair<__map_iterator<__tree_iterator_d7c6>, bool>;

#[cfg(feature = "v8")]
pub type pair_8d97 = pair<__map_iterator<__tree_iterator_e97e>, bool>;

#[cfg(feature = "v8")]
pub type pair_542e = pair<__map_iterator<__tree_iterator_7e95>, bool>;

#[cfg(feature = "v8")]
pub type pair_917a = pair<__map_iterator<__tree_iterator_c475>, bool>;

#[cfg(feature = "v8")]
pub type pair_82aa = pair<__map_iterator<__tree_iterator_a274>, bool>;

#[cfg(feature = "v8")]
pub type pair_0cc9 = pair<__map_iterator<__tree_iterator_d060>, bool>;

#[cfg(feature = "v8")]
pub type pair_8305 = pair<__map_iterator<__tree_iterator_1ac4>, bool>;

#[cfg(feature = "v8")]
pub type pair_012b = pair<__map_iterator<__tree_iterator_6c58>, bool>;

#[cfg(feature = "v8")]
pub type pair_ad95 = pair<__map_iterator<__tree_iterator_bdb7>, bool>;

#[cfg(feature = "v8")]
pub type pair_ea04 = pair<__map_iterator<__tree_iterator_5d4c>, bool>;

#[cfg(feature = "v8")]
pub type __Cr_pair_0767_10767 = pair<__map_iterator<__tree_iterator_6757>, bool>;

#[cfg(feature = "v8")]
pub type pair_a41a = pair<__map_iterator<__tree_iterator_3734>, bool>;

#[cfg(feature = "v8")]
pub type pair_6494 = pair<__map_iterator<__tree_iterator_3dda>, bool>;

#[cfg(feature = "v8")]
pub type pair_902a = pair<__map_iterator<__tree_iterator_00b2>, bool>;

#[cfg(feature = "v8")]
pub type pair_fdb2 = pair<__map_iterator<__tree_iterator_6baa>, bool>;

#[cfg(feature = "v8")]
pub type pair_da25 = pair<__map_iterator<__tree_iterator_d404>, bool>;

#[cfg(feature = "v8")]
pub type pair_1f5e = pair<__map_iterator<__tree_iterator_42b5>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_13c7 = pair<__map_iterator<__tree_iterator_3813>, bool>;

#[cfg(feature = "torque_base")]
pub type pair_fe2e = pair<__map_iterator<__Cr___tree_iterator_0cf1_e0cf1>, bool>;

#[cfg(feature = "v8")]
pub type pair_1f71 = pair<__map_iterator<__tree_iterator_4a96>, bool>;

#[cfg(feature = "v8")]
pub type pair_3839 = pair<__map_iterator<__tree_iterator_178d>, bool>;

#[cfg(feature = "v8")]
pub type pair_593b = pair<__map_iterator<__tree_iterator_b17b>, bool>;

pub type pair_afad = pair<__wrap_iter<*mut i8>, __wrap_iter<*mut i8>>;

pub type pair_6dbd = pair<__wrap_iter<*const i8>, __wrap_iter<*const i8>>;

pub type pair_dae1 = pair<__wrap_iter<*const i32>, __wrap_iter<*const i32>>;

pub type pair_8ac1 = pair<__wrap_iter<*const u8>, __wrap_iter<*const u8>>;

pub type pair_e701 = pair<__wrap_iter<*const u16>, __wrap_iter<*const u16>>;

#[cfg(feature = "torque_base")]
pub type pair_f4d0 = pair<__wrap_iter<*mut *const ExternMacro>, __wrap_iter<*mut *const ExternMacro>>;

pub type pair_95e3 = pair<__wrap_iter<*mut f64>, __wrap_iter<*mut f64>>;

pub type pair_1ffb = pair<__wrap_iter<*mut f32>, __wrap_iter<*mut f32>>;

pub type pair_90db = pair<__wrap_iter<*mut i32>, __wrap_iter<*mut i32>>;

pub type pair_baf7 =
    pair<__wrap_iter<*mut pair_span_const_u8_span_const_u8>, __wrap_iter<*mut pair_span_const_u8_span_const_u8>>;

#[cfg(feature = "v8")]
pub type pair_2cb7 = pair<__wrap_iter<*mut pair_span_const_u8_f2cd>, __wrap_iter<*mut pair_span_const_u8_f2cd>>;

pub type pair_a803 = pair<__wrap_iter<*mut basic_string<i8>>, __wrap_iter<*mut basic_string<i8>>>;

#[cfg(feature = "testing")]
pub type pair_502c = pair<__wrap_iter<*mut *mut TestInfo>, __wrap_iter<*mut *mut TestInfo>>;

pub type pair_e85d = pair<__wrap_iter<*mut u8>, __wrap_iter<*mut u8>>;

pub type pair_f3c4 = pair<__wrap_iter<*mut u32>, __wrap_iter<*mut u32>>;

pub type pair_5d0b = pair<__wrap_iter<*mut usize>, __wrap_iter<*mut usize>>;

#[cfg(feature = "v8")]
pub type pair_c70e = pair<__wrap_iter<*mut CaseInfo>, __wrap_iter<*mut CaseInfo>>;

#[cfg(feature = "v8")]
pub type pair_ebaf = pair<__wrap_iter<*mut WasmExport>, __wrap_iter<*mut WasmExport>>;

pub type pair_b77e = pair<
    move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
    move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
>;

#[cfg(feature = "v8")]
pub type __Cr_pair_9fd5_69fd5 = pair<
    move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
>;

#[cfg(feature = "v8")]
pub type pair_bccf = pair<move_iterator<__wrap_iter<*mut PooledPage>>, move_iterator<__wrap_iter<*mut PooledPage>>>;

#[cfg(feature = "v8")]
pub type pair_f46b =
    pair<move_iterator<__wrap_iter<*mut DeserializationUnit>>, move_iterator<__wrap_iter<*mut DeserializationUnit>>>;

#[cfg(feature = "v8")]
pub type pair_3db7 =
    pair<move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>, move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>>;

#[cfg(feature = "v8")]
pub type pair_7f80 = pair<*mut *mut pair<*const PendingAssessment, i32>, *mut *mut pair<*const PendingAssessment, i32>>;

pub type pair_ef44 = pair<*mut pair<*const rt::c_void, *const rt::c_void>, bool>;

pub type pair_pair_i32_i32_ptr_bool = pair<*mut pair<i32, i32>, bool>;

pub type pair_e338 = pair<*mut pair<i32, usize>, *mut pair<i32, usize>>;

#[cfg(feature = "unittests")]
pub type pair_pair_i32_MockNodeInfo_ptr_bool = pair<*mut pair<i32, MockNodeInfo>, bool>;

#[cfg(feature = "unittests")]
pub type pair_2f46 = pair<*mut pair<i32, KnaMap_i32_i32_4>, bool>;

#[cfg(feature = "v8")]
pub type pair_pair_i32_Node_ptr_ptr_isize = pair<*mut pair<i32, *mut crate::src::maglev::maglev_ir::Node>, isize>;

#[cfg(feature = "v8")]
pub type pair_f8e8 = pair<
    *mut pair<i32, *mut crate::src::maglev::maglev_ir::Node>,
    *mut pair<i32, *mut crate::src::maglev::maglev_ir::Node>,
>;

#[cfg(feature = "v8")]
pub type pair_4817 = pair<*mut *mut pair<i32, V8StackTraceId>, *mut *mut pair<i32, V8StackTraceId>>;

#[cfg(feature = "redline")]
pub type pair_52ad = pair<*mut pair<Builder_Slot, *mut Statement>, isize>;

#[cfg(feature = "redline")]
pub type pair_69e3 = pair<*mut pair<Builder_Slot, *mut Statement>, *mut pair<Builder_Slot, *mut Statement>>;

#[cfg(feature = "v8")]
pub type pair_7781 = pair<*mut pair<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>;

pub type pair_pair_u32_u32_ptr_bool = pair<*mut pair<u32, u32>, bool>;

#[cfg(feature = "unittests")]
pub type pair_666a = pair<*mut pair<u32, MockAvailableExpression>, bool>;

#[cfg(feature = "v8")]
pub type pair_7a99 = pair<*mut pair<u32, KnownNodeAspects_AvailableExpression>, bool>;

pub type pair_pair_usize_i32_ptr_isize = pair<*mut pair<usize, i32>, isize>;

pub type pair_830f = pair<*mut pair<usize, i32>, *mut pair<usize, i32>>;

pub type pair_pair_usize_u32_ptr_bool = pair<*mut pair<usize, u32>, bool>;

pub type pair_7c88 = pair<*mut *mut pair<usize, usize>, *mut *mut pair<usize, usize>>;

pub type pair_pair_usize_usize_ptr_bool = pair<*mut pair<usize, usize>, bool>;

#[cfg(feature = "v8")]
pub type pair_b704 = pair<*mut pair<usize, *mut NormalPage>, bool>;

#[cfg(feature = "v8")]
pub type pair_60e3 = pair<pair<InstanceType, InstanceType>, pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type pair_574f = pair<*mut pair<InstanceType, MapRef>, *mut pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type pair_673a = pair<*mut pair<*mut ValueNode, NodeInfo>, bool>;

#[cfg(feature = "v8")]
pub type __Cr_pair_e707_ce707 = pair<*mut pair<*mut ValueNode, *mut ValueNode>, bool>;

#[cfg(feature = "v8")]
pub type __Cr_pair_0767_40767 = pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;

#[cfg(feature = "v8")]
pub type pair_e682 = pair<
    *mut *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    *mut *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
>;

#[cfg(feature = "v8")]
pub type pair_cdc2 = pair<
    *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
>;

#[cfg(feature = "torque_base")]
pub type pair_df3e = pair<reverse_iterator<*mut *const ExternMacro>, reverse_iterator<*mut *const ExternMacro>>;

pub type pair_bd98 = pair<
    reverse_iterator<*mut pair_span_const_u8_span_const_u8>,
    reverse_iterator<*mut pair_span_const_u8_span_const_u8>,
>;

#[cfg(feature = "v8")]
pub type pair_48cc =
    pair<reverse_iterator<*mut pair_span_const_u8_f2cd>, reverse_iterator<*mut pair_span_const_u8_f2cd>>;

#[cfg(feature = "testing")]
pub type pair_f138 = pair<reverse_iterator<*mut *mut TestInfo>, reverse_iterator<*mut *mut TestInfo>>;

pub type pair_6708 = pair<reverse_iterator<*mut u32>, reverse_iterator<*mut u32>>;

#[cfg(feature = "v8")]
pub type pair_8553 = pair<reverse_iterator<*mut CaseInfo>, reverse_iterator<*mut CaseInfo>>;

#[cfg(feature = "v8")]
pub type pair_ec57 = pair<reverse_iterator<*mut SwitchOp_Case>, reverse_iterator<*mut SwitchOp_Case>>;

#[cfg(feature = "v8")]
pub type pair_33b6 = pair<reverse_iterator<*mut *mut Tree>, reverse_iterator<*mut *mut Tree>>;

#[cfg(feature = "v8")]
pub type pair_d728 = pair<reverse_iterator<*mut WasmExport>, reverse_iterator<*mut WasmExport>>;

#[cfg(feature = "v8")]
pub type pair_9527 = pair<shared_ptr<TaskRunner>, unique_ptr_LogCodesTask>;

#[cfg(feature = "v8")]
pub type pair_shared_ptr_NativeModule_bool = pair<shared_ptr<NativeModule>, bool>;

#[cfg(feature = "v8")]
pub type pair_5612 = pair<*mut shared_ptr<StackFrame>, *mut shared_ptr<StackFrame>>;

pub type pair_span_const_u8_span_const_u8 = pair<__Cr_span_af3c9<u8, *const u8>, __Cr_span_af3c9<u8, *const u8>>;

#[cfg(feature = "unittests")]
pub type pair_span_const_u8_9d38 = pair<__Cr_span_af3c9<u8, *const u8>, unique_ptr_TestObject>;

#[cfg(feature = "v8")]
pub type pair_span_const_u8_f2cd = pair<__Cr_span_af3c9<u8, *const u8>, unique_ptr_DomainDispatcher>;

pub type pair_span_const_u8_member = pair<__Cr_span_af3c9<u8, *const u8>, rt::MemberFn>;

pub type pair_string_ptr_ptr_string_ptr_ptr = pair<*mut *mut basic_string<i8>, *mut *mut basic_string<i8>>;

pub type pair_string_ptr_bool = pair<*mut basic_string<i8>, bool>;

pub type pair_string_ptr_string_ptr = pair<*mut basic_string<i8>, *mut basic_string<i8>>;

pub type pair_string_isize = pair<basic_string<i8>, isize>;

#[cfg(feature = "unittests")]
pub type pair_string_Regexp_ptr = pair<basic_string<i8>, *mut Regexp>;

#[cfg(feature = "redline")]
pub type pair_string_JsonValue = pair<basic_string<i8>, crate::experimental::redline::base::json_parser::JsonValue>;

#[cfg(feature = "debug_helper")]
pub type pair_string_5a2e = pair<basic_string<i8>, vector_unique_ptr_ObjectProperty>;

#[cfg(feature = "unittests")]
pub type pair_string_ByteSize = pair<basic_string<i8>, StrongAlias<ByteSizeTag, usize>>;

#[cfg(feature = "unittests")]
pub type pair_string_Handle_Object = pair<basic_string<i8>, Handle<Object>>;

#[cfg(feature = "unittests")]
pub type pair_string_Handle_Smi = pair<basic_string<i8>, Handle<Smi>>;

pub type pair_string_view_ptr_bool = pair<*mut basic_string_view<i8, char_traits_i8>, bool>;

pub type pair_string_view_ptr_string_view_ptr =
    pair<*mut basic_string_view<i8, char_traits_i8>, *mut basic_string_view<i8, char_traits_i8>>;

pub type pair_string_view_bool = pair<basic_string_view<i8, char_traits_i8>, bool>;

pub type pair_string_view_const_i8_ptr = pair<basic_string_view<i8, char_traits_i8>, *const i8>;

#[cfg(feature = "redline")]
pub type pair_string_view_Expression_ptr = pair<basic_string_view<i8, char_traits_i8>, *mut Expression>;

pub type pair_string_view_string_view =
    pair<basic_string_view<i8, char_traits_i8>, basic_string_view<i8, char_traits_i8>>;

pub type pair_string_view_SectionCode = pair<basic_string_view<i8, char_traits_i8>, SectionCode>;

#[cfg(feature = "v8")]
pub type pair_SandboxChars_u32 = pair<__Cr_unique_ptr_3dab3<u8, SandboxFreeDeleter>, u32>;

#[cfg(feature = "v8")]
pub type pair_3721 = pair<__Cr_unique_ptr_BackingStore_43bf7, __Cr_optional_15d95<i32>>;

impl<T: Copy, U: Copy> pair<__Cr_vector_a38e9<T, allocator<T>>, __Cr_vector_a38e9<U, allocator<U>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_942e7(this: *mut Self) {
        __Cr_vector_a38e9::<U, allocator<U>>::__Cr_dtor_6810b(&raw mut (*this).second);
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(&raw mut (*this).first);
    }
}

#[cfg(feature = "unittests")]
pub type pair_3bd7 = pair<PolymorphicMatcher<HasSubstrMatcher_string>, LineAndColumn>;

#[cfg(feature = "v8")]
pub type pair_u32_36f2 = pair<u32, *const ZoneVector<MachineType>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_u32_UnresolvedForwardRef_55b09 = pair<u32, Deserializer_UnresolvedForwardRef<Isolate>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_u32_UnresolvedForwardRef_a616e = pair<u32, Deserializer_UnresolvedForwardRef<LocalIsolate>>;

pub type __Cr_pair_fn_void_ptr_0232b = pair<Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>, *mut rt::c_void>;

#[cfg(feature = "v8")]
pub type __Cr_pair_fn_void_ptr_6cd87 = pair<
    Option<
        unsafe fn(
            *mut crate::include::v8_isolate::Isolate,
            *const Local<Value>,
            u16,
            *mut rt::c_void,
        ) -> EmbedderGraph_Node_Detachedness,
    >,
    *mut rt::c_void,
>;

#[cfg(feature = "testing")]
pub type pair_ea06 = pair<*mut Global<Context>, *mut Global<Context>>;

#[cfg(feature = "v8")]
pub type pair_Global_Context_const_i8_ptr = pair<Global<Context>, *const i8>;

#[cfg(feature = "shell")]
pub type pair_Global_Context_Global_Function = pair<Global<Context>, Global<Function>>;

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> pair<Global<T>, Global<U>> {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_dtor_455a9(this: *mut Self) {
        Global::<U>::dtor(&raw mut (*this).second);
        Global::<T>::dtor(&raw mut (*this).first);
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_21ac9(this: *mut Self, p1: *mut Self) {
        Global::<T>::ctor(&raw mut (*this).first, &raw mut (*p1).first);
        Global::<U>::ctor(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_T_155_082ef(this: *mut Self, __u1: *mut Global<T>, __u2: *mut Global<U>) {
        Global::<T>::ctor(&raw mut (*this).first, __u1);
        Global::<U>::ctor(&raw mut (*this).second, __u2);
    }
}

#[cfg(feature = "shell")]
pub type pair_Global_Function_Global_Context = pair<Global<Function>, Global<Context>>;

#[cfg(feature = "shell")]
pub type pair_Global_String__Global_Module = pair<Global<crate::include::v8_primitive::String_>, Global<Module>>;

#[cfg(feature = "v8")]
pub type pair_Isolate_ptr_3e0a =
    pair<*mut crate::include::v8_isolate::Isolate, shared_ptr<DefaultForegroundTaskRunner>>;

#[cfg(feature = "shell")]
pub type pair_Local_Context_Local_Function = pair<Local<Context>, Local<Function>>;

#[cfg(feature = "unittests")]
pub type pair_Local_Promise_45d0 = pair<Local<Promise>, shared_ptr<WasmStreaming>>;

#[cfg(feature = "v8")]
pub type pair_cca7 = pair<LocalVector<Module>, LocalVector<Message>>;

#[cfg(feature = "unittests")]
pub type pair_Persistent_Value_ptr_i32 = pair<*mut Persistent<Value>, i32>;

#[cfg(feature = "shell")]
pub type pair_b085 = pair<*mut TaskRunner, weak_ptr<DelayedTasksPlatform_DelayedTaskRunner>>;

#[cfg(feature = "v8")]
pub type pair_JSDispatchHandle_u16 = pair<StrongAlias<JSDispatchHandleAliasTag, u32>, u16>;

#[cfg(feature = "v8")]
pub type pair_b4db = pair<*mut base_Vector_d161b<u8>, *mut base_Vector_d161b<u8>>;

#[cfg(feature = "v8")]
pub type pair_Vector_u8_JumpTablesRef = pair<base_Vector_02473<u8>, NativeModule_JumpTablesRef>;

#[cfg(feature = "v8")]
pub type pair_DirectHandle_JSObject_Builtin = pair<DirectHandle<JSObject>, Builtin>;

#[cfg(feature = "v8")]
pub type pair_DirectHandle_Map_aa6b = pair<DirectHandle<Map>, MaybeObjectDirectHandle>;

#[cfg(feature = "v8")]
pub type pair_DirectHandle_String__f64_ptr = pair<DirectHandle<String_>, *mut f64>;

#[cfg(feature = "v8")]
pub type pair_42fc = pair<DirectHandle<String_>, DirectHandle<Map>>;

#[cfg(feature = "unittests")]
pub type pair_158c = pair<DirectHandle<String_>, MaybeDirectHandle<String_>>;

#[cfg(feature = "v8")]
pub type pair_5b45 = pair<DirectHandleVector<SourceTextModule>, DirectHandleVector<JSMessageObject>>;

#[cfg(feature = "v8")]
pub type pair_41d9 = pair<Handle<AccessorPair>, Handle<NativeContext>>;

#[cfg(feature = "unittests")]
pub type pair_8369 = pair<*mut Handle<FixedArray>, *mut Handle<FixedArray>>;

#[cfg(feature = "v8")]
pub type pair_2165 = pair<Handle<JSFunction>, DirectHandle<String_>>;

#[cfg(feature = "v8")]
pub type pair_Handle_JSFunction_Handle_String_ = pair<Handle<JSFunction>, Handle<String_>>;

#[cfg(feature = "v8")]
pub type pair_8525 =
    pair<*mut *mut Handle<Module_InState_SourceTextModule_5_6>, *mut *mut Handle<Module_InState_SourceTextModule_5_6>>;

#[cfg(feature = "unittests")]
pub type pair_Handle_Object_ptr_i32 = pair<*mut Handle<Object>, i32>;

#[cfg(feature = "v8")]
pub type pair_Handle_Object_Handle_FixedArray = pair<Handle<Object>, Handle<FixedArray>>;

#[cfg(feature = "v8")]
pub type pair_Handle_Object_Handle_Object = pair<Handle<Object>, Handle<Object>>;

#[cfg(feature = "v8")]
pub type pair_Handle_Object_aa96 = pair<Handle<Object>, Handle<ObjectTwoHashTable>>;

#[cfg(feature = "unittests")]
pub type pair_Handle_Object_LiteralFlag = pair<Handle<Object>, TestTypeOfFlags_LiteralFlag>;

#[cfg(feature = "v8")]
pub type pair_a11d = pair<Handle<SharedFunctionInfo>, Handle<AbstractCode>>;

#[cfg(feature = "v8")]
pub type pair_Handle_String__ptr_bool = pair<*mut Handle<String_>, bool>;

#[cfg(feature = "v8")]
pub type pair_Handle_String__Handle_Cell = pair<Handle<String_>, Handle<Cell>>;

#[cfg(feature = "v8")]
pub type pair_Handle_String__Handle_Map = pair<Handle<String_>, Handle<Map>>;

#[cfg(feature = "unittests")]
pub type pair_Handle_String__f3fb = pair<Handle<String_>, MaybeHandle<String_>>;

#[cfg(feature = "v8")]
pub type pair_c4e9 = pair<*mut *mut Handle<TrustedObject>, *mut *mut Handle<TrustedObject>>;

#[cfg(feature = "v8")]
impl pair<*mut Isolate, vector_PooledVirtualMemory> {
    #[inline]
    pub unsafe fn __Cr_dtor_e741d(this: *mut Self) {
        vector_PooledVirtualMemory::__Cr_dtor_5b19b(&raw mut (*this).second);
    }
}

#[cfg(feature = "v8")]
impl pair<*mut Isolate, vector_PooledPage> {
    #[inline]
    pub unsafe fn __Cr_dtor_0ed73(this: *mut Self) { vector_PooledPage::__Cr_dtor_86f37(&raw mut (*this).second); }
}

#[cfg(feature = "v8")]
pub type pair_Literal_ptr_f5fa = pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>;

#[cfg(feature = "v8")]
pub type pair_Literal_ptr_7e99 = pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_AtomRegExpData = pair<MachineType, TNode<AtomRegExpData>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_BigInt = pair<MachineType, TNode<BigInt>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_Context = pair<MachineType, TNode<crate::src::objects::contexts::Context>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_4e50 = pair<MachineType, TNode<ExternalOneByteString>>;

#[cfg(feature = "v8")]
pub type pair_MachineType_0b8e = pair<MachineType, TNode<ExternalReference>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_a7e2 = pair<MachineType, TNode<ExternalTwoByteString>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_FixedArray = pair<MachineType, TNode<FixedArray>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_aafa = pair<MachineType, TNode<FixedDoubleArray>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_HeapObject = pair<MachineType, TNode<HeapObject>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_Int32T = pair<MachineType, TNode<Int32T>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_IntPtrT = pair<MachineType, TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_IrRegExpData = pair<MachineType, TNode<IrRegExpData>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_JSArray = pair<MachineType, TNode<JSArray>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_JSArrayBuffer = pair<MachineType, TNode<JSArrayBuffer>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_JSDate = pair<MachineType, TNode<JSDate>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_JSRegExp = pair<MachineType, TNode<JSRegExp>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_JSTypedArray = pair<MachineType, TNode<JSTypedArray>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_Map = pair<MachineType, TNode<Map>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_Microtask = pair<MachineType, TNode<Microtask>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_NativeContext = pair<MachineType, TNode<NativeContext>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_Object = pair<MachineType, TNode<Object>>;

#[cfg(feature = "v8")]
pub type pair_MachineType_TNode_RawPtrT = pair<MachineType, TNode<RawPtrT>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_1d17 = pair<MachineType, TNode<SharedFunctionInfo>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_Smi = pair<MachineType, TNode<Smi>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_String_ = pair<MachineType, TNode<String_>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_Uint32T = pair<MachineType, TNode<Uint32T>>;

#[cfg(feature = "builtins")]
pub type pair_MachineType_TNode_UintPtrT = pair<MachineType, TNode<UintPtrT>>;

#[cfg(feature = "v8")]
pub type pair_8f24 = pair<MaybeDirectHandle<JSFunction>, DirectHandle<String_>>;

#[cfg(feature = "v8")]
pub type pair_MaybeDirectHandle_String__bool = pair<MaybeDirectHandle<String_>, bool>;

#[cfg(feature = "v8")]
pub type pair_MaybeHandle_Code_BailoutReason = pair<MaybeHandle<Code>, BailoutReason>;

#[cfg(feature = "v8")]
pub type pair_1afd = pair<MaybeHandle<JSFunction>, Handle<String_>>;

#[cfg(feature = "v8")]
impl pair<*mut MutablePage, unique_ptr_TypedSlots> {
    #[inline]
    pub unsafe fn __Cr_dtor_a25e3(this: *mut Self) { unique_ptr_TypedSlots::__Cr_dtor_d7f33(&raw mut (*this).second); }
}

#[cfg(feature = "v8")]
pub type __Cr_pair_Segment_FreelistHead_6d28f = pair<
    SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>,
    SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type pair_Segment_CompactionResult = pair<
    SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
    CompactibleExternalEntityTable_d881_CompactionResult,
>;

#[cfg(feature = "v8")]
pub type __Cr_pair_Segment_FreelistHead_a23c3 = pair<
    SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
    SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type __Cr_pair_Segment_FreelistHead_82fbf =
    pair<SegmentedTable_Segment<JSDispatchEntry, 536870912>, SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr_pair_Segment_FreelistHead_c558a = pair<
    SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>,
    SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>,
>;

#[cfg(feature = "v8")]
pub type __Cr_pair_Segment_FreelistHead_150a1 = pair<
    SegmentedTable_Segment<WasmCodePointerTableEntry, 134217728>,
    SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728>,
>;

#[cfg(feature = "builtins")]
pub type pair_TNode_JSArray_1f9d = pair<TNode<JSArray>, TNode<FixedArrayBase>>;

#[cfg(feature = "builtins")]
pub type pair_TNode_JSFunction_3615 = pair<TNode<JSFunction>, TNode<JSFunction>>;

#[cfg(feature = "builtins")]
pub type pair_TNode_Object_const_i8_ptr = pair<TNode<Object>, *const i8>;

#[cfg(feature = "builtins")]
pub type pair_TNode_Object_TNode_Boolean = pair<TNode<Object>, TNode<Boolean>>;

#[cfg(feature = "builtins")]
pub type pair_TNode_Object_TNode_Object = pair<TNode<Object>, TNode<Object>>;

#[cfg(feature = "builtins")]
pub type pair_TNode_Object_50ef = pair<TNode<Object>, CodeAssembler_CheckedNode<Object, true>>;

#[cfg(feature = "builtins")]
pub type pair_2c20 = pair<TNode<OrderedHashMap>, TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type pair_a0c8 = pair<TNode<OrderedHashSet>, TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type pair_TNode_RawPtrT_TNode_BoolT = pair<TNode<RawPtrT>, TNode<BoolT>>;

#[cfg(feature = "v8")]
pub type pair_TNode_Number_TNode_Object = pair<TNode_Number, TNode<Object>>;

#[cfg(feature = "v8")]
pub type pair_Tagged_Code_i32 = pair<internal_Tagged_c3d49<Code>, i32>;

#[cfg(feature = "v8")]
pub type pair_a7af = pair<
    *mut internal_Tagged_c3d49<crate::src::objects::contexts::Context>,
    *mut internal_Tagged_c3d49<crate::src::objects::contexts::Context>,
>;

#[cfg(feature = "v8")]
pub type pair_Tagged_GcSafeCode_i32 = pair<internal_Tagged_c3d49<GcSafeCode>, i32>;

#[cfg(feature = "v8")]
pub type pair_36a5 = pair<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>;

#[cfg(feature = "v8")]
pub type pair_Tagged_Map_SafeHeapObjectSize = pair<internal_Tagged_c3d49<Map>, StrongAlias<HeapObjectSizeTag, u32>>;

#[cfg(feature = "v8")]
pub type pair_31e5 = pair<*mut internal_Tagged_c3d49<NativeContext>, *mut internal_Tagged_c3d49<NativeContext>>;

#[cfg(feature = "v8")]
pub type pair_Tagged_Script_f480 = pair<internal_Tagged_c3d49<Script>, internal_Tagged_c3d49<SharedFunctionInfo>>;

#[cfg(feature = "v8")]
pub type pair_d290 = pair<internal_Tagged_c3d49<SharedFunctionInfo>, internal_Tagged_c3d49<AbstractCode>>;

#[cfg(feature = "v8")]
pub type pair_Tagged_String__ptr_bool = pair<*mut internal_Tagged_c3d49<String_>, bool>;

#[cfg(feature = "v8")]
pub type pair_Tagged_String__i32 = pair<internal_Tagged_c3d49<String_>, i32>;

#[cfg(feature = "v8")]
pub type pair_388b = pair<*mut internal_Tagged_351e1<Union_JSObject_bc8a>, bool>;

#[cfg(feature = "v8")]
pub type pair_UnalignedSlot_f64_bool = pair<UnalignedSlot<f64>, bool>;

#[cfg(feature = "v8")]
pub type pair_UnalignedSlot_f32_bool = pair<UnalignedSlot<f32>, bool>;

#[cfg(feature = "v8")]
pub type pair_UnalignedSlot_i32_bool = pair<UnalignedSlot<i32>, bool>;

#[cfg(feature = "v8")]
pub type pair_UnalignedSlot_isize_bool = pair<UnalignedSlot<isize>, bool>;

#[cfg(feature = "v8")]
pub type pair_UnalignedSlot_i16_bool = pair<UnalignedSlot<i16>, bool>;

#[cfg(feature = "v8")]
pub type pair_UnalignedSlot_i8_bool = pair<UnalignedSlot<i8>, bool>;

#[cfg(feature = "v8")]
pub type pair_UnalignedSlot_u8_bool = pair<UnalignedSlot<u8>, bool>;

#[cfg(feature = "v8")]
pub type pair_UnalignedSlot_u32_bool = pair<UnalignedSlot<u32>, bool>;

#[cfg(feature = "v8")]
pub type pair_UnalignedSlot_usize_bool = pair<UnalignedSlot<usize>, bool>;

#[cfg(feature = "v8")]
pub type pair_UnalignedSlot_u16_bool = pair<UnalignedSlot<u16>, bool>;

#[cfg(feature = "v8")]
pub type pair_Node_ptr_ZoneCompactSet_MapRef = pair<*mut crate::src::compiler::node::Node, ZoneCompactSet<MapRef>>;

#[cfg(feature = "v8")]
pub type pair_Node_ptr_b17a = pair<
    *mut crate::src::compiler::node::Node,
    compiler_PersistentMap_7e2e3<*mut crate::src::compiler::node::Node, CsaLoadElimination_FieldInfo>,
>;

#[cfg(feature = "v8")]
pub type pair_Node_ptr_d203 = pair<
    *mut crate::src::compiler::node::Node,
    compiler_PersistentMap_7e2e3<*mut crate::src::compiler::node::Node, WasmLoadElimination_FieldOrElementValue>,
>;

#[cfg(feature = "v8")]
pub type pair_const_Node_ptr_e8ba =
    pair<*mut crate::src::compiler::node::Node, ZoneVector<*mut crate::src::compiler::node::Node>>;

#[cfg(feature = "unittests")]
pub type pair_CanonicalShuffle_d4f0 = pair<SimdShuffle_CanonicalShuffle, __Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type pair_CanonicalShuffle_d4ca = pair<SimdShuffle_CanonicalShuffle, __Cr_array_b7f31<u8, 8>>;

#[cfg(feature = "v8")]
pub type pair_ddc6 = pair<FixedOpIndexSidetable<u8>, SparseOpIndexSideTable<BlockIndex>>;

#[cfg(feature = "v8")]
pub type pair_OpIndex_V_Word32 = pair<OpIndex, V<WordWithBits<32>>>;

#[cfg(feature = "unittests")]
pub type pair_e403 = pair<
    *mut *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
    *mut *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "v8")]
pub type pair_5c1a = pair<*mut *mut SnapshotTable_SnapshotData<bool>, *mut *mut SnapshotTable_SnapshotData<bool>>;

#[cfg(feature = "v8")]
pub type pair_b1d7 = pair<
    *mut *mut SnapshotTable_SnapshotData<*const ValueNode>,
    *mut *mut SnapshotTable_SnapshotData<*const ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type pair_acfc = pair<
    *mut *mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
    *mut *mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "unittests")]
pub type pair_e70d = pair<*mut *mut SnapshotTable_SnapshotData<i32>, *mut *mut SnapshotTable_SnapshotData<i32>>;

#[cfg(feature = "v8")]
pub type pair_b228 =
    pair<*mut *mut SnapshotTable_SnapshotData<MapMaskAndOr>, *mut *mut SnapshotTable_SnapshotData<MapMaskAndOr>>;

#[cfg(feature = "v8")]
pub type pair_97fe = pair<
    *mut *mut SnapshotTable_SnapshotData<OpIndex, KeyData>,
    *mut *mut SnapshotTable_SnapshotData<OpIndex, KeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_pair_af27_3af27 = pair<
    *mut *mut SnapshotTable_SnapshotData<OpIndex, VariableData>,
    *mut *mut SnapshotTable_SnapshotData<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type pair_84be = pair<
    *mut *mut SnapshotTable_SnapshotData<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
    *mut *mut SnapshotTable_SnapshotData<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type pair_8727 = pair<
    *mut *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type pair_59fb = pair<*mut *mut SnapshotTable_SnapshotData<Type>, *mut *mut SnapshotTable_SnapshotData<Type>>;

#[cfg(feature = "v8")]
pub type pair_5c78 =
    pair<*mut *mut SnapshotTable_SnapshotData<*mut ValueNode>, *mut *mut SnapshotTable_SnapshotData<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type pair_4478 = pair<
    *mut *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type pair_23df =
    pair<*mut *mut SnapshotTable_SnapshotData<ValueType>, *mut *mut SnapshotTable_SnapshotData<ValueType>>;

#[cfg(feature = "unittests")]
pub type pair_bf23 = pair<
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        bool,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    >,
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        bool,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type pair_3d8e =
    pair<*mut *mut turboshaft_SnapshotTableEntry_0c7b9<bool>, *mut *mut turboshaft_SnapshotTableEntry_0c7b9<bool>>;

#[cfg(feature = "v8")]
pub type pair_d16d = pair<
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type pair_b690 = pair<
    *mut *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "unittests")]
pub type pair_9ef5 =
    pair<*mut *mut turboshaft_SnapshotTableEntry_0c7b9<i32>, *mut *mut turboshaft_SnapshotTableEntry_0c7b9<i32>>;

#[cfg(feature = "v8")]
pub type pair_2232 = pair<
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>,
>;

#[cfg(feature = "v8")]
pub type pair_434f = pair<
    *mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>,
>;

#[cfg(feature = "v8")]
pub type pair_2a27 = pair<
    *mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type pair_3f81 = pair<
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type pair_4284 = pair<
    *mut *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type pair_6605 =
    pair<*mut *mut turboshaft_SnapshotTableEntry_0c7b9<Type>, *mut *mut turboshaft_SnapshotTableEntry_0c7b9<Type>>;

#[cfg(feature = "v8")]
pub type pair_31f5 = pair<
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type pair_1f5d = pair<
    *mut *mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type pair_0b65 = pair<
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<ValueType>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<ValueType>,
>;

#[cfg(feature = "v8")]
pub type pair_V_Object_ptr_V_Object_ptr = pair<*mut V<Object>, *mut V<Object>>;

#[cfg(feature = "v8")]
pub type pair_V_None__ptr_bool = pair<*mut V<None_>, bool>;

#[cfg(feature = "v8")]
pub type pair_V_Word32_V_ExposedTrustedObject = pair<V<WordWithBits<32>>, V<ExposedTrustedObject>>;

#[cfg(feature = "v8")]
pub type pair_V_Word32_V_HeapObject = pair<V<WordWithBits<32>>, V<HeapObject>>;

#[cfg(feature = "v8")]
pub type pair_V_Word64_Vector_EffectHandler = pair<V<WordWithBits<64>>, base_Vector_02473<EffectHandler>>;

#[cfg(feature = "v8")]
pub type pair_V_Word64_BoundsCheckResult = pair<V<WordWithBits<64>>, BoundsCheckResult>;

#[cfg(feature = "v8")]
pub type pair_V_Word64_V_Object = pair<V<WordWithBits<64>>, V<Object>>;

#[cfg(feature = "v8")]
pub type pair_V_Word64_V_Word64 = pair<V<WordWithBits<64>>, V<WordWithBits<64>>>;

#[cfg(feature = "v8")]
pub type pair_BasicBlock_ptr_MaybeSnapshot =
    pair<*mut BasicBlock, SnapshotTable_MaybeSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type pair_DeoptFrame_ptr_pair_Register_i32 =
    pair<*mut DeoptFrame, pair<crate::src::interpreter::bytecode_register::Register, i32>>;

#[cfg(feature = "unittests")]
pub type __Cr_pair_iterator_bool_c36cb = pair<KnaMap_iterator<i32, i32>, bool>;

#[cfg(feature = "v8")]
pub type __Cr_pair_iterator_bool_7aaf2 = pair<KnaMap_iterator<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>;

#[cfg(feature = "v8")]
pub type __Cr_pair_iterator_bool_10706 = pair<KnaMap_iterator<u32, KnownNodeAspects_AvailableExpression>, bool>;

#[cfg(feature = "v8")]
pub type __Cr_pair_iterator_bool_5d894 = pair<KnaMap_iterator<*mut ValueNode, NodeInfo>, bool>;

#[cfg(feature = "v8")]
pub type __Cr_pair_iterator_bool_b211a = pair<KnaMap_iterator<*mut ValueNode, *mut ValueNode>, bool>;

#[cfg(feature = "v8")]
pub type pair_NodeBase_ptr_Snapshot = pair<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type pair_Phi_ptr_13cd = pair<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type pair_PropertyKey_809d = pair<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type pair_ReduceResult_2416 = pair<ReduceResult, base_Vector_02473<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type pair_34f2 = pair<
    *const *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    *const *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

#[cfg(feature = "v8")]
pub type pair_6a94 = pair<*mut Capture, *mut ZoneList<i32>>;

#[cfg(feature = "torque_base")]
pub type pair_fb50 = pair<*const *mut Binding<LocalLabel>, *const *mut Binding<LocalLabel>>;

#[cfg(feature = "torque_base")]
pub type pair_GenericCallable_ptr_string = pair<*mut GenericCallable, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type pair_CompilationPhase_31b6 = pair<CompilationPhase, base_Vector_02473<WasmCompilationUnit>>;

#[cfg(feature = "v8")]
impl pair<*mut NativeModule, unique_ptr_NativeModuleInfo> {
    #[inline]
    pub unsafe fn __Cr_dtor_a9869(this: *mut Self) {
        unique_ptr_NativeModuleInfo::__Cr_dtor_0a5f7(&raw mut (*this).second);
    }
}

#[cfg(feature = "v8")]
pub type pair_968c = pair<WasmModuleSignatureStorage, *const Signature<ValueType>>;

#[cfg(feature = "unittests")]
pub type pair_fn_const_void_ptr = pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>;

#[cfg(feature = "v8")]
pub type __Cr_pair_fn_void_ptr_b2c61 = pair<
    Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
    *mut rt::c_void,
>;

#[cfg(feature = "v8")]
pub type __Cr_pair_fn_void_ptr_77475 =
    pair<Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>;

#[cfg(feature = "v8")]
pub type pair_const_void_ptr_43a2 = pair<*mut rt::c_void, weak_ptr<AsyncStackTrace>>;

#[cfg(feature = "v8")]
impl pair_const_i32_9ae8 {
    #[inline]
    pub unsafe fn __Cr_ctor_T_04cdb(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::ctor_DoublyThreadedList_ed9f_ref(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_i32_ref_DoublyThreadedList_ed9f_ref_155(
        this: *mut Self,
        __u1: i32,
        __u2: *mut DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>,
    ) {
        (*this).first = __u1;
        DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::ctor_DoublyThreadedList_ed9f_ref(&raw mut (*this).second, __u2);
    }
}

impl<T: Copy> pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    #[inline]
    pub unsafe fn __Cr_ctor_T_06c59(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(&raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_T_155_98837(
        this: *mut Self,
        __u1: *const basic_string<i8>,
        __u2: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(__u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_5264d(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_11b91(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_5b4bf(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_35a99(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_11b91(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        (*this).second = __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new_157();
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_35a99(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__first_args),
        );
        (*this).second = __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new_157();
    }
}

#[cfg(feature = "v8")]
impl pair<u32, RegallocBlockInfo_RegallocLoopInfo> {
    #[inline]
    pub unsafe fn __Cr_ctor_T_cd58f(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        RegallocBlockInfo_RegallocLoopInfo::ctor(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn new_u32_ref_Zone_ptr_ref_155(__u1: u32, __u2: *mut Zone) -> Self {
        Self { first: __u1, second: RegallocBlockInfo_RegallocLoopInfo::new(__u2) }
    }
}

#[cfg(feature = "v8")]
impl<_T1: Copy, T: Copy> pair<_T1, ZoneVector<T>> {
    #[inline]
    pub unsafe fn __Cr_ctor_T_d4125(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        ZoneVector::<T>::internal_ctor_T_526a1(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_T_155_39f13(this: *mut Self, __u1: _T1, __u2: *mut ZoneVector<T>) {
        (*this).first = __u1;
        ZoneVector::<T>::internal_ctor_T_526a1(&raw mut (*this).second, __u2);
    }
}

#[cfg(feature = "v8")]
impl pair<OpIndex, BaseData> {
    #[inline]
    pub unsafe fn __Cr_ctor_T_a298d(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        BaseData::ctor(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_OpIndex_ref(this: *mut Self, __u1: OpIndex, __u2: *mut BaseData) {
        (*this).first = __u1;
        BaseData::ctor(&raw mut (*this).second, __u2);
    }
}

impl<_T1: Copy, T: Copy> pair<_T1, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    #[inline]
    pub unsafe fn __Cr_new_T_bfefb(p1: *mut Self) -> Self {
        Self {
            first: (*p1).first,
            second: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(&raw mut (*p1).second),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_T_155_97a3d(
        __u1: _T1,
        __u2: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> Self {
        Self { first: __u1, second: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_185_3cff1(__p: *mut Self) -> Self {
        Self {
            first: (*__p).first,
            second: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(&raw mut (*__p).second),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_8bff9(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_d165d(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_d165d(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const _T1>(__first_args),
            second: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new_157(),
        }
    }
}

#[cfg(feature = "v8")]
impl pair<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis> {
    #[inline]
    pub unsafe fn __Cr_ctor_T_39e3d(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        TurboshaftGraphBuildingInterface_BlockPhis::ctor(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_Block_ptr_ref(
        this: *mut Self,
        __u1: *mut Block,
        __u2: *mut TurboshaftGraphBuildingInterface_BlockPhis,
    ) {
        (*this).first = __u1;
        TurboshaftGraphBuildingInterface_BlockPhis::ctor(&raw mut (*this).second, __u2);
    }
}

impl<T: Copy> pair<*const T, *const i8> {
    #[inline]
    pub unsafe fn __Cr_new_134_c8de1() -> Self { Self { first: std::ptr::null::<T>(), second: std::ptr::null::<i8>() } }
}

impl pair<usize, usize> {
    #[inline]
    pub unsafe fn __Cr_new_134_cc165() -> Self { Self { first: 0, second: 0 } }
}

impl<T: Copy> pair<*mut T, usize> {
    #[inline]
    pub unsafe fn __Cr_new_134_ef227() -> Self { Self { first: std::ptr::null_mut::<T>(), second: 0 } }
}

impl<_T1: Copy, _T2: Copy> pair<_T1, _T2> {
    #[inline]
    pub unsafe fn __Cr_new_T_T_141_d5787(__t1: _T1, __t2: _T2) -> Self { Self { first: __t1, second: __t2 } }

    #[inline]
    pub unsafe fn __Cr_new_T_T_141_c1d35(__t1: _T1, __t2: *const _T2) -> Self { Self { first: __t1, second: *__t2 } }

    #[inline]
    pub unsafe fn __Cr_new_T_T_155_a811d(__u1: _T1, __u2: _T2) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn __Cr_new_T_T_155_eb143(__u1: _T1, __u2: *mut _T2) -> Self { Self { first: __u1, second: *__u2 } }

    #[inline]
    pub unsafe fn __Cr_new_T_T_155_d0c1f(__u1: *const _T1, __u2: _T2) -> Self { Self { first: *__u1, second: __u2 } }

    #[inline]
    pub unsafe fn __Cr_new_T_177_7c4c9(__p: Self) -> Self { Self { first: __p.first, second: __p.second } }

    #[inline]
    pub unsafe fn __Cr_new_T_177_2454b(__p: *const Self) -> Self { Self { first: (*__p).first, second: (*__p).second } }

    #[inline]
    pub unsafe fn __Cr_new_T_185_7fbb1(__p: Self) -> Self { Self { first: __p.first, second: __p.second } }

    #[inline]
    pub unsafe fn __Cr_new_T_185_30cfb(__p: *mut Self) -> Self { Self { first: (*__p).first, second: (*__p).second } }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_T_213_099e1(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        mut __second_args: __Cr_tuple_39ed7<*mut _T2>,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_T___integer_sequence_us_cc4a1(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_b4523(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_84f13(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_T_213_e139f(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        mut __second_args: __Cr_tuple_39ed7<*const _T2>,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_T___integer_sequence_us_26f45(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_a1b69(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }

    #[inline]
    pub unsafe fn __Cr_swap_T_eae81(this: *mut Self, __p: *mut Self) {
        __Cr_swap_T_T_41_4e003::<_T1>(&raw mut (*this).first, &raw mut (*__p).first);
        __Cr_swap_T_T_41_4e003::<_T2>(&raw mut (*this).second, &raw mut (*__p).second);
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_T___integer_sequence_us_cc4a1(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: *mut __Cr_tuple_39ed7<*mut _T2>,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const _T1>(__first_args),
            second: *__Cr_get_T_1086_dd313::<*mut _T2>(__second_args),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_84f13(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*mut _T1>(__first_args), second: rt::zeroed::<_T2>() }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_T___integer_sequence_us_26f45(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: *mut __Cr_tuple_39ed7<*const _T2>,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const _T1>(__first_args),
            second: *__Cr_get_T_1086_dd313::<*const _T2>(__second_args),
        }
    }
}

impl<T: Copy> pair<__Cr_vector_a38e9<T, allocator<T>>, vector_i32> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ctor_vector_i32_ref(
        this: *mut Self,
        __t1: *const __Cr_vector_a38e9<T, allocator<T>>,
        __t2: *const vector_i32,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(&raw mut (*this).first, __t1);
        vector_i32::__Cr_ctor_T_b7b0f(&raw mut (*this).second, __t2);
    }
}

impl<_T1: Copy> pair<_T1, usize> {
    #[inline]
    pub unsafe fn __Cr_new_T_i32_ref_155_2f429(__u1: _T1, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 as usize }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_75809(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_7c545(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_7c545(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const _T1>(__first_args), second: 0 }
    }
}

impl<T: Copy, _T2: Copy> pair<*const T, _T2> {
    #[inline]
    pub unsafe fn __Cr_new_T_T_155_6ee25<U: Copy>(__u1: *const U, __u2: _T2) -> Self {
        Self { first: __u1 as *const T, second: __u2 }
    }
}

impl<_T1: Copy, T: Copy> pair<_T1, *mut T> {
    #[inline]
    pub unsafe fn new_T_mutrtcvoid_ref_155(__u1: _T1, __u2: *mut *mut rt::c_void) -> Self {
        Self { first: __u1, second: std::ptr::null_mut::<T>() }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_159f7(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_4b63b(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_8ea4d(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_0ad79(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_4b63b(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const _T1>(__first_args), second: std::ptr::null_mut::<T>() }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_0ad79(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*mut _T1>(__first_args), second: std::ptr::null_mut::<T>() }
    }
}

#[cfg(feature = "unittests")]
impl pair_const_i8_ptr_Handle_Object {
    #[inline]
    pub unsafe fn new_i8_array_ref_T_155<const N: usize, T: Copy>(__u1: *const [i8; N], __u2: Handle<T>) -> Self {
        Self { first: __u1 as *const i8, second: Handle::<Object>::new_T_172::<T>(__u2) }
    }
}

impl<T: Copy, U: Copy> pair<*const T, *mut U> {
    #[inline]
    pub unsafe fn __Cr_new_T_T_155_13b7f(__u1: *mut T, __u2: *mut U) -> Self { Self { first: __u1, second: __u2 } }
}

impl<_T2: Copy> pair<u32, _T2> {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_T_155_236b9(__u1: i32, __u2: _T2) -> Self {
        Self { first: __u1 as u32, second: __u2 }
    }
}

#[cfg(feature = "v8")]
impl pair_const_Vector_const_u32_Tree_ptr {
    #[inline]
    pub unsafe fn new_Vector_u32_ref(__u1: base_Vector_02473<u32>, __u2: *mut Tree) -> Self {
        Self { first: __u1.to_Vector_const_u32_u32(), second: __u2 }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>> {
    #[inline]
    pub unsafe fn ctor_Builtin_ref(
        this: *mut Self,
        __u1: Builtin,
        __u2: *mut __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
    ) {
        (*this).first = __u1;
        __Cr_unordered_map_1adad::<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>::ctor(
            &raw mut (*this).second,
            __u2,
        );
    }
}

impl<_T1: Copy> pair<_T1, u32> {
    #[inline]
    pub unsafe fn __Cr_new_T_i32_ref_155_6ed85(__u1: _T1, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 as u32 }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_177_cd3c3(__p: pair<_T1, i32>) -> Self {
        Self { first: __p.first, second: __p.second as u32 }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_7c225(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_2258d(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_00487(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_54c53(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_2258d(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const _T1>(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_54c53(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*mut _T1>(__first_args), second: 0 }
    }
}

#[cfg(feature = "v8")]
impl pair_const_OpIndex_ZoneVector_OpIndex {
    #[inline]
    pub unsafe fn new_OpIndex_ref_Zone_ptr_ref_155(__u1: OpIndex, __u2: *mut Zone) -> Self {
        Self { first: __u1, second: ZoneVector::<OpIndex>::new(__u2) }
    }
}

#[cfg(feature = "v8")]
impl pair<*const Operation, DemandedBytes> {
    #[inline]
    pub unsafe fn new_Simd128ShuffleOp_ptr_ref(__u1: *const Simd128ShuffleOp, __u2: DemandedBytes) -> Self {
        Self { first: &raw const (*__u1).base.base.base, second: __u2 }
    }
}

#[cfg(feature = "v8")]
impl<_T1: Copy> pair<_T1, OpIndex> {
    #[inline]
    pub unsafe fn new_V_Any_ref(__u1: _T1, __u2: V<Any>) -> Self { Self { first: __u1, second: __u2.base } }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_63a9d(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_e3ed5(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_e3ed5(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const _T1>(__first_args), second: OpIndex::new() }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    #[inline]
    pub unsafe fn ctor_String16_ref_T_155(
        this: *mut Self,
        __u1: *const String16,
        __u2: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) {
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).first, __u1);
        (*this).second = __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(__u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_String16_ref_tuple__dd95d(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const String16>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_tuple_String16_ref_ref_tu_c26c5(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_String16_ref_ref_tu_c26c5(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const String16>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        String16::v8_inspector_ctor_String16_ref_58ce5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const String16>(__first_args),
        );
        (*this).second = __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new_157();
    }
}

#[cfg(feature = "unittests")]
impl pair_string_Handle_Object {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_T_155_bb213<T: Copy>(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *mut Handle<T>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        (*this).second = Handle::<Object>::new_T_172::<T>(*__u2);
    }
}

impl pair_const_string_view_i32 {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new_i8_array_ref_Enum_ref_155<const N: usize>(__u1: *const [i8; N], __u2: GenIntlOps_Enum) -> Self {
        Self {
            first: basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(__u1 as *const i8),
            second: __u2 as i32,
        }
    }
}

impl pair_string_view_string_view {
    #[inline]
    pub unsafe fn new_i8_array_ref_i8_array_ref_155<const N: usize, const M: usize>(
        __u1: *const [i8; N],
        __u2: *const [i8; M],
    ) -> Self {
        Self {
            first: basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(__u1 as *const i8),
            second: basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(__u2 as *const i8),
        }
    }
}

impl<T: Copy, U: Copy, _T2: Copy> pair<__Cr_unique_ptr_3dab3<T, U>, _T2> {
    #[inline]
    pub unsafe fn __Cr_new_T_T_155_7158f(__u1: *mut __Cr_unique_ptr_3dab3<T, U>, __u2: *mut _T2) -> Self {
        Self { first: __Cr_unique_ptr_3dab3::<T, U>::new(__u1), second: *__u2 }
    }
}

#[cfg(feature = "v8")]
impl pair_3721 {
    #[inline]
    pub unsafe fn new_mutrtcvoid_ref_MessageTemplate_ref_155(
        __u1: *mut *mut rt::c_void,
        __u2: MessageTemplate,
    ) -> Self {
        Self {
            first: __Cr_unique_ptr_BackingStore_43bf7::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            second: __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(__u2),
        }
    }
}

impl<_T2: Copy> pair<usize, _T2> {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_T_155_16bd7(__u1: i32, __u2: _T2) -> Self {
        Self { first: __u1 as usize, second: __u2 }
    }
}

#[cfg(feature = "unittests")]
impl pair_Handle_Object_LiteralFlag {
    #[inline]
    pub unsafe fn new_LiteralFlag_ref<T: Copy>(__u1: Handle<T>, __u2: TestTypeOfFlags_LiteralFlag) -> Self {
        Self { first: Handle::<Object>::new_T_172::<T>(__u1), second: __u2 }
    }
}

impl<_T1: Copy> pair<_T1, *const i8> {
    #[inline]
    pub unsafe fn new_T_i8_array_ref_155<const N: usize>(__u1: _T1, __u2: *const [i8; N]) -> Self {
        Self { first: __u1, second: __u2 as *const i8 }
    }
}

#[cfg(feature = "v8")]
impl pair_MaybeDirectHandle_String__bool {
    #[inline]
    pub unsafe fn new_MaybeHandle_String__ref(__u1: MaybeHandle<String_>, __u2: bool) -> Self {
        Self { first: MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(__u1), second: __u2 }
    }
}

#[cfg(feature = "v8")]
impl pair<ParallelWorkItem, *mut MutablePage> {
    #[inline]
    pub unsafe fn new_ParallelWorkItem_ref<T: Copy>(__u1: ParallelWorkItem, __u2: *mut T) -> Self {
        Self { first: __u1, second: __u2 as *mut MutablePage }
    }
}

#[cfg(feature = "v8")]
impl pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    #[inline]
    pub unsafe fn __Cr_new_T_T_155_da54b<T: Copy, U: Copy>(__u1: *mut T, __u2: *mut U) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: __u2 as *mut AstNodeSourceRanges }
    }
}

#[cfg(feature = "v8")]
impl<_T2: Copy> pair<OpIndex, _T2> {
    #[inline]
    pub unsafe fn __Cr_new_T_T_155_5f313<T: Copy>(__u1: V<T>, __u2: _T2) -> Self {
        Self { first: __u1.base, second: __u2 }
    }
}

impl<_T1: Copy> pair<_T1, _T1> {
    #[inline]
    pub unsafe fn __Cr_new_T_T_155_70917(__u1: *mut _T1, __u2: *mut _T1) -> Self {
        Self { first: *__u1, second: *__u2 }
    }
}

#[cfg(feature = "v8")]
impl pair_NodeBase_ptr_Snapshot {
    #[inline]
    pub unsafe fn new_Abort_ptr_ref(
        __u1: *mut Abort,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_AllocateElementsArray_ptr_ref(
        __u1: *mut AllocateElementsArray,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_AllocationBlock_ptr_ref(
        __u1: *mut AllocationBlock,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ArgumentsElements_ptr_ref(
        __u1: *mut ArgumentsElements,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ArgumentsLength_ptr_ref(
        __u1: *mut ArgumentsLength,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_AssertInt32_ptr_ref(
        __u1: *mut AssertInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_AssertPeeled_ptr_ref(
        __u1: *mut AssertPeeled,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_AssertRangeFloat64_ptr_ref(
        __u1: *mut AssertRangeFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_AssertRangeInt32_ptr_ref(
        __u1: *mut AssertRangeInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_AssumeMap_ptr_ref(
        __u1: *mut AssumeMap,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_AssumeType_ptr_ref(
        __u1: *mut AssumeType,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BigIntBinaryOperation_ptr_ref(
        __u1: *mut BigIntBinaryOperation,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BigIntCompare_ptr_ref(
        __u1: *mut BigIntCompare,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BigIntNegate_ptr_ref(
        __u1: *mut BigIntNegate,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfFloat64Compare_ptr_ref(
        __u1: *mut BranchIfFloat64Compare,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfFloat64IsHole_ptr_ref(
        __u1: *mut BranchIfFloat64IsHole,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfFloat64IsUndefinedOrHole_ptr_ref(
        __u1: *mut BranchIfFloat64IsUndefinedOrHole,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfFloat64ToBooleanTrue_ptr_ref(
        __u1: *mut BranchIfFloat64ToBooleanTrue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfHoleyFloat64ToBooleanTrue_ptr_ref(
        __u1: *mut BranchIfHoleyFloat64ToBooleanTrue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfInt32BitwiseAndNonZero_ptr_ref(
        __u1: *mut BranchIfInt32BitwiseAndNonZero,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfInt32Compare_ptr_ref(
        __u1: *mut BranchIfInt32Compare,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfInt32ToBooleanTrue_ptr_ref(
        __u1: *mut BranchIfInt32ToBooleanTrue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfIntPtrToBooleanTrue_ptr_ref(
        __u1: *mut BranchIfIntPtrToBooleanTrue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfJSReceiver_ptr_ref(
        __u1: *mut BranchIfJSReceiver,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfReferenceEqual_ptr_ref(
        __u1: *mut BranchIfReferenceEqual,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfRootConstant_ptr_ref(
        __u1: *mut BranchIfRootConstant,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfSmi_ptr_ref(
        __u1: *mut BranchIfSmi,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfToBooleanTrue_ptr_ref(
        __u1: *mut BranchIfToBooleanTrue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfTypedArrayBounds_ptr_ref(
        __u1: *mut BranchIfTypedArrayBounds,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfUint32Compare_ptr_ref(
        __u1: *mut BranchIfUint32Compare,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfUndefinedOrNull_ptr_ref(
        __u1: *mut BranchIfUndefinedOrNull,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BranchIfUndetectable_ptr_ref(
        __u1: *mut BranchIfUndetectable,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BuiltinStringFromCharCode_ptr_ref(
        __u1: *mut BuiltinStringFromCharCode,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_BuiltinStringPrototypeCharCodeOrCodePointAt_ptr_ref(
        __u1: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Call_ptr_ref(__u1: *mut Call, __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CallBuiltin_ptr_ref(
        __u1: *mut CallBuiltin,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CallForwardVarargs_ptr_ref(
        __u1: *mut CallForwardVarargs,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CallKnownApiFunction_ptr_ref(
        __u1: *mut CallKnownApiFunction,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CallKnownBuiltin_ptr_ref(
        __u1: *mut CallKnownBuiltin,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CallKnownJSFunction_ptr_ref(
        __u1: *mut CallKnownJSFunction,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CallRuntime_ptr_ref(
        __u1: *mut CallRuntime,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CallSelf_ptr_ref(
        __u1: *mut CallSelf,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CallWithArrayLike_ptr_ref(
        __u1: *mut CallWithArrayLike,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CallWithSpread_ptr_ref(
        __u1: *mut CallWithSpread,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ChangeFloat64ToHoleyFloat64_ptr_ref(
        __u1: *mut ChangeFloat64ToHoleyFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ChangeInt32ToFloat64_ptr_ref(
        __u1: *mut ChangeInt32ToFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ChangeInt32ToHoleyFloat64_ptr_ref(
        __u1: *mut ChangeInt32ToHoleyFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ChangeIntPtrToFloat64_ptr_ref(
        __u1: *mut ChangeIntPtrToFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ChangeUint32ToFloat64_ptr_ref(
        __u1: *mut ChangeUint32ToFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ChangeUint32ToHoleyFloat64_ptr_ref(
        __u1: *mut ChangeUint32ToHoleyFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckCacheIndicesNotCleared_ptr_ref(
        __u1: *mut CheckCacheIndicesNotCleared,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckConstructResult_ptr_ref(
        __u1: *mut CheckConstructResult,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckDerivedConstructResult_ptr_ref(
        __u1: *mut CheckDerivedConstructResult,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckDetectableCallable_ptr_ref(
        __u1: *mut CheckDetectableCallable,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckDynamicValue_ptr_ref(
        __u1: *mut CheckDynamicValue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckFloat64IsSmi_ptr_ref(
        __u1: *mut CheckFloat64IsSmi,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckFloat64SameValue_ptr_ref(
        __u1: *mut CheckFloat64SameValue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckHeapObject_ptr_ref(
        __u1: *mut CheckHeapObject,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckHoleyFloat64IsSmi_ptr_ref(
        __u1: *mut CheckHoleyFloat64IsSmi,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckHoleyFloat64NotHoleOrUndefined_ptr_ref(
        __u1: *mut CheckHoleyFloat64NotHoleOrUndefined,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckHomomorphicMap_ptr_ref(
        __u1: *mut CheckHomomorphicMap,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckInstanceType_ptr_ref(
        __u1: *mut CheckInstanceType,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckInt32Condition_ptr_ref(
        __u1: *mut CheckInt32Condition,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckInt32IsSmi_ptr_ref(
        __u1: *mut CheckInt32IsSmi,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckIntPtrIsSmi_ptr_ref(
        __u1: *mut CheckIntPtrIsSmi,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckJSDataViewBounds_ptr_ref(
        __u1: *mut CheckJSDataViewBounds,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckJSReceiverOrNullOrUndefined_ptr_ref(
        __u1: *mut CheckJSReceiverOrNullOrUndefined,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckMaglevType_ptr_ref(
        __u1: *mut CheckMaglevType,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckMaps_ptr_ref(
        __u1: *mut CheckMaps,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckMapsWithAlreadyLoadedMap_ptr_ref(
        __u1: *mut CheckMapsWithAlreadyLoadedMap,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckMapsWithMigration_ptr_ref(
        __u1: *mut CheckMapsWithMigration,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckMapsWithMigrationAndDeopt_ptr_ref(
        __u1: *mut CheckMapsWithMigrationAndDeopt,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckNotHole_ptr_ref(
        __u1: *mut CheckNotHole,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckNotUndefined_ptr_ref(
        __u1: *mut CheckNotUndefined,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckNumber_ptr_ref(
        __u1: *mut CheckNumber,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckSmi_ptr_ref(
        __u1: *mut CheckSmi,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckString_ptr_ref(
        __u1: *mut CheckString,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckStringOrOddball_ptr_ref(
        __u1: *mut CheckStringOrOddball,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckStringOrStringWrapper_ptr_ref(
        __u1: *mut CheckStringOrStringWrapper,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckSymbol_ptr_ref(
        __u1: *mut CheckSymbol,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckTypedArrayBounds_ptr_ref(
        __u1: *mut CheckTypedArrayBounds,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckTypedArrayValid_ptr_ref(
        __u1: *mut CheckTypedArrayValid,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckUint32IsSmi_ptr_ref(
        __u1: *mut CheckUint32IsSmi,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckValue_ptr_ref(
        __u1: *mut CheckValue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckValueEqualsInt32_ptr_ref(
        __u1: *mut CheckValueEqualsInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckValueEqualsString_ptr_ref(
        __u1: *mut CheckValueEqualsString,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedFloat64ToInt32_ptr_ref(
        __u1: *mut CheckedFloat64ToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedFloat64ToSmiSizedInt32_ptr_ref(
        __u1: *mut CheckedFloat64ToSmiSizedInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedFloat64ToUint32_ptr_ref(
        __u1: *mut CheckedFloat64ToUint32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedHoleyFloat64ToFloat64_ptr_ref(
        __u1: *mut CheckedHoleyFloat64ToFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedHoleyFloat64ToInt32_ptr_ref(
        __u1: *mut CheckedHoleyFloat64ToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedHoleyFloat64ToSmiSizedInt32_ptr_ref(
        __u1: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedHoleyFloat64ToUint32_ptr_ref(
        __u1: *mut CheckedHoleyFloat64ToUint32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedInt32ToUint32_ptr_ref(
        __u1: *mut CheckedInt32ToUint32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedIntPtrToInt32_ptr_ref(
        __u1: *mut CheckedIntPtrToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedIntPtrToUint32_ptr_ref(
        __u1: *mut CheckedIntPtrToUint32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedInternalizedString_ptr_ref(
        __u1: *mut CheckedInternalizedString,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedNumberOrOddballToFloat64_ptr_ref(
        __u1: *mut CheckedNumberOrOddballToFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedNumberOrOddballToHoleyFloat64_ptr_ref(
        __u1: *mut CheckedNumberOrOddballToHoleyFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedNumberOrOddballToUint8Clamped_ptr_ref(
        __u1: *mut CheckedNumberOrOddballToUint8Clamped,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedNumberToFloat64_ptr_ref(
        __u1: *mut CheckedNumberToFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedNumberToInt32_ptr_ref(
        __u1: *mut CheckedNumberToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedObjectToIndex_ptr_ref(
        __u1: *mut CheckedObjectToIndex,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedSmiDecrement_ptr_ref(
        __u1: *mut CheckedSmiDecrement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedSmiIncrement_ptr_ref(
        __u1: *mut CheckedSmiIncrement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedSmiSizedInt32_ptr_ref(
        __u1: *mut CheckedSmiSizedInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedSmiTagFloat64_ptr_ref(
        __u1: *mut CheckedSmiTagFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedSmiTagHoleyFloat64_ptr_ref(
        __u1: *mut CheckedSmiTagHoleyFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedSmiTagInt32_ptr_ref(
        __u1: *mut CheckedSmiTagInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedSmiTagIntPtr_ptr_ref(
        __u1: *mut CheckedSmiTagIntPtr,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedSmiTagUint32_ptr_ref(
        __u1: *mut CheckedSmiTagUint32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedSmiUntag_ptr_ref(
        __u1: *mut CheckedSmiUntag,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckedUint32ToInt32_ptr_ref(
        __u1: *mut CheckedUint32ToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CheckpointedJump_ptr_ref(
        __u1: *mut CheckpointedJump,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ConsStringMap_ptr_ref(
        __u1: *mut ConsStringMap,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ConstantGapMove_ptr_ref(
        __u1: *mut ConstantGapMove,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Construct_ptr_ref(
        __u1: *mut Construct,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ConstructForwardVarargs_ptr_ref(
        __u1: *mut ConstructForwardVarargs,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ConstructWithSpread_ptr_ref(
        __u1: *mut ConstructWithSpread,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ConvertHoleToUndefined_ptr_ref(
        __u1: *mut ConvertHoleToUndefined,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ConvertReceiver_ptr_ref(
        __u1: *mut ConvertReceiver,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CreateArrayLiteral_ptr_ref(
        __u1: *mut CreateArrayLiteral,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CreateClosure_ptr_ref(
        __u1: *mut CreateClosure,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CreateFastArrayElements_ptr_ref(
        __u1: *mut CreateFastArrayElements,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CreateFunctionContext_ptr_ref(
        __u1: *mut CreateFunctionContext,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CreateObjectLiteral_ptr_ref(
        __u1: *mut CreateObjectLiteral,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CreateRegExpLiteral_ptr_ref(
        __u1: *mut CreateRegExpLiteral,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CreateShallowArrayLiteral_ptr_ref(
        __u1: *mut CreateShallowArrayLiteral,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_CreateShallowObjectLiteral_ptr_ref(
        __u1: *mut CreateShallowObjectLiteral,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Dead_ptr_ref(__u1: *mut Dead, __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_DeadValue_ptr_ref(
        __u1: *mut DeadValue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_DebugBreak_ptr_ref(
        __u1: *mut DebugBreak,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_DefineKeyedOwnGeneric_ptr_ref(
        __u1: *mut DefineKeyedOwnGeneric,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_DefineNamedOwnGeneric_ptr_ref(
        __u1: *mut DefineNamedOwnGeneric,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_DeleteProperty_ptr_ref(
        __u1: *mut DeleteProperty,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Deopt_ptr_ref(
        __u1: *mut Deopt,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_EnsureWritableFastElements_ptr_ref(
        __u1: *mut EnsureWritableFastElements,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ExtendPropertiesBackingStore_ptr_ref(
        __u1: *mut ExtendPropertiesBackingStore,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_FastCreateClosure_ptr_ref(
        __u1: *mut FastCreateClosure,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Abs_ptr_ref(
        __u1: *mut Float64Abs,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Add_ptr_ref(
        __u1: *mut Float64Add,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Compare_ptr_ref(
        __u1: *mut Float64Compare,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Constant_ptr_ref(
        __u1: *mut Float64Constant,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64CountLeadingZeros_ptr_ref(
        __u1: *mut Float64CountLeadingZeros,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Divide_ptr_ref(
        __u1: *mut Float64Divide,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Exponentiate_ptr_ref(
        __u1: *mut Float64Exponentiate,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Ieee754Binary_ptr_ref(
        __u1: *mut Float64Ieee754Binary,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Ieee754Unary_ptr_ref(
        __u1: *mut Float64Ieee754Unary,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Max_ptr_ref(
        __u1: *mut Float64Max,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Min_ptr_ref(
        __u1: *mut Float64Min,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Modulus_ptr_ref(
        __u1: *mut Float64Modulus,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Multiply_ptr_ref(
        __u1: *mut Float64Multiply,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Negate_ptr_ref(
        __u1: *mut Float64Negate,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Round_ptr_ref(
        __u1: *mut Float64Round,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64RoundToFloat32_ptr_ref(
        __u1: *mut Float64RoundToFloat32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64SameValue_ptr_ref(
        __u1: *mut Float64SameValue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64SpeculateSafeAdd_ptr_ref(
        __u1: *mut Float64SpeculateSafeAdd,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Sqrt_ptr_ref(
        __u1: *mut Float64Sqrt,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64Subtract_ptr_ref(
        __u1: *mut Float64Subtract,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64ToBoolean_ptr_ref(
        __u1: *mut Float64ToBoolean,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64ToSilencedFloat64_ptr_ref(
        __u1: *mut Float64ToSilencedFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64ToString_ptr_ref(
        __u1: *mut Float64ToString,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64ToTagged_ptr_ref(
        __u1: *mut Float64ToTagged,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Float64ToUint8Clamped_ptr_ref(
        __u1: *mut Float64ToUint8Clamped,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ForInNext_ptr_ref(
        __u1: *mut ForInNext,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ForInPrepare_ptr_ref(
        __u1: *mut ForInPrepare,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_FulfillPromise_ptr_ref(
        __u1: *mut FulfillPromise,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_FunctionEntryStackCheck_ptr_ref(
        __u1: *mut FunctionEntryStackCheck,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GapMove_ptr_ref(
        __u1: *mut GapMove,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GeneratorRestoreRegister_ptr_ref(
        __u1: *mut GeneratorRestoreRegister,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GeneratorStore_ptr_ref(
        __u1: *mut GeneratorStore,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericAdd_ptr_ref(
        __u1: *mut GenericAdd,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericBitwiseAnd_ptr_ref(
        __u1: *mut GenericBitwiseAnd,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericBitwiseNot_ptr_ref(
        __u1: *mut GenericBitwiseNot,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericBitwiseOr_ptr_ref(
        __u1: *mut GenericBitwiseOr,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericBitwiseXor_ptr_ref(
        __u1: *mut GenericBitwiseXor,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericDecrement_ptr_ref(
        __u1: *mut GenericDecrement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericDivide_ptr_ref(
        __u1: *mut GenericDivide,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericEqual_ptr_ref(
        __u1: *mut GenericEqual,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericExponentiate_ptr_ref(
        __u1: *mut GenericExponentiate,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericGreaterThan_ptr_ref(
        __u1: *mut GenericGreaterThan,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericGreaterThanOrEqual_ptr_ref(
        __u1: *mut GenericGreaterThanOrEqual,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericIncrement_ptr_ref(
        __u1: *mut GenericIncrement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericLessThan_ptr_ref(
        __u1: *mut GenericLessThan,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericLessThanOrEqual_ptr_ref(
        __u1: *mut GenericLessThanOrEqual,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericModulus_ptr_ref(
        __u1: *mut GenericModulus,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericMultiply_ptr_ref(
        __u1: *mut GenericMultiply,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericNegate_ptr_ref(
        __u1: *mut GenericNegate,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericShiftLeft_ptr_ref(
        __u1: *mut GenericShiftLeft,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericShiftRight_ptr_ref(
        __u1: *mut GenericShiftRight,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericShiftRightLogical_ptr_ref(
        __u1: *mut GenericShiftRightLogical,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericStrictEqual_ptr_ref(
        __u1: *mut GenericStrictEqual,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GenericSubtract_ptr_ref(
        __u1: *mut GenericSubtract,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GetContinuationPreservedEmbedderData_ptr_ref(
        __u1: *mut GetContinuationPreservedEmbedderData,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GetIterator_ptr_ref(
        __u1: *mut GetIterator,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GetKeyedGeneric_ptr_ref(
        __u1: *mut GetKeyedGeneric,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GetSecondReturnedValue_ptr_ref(
        __u1: *mut GetSecondReturnedValue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_GetTemplateObject_ptr_ref(
        __u1: *mut GetTemplateObject,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_HandleNoHeapWritesInterrupt_ptr_ref(
        __u1: *mut HandleNoHeapWritesInterrupt,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_HasInPrototypeChain_ptr_ref(
        __u1: *mut HasInPrototypeChain,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_HeapConstant_ptr_ref(
        __u1: *mut HeapConstant,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_HoleyFloat64Constant_ptr_ref(
        __u1: *mut HoleyFloat64Constant,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_HoleyFloat64IsUndefinedOrHole_ptr_ref(
        __u1: *mut HoleyFloat64IsUndefinedOrHole,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_HoleyFloat64ToTagged_ptr_ref(
        __u1: *mut HoleyFloat64ToTagged,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Identity_ptr_ref(
        __u1: *mut Identity,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_InitialValue_ptr_ref(
        __u1: *mut InitialValue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32AbsWithOverflow_ptr_ref(
        __u1: *mut Int32AbsWithOverflow,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32Add_ptr_ref(
        __u1: *mut Int32Add,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32AddWithOverflow_ptr_ref(
        __u1: *mut Int32AddWithOverflow,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32BitwiseAnd_ptr_ref(
        __u1: *mut Int32BitwiseAnd,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32BitwiseNot_ptr_ref(
        __u1: *mut Int32BitwiseNot,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32BitwiseOr_ptr_ref(
        __u1: *mut Int32BitwiseOr,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32BitwiseXor_ptr_ref(
        __u1: *mut Int32BitwiseXor,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32Compare_ptr_ref(
        __u1: *mut Int32Compare,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32Constant_ptr_ref(
        __u1: *mut Int32Constant,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32CountLeadingZeros_ptr_ref(
        __u1: *mut Int32CountLeadingZeros,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32Decrement_ptr_ref(
        __u1: *mut Int32Decrement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32DecrementWithOverflow_ptr_ref(
        __u1: *mut Int32DecrementWithOverflow,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32Divide_ptr_ref(
        __u1: *mut Int32Divide,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32DivideWithOverflow_ptr_ref(
        __u1: *mut Int32DivideWithOverflow,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32Increment_ptr_ref(
        __u1: *mut Int32Increment,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32IncrementWithOverflow_ptr_ref(
        __u1: *mut Int32IncrementWithOverflow,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32ModulusWithOverflow_ptr_ref(
        __u1: *mut Int32ModulusWithOverflow,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32Multiply_ptr_ref(
        __u1: *mut Int32Multiply,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32MultiplyOverflownBits_ptr_ref(
        __u1: *mut Int32MultiplyOverflownBits,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32MultiplyWithOverflow_ptr_ref(
        __u1: *mut Int32MultiplyWithOverflow,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32NegateWithOverflow_ptr_ref(
        __u1: *mut Int32NegateWithOverflow,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32ShiftLeft_ptr_ref(
        __u1: *mut Int32ShiftLeft,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32ShiftRight_ptr_ref(
        __u1: *mut Int32ShiftRight,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32ShiftRightLogical_ptr_ref(
        __u1: *mut Int32ShiftRightLogical,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32Subtract_ptr_ref(
        __u1: *mut Int32Subtract,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32SubtractWithOverflow_ptr_ref(
        __u1: *mut Int32SubtractWithOverflow,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32ToBoolean_ptr_ref(
        __u1: *mut Int32ToBoolean,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32ToNumber_ptr_ref(
        __u1: *mut Int32ToNumber,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32ToString_ptr_ref(
        __u1: *mut Int32ToString,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Int32ToUint8Clamped_ptr_ref(
        __u1: *mut Int32ToUint8Clamped,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_IntPtrConstant_ptr_ref(
        __u1: *mut IntPtrConstant,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_IntPtrToBoolean_ptr_ref(
        __u1: *mut IntPtrToBoolean,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_IntPtrToNumber_ptr_ref(
        __u1: *mut IntPtrToNumber,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Jump_ptr_ref(__u1: *mut Jump, __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_JumpLoop_ptr_ref(
        __u1: *mut JumpLoop,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadContextSlot_ptr_ref(
        __u1: *mut LoadContextSlot,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadContextSlotNoCells_ptr_ref(
        __u1: *mut LoadContextSlotNoCells,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadDataViewByteLength_ptr_ref(
        __u1: *mut LoadDataViewByteLength,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadDataViewDataPointer_ptr_ref(
        __u1: *mut LoadDataViewDataPointer,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadDictionaryField_ptr_ref(
        __u1: *mut LoadDictionaryField,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadDoubleConstantTypedArrayElement_ptr_ref(
        __u1: *mut LoadDoubleConstantTypedArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadDoubleDataViewElement_ptr_ref(
        __u1: *mut LoadDoubleDataViewElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadDoubleTypedArrayElement_ptr_ref(
        __u1: *mut LoadDoubleTypedArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadEnumCacheLength_ptr_ref(
        __u1: *mut LoadEnumCacheLength,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadFixedArrayElement_ptr_ref(
        __u1: *mut LoadFixedArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadFixedDoubleArrayElement_ptr_ref(
        __u1: *mut LoadFixedDoubleArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadFloat64_ptr_ref(
        __u1: *mut LoadFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadGlobal_ptr_ref(
        __u1: *mut LoadGlobal,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadHoleyFixedDoubleArrayElement_ptr_ref(
        __u1: *mut LoadHoleyFixedDoubleArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadInt32_ptr_ref(
        __u1: *mut LoadInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadInt32DataViewElement_ptr_ref(
        __u1: *mut LoadInt32DataViewElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadNamedFromSuperGeneric_ptr_ref(
        __u1: *mut LoadNamedFromSuperGeneric,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadNamedGeneric_ptr_ref(
        __u1: *mut LoadNamedGeneric,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadSignedIntConstantTypedArrayElement_ptr_ref(
        __u1: *mut LoadSignedIntConstantTypedArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadSignedIntTypedArrayElement_ptr_ref(
        __u1: *mut LoadSignedIntTypedArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadTaggedField_ptr_ref(
        __u1: *mut LoadTaggedField,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadTaggedFieldByFieldIndex_ptr_ref(
        __u1: *mut LoadTaggedFieldByFieldIndex,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadTypedArrayLength_ptr_ref(
        __u1: *mut LoadTypedArrayLength,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadUint32DataViewElement_ptr_ref(
        __u1: *mut LoadUint32DataViewElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadUnsignedIntConstantTypedArrayElement_ptr_ref(
        __u1: *mut LoadUnsignedIntConstantTypedArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LoadUnsignedIntTypedArrayElement_ptr_ref(
        __u1: *mut LoadUnsignedIntTypedArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_LogicalNot_ptr_ref(
        __u1: *mut LogicalNot,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MajorGCForCompilerTesting_ptr_ref(
        __u1: *mut MajorGCForCompilerTesting,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MapPrototypeGet_ptr_ref(
        __u1: *mut MapPrototypeGet,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MapPrototypeGetInt32Key_ptr_ref(
        __u1: *mut MapPrototypeGetInt32Key,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MaybeGrowFastElements_ptr_ref(
        __u1: *mut MaybeGrowFastElements,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MigrateMapIfNeeded_ptr_ref(
        __u1: *mut MigrateMapIfNeeded,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_NewConsString_ptr_ref(
        __u1: *mut NewConsString,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_NumberToString_ptr_ref(
        __u1: *mut NumberToString,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ObjectIsArray_ptr_ref(
        __u1: *mut ObjectIsArray,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ProcessWasmArgument_ptr_ref(
        __u1: *mut ProcessWasmArgument,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ReduceInterruptBudgetForLoop_ptr_ref(
        __u1: *mut ReduceInterruptBudgetForLoop,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ReduceInterruptBudgetForReturn_ptr_ref(
        __u1: *mut ReduceInterruptBudgetForReturn,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_RegisterInput_ptr_ref(
        __u1: *mut RegisterInput,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_RestLength_ptr_ref(
        __u1: *mut RestLength,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Retain_ptr_ref(
        __u1: *mut Retain,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Return_ptr_ref(
        __u1: *mut Return,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ReturnedValue_ptr_ref(
        __u1: *mut ReturnedValue,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_RootConstant_ptr_ref(
        __u1: *mut RootConstant,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_SetContinuationPreservedEmbedderData_ptr_ref(
        __u1: *mut SetContinuationPreservedEmbedderData,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_SetKeyedGeneric_ptr_ref(
        __u1: *mut SetKeyedGeneric,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_SetNamedGeneric_ptr_ref(
        __u1: *mut SetNamedGeneric,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_SetPendingMessage_ptr_ref(
        __u1: *mut SetPendingMessage,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_SetPrototypeHas_ptr_ref(
        __u1: *mut SetPrototypeHas,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_SmiConstant_ptr_ref(
        __u1: *mut SmiConstant,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_SmiToString_ptr_ref(
        __u1: *mut SmiToString,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreContextSlotWithWriteBarrier_ptr_ref(
        __u1: *mut StoreContextSlotWithWriteBarrier,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreDoubleConstantTypedArrayElement_ptr_ref(
        __u1: *mut StoreDoubleConstantTypedArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreDoubleDataViewElement_ptr_ref(
        __u1: *mut StoreDoubleDataViewElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreDoubleTypedArrayElement_ptr_ref(
        __u1: *mut StoreDoubleTypedArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreFixedArrayElementNoWriteBarrier_ptr_ref(
        __u1: *mut StoreFixedArrayElementNoWriteBarrier,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreFixedArrayElementWithWriteBarrier_ptr_ref(
        __u1: *mut StoreFixedArrayElementWithWriteBarrier,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreFixedDoubleArrayElement_ptr_ref(
        __u1: *mut StoreFixedDoubleArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreFixedDoubleArrayHole_ptr_ref(
        __u1: *mut StoreFixedDoubleArrayHole,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreFixedHoleyDoubleArrayElement_ptr_ref(
        __u1: *mut StoreFixedHoleyDoubleArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreFloat64_ptr_ref(
        __u1: *mut StoreFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreFloat64ContextCell_ptr_ref(
        __u1: *mut StoreFloat64ContextCell,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreGlobal_ptr_ref(
        __u1: *mut StoreGlobal,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreInArrayLiteralGeneric_ptr_ref(
        __u1: *mut StoreInArrayLiteralGeneric,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreInt32_ptr_ref(
        __u1: *mut StoreInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreInt32ContextCell_ptr_ref(
        __u1: *mut StoreInt32ContextCell,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreInt32DataViewElement_ptr_ref(
        __u1: *mut StoreInt32DataViewElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreIntConstantTypedArrayElement_ptr_ref(
        __u1: *mut StoreIntConstantTypedArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreIntTypedArrayElement_ptr_ref(
        __u1: *mut StoreIntTypedArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreMap_ptr_ref(
        __u1: *mut StoreMap,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreSmiContextCell_ptr_ref(
        __u1: *mut StoreSmiContextCell,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreTaggedFieldNoWriteBarrier_ptr_ref(
        __u1: *mut StoreTaggedFieldNoWriteBarrier,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreTaggedFieldWithWriteBarrier_ptr_ref(
        __u1: *mut StoreTaggedFieldWithWriteBarrier,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StoreTrustedPointerFieldWithWriteBarrier_ptr_ref(
        __u1: *mut StoreTrustedPointerFieldWithWriteBarrier,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StringAt_ptr_ref(
        __u1: *mut StringAt,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StringConcat_ptr_ref(
        __u1: *mut StringConcat,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StringEqual_ptr_ref(
        __u1: *mut StringEqual,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StringIndexOf_ptr_ref(
        __u1: *mut StringIndexOf,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StringLength_ptr_ref(
        __u1: *mut StringLength,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StringLocaleCompareIntl_ptr_ref(
        __u1: *mut StringLocaleCompareIntl,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StringSlice_ptr_ref(
        __u1: *mut StringSlice,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_StringSubstring_ptr_ref(
        __u1: *mut StringSubstring,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Switch_ptr_ref(
        __u1: *mut Switch,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TaggedCountLeadingZeros_ptr_ref(
        __u1: *mut TaggedCountLeadingZeros,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TaggedEqual_ptr_ref(
        __u1: *mut TaggedEqual,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TaggedIndexConstant_ptr_ref(
        __u1: *mut TaggedIndexConstant,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TaggedNotEqual_ptr_ref(
        __u1: *mut TaggedNotEqual,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TestInstanceOf_ptr_ref(
        __u1: *mut TestInstanceOf,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TestTypeOf_ptr_ref(
        __u1: *mut TestTypeOf,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TestUndetectable_ptr_ref(
        __u1: *mut TestUndetectable,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Throw_ptr_ref(
        __u1: *mut Throw,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ThrowIfNotCallable_ptr_ref(
        __u1: *mut ThrowIfNotCallable,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ThrowIfNotSuperConstructor_ptr_ref(
        __u1: *mut ThrowIfNotSuperConstructor,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ThrowReferenceErrorIfTdzHole_ptr_ref(
        __u1: *mut ThrowReferenceErrorIfTdzHole,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ThrowSuperAlreadyCalledIfNotTdzHole_ptr_ref(
        __u1: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ThrowSuperNotCalledIfTdzHole_ptr_ref(
        __u1: *mut ThrowSuperNotCalledIfTdzHole,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ToBoolean_ptr_ref(
        __u1: *mut ToBoolean,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ToBooleanLogicalNot_ptr_ref(
        __u1: *mut ToBooleanLogicalNot,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ToName_ptr_ref(
        __u1: *mut ToName,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ToNumberOrNumeric_ptr_ref(
        __u1: *mut ToNumberOrNumeric,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ToObject_ptr_ref(
        __u1: *mut ToObject,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ToString_ptr_ref(
        __u1: *mut ToString,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TransitionAndStoreArrayElement_ptr_ref(
        __u1: *mut TransitionAndStoreArrayElement,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TransitionElementsKind_ptr_ref(
        __u1: *mut TransitionElementsKind,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TransitionElementsKindOrCheckMap_ptr_ref(
        __u1: *mut TransitionElementsKindOrCheckMap,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Trap_ptr_ref(__u1: *mut Trap, __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TruncateCheckedNumberAsSafeIntToInt32_ptr_ref(
        __u1: *mut TruncateCheckedNumberAsSafeIntToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TruncateCheckedNumberOrOddballToInt32_ptr_ref(
        __u1: *mut TruncateCheckedNumberOrOddballToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TruncateFloat64AsSafeIntToInt32_ptr_ref(
        __u1: *mut TruncateFloat64AsSafeIntToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TruncateFloat64ToInt32_ptr_ref(
        __u1: *mut TruncateFloat64ToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TruncateHoleyFloat64AsSafeIntToInt32_ptr_ref(
        __u1: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TruncateHoleyFloat64ToInt32_ptr_ref(
        __u1: *mut TruncateHoleyFloat64ToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TruncateUint32ToInt32_ptr_ref(
        __u1: *mut TruncateUint32ToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TruncateUnsafeNumberAsSafeIntToInt32_ptr_ref(
        __u1: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TruncateUnsafeNumberOrOddballToInt32_ptr_ref(
        __u1: *mut TruncateUnsafeNumberOrOddballToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TrustedConstant_ptr_ref(
        __u1: *mut TrustedConstant,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_TurbofanStaticAssert_ptr_ref(
        __u1: *mut TurbofanStaticAssert,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Uint32Constant_ptr_ref(
        __u1: *mut Uint32Constant,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Uint32ToNumber_ptr_ref(
        __u1: *mut Uint32ToNumber,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Uint32ToUint8Clamped_ptr_ref(
        __u1: *mut Uint32ToUint8Clamped,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeFloat64ToHoleyFloat64_ptr_ref(
        __u1: *mut UnsafeFloat64ToHoleyFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeFloat64ToInt32_ptr_ref(
        __u1: *mut UnsafeFloat64ToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeHoleyFloat64ToFloat64_ptr_ref(
        __u1: *mut UnsafeHoleyFloat64ToFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeHoleyFloat64ToInt32_ptr_ref(
        __u1: *mut UnsafeHoleyFloat64ToInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeInt32ToUint32_ptr_ref(
        __u1: *mut UnsafeInt32ToUint32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeNumberOrOddballToFloat64_ptr_ref(
        __u1: *mut UnsafeNumberOrOddballToFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeNumberOrOddballToHoleyFloat64_ptr_ref(
        __u1: *mut UnsafeNumberOrOddballToHoleyFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeNumberToFloat64_ptr_ref(
        __u1: *mut UnsafeNumberToFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeSmiTagFloat64_ptr_ref(
        __u1: *mut UnsafeSmiTagFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeSmiTagHoleyFloat64_ptr_ref(
        __u1: *mut UnsafeSmiTagHoleyFloat64,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeSmiTagInt32_ptr_ref(
        __u1: *mut UnsafeSmiTagInt32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeSmiTagIntPtr_ptr_ref(
        __u1: *mut UnsafeSmiTagIntPtr,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeSmiTagUint32_ptr_ref(
        __u1: *mut UnsafeSmiTagUint32,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnsafeSmiUntag_ptr_ref(
        __u1: *mut UnsafeSmiUntag,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UnwrapStringWrapper_ptr_ref(
        __u1: *mut UnwrapStringWrapper,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_UpdateJSArrayLength_ptr_ref(
        __u1: *mut UpdateJSArrayLength,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_VirtualObject_ptr_ref(
        __u1: *mut VirtualObject,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: __u1 as *mut NodeBase, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_WeakMapPrototypeGet_ptr_ref(
        __u1: *mut WeakMapPrototypeGet,
        __u2: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }
}

#[cfg(feature = "v8")]
impl pair<WasmCompilationResult, WasmCode_Kind> {
    #[inline]
    pub unsafe fn ctor_WasmCompilationResult_ref(
        this: *mut Self,
        __u1: *mut WasmCompilationResult,
        __u2: *mut WasmCode_Kind,
    ) {
        WasmCompilationResult::ctor_WasmCompilationResult_ref(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

#[cfg(feature = "v8")]
impl pair<MachineType, *mut crate::src::compiler::node::Node> {
    #[inline]
    pub unsafe fn __Cr_new_T_177_11f2f<T: Copy>(__p: pair<MachineType, TNode<T>>) -> Self {
        Self { first: __p.first, second: __p.second.to_Node_ptr() }
    }
}

#[cfg(feature = "v8")]
impl<_T1: Copy> pair<_T1, Handle<Object>> {
    #[inline]
    pub unsafe fn __Cr_new_T_185_8bf81<T: Copy>(__p: pair<_T1, Handle<T>>) -> Self {
        Self { first: __p.first, second: Handle::<Object>::new_T_172::<T>(__p.second) }
    }
}

#[cfg(feature = "v8")]
impl pair<InstructionOperand, *mut Assessment> {
    #[inline]
    pub unsafe fn __Cr_new_T_185_233ad<T: Copy>(__p: pair<InstructionOperand, *mut T>) -> Self {
        Self { first: __p.first, second: __p.second as *mut Assessment }
    }
}

impl<T: Copy> pair<__hash_const_iterator<*mut __hash_node<T, T>>, bool> {
    #[inline]
    pub unsafe fn __Cr_new_T_185_0b785(__p: pair<__hash_iterator<*mut __hash_node<T, T>>, bool>) -> Self {
        Self { first: __hash_const_iterator::<*mut __hash_node<T, T>>::__Cr_new_T_f085d(__p.first), second: __p.second }
    }
}

impl<T: Copy, U: Copy>
    pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
{
    #[inline]
    pub unsafe fn __Cr_new_T_185_9f4a5(
        __p: pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>,
    ) -> Self {
        Self {
            first: __hash_map_iterator::<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>::new_T(
                __p.first,
            ),
            second: __p.second,
        }
    }
}

impl<T: Copy, U: Copy, V: Copy> pair<__map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>, bool> {
    #[inline]
    pub unsafe fn __Cr_new_T_185_7f1c3(__p: pair<__tree_iterator<__value_type<T, U>, *mut V>, bool>) -> Self {
        Self {
            first: __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::new_T(__p.first),
            second: __p.second,
        }
    }
}

impl<T: Copy, U: Copy> pair<__tree_const_iterator<T, *mut U>, bool> {
    #[inline]
    pub unsafe fn __Cr_new_T_185_989d9(__p: pair<__tree_iterator<T, *mut U>, bool>) -> Self {
        Self { first: __tree_const_iterator::<T, *mut U>::__Cr_new_T_f762f(__p.first), second: __p.second }
    }
}

impl<_T1: Copy> pair<_T1, i32> {
    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_38b11(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_b97f1(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_46ecd(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_805d7(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_b97f1(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const _T1>(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_805d7(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*mut _T1>(__first_args), second: 0 }
    }
}

impl<_T1: Copy, T: Copy> pair<_T1, __Cr_map_a2b55<i32, T, __Cr_less_755af<i32>, allocator<pair<i32, T>>>> {
    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_T_tuple_213_10cf5(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_T_tuple_ref___integer_seq_aaa3b(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_T_tuple_ref___integer_seq_aaa3b(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const _T1>(__first_args);
        __Cr_map_a2b55::<i32, T, __Cr_less_755af<i32>, allocator<pair<i32, T>>>::ctor(&raw mut (*this).second);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> pair<i32, Handle<T>> {
    #[inline]
    pub unsafe fn new_piecewise_construct_t_tuple_i32_ref_tuple_213(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::new_piecewise_construct_t_tuple_i32_ref_ref_tuple_r(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn new_piecewise_construct_t_tuple_i32_ref_ref_tuple_r(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*mut i32>(__first_args), second: Handle::<T>::new() }
    }
}

#[cfg(feature = "v8")]
impl<_T1: Copy, T: Copy, U: Copy, V: Copy> pair<_T1, SnapshotTableKey<T, U, V>> {
    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_a0afb(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_238b7(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_238b7(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*mut _T1>(__first_args), second: SnapshotTableKey::<T, U, V>::new() }
    }
}

impl<T: Copy> pair<basic_string<i8>, *const T> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_5016d(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_b863f(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_b863f(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        (*this).second = std::ptr::null::<T>();
    }
}

impl pair_const_string_i32 {
    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_46c47(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_229dd(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_229dd(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        (*this).second = 0;
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> pair<basic_string<i8>, __Cr_optional_15d95<*mut Binding<T>>> {
    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_97793(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_5fab7(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_5fab7(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );

        (*this).second = __Cr_optional_15d95::<*mut Binding<T>>::__Cr_new_192e9();
    }
}

impl pair_const_string_pair_fn_fn {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ctor_piecewise_construct_t_tuple_string_ref_tuple_fn(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        mut __second_args: tuple_fn_ref_fn_ref,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_307a9(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0_1),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_307a9(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: *mut tuple_fn_ref_fn_ref,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0_1,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__first_args),
        );
        (*this).second = pair::<Option<unsafe fn()>, Option<unsafe fn()>>::__Cr_new_T_T_155_a811d(
            *get_0_fn_ref_fn_ref(__second_args),
            *get_1_fn_ref_fn_ref(__second_args),
        );
    }
}

impl pair_const_string_usize {
    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_730ed(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_aa797(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_piecewise_construct_t_tuple_string_ref_ref_tupl_aa797(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        (*this).second = 0;
    }
}

impl<_T1: Copy> pair<_T1, bool> {
    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_9013b(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_0f091(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_94b91(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_92f73(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_0f091(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*mut _T1>(__first_args), second: false }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_92f73(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const _T1>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const _T1>(__first_args), second: false }
    }
}

#[cfg(feature = "v8")]
impl pair<u32, SmallVector_u8_8> {
    #[inline]
    pub unsafe fn ctor_piecewise_construct_t_tuple_u32_ref_tuple_213(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut u32>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::ctor_piecewise_construct_t_tuple_u32_ref_ref_tuple_r(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn ctor_piecewise_construct_t_tuple_u32_ref_ref_tuple_r(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut u32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*mut u32>(__first_args);
        (*this).second = rt::zeroed!(SmallVector_u8_8);
        SmallVector_u8_8::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).second);
    }
}

impl<T: Copy, U: Copy> pair<*const T, *const U> {
    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_e9e31(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut *const T>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_0d71b(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_213_d1295(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *const T>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_f0985(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_0d71b(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut *const T>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*mut *const T>(__first_args), second: std::ptr::null::<U>() }
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_T_tuple_ref___integer_seq_f0985(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *const T>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const *const T>(__first_args), second: std::ptr::null::<U>() }
    }
}

#[cfg(feature = "v8")]
impl pair<OpIndex, BlockIndex> {
    #[inline]
    pub unsafe fn new_piecewise_construct_t_tuple_OpIndex_ref_tuple_2(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const OpIndex>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::new_piecewise_construct_t_tuple_OpIndex_ref_ref_tup(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn new_piecewise_construct_t_tuple_OpIndex_ref_ref_tup(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const OpIndex>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const OpIndex>(__first_args), second: BlockIndex::new() }
    }
}

#[cfg(feature = "v8")]
impl pair<*const NodeBase, MaglevGraphLabeller_NodeInfo> {
    #[inline]
    pub unsafe fn new_piecewise_construct_t_tuple_NodeBase_ptr_ref_tu(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *const NodeBase>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::new_piecewise_construct_t_tuple_NodeBase_ptr_ref_re(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn new_piecewise_construct_t_tuple_NodeBase_ptr_ref_re(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *const NodeBase>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const *const NodeBase>(__first_args),
            second: MaglevGraphLabeller_NodeInfo::new(),
        }
    }
}

#[cfg(feature = "v8")]
impl pair_BasicBlock_ptr_MaybeSnapshot {
    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_tuple_BasicBlock_ptr_ref__3128b(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut *mut BasicBlock>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_piecewise_construct_t_tuple_BasicBlock_ptr_ref__fe7a3(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_piecewise_construct_t_tuple_BasicBlock_ptr_ref__fe7a3(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut *mut BasicBlock>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut *mut BasicBlock>(__first_args),
            second: SnapshotTable_MaybeSnapshot::<*mut ValueNode, ObjectField>::new(),
        }
    }
}

#[cfg(feature = "v8")]
impl pair<*mut ValueNode, *mut ValueNode> {
    #[inline]
    pub unsafe fn new_piecewise_construct_t_tuple_Phi_ptr_ref_tuple_2(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut *mut Phi>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::new_piecewise_construct_t_tuple_Phi_ptr_ref_ref_tup(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn new_piecewise_construct_t_tuple_Phi_ptr_ref_ref_tup(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut *mut Phi>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut *mut Phi>(__first_args) as *mut ValueNode,
            second: std::ptr::null_mut::<ValueNode>(),
        }
    }
}

impl<A0: Copy, A1: Copy> pair<A0, A1> {
    #[inline]
    pub unsafe fn __Cr_op_assign_T_137b1(this: *mut Self, __p: *const Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl<T: Copy> pair<basic_string<i8>, *mut T> {
    #[inline]
    pub unsafe fn __Cr_op_assign_T_c1b97(this: *mut Self, __p: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = (*__p).second;
        this
    }

    #[inline]
    pub unsafe fn __Cr_swap_T_21453(this: *mut Self, __p: *mut Self) {
        swap_i8_char_traits_i8_allocator_i8(&raw mut (*this).first, &raw mut (*__p).first);
        __Cr_swap_T_T_41_4e003::<*mut T>(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

// [pairs.spec], specialized algorithms

#[inline]
pub unsafe fn __Cr_op_eq_T_T_441_422bd(__x: pair<i32, i32>, __y: pair<i32, i32>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_441_cbc8b(__x: pair<u32, i32>, __y: pair<u32, i32>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_pair_fn_void_ptr_ref<T: Copy>(
    __x: pair<Option<T>, *mut rt::c_void>,
    __y: pair<Option<T>, *mut rt::c_void>,
) -> bool {
    rt::fn_address(__x.first) == rt::fn_address(__y.first) && __x.second == __y.second
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn op_cmp(__x: *const pair_const_string_i32, __y: *const pair_const_string_i32) -> strong_ordering {
    let c = Lambda::call_string_string(__synth_three_way_.p(), &raw const (*__x).first, &raw const (*__y).first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Lambda::__Cr_call_T_T_const_28_aacb5(__synth_three_way_.p(), (*__x).second, (*__y).second)
}

#[inline]
pub unsafe fn __Cr_swap_T_T_510_c58d7<_T1: Copy, _T2: Copy>(__x: *mut pair<_T1, _T2>, __y: *mut pair<_T1, _T2>) {
    pair::<_T1, _T2>::__Cr_swap_T_eae81(__x, __y);
}

#[inline]
pub unsafe fn __Cr_swap_T_T_510_deef5<T: Copy>(
    __x: *mut pair<basic_string<i8>, *mut T>,
    __y: *mut pair<basic_string<i8>, *mut T>,
) {
    pair::<basic_string<i8>, *mut T>::__Cr_swap_T_21453(__x, __y);
}

#[inline]
pub unsafe fn __Cr_make_pair_T_T_525_9be21<T: Copy, U: Copy>(__t1: T, __t2: U) -> pair<T, U> {
    pair::<T, U>::__Cr_new_T_T_155_a811d(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_T_T_525_a8df9<T: Copy, U: Copy>(__t1: T, __t2: U) -> pair<T, U> {
    pair::<T, U>::__Cr_new_T_T_141_d5787(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i8_array_ref_T_525<const N: usize, _T2: Copy>(
    __t1: *const [i8; N],
    __t2: _T2,
) -> pair<*const i8, _T2> {
    pair::<*const i8, _T2>::__Cr_new_T_T_155_6ee25::<[i8; N]>(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i8_array_ref_i8_array_ref_525<const N: usize, const M: usize>(
    __t1: *const [i8; N],
    __t2: *const [i8; M],
) -> pair<*const i8, *const i8> {
    pair::<*const i8, *const i8>::__Cr_new_T_T_141_d5787(__t1 as *const i8, __t2 as *const i8)
}

#[inline]
pub unsafe fn __Cr_make_pair_T_T_525_4eb0f<T: Copy, U: Copy>(
    __t1: T,
    __t2: *mut __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
) -> pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>> {
    pair::<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>::__Cr_new_T_T_155_97a3d(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_T_T_525_01d95<T: Copy, U: Copy>(__t1: T, __t2: *mut U) -> pair<T, U> {
    pair::<T, U>::__Cr_new_T_T_155_eb143(__t1, __t2)
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn make_pair_pair_string_ModuleType_ref<T: Copy>(
    ret: *mut pair<pair_const_string_i32, Global<T>>,
    __t1: *mut pair_const_string_i32,
    __t2: *mut Global<T>,
) {
    pair::<pair_const_string_i32, Global<T>>::ctor_pair_string_ModuleType_ref(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string_ref_T_525<T: Copy>(
    ret: *mut pair<basic_string<i8>, T>,
    __t1: *mut basic_string<i8>,
    __t2: *mut T,
) {
    pair::<basic_string<i8>, T>::__Cr_ctor_string_ref_T_155_d32c7(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string_ref_string_ref_525(
    ret: *mut pair_const_string_const_string,
    __t1: *mut basic_string<i8>,
    __t2: *mut basic_string<i8>,
) {
    pair_const_string_const_string::ctor_string_ref_string_ref_155(ret, __t1, __t2);
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn __Cr_make_pair_T_T_525_57bbf<T: Copy, U: Copy>(
    ret: *mut pair<Global<T>, Global<U>>,
    __t1: *mut Global<T>,
    __t2: *mut Global<U>,
) {
    pair::<Global<T>, Global<U>>::__Cr_ctor_T_T_155_082ef(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_T_i8_array_ref_525<_T1: Copy, const N: usize>(
    __t1: _T1,
    __t2: *const [i8; N],
) -> pair<_T1, *const i8> {
    pair::<_T1, *const i8>::new_T_i8_array_ref_155::<N>(__t1, __t2)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __get_pair_0 {
    pub _empty: u8,
}

impl __get_pair_0 {
    #[inline]
    pub unsafe fn __Cr_get_T_553_1ef07<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *const _T1 {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_T_553_d00ff<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *mut _T1 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn get_558<_T1: Copy, _T2: Copy>(__p: *const pair<_T1, _T2>) -> *const _T1 { &raw const (*__p).first }

    #[inline]
    pub unsafe fn __Cr_get_T_563_0f675<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *mut _T1 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_T_563_e83cb<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *const _T1 {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_568<_T1: Copy, _T2: Copy>(__p: *const pair<_T1, _T2>) -> *const _T1 { &raw const (*__p).first }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __get_pair_1 {
    pub _empty: u8,
}

impl __get_pair_1 {
    #[inline]
    pub unsafe fn get<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *mut _T2 { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_581<_T1: Copy, _T2: Copy>(__p: *const pair<_T1, _T2>) -> *const _T2 { &raw const (*__p).second }

    #[inline]
    pub unsafe fn __Cr_get_T_586_0d385<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *mut _T2 {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_T_586_fd049<T: Copy, U: Copy>(__p: *mut pair<*mut T, *mut U>) -> *mut U { (*__p).second }

    #[inline]
    pub unsafe fn get_591<_T1: Copy, _T2: Copy>(__p: *const pair<_T1, _T2>) -> *const _T2 { &raw const (*__p).second }
}

#[inline]
pub unsafe fn __Cr_get_T_598_adfe9<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *const _T1 {
    __get_pair_0::__Cr_get_T_553_1ef07::<_T1, _T2>(__p)
}

#[inline]
pub unsafe fn __Cr_get_T_598_fcd71<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *mut _T1 {
    __get_pair_0::__Cr_get_T_553_d00ff::<_T1, _T2>(__p)
}

#[inline]
pub unsafe fn __Cr_get_T_598_ee0ff<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *mut _T2 {
    __get_pair_1::get::<_T1, _T2>(__p)
}

#[inline]
pub unsafe fn __Cr_get_T_604_b0417<_T1: Copy, _T2: Copy>(__p: *const pair<_T1, _T2>) -> *const _T1 {
    __get_pair_0::get_558::<_T1, _T2>(__p)
}

#[inline]
pub unsafe fn __Cr_get_T_604_94f2d<_T1: Copy, _T2: Copy>(__p: *const pair<_T1, _T2>) -> *const _T2 {
    __get_pair_1::get_581::<_T1, _T2>(__p)
}

#[inline]
pub unsafe fn __Cr_get_T_610_8d36b<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *mut _T1 {
    __get_pair_0::__Cr_get_T_563_0f675::<_T1, _T2>(__p)
}

#[inline]
pub unsafe fn __Cr_get_T_610_76855<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *const _T1 {
    __get_pair_0::__Cr_get_T_563_e83cb::<_T1, _T2>(__p)
}

#[inline]
pub unsafe fn __Cr_get_T_610_04e97<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *mut _T2 {
    __get_pair_1::__Cr_get_T_586_0d385::<_T1, _T2>(__p)
}

#[inline]
pub unsafe fn __Cr_get_T_610_df36d<T: Copy, U: Copy>(__p: *mut pair<*mut T, *mut U>) -> *mut U {
    __get_pair_1::__Cr_get_T_586_fd049::<T, U>(__p)
}

#[inline]
pub unsafe fn __Cr_get_T_616_81f49<_T1: Copy, _T2: Copy>(__p: *const pair<_T1, _T2>) -> *const _T1 {
    __get_pair_0::get_568::<_T1, _T2>(__p)
}

#[inline]
pub unsafe fn __Cr_get_T_616_631ff<_T1: Copy, _T2: Copy>(__p: *const pair<_T1, _T2>) -> *const _T2 {
    __get_pair_1::get_591::<_T1, _T2>(__p)
}
