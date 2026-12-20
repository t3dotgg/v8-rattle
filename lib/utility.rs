//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h, third_party/libc++/src/include/__utility/element_count.h, third_party/libc++/src/include/__utility/empty.h, third_party/libc++/src/include/__utility/exception_guard.h, third_party/libc++/src/include/__utility/exchange.h, third_party/libc++/src/include/__utility/in_place.h, third_party/libc++/src/include/__utility/integer_sequence.h, third_party/libc++/src/include/__utility/is_pointer_in_range.h, third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/no_destroy.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/piecewise_construct.h, third_party/libc++/src/include/__utility/priority_tag.h, third_party/libc++/src/include/__utility/private_constructor_tag.h, third_party/libc++/src/include/__utility/scope_guard.h, third_party/libc++/src/include/__utility/swap.h, third_party/libc++/src/include/__utility/try_key_extraction.h, third_party/libc++/src/include/__utility/unreachable.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{Destroy, ExportSnapshot};
use crate::experimental::redline::base::json_parser;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::fast::scope;
use crate::imports::__libcpp_verbose_abort;
use crate::include::{v8_local_handle, v8_platform};
use crate::lib::{compare, functional, hash_table, memory, string, string_view, tree};
use crate::lib::algorithm::LessVoid;
use crate::lib::array::array;
use crate::lib::bit_reference::__bit_iterator;
use crate::lib::compare::{
    Closure, CmpUnspecifiedParam, Gt, Lt, SYNTH_THREE_WAY_STATIC, cmp_2, eq_strong_ordering_2, gt_strong_ordering,
    gt_strong_ordering_2, lt_strong_ordering, lt_strong_ordering_2, strong_ordering, weak_ordering,
};
use crate::lib::functional::{HashPtr, LessStringView, equal_to, less};
use crate::lib::hash_table::{
    Call_5, Call_6, ConstructNodeHash, HashIteratorI32HashValueTypeHashNodePtr_8, HashIteratorString,
    HashIteratorStringView, HashIteratorString_12, HashIteratorString_3, HashIteratorString_7,
    HashIteratorUsizeHashValueTypeHashNodePtr, HashNodeBranchHint, HashNodeBuiltin, HashNodeI32I32, HashNodeI32U32,
    HashNodeI32VectorI32, HashNodeI8ArrayUniquePtr, HashNodeI8CharTraits, HashNodeStrUsize, HashNodeU16,
    HashNodeU32U32, HashNodeU32Usize, HashNodeU32Vector, HashNodeUsizeI32, HashNodeUsizePtr, HashNodeUsizeUsize,
    HashNodeUsizeVectorU32, HashNodeUsizeVectorUsize, HashNodeUsizeVoid, HashNodeUsizeVoid_2, HashNodeVoidPtrPtr,
    HashNodeVoidPtrUsize, HashNodeVoidPtrVoid, HashTableEmplaceUniqueClosure, HashTableEmplaceUniqueClosureTuple,
    HashTableEmplaceUniqueClosureTuple_2, HashTableEmplaceUniqueClosure_2, HashTableEmplaceUniqueClosure_3,
    HashTableEmplaceUniqueClosure_4, __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_destructor,
    __hash_table,
};
use crate::lib::iterator::{__wrap_iter, istreambuf_iterator, move_iterator, reverse_iterator};
use crate::lib::list::ListI32Allocator;
use crate::lib::map::{MapUsizeString, __map_const_iterator, __map_iterator, __map_value_compare};
use crate::lib::memory::{
    AllocatorDestroyRangeReverse, Deref, Get, GetDeleter, New_7, Release, Swap, UninitializedCopyClosure,
    UninitializedDefaultConstructClosure, UninitializedFillNClosure, UninitializedMoveClosure,
    UninitializedValueConstructNClosure, UniquePtrI32, UniquePtrI32Vector, UniquePtrSyncPointState, UniquePtrTask,
    __is_valid_range, allocator, allocator_traits, default_delete, shared_ptr, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::optional::{optional, optional_2};
use crate::lib::set::{SetI32Allocator, set};
use crate::lib::span::span;
use crate::lib::string::{
    BasicStringInitWithSizeClosureI8PtrI32, BasicStringInitWithSizeClosureI8PtrI8,
    BasicStringInitWithSizeClosureI8PtrWrapIter, BasicStringInitWithSizeClosureStrI8_2, CharTraitsI8, HashString,
    InitWithSentinelClosure, basic_string, cmp_str,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    Call_3, Call_4, ConstructNode, FindEqual, TreeConstIteratorStringBasicString, TreeEmplaceUniqueClosure,
    TreeEmplaceUniqueClosureTuple, TreeEmplaceUniqueClosureTuple_2, TreeEmplaceUniqueClosureValueType,
    TreeEmplaceUniqueClosureValueType_2, TreeEmplaceUniqueClosure_2, TreeInsertRangeUniqueClosure,
    TreeInsertRangeUniqueClosureAddressRegion, TreeInsertRangeUniqueClosureAddressRegion_2,
    TreeInsertRangeUniqueClosureU32PtrWrapIter, TreeInsertRangeUniqueClosureU32PtrWrapIter_2,
    TreeInsertRangeUniqueClosure_2, TreeIteratorBoolU32, TreeIteratorBoolUsizePairValueType,
    TreeIteratorExportSnapshot, TreeIteratorI32I32ValueType, TreeIteratorI32Isize, TreeIteratorI32String,
    TreeIteratorI32U32, TreeIteratorI8UniqueArrayVector, TreeIteratorJitAllocation, TreeIteratorJitPage,
    TreeIteratorStringBasicStringConst, TreeIteratorStringBasicStringDefinitionLocation, TreeIteratorTimeTicks,
    TreeIteratorU32I32, TreeIteratorU32U32, TreeIteratorU8, TreeIteratorU8Ptr, TreeIteratorUsizeI32,
    TreeIteratorUsizeString, TreeIteratorUsizeUsize, TreeIteratorWasmCodePointer, TreeNodeI8CharTraitsString,
    TreeStartAddressLess, TreeU32U32Allocator, __tree, __tree_2, __tree_iterator, __tree_node, __tree_node_2,
    __tree_node_destructor,
};
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeListU8, TupleStringViewMove, get_0, get_0_tuple_ref_2, get_1_tuple_ref_2, tuple,
    tuple_2, tuple_5,
};
use crate::lib::unordered_map::{__hash_map_iterator, __unordered_map_equal, __unordered_map_hasher, unordered_map};
use crate::lib::vector::{VectorI32Allocator, VectorU16Allocator, VectorWasmType, vector, vector_destroy_vector};
use crate::opaque::{
    ByteSizeTag, HeapObjectSizeTag, JSDispatchHandleAliasTag, SharedFlagTag, __hash_value_type, __value_type,
};
use crate::src::base::{address_region, small_vector};
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::hashing::hash;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::region_allocator::{AddressEndOrder, RegionAllocatorRegion, SizeAddressOrder};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::builtins::{builtins, profile_data_reader};
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
use crate::src::codegen::signature;
use crate::src::codegen::signature::Signature;
use crate::src::common::code_memory_access::{Allocate, JitPageReference};
use crate::src::common::globals::{HeapObjectReferenceType, VariableAllocationInfo, WasmCodePointer};
use crate::src::compiler::backend::move_optimizer;
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, DirectHandleVector, Handle};
use crate::src::sandbox::segmented_table::{FreelistHead, SegmentedTableSegment};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::wasm::wasm_constants::SectionCode;
use crate::src::zone::zone_containers;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyFnPair;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetI32Allocator, FlatHashSetPolicy, flat_hash_set,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{MapSlotTypeFnPair, map_slot_type};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::NonIterableBitMask;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    CommonFields, CreateDefault, FindInfo, raw_hash_set, raw_hash_set_iterator,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "benchmarks")]
use crate::lib::tree::{TreeIteratorCounterStat, TreeIteratorObjectTemplate};
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::statistics::CounterStat;
#[cfg(feature = "cctest")]
use crate::lib::tree::{TreeIteratorCcTest, TreeIteratorCodeEventEntry, TreeIteratorSymbolInfo};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::{CcTest, StartThreadForTaskAndJoinClosure};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::SymbolInfo;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_sampler_api::CodeEventEntry;
#[cfg(feature = "debug_helper")]
use crate::lib::vector::VectorObjectPropertyUniquePtrAllocator;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::BuilderSlot;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::SelectorRegistryEntry;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Expression, Statement};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Scope;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::Generator;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generators::GenIntlOpsEnum;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::lib::tree::{
    TreeIteratorSelectorRegistryEntry, TreeIteratorSelectorRegistryEntry_2, TreeIteratorSelectorRegistryEntry_3,
};
#[cfg(feature = "redline")]
use crate::lib::vector::VectorHit;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBinding;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeBinding;
#[cfg(feature = "shell")]
use crate::lib::hash_table::{HashIteratorModuleGlobalHashValueTypeHashNodePtr, HashIteratorString_13, HashNodeWorker};
#[cfg(feature = "shell")]
use crate::lib::tree::{TreeIteratorContextGlobalPair, TreeIteratorModuleStringPairValueType, TreeIteratorObject};
#[cfg(feature = "shell")]
use crate::src::d8::d8::Worker;
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTaskRunner;
#[cfg(feature = "testing")]
use crate::lib::hash_table::{HashIteratorString_11, HashNodeCallReaction, HashNodeInstructionStatisticsEntry};
#[cfg(feature = "testing")]
use crate::lib::tree::TreeIteratorTypeParameterizedTestSuiteInfo;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "testing")]
use crate::test_::inspector::task_runner::{GetNextClosure, TaskRunner};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{Expectation, ExpectationLess};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestInfo, TestSuite};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, PolymorphicMatcher};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteInfo;
#[cfg(feature = "torque_base")]
use crate::lib::hash_table::{
    HashNodeCallable, HashNodeIdentifier, HashNodeInstanceTypeTree, HashNodeType, HashNodeUsizeCallable,
    HashNodeUsizeDeclarable, HashNodeUsizeField, HashNodeUsizeValue,
};
#[cfg(feature = "torque_base")]
use crate::lib::map::{MapJsonValue, MapSourcePosition};
#[cfg(feature = "torque_base")]
use crate::lib::set::SetItem;
#[cfg(feature = "torque_base")]
use crate::lib::tree::{
    TreeInsertRangeUniqueClosureType, TreeInsertRangeUniqueClosureType_2, TreeIteratorAnnotationParameter,
    TreeIteratorBitFieldStructDeclaration, TreeIteratorInstanceTypeTreeInstanceTypeTree, TreeIteratorJsonObject,
    TreeIteratorJsonValue, TreeIteratorLocalValue, TreeIteratorSourceIdString, TreeIteratorSourcePosition,
    TreeTypeLess,
};
#[cfg(feature = "torque_base")]
use crate::lib::vector::{VectorDeclarablePtrAllocator, VectorExternMacro, VectorTypePtrAllocator};
#[cfg(feature = "torque_base")]
use crate::src::torque::{source_positions, types};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{AnnotationParameter, BitFieldStructDeclaration};
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::utility;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{ExternMacro, GenericCallable, TorqueMacro};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Symbol;
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::CppInclude;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue};
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::message::{PublishDiagnosticsParams, RequestVtable};
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{LineAndColumn, SourceId};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{AggregateType, ClassType, TypeLess, VisitResult};
#[cfg(feature = "unittests")]
use crate::imports::destroy_34;
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::hash_table::{HashIteratorString_8, HashNodeI32ScriptType};
#[cfg(feature = "unittests")]
use crate::lib::json::value;
#[cfg(feature = "unittests")]
use crate::lib::list::{
    ListCopyableAny, ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListString, ListVariant,
};
#[cfg(feature = "unittests")]
use crate::lib::memory::{UniquePtrCrashKeyStoreEntry, UniquePtrGcHistogram, UniquePtrMoveOnlyAny, UniquePtrTestObject};
#[cfg(feature = "unittests")]
use crate::lib::tree::{
    TreeI8CharTraitsLengthThenLex, TreeInsertRangeUniqueClosurePositionTableEntry,
    TreeInsertRangeUniqueClosurePositionTableEntry_2, TreeInsertRangeUniqueClosureStringTreeConstIterator,
    TreeInsertRangeUniqueClosureStringTreeConstIterator_2, TreeIteratorAllocatedOperandVector, TreeIteratorBlock_2,
    TreeIteratorCanonicalTypeIndex, TreeIteratorCapturedOperation, TreeIteratorConstant, TreeIteratorConstantOperand,
    TreeIteratorI32MachineRepresentation, TreeIteratorI32MoveOnlyType, TreeIteratorMachineRepresentation,
    TreeIteratorModuleStringValueType, TreeIteratorUsizeMoveOnlyType, TreeIteratorValue,
    TreePositionTableEntryComparer,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::VariantTupleListTupleVariantTupleListTuple;
#[cfg(feature = "unittests")]
use crate::lib::vector::{
    VectorASTNodePtrAllocator, VectorIdentityMapOnClientThread, VectorInfiniteLooperThread,
    VectorTrustedToSharedTrustedPointerOnClient,
};
#[cfg(feature = "unittests")]
use crate::src::maglev::maglev_kna_map::{
    KnaMapLeafNodeMockAvailableExpression, KnaMapLeafNodeMockNodeInfo, KnaMapTreeNodeBaseMockAvailableExpression,
    KnaMapTreeNodeBaseMockNodeInfo,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::smallmap_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::small_vector_unittest::{ImplicitLifetimeNonTrivialConstructor, NonTrivial};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::ListTuple;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::utility::{
    PairTupleVariantTupleListTupleVariantPtr, eq_interpreter_state_key, eq_u32, eq_variable_allocation_info,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::concurrent_allocation_unittest::ConcurrentBlackAllocationThreadRunClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::local_handles_unittest::LocalHandlesThreadRunClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::persistent_handles_unittest::PersistentHandlesThreadRunClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{MockAvailableExpression, MockNodeInfo};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicyFn, FlatHashMapPolicyMoveOnlyAny};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{MapSlotTypeFn, MapSlotTypeMoveOnlyAny};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::nfa::NFAThread;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::{LengthThenLex, PrefilterInfo};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::sparse_array::IndexValue;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::experimental::redline::mutators::explore::Action;
#[cfg(feature = "v8")]
use crate::include::{v8_isolate, v8_object, v8_primitive, v8_profiler, v8_value};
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
use crate::include::v8_callbacks::CrashKeyId;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_function::Function;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::V8StackTraceId;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalUnchecked, LocalVector};
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::{Global, Persistent};
#[cfg(feature = "v8")]
use crate::include::v8_profiler::EmbedderGraph;
#[cfg(feature = "v8")]
use crate::include::v8_promise::Promise;
#[cfg(feature = "v8")]
use crate::include::v8_script::{Module, ScriptType};
#[cfg(feature = "v8")]
use crate::include::v8_template::ObjectTemplate;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::WasmStreaming;
#[cfg(feature = "v8")]
use crate::lib::hash_table::{
    HashIteratorCachedStackFrameKey, HashIteratorEphemeronHashTable, HashIteratorFunctionSig,
    HashIteratorHeapObjectTaggedHashValueTypeHashNodePtr, HashIteratorI32HashValueTypeHashNodePtr,
    HashIteratorI32HashValueTypeHashNodePtr_12, HashIteratorI32HashValueTypeHashNodePtr_4,
    HashIteratorI32HashValueTypeHashNodePtr_7, HashIteratorJSDispatchHandle, HashIteratorMap,
    HashIteratorModuleHandleHashValueTypeHashNodePtr, HashIteratorNodePtrHashValueTypeHashNodePtr,
    HashIteratorOpIndexHashValueTypeHashNodePtr, HashIteratorOpIndexHashValueTypeHashNodePtr_2, HashIteratorRpoNumber,
    HashIteratorString_17, HashIteratorUsizeHashValueTypeHashNodePtr_3, HashIteratorVoidPtrHashValueTypeHashNodePtr,
    HashIteratorWasmCodePtrHashValueTypeHashNodePtr, HashNodeAsyncCompileJob, HashNodeBaseData,
    HashNodeBasicBlockBasicBlock, HashNodeBasicBlockNodeBase, HashNodeBlock, HashNodeBool, HashNodeBranchHintMap,
    HashNodeBytecodeSequenceNode, HashNodeCallProbabilities, HashNodeCallProbability, HashNodeCancelable,
    HashNodeCluster, HashNodeCodeToLogPerModule, HashNodeConstant, HashNodeCpuProfiler, HashNodeDebugSideTable,
    HashNodeEvaluateCallback, HashNodeFixedUInt16Array, HashNodeFunctionTypeFeedback, HashNodeGeneratorSplitEdge,
    HashNodeHeapObject, HashNodeHeapObjectTagged, HashNodeHeapObjectTaggedUnorderedSetUniquePtr, HashNodeI32DeoptFrame,
    HashNodeI32Map, HashNodeI32Node, HashNodeI32PairVector, HashNodeI32Scope, HashNodeI32UnorderedMap,
    HashNodeI32UnorderedMapUniquePtr, HashNodeI32UnorderedSet, HashNodeI32V8DebuggerAgentImpl,
    HashNodeI32V8RuntimeAgentImpl, HashNodeI32VectorString16, HashNodeI32VirtualObject, HashNodeInlinedAllocation,
    HashNodeIsize, HashNodeIsolateInfo, HashNodeIterationCount, HashNodeLoopInfo, HashNodeModule,
    HashNodeNativeContextTagInfo, HashNodeNativeModuleInfo, HashNodeNodeBase, HashNodeNodeI32, HashNodeNodeIsize,
    HashNodeOpIndexNodeBase, HashNodeOpIndexSimd128ReplaceLaneOp, HashNodeOpIndexSnapshotTableKey, HashNodePackNode,
    HashNodePageMemoryRegion, HashNodePerIsolateDebugData, HashNodePerIsolateThreadData, HashNodeProcessedFeedback,
    HashNodeProfileNode, HashNodeProfileStackTrace, HashNodePropertyAccessInfo, HashNodePropertyPreview,
    HashNodeSampler, HashNodeSamplingHeapProfilerSample, HashNodeScheduleGraphNode, HashNodeScript, HashNodeScriptData,
    HashNodeSerializerReference, HashNodeSimd128ReplaceLaneOp, HashNodeSourceTextModule, HashNodeStrHeapObject,
    HashNodeString, HashNodeString16, HashNodeString_2, HashNodeTypedSlots, HashNodeU32Builtin,
    HashNodeUsizePairVector, HashNodeV8ConsoleMessageStorage, HashNodeV8DebuggerId, HashNodeValue, HashNodeValueType,
    HashNodeVariable, HashNodeVariableTrackerState, HashNodeVirtualObjectU32, HashNodeVirtualObjectValueNode,
    HashNodeWasmCode, HashNodeWasmGCForegroundTask, HashNodeWasmWrapperHandle, HashNodeWeakScriptHandle,
};
#[cfg(feature = "v8")]
use crate::lib::map::MapValueCompareAssessment;
#[cfg(feature = "v8")]
use crate::lib::memory::{
    UniquePtrBackingStore_2, UniquePtrCalendar, UniquePtrDateTimePatternGenerator, UniquePtrDomainDispatcher,
    UniquePtrLogCodesTask, UniquePtrSimpleDateFormat, UniquePtrTypedSlots,
};
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalMoveBaseVariablePairZoneVector;
#[cfg(feature = "v8")]
use crate::lib::regex::sub_match;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::tree::{
    TreeAssessment, TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2,
    TreeConstIteratorInstructionOperand, TreeInsertRangeUniqueClosureInstructionOperandTreeConstIterator,
    TreeInsertRangeUniqueClosureInstructionOperandTreeConstIterator_2, TreeIteratorAllocatedOperandPtr,
    TreeIteratorAllocationNode, TreeIteratorAssessment, TreeIteratorAstNodeSourceRanges, TreeIteratorAstRawString,
    TreeIteratorBasicBlock, TreeIteratorBoundsCheckInfo, TreeIteratorBranchCondition, TreeIteratorCalendar,
    TreeIteratorCaseClause, TreeIteratorChooseOneOfTwoPredecessorStatesDummy, TreeIteratorCodeEntryMapInfo,
    TreeIteratorCompilationPriority, TreeIteratorComputeStateFromManyPredecessorsVote, TreeIteratorContextScopeInfo,
    TreeIteratorDateTimePatternGenerator, TreeIteratorDefaultForegroundTaskRunner, TreeIteratorDelayedAssessments,
    TreeIteratorF64_2, TreeIteratorFieldInfo, TreeIteratorFieldInfo_2, TreeIteratorFieldOrElementValue,
    TreeIteratorFloat64Constant, TreeIteratorHeadAndTailIsolate, TreeIteratorHeadAndTailVoid,
    TreeIteratorHeapConstantHeapObjectRef, TreeIteratorHeapConstantUsize, TreeIteratorHoleyFloat64Constant,
    TreeIteratorI32InstructionOperand, TreeIteratorI32SlotKind, TreeIteratorI32TopLevelLiveRange,
    TreeIteratorI32ZoneListPtr, TreeIteratorInlinedAllocation, TreeIteratorInliningTree,
    TreeIteratorInstructionOperand, TreeIteratorInt32Constant, TreeIteratorIntPtrConstant, TreeIteratorLocation,
    TreeIteratorMapRefZoneCompactSet, TreeIteratorMapRefZoneVector, TreeIteratorMigrateMovesDummy,
    TreeIteratorMovableLabel, TreeIteratorNameMap, TreeIteratorNativeModule, TreeIteratorNodePtrPersistentMapI32,
    TreeIteratorNodePtrPersistentMapNode, TreeIteratorNodePtrPersistentMapU32, TreeIteratorNodePtrVariable,
    TreeIteratorNodePtrZoneVector, TreeIteratorNodeUse, TreeIteratorNodeWithType, TreeIteratorOpIndex,
    TreeIteratorOrderedStats, TreeIteratorOsrScopeState, TreeIteratorPageMemoryRegion, TreeIteratorPhaseStats,
    TreeIteratorPhiMapValue, TreeIteratorProtocolPromiseHandler, TreeIteratorRange, TreeIteratorRangeStack,
    TreeIteratorRootConstant, TreeIteratorSimpleDateFormat, TreeIteratorSmiConstant,
    TreeIteratorSourceTextModuleDescriptorEntry, TreeIteratorSourceTextModuleDescriptorEntry_2,
    TreeIteratorTaggedIndexConstant, TreeIteratorTree, TreeIteratorTrustedConstant, TreeIteratorU32Smi,
    TreeIteratorUint32Constant, TreeIteratorUsePosition, TreeIteratorUsizeMoveKey, TreeIteratorUsizeOpIndex,
    TreeIteratorUsizePairUsize, TreeIteratorUsizeZone, TreeIteratorWireBytesRef, TreeOperandAsKeyLess,
};
#[cfg(feature = "v8")]
use crate::lib::tuple::{TupleContextLocalMove, TupleI32Void, TupleIsolatePtrRef};
#[cfg(feature = "v8")]
use crate::lib::variant::{VariantElementOfImplCorpusTypeI8, VariantFlag};
#[cfg(feature = "v8")]
use crate::lib::vector::{VectorFlagPtrAllocator, VectorPooledPage, VectorPooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::ast::{modules, scopes};
#[cfg(feature = "v8")]
use crate::src::ast::ast::{ClassLiteralProperty, Literal, ObjectLiteralProperty, VariableProxy};
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::AstNodeSourceRanges;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::ast::modules::{AstModuleRequest, AstRawStringComparer, ModuleRequestComparer};
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::{DoublyThreadedList, NonEmpty, Prev};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::vector::{ConstVector, Vector};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::bailout_reason::BailoutReason;
#[cfg(feature = "v8")]
use crate::src::codegen::external_reference::ExternalReference;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::{BoolT, Int32T, IntPtrT, RawPtrT, TNode, TNodeNumber, Uint32T, UintPtrT};
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::common::message_template::MessageTemplate;
#[cfg(feature = "v8")]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule;
#[cfg(feature = "v8")]
use crate::src::compiler::access_info::PropertyAccessInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{
    CompareOperandModuloType, Instruction, InstructionOperand, ParallelMove, RpoNumber,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::jump_threading::GapJumpRecordRecord;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::move_optimizer::MoveKey;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    DelayedInsertionMapCompare, RangeUseCount, TopLevelLiveRange, TopLevelLiveRangeComparator,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, OperandAsKeyLess, PendingAssessment};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::simd_shuffle::CanonicalShuffle;
#[cfg(feature = "v8")]
use crate::src::compiler::branch_elimination::BranchCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerCheckedNode, CodeAssemblerVariableImpl, ImplComparator};
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::Variable;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
#[cfg(feature = "v8")]
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
#[cfg(feature = "v8")]
use crate::src::compiler::js_inlining_heuristic::{CandidateCompare, JSInliningHeuristicCandidate};
#[cfg(feature = "v8")]
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::node::{Edge, Node};
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::PersistentMap;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{Get_2, ScopedVar, Var};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::OperationStateLiveness;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataInstr;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, None_, OpIndex, V, VFixedArray, VHeapNumber, VNumber, WordWithBits,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    BaseData, KeyData, MapMaskAndOr, MemoryAddress, OffsetListTraits,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_finder::BlockCmp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, EffectHandler, FrameStateOp, Operation, Simd128ShuffleOp, StoreOp, SwitchOpCase, VariableData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable, SparseOpIndexSideTable};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    MaybeSnapshot, NoKeyData, SnapshotTableEntry, SnapshotTableEntryNoKeyData, SnapshotTableKey,
    SnapshotTableKeyKeyDataOpIndex, SnapshotTableKeyKeyDataOpIndex_2, SnapshotTableKeyMaybeRedundantStoresKeyData,
    SnapshotTableKeyObjectField, SnapshotTableSnapshot, SnapshotTableSnapshotData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::{
    ElidedStringPart, StringEscapeAnalysisReducerDeduplicator,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducerAssembler;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{PackNode, ShufflePackNode, StoreInfoCompare, StoreLoadInfo};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{
    DeinterleaveLoadCandidate, DemandedBytes, DotCandidate, NarrowShuffleCandidate, ShuffleWindow,
};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_compiler_definitions::BoundsCheckResult;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInlinerImplValue;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::{
    __exchange_u32, cmp_i32, eq_i32, eq_isize_i8, eq_node_ptr_const_field_info, eq_node_ptr_const_map_ref, eq_op_index,
    eq_shared_function_info,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::vector::VectorBoolAllocator;
#[cfg(feature = "v8")]
use crate::src::d8::d8;
#[cfg(feature = "v8")]
use crate::src::d8::d8::ModuleType;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::translated_state::{TranslatedFrame, TranslatedValue};
#[cfg(feature = "v8")]
use crate::src::diagnostics::compilation_statistics::{OrderedStats, PhaseStats};
#[cfg(feature = "v8")]
use crate::src::execution::frames::FrameSummary;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::execution::local_isolate::LocalIsolate;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle};
#[cfg(feature = "v8")]
use crate::src::heap::collection_barrier::AwaitCollectionBackgroundClosure;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_snapshot::WrapperInfo;
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::GCRootsProvider;
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::{ExecuteBackgroundThreadWhileParkedClosure, ExecuteWhileParkedClosure, LocalHeap};
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::ParallelItem;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::MemoryChunk;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::JSObjectFieldStats;
#[cfg(feature = "v8")]
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::heap::parked_scope::{
    ParkedJoinAllClosure, ParkedJoinClosure, ParkedMutexGuardClosure, ParkedMutexGuardIfClosure, ParkedWaitClosure,
};
#[cfg(feature = "v8")]
use crate::src::heap::safepoint::{GlobalSafepointEnterGlobalSafepointScopeClosure, LockMutexClosure};
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::InjectedScript;
#[cfg(feature = "v8")]
use crate::src::inspector::inspected_context::InspectedContext;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger::CachedStackFrameKey;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_generator::Accessors;
#[cfg(feature = "v8")]
use crate::src::interpreter::interpreter::InterpreterCompilationJobExecuteJobImplClosure;
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonProperty;
#[cfg(feature = "v8")]
use crate::src::json::json_stringifier::ContinuationRecord;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner, DefaultForegroundTaskRunnerNestability,
};
#[cfg(feature = "v8")]
use crate::src::maglev::{maglev_ir, maglev_kna_map};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::{
    AssignMove, ExceptionHandlerTrampolineBuilderMove, GapMoveTargets, GapMoveTargetsRegister,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerNodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertInt32, AssertPeeled,
    AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation, BigIntCompare, BigIntNegate,
    BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue,
    BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare,
    BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver, BranchIfReferenceEqual,
    BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds, BranchIfUint32Compare,
    BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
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
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, ConsStringMap, ConstantGapMove, ConstructForwardVarargs,
    ConstructWithSpread, ControlNode, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral, CreateClosure,
    CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral,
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
use crate::src::maglev::maglev_kna_map::{
    KnaMapI32_4, KnaMapIterator, KnaMapLeafNodeI32, KnaMapLeafNodeI32KnaMap, KnaMapLeafNodeValueNodeValueNodePtrPair,
    KnaMapLeafNodeValueNodeValueNodePtrTuple, KnaMapPool, KnaMapTreeNodeBaseI32, KnaMapTreeNodeBaseI32KnaMap,
    KnaMapTreeNodeBaseValueNodeValueNodePtrPair, KnaMapTreeNodeBaseValueNodeValueNodePtrTuple,
    KnaMapValueNodePtrValueNodePtr, NewCopy,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{AvailableExpression, NodeInfo};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_phi_representation_selector::UntaggingKind;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range_analysis::NodeRangesBlockState;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{ReduceResult, SubgraphBaseVariable};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::RegallocLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::{backing_store, contexts, module};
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
use crate::src::objects::elements_kind::ElementsKind;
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
use crate::src::objects::module::ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync;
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
use crate::src::objects::source_text_module::{AsyncEvaluationOrdinalCompare, SourceTextModule, UnorderedStringSet};
#[cfg(feature = "v8")]
use crate::src::objects::string::{ExternalOneByteString, ExternalTwoByteString, String};
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedSmi, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
#[cfg(feature = "v8")]
use crate::src::objects::union::UnionCppHeapExternalObject;
#[cfg(feature = "v8")]
use crate::src::parsing::func_name_inferrer::FuncNameInferrerName;
#[cfg(feature = "v8")]
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::{ExportClauseData, ParseOnBackgroundClosure};
#[cfg(feature = "v8")]
use crate::src::parsing::scanner::ScannerLocation;
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::AllocationTrackerScriptData;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_nodes;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, CharacterRange, Interval, Tree};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_parser::{CaptureNameLess, ParseMode};
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_regexp::ReplacementPart;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test::RuntimeWaitUntilBlockedImplClosure;
#[cfg(feature = "v8")]
use crate::src::sandbox::compactible_external_entity_table::CompactionResult;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::sandbox_malloc::SandboxFreeDeleter;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::snapshot::deserializer::UnresolvedForwardRef;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlotsSlot;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::HashValue;
#[cfg(feature = "v8")]
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterfaceValue;
#[cfg(feature = "v8")]
use crate::src::wasm::decoder::{FullValidationTag, NoValidationTag};
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::DecodedLocalEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::WasmCompilationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::InliningTree;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::CompilationPhase;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::{BlockPhis, Value};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{JumpTablesRef, NativeModule, UnpublishedWasmCode, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::{LogOutstandingCodesForIsolateScriptData, NativeModuleCacheKey};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{AdaptiveMap, CallTarget, WasmExport, WasmModuleSignatureStorage, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone::ZoneObject;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneAllocatorInstructionOperandPairAssessment};
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneMap, ZoneVector, ZoneVectorPhi, ZoneVectorVariable};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyGapMoveTargets, FlatHashMapPolicyGapMoveTargets_2, FlatHashMapPolicyHeapEntry,
    FlatHashMapPolicyHeapNumber, FlatHashMapPolicySnapshotTableSnapshotU32,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::btree::{btree_iterator, btree_node};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotTypeGapMoveTargets, MapSlotTypeGapMoveTargets_2, MapSlotTypeHeapEntry, MapSlotTypeHeapNumber,
    MapSlotTypeSnapshotTableSnapshotU32,
};
#[cfg(feature = "v8")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator<_LHS> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_LHS>,
}

impl __default_three_way_comparator<u16> {
    #[inline]
    pub unsafe fn call(__lhs: u16, __rhs: u16) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(__lhs: T, __rhs: U) -> i32;
}

impl Call<u16, u16> for __default_three_way_comparator<u16> {
    #[inline(always)]
    unsafe fn call(__lhs: u16, __rhs: u16) -> i32 { __default_three_way_comparator::<u16>::call(__lhs, __rhs) }
}

#[cfg(feature = "v8")]
impl Call<f64, f64> for __default_three_way_comparator<f64> {
    #[inline(always)]
    unsafe fn call(__lhs: f64, __rhs: f64) -> i32 { __default_three_way_comparator::<f64>::call(__lhs, __rhs) }
}

#[cfg(feature = "unittests")]
impl Call<f32, f32> for __default_three_way_comparator<f32> {
    #[inline(always)]
    unsafe fn call(__lhs: f32, __rhs: f32) -> i32 { __default_three_way_comparator::<f32>::call(__lhs, __rhs) }
}

#[cfg(feature = "v8")]
impl Call<i32, i32> for __default_three_way_comparator<i32> {
    #[inline(always)]
    unsafe fn call(__lhs: i32, __rhs: i32) -> i32 { __default_three_way_comparator::<i32>::call(__lhs, __rhs) }
}

#[cfg(feature = "unittests")]
impl Call<i64, i64> for __default_three_way_comparator<i64> {
    #[inline(always)]
    unsafe fn call(__lhs: i64, __rhs: i64) -> i32 { __default_three_way_comparator::<i64>::call(__lhs, __rhs) }
}

#[cfg(feature = "v8")]
impl Call<isize, isize> for __default_three_way_comparator<isize> {
    #[inline(always)]
    unsafe fn call(__lhs: isize, __rhs: isize) -> i32 { __default_three_way_comparator::<isize>::call(__lhs, __rhs) }
}

#[cfg(feature = "unittests")]
impl Call<i16, i16> for __default_three_way_comparator<i16> {
    #[inline(always)]
    unsafe fn call(__lhs: i16, __rhs: i16) -> i32 { __default_three_way_comparator::<i16>::call(__lhs, __rhs) }
}

#[cfg(feature = "unittests")]
impl Call<i8, i8> for __default_three_way_comparator<i8> {
    #[inline(always)]
    unsafe fn call(__lhs: i8, __rhs: i8) -> i32 { __default_three_way_comparator::<i8>::call(__lhs, __rhs) }
}

#[cfg(feature = "v8")]
impl Call<u8, u8> for __default_three_way_comparator<u8> {
    #[inline(always)]
    unsafe fn call(__lhs: u8, __rhs: u8) -> i32 { __default_three_way_comparator::<u8>::call(__lhs, __rhs) }
}

#[cfg(feature = "v8")]
impl Call<u32, u32> for __default_three_way_comparator<u32> {
    #[inline(always)]
    unsafe fn call(__lhs: u32, __rhs: u32) -> i32 { __default_three_way_comparator::<u32>::call(__lhs, __rhs) }
}

#[cfg(feature = "unittests")]
impl Call<u64, u64> for __default_three_way_comparator<u64> {
    #[inline(always)]
    unsafe fn call(__lhs: u64, __rhs: u64) -> i32 { __default_three_way_comparator::<u64>::call(__lhs, __rhs) }
}

#[cfg(feature = "v8")]
impl Call<usize, usize> for __default_three_way_comparator<usize> {
    #[inline(always)]
    unsafe fn call(__lhs: usize, __rhs: usize) -> i32 { __default_three_way_comparator::<usize>::call(__lhs, __rhs) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_2<_LHS, _RHS> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_LHS, _RHS)>,
}

pub type DefaultThreeWayComparatorI8 = __default_three_way_comparator_2<[i8; 10], basic_string<i8>>;

pub type DefaultThreeWayComparatorI8_2 = __default_three_way_comparator_2<[i8; 17], basic_string<i8>>;

pub type DefaultThreeWayComparatorI8_3 = __default_three_way_comparator_2<[i8; 19], basic_string<i8>>;

pub type DefaultThreeWayComparatorI8_4 = __default_three_way_comparator_2<[i8; 23], basic_string<i8>>;

pub type DefaultThreeWayComparatorI8_5 = __default_three_way_comparator_2<[i8; 3], basic_string<i8>>;

pub type DefaultThreeWayComparatorI8_6 = __default_three_way_comparator_2<[i8; 4], basic_string<i8>>;

pub type DefaultThreeWayComparatorI8_7 = __default_three_way_comparator_2<[i8; 5], basic_string<i8>>;

pub type DefaultThreeWayComparatorI8_8 = __default_three_way_comparator_2<[i8; 6], basic_string<i8>>;

pub type DefaultThreeWayComparatorI8_9 = __default_three_way_comparator_2<[i8; 7], basic_string<i8>>;

pub type DefaultThreeWayComparatorI8_10 = __default_three_way_comparator_2<[i8; 8], basic_string<i8>>;

pub type DefaultThreeWayComparatorI8_11 = __default_three_way_comparator_2<[i8; 9], basic_string<i8>>;

pub type DefaultThreeWayComparatorStr = __default_three_way_comparator_2<*const i8, basic_string<i8>>;

pub type DefaultThreeWayComparatorString = __default_three_way_comparator_2<basic_string<i8>, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type DefaultThreeWayComparatorI32 = __default_three_way_comparator_2<pair<i32, String16>, pair<i32, String16>>;

pub type DefaultThreeWayComparatorIsize = __default_three_way_comparator_2<pair<isize, isize>, pair<isize, isize>>;

pub type DefaultThreeWayComparatorUsize = __default_three_way_comparator_2<pair<usize, usize>, pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type DefaultThreeWayComparatorNode =
    __default_three_way_comparator_2<pair<*mut Node, usize>, pair<*mut Node, usize>>;

#[cfg(feature = "torque_base")]
pub type DefaultThreeWayComparatorTorqueMacro =
    __default_three_way_comparator_2<pair<*mut TorqueMacro, SourceId>, pair<*mut TorqueMacro, SourceId>>;

#[cfg(feature = "shell")]
pub type DefaultThreeWayComparatorWorker = __default_three_way_comparator_2<shared_ptr<Worker>, shared_ptr<Worker>>;

#[cfg(feature = "v8")]
pub type DefaultThreeWayComparatorNativeModule =
    __default_three_way_comparator_2<shared_ptr<NativeModule>, shared_ptr<NativeModule>>;

pub type DefaultThreeWayComparatorStringViewString =
    __default_three_way_comparator_2<basic_string_view<i8, CharTraitsI8>, basic_string<i8>>;

pub type DefaultThreeWayComparatorStringViewStringView =
    __default_three_way_comparator_2<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>;

#[cfg(feature = "v8")]
pub type DefaultThreeWayComparatorValueNode =
    __default_three_way_comparator_2<tuple_2<*mut ValueNode, i32>, tuple_2<*mut ValueNode, i32>>;

impl<const N: usize> __default_three_way_comparator_2<[i8; N], basic_string<i8>> {
    #[inline]
    pub unsafe fn call_i8(__lhs: *const [i8; N], __rhs: *const basic_string<i8>) -> i32 {
        let res: strong_ordering = compare::cmp(CmpUnspecifiedParam { _empty: 0 }, cmp_str(__rhs, __lhs as *const i8));
        if lt_strong_ordering(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }

    #[inline]
    pub unsafe fn call(__lhs: *const [i8; N], __rhs: *const basic_string<i8>) -> i32 {
        let res = cmp_2(CmpUnspecifiedParam { _empty: 0 }, cmp_str(__rhs, __lhs as *const i8));
        if lt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl DefaultThreeWayComparatorString {
    #[inline]
    pub unsafe fn call_string(__lhs: *const basic_string<i8>, __rhs: *const basic_string<i8>) -> i32 {
        let res = string::cmp(__lhs, __rhs);
        if lt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl<_LHS: Copy> __default_three_way_comparator_2<_LHS, _LHS> {
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, V: Copy, W: Copy>(__lhs: T, __rhs: T) -> i32
    where
        T: Cmp<U, V, W>,
        U: Lt + Gt,
    {
        let res = <T as Cmp<U, V, W>>::cmp(__lhs, __rhs);
        if <U as Lt>::lt(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if <U as Gt>::gt(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }

    #[inline]
    pub unsafe fn call_3<T: Copy, U: Copy, V: Copy>(__lhs: T, __rhs: T) -> i32
    where
        T: memory::Cmp<U, V>,
    {
        let res = <T as memory::Cmp<U, V>>::cmp(__lhs, __rhs);
        if lt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl DefaultThreeWayComparatorStringViewString {
    #[inline]
    pub unsafe fn call_string_view(__lhs: basic_string_view<i8, CharTraitsI8>, __rhs: *const basic_string<i8>) -> i32 {
        let res = string_view::cmp::<i8, CharTraitsI8>(__lhs, <basic_string<i8>>::to_string_view(__rhs));
        if lt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl<const N: usize> Call<*const [i8; N], *const basic_string<i8>>
    for __default_three_way_comparator_2<[i8; N], basic_string<i8>>
{
    #[inline(always)]
    unsafe fn call(__lhs: *const [i8; N], __rhs: *const basic_string<i8>) -> i32 {
        __default_three_way_comparator_2::<[i8; N], basic_string<i8>>::call(__lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl Call<*const i8, *const basic_string<i8>> for DefaultThreeWayComparatorStr {
    #[inline(always)]
    unsafe fn call(__lhs: *const i8, __rhs: *const basic_string<i8>) -> i32 {
        DefaultThreeWayComparatorStr::call_str(__lhs, __rhs)
    }
}

impl Call<*const basic_string<i8>, *const basic_string<i8>> for DefaultThreeWayComparatorString {
    #[inline(always)]
    unsafe fn call(__lhs: *const basic_string<i8>, __rhs: *const basic_string<i8>) -> i32 {
        DefaultThreeWayComparatorString::call_string(__lhs, __rhs)
    }
}

impl Call<basic_string_view<i8, CharTraitsI8>, *const basic_string<i8>> for DefaultThreeWayComparatorStringViewString {
    #[inline(always)]
    unsafe fn call(__lhs: basic_string_view<i8, CharTraitsI8>, __rhs: *const basic_string<i8>) -> i32 {
        DefaultThreeWayComparatorStringViewString::call_string_view(__lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl Call<*const TupleI32Void, *const TupleI32Void> for __default_three_way_comparator_2<TupleI32Void, TupleI32Void> {
    #[inline(always)]
    unsafe fn call(__lhs: *const TupleI32Void, __rhs: *const TupleI32Void) -> i32 {
        __default_three_way_comparator_2::<TupleI32Void, TupleI32Void>::call_slot_kind(__lhs, __rhs)
    }
}

/// Type used to encode that a function takes an integer that represents a number
/// of elements as opposed to a number of bytes.
pub type __element_count = usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __empty {
    pub _empty: u8,
}

// __exception_guard is a helper class for writing code with the strong exception guarantee.
//
// When writing code that can throw an exception, one can store rollback instructions in an
// exception guard so that if an exception is thrown at any point during the lifetime of the
// exception guard, it will be rolled back automatically. When the exception guard is done, one
// must mark it as being complete so it isn't rolled back when the exception guard is destroyed.
//
// Exception guards are not default constructible, they can't be copied or assigned to, but
// they can be moved around for convenience.
//
// __exception_guard is a no-op in -fno-exceptions mode to produce better code-gen. This means
// that we don't provide the strong exception guarantees. However, Clang doesn't generate cleanup
// code with exceptions disabled, so even if we wanted to provide the strong exception guarantees
// we couldn't. This is also only relevant for constructs with a stack of
// -fexceptions > -fno-exceptions > -fexceptions code, since the exception can't be caught where
// exceptions are disabled. While -fexceptions > -fno-exceptions is quite common
// (e.g. libc++.dylib > -fno-exceptions), having another layer with exceptions enabled seems a lot
// less common, especially one that tries to catch an exception through -fno-exceptions code.
//
// __exception_guard can help greatly simplify code that would normally be cluttered by
// `#if _LIBCPP_HAS_EXCEPTIONS`. For example:
//
//    template <class Iterator, class Size, class OutputIterator>
//    Iterator uninitialized_copy_n(Iterator iter, Size n, OutputIterator out) {
//        typedef typename iterator_traits<Iterator>::value_type value_type;
//        __exception_guard guard([start=out, &out] {
//            std::destroy(start, out);
//        });
//
//        for (; n > 0; ++iter, ++out, --n) {
//            ::new ((void*)std::addressof(*out)) value_type(*iter);
//        }
//        guard.__complete();
//        return out;
//    }
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions<_Rollback> {
    pub __rollback: _Rollback,
    pub __completed: bool,
}

impl<_Rollback: Copy> __exception_guard_exceptions<_Rollback> {
    #[inline]
    pub unsafe fn new(__rollback: _Rollback) -> Self { Self { __rollback, __completed: false } }

    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed = true; }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Rollback: memory::Call,
    {
        if !(*this).__completed {
            <_Rollback as memory::Call>::call(&raw const (*this).__rollback);
        }
    }
}

impl<T: Copy>
    __exception_guard_exceptions<
        AllocatorDestroyRangeReverse<allocator<pair<basic_string<i8>, T>>, *mut pair<basic_string<i8>, T>>,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if !(*this).__completed {
            AllocatorDestroyRangeReverse::<allocator<pair<basic_string<i8>, T>>, *mut pair<basic_string<i8>, T>>::call_2(&raw const (*this).__rollback);
        }
    }
}

impl<T: Copy> __exception_guard_exceptions<vector_destroy_vector<T, allocator<T>, vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        if !(*this).__completed {
            vector_destroy_vector::<T, allocator<T>, vector<T, allocator<T>>>::call(&raw mut (*this).__rollback);
        }
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if !(*this).__completed {
            vector_destroy_vector::<T, allocator<T>, vector<T, allocator<T>>>::call_9(&raw mut (*this).__rollback);
        }
    }
}

impl rt::Destroy for __exception_guard_exceptions<InitWithSentinelClosure<istreambuf_iterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<InitWithSentinelClosure<istreambuf_iterator>>) {
        __exception_guard_exceptions::<InitWithSentinelClosure<istreambuf_iterator>>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<BasicStringInitWithSizeClosureI8PtrI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<BasicStringInitWithSizeClosureI8PtrI32>) {
        __exception_guard_exceptions::<BasicStringInitWithSizeClosureI8PtrI32>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<BasicStringInitWithSizeClosureI8PtrI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<BasicStringInitWithSizeClosureI8PtrI8>) {
        __exception_guard_exceptions::<BasicStringInitWithSizeClosureI8PtrI8>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<BasicStringInitWithSizeClosureStrI8_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<BasicStringInitWithSizeClosureStrI8_2>) {
        __exception_guard_exceptions::<BasicStringInitWithSizeClosureStrI8_2>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<BasicStringInitWithSizeClosureI8PtrWrapIter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<BasicStringInitWithSizeClosureI8PtrWrapIter>) {
        __exception_guard_exceptions::<BasicStringInitWithSizeClosureI8PtrWrapIter>::destroy(this)
    }
}

pub trait New_6<_Rollback>: Sized {
    unsafe fn new(p1: _Rollback) -> Self;
}

impl<_Rollback: Copy> New_6<_Rollback> for __exception_guard_exceptions<_Rollback> {
    #[inline(always)]
    unsafe fn new(__rollback: _Rollback) -> Self { __exception_guard_exceptions::<_Rollback>::new(__rollback) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions<_Rollback> {
    pub __completed: bool,
    pub _of: std::marker::PhantomData<_Rollback>,
}

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedFillNClosure =
    __exception_guard_noexceptions<UninitializedFillNClosure<ContextScopeInfo, i32>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedFillNClosure_2 =
    __exception_guard_noexceptions<UninitializedFillNClosure<*mut ValueNode, i32>>;

pub type ExceptionGuardNoexceptionsUninitializedFillNClosure_3 =
    __exception_guard_noexceptions<UninitializedFillNClosure<usize, usize>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedFillNClosure_4 =
    __exception_guard_noexceptions<UninitializedFillNClosure<NodeRangesBlockState, usize>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedDefaultConstructClosure =
    __exception_guard_noexceptions<UninitializedDefaultConstructClosure<DecodedLocalEntry<NoValidationTag>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedDefaultConstructClosure_2 =
    __exception_guard_noexceptions<UninitializedDefaultConstructClosure<ConstVector<u8>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedDefaultConstructClosure_3 =
    __exception_guard_noexceptions<UninitializedDefaultConstructClosure<Handle<Object>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedDefaultConstructClosure_4 =
    __exception_guard_noexceptions<UninitializedDefaultConstructClosure<DecodedLocalEntry<FullValidationTag>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedValueConstructNClosure = __exception_guard_noexceptions<
    UninitializedValueConstructNClosure<ValueNumberingReducerEntry<TypeInferenceReducerAssembler>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure = __exception_guard_noexceptions<
    UninitializedMoveClosure<LogOutstandingCodesForIsolateScriptData, *mut LogOutstandingCodesForIsolateScriptData>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_2 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut ValueNode, *const *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_3 = __exception_guard_noexceptions<
    UninitializedMoveClosure<ConstantExpressionInterfaceValue, *mut ConstantExpressionInterfaceValue>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_4 =
    __exception_guard_noexceptions<UninitializedMoveClosure<MachineRepresentation, *mut MachineRepresentation>>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_5 =
    __exception_guard_noexceptions<UninitializedMoveClosure<u32, *mut u32>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_6 =
    __exception_guard_noexceptions<UninitializedMoveClosure<RangeUseCount, *mut RangeUseCount>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_7 =
    __exception_guard_noexceptions<UninitializedMoveClosure<UntaggingKind, *mut UntaggingKind>>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_8 =
    __exception_guard_noexceptions<UninitializedMoveClosure<u8, *mut u8>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_9 =
    __exception_guard_noexceptions<UninitializedMoveClosure<ShuffleWindow, *mut ShuffleWindow>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_10 = __exception_guard_noexceptions<
    UninitializedMoveClosure<
        *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair,
        *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrPair,
    >,
>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_11 =
    __exception_guard_noexceptions<UninitializedMoveClosure<HeapObjectReferenceType, *mut HeapObjectReferenceType>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_12 = __exception_guard_noexceptions<
    UninitializedMoveClosure<*mut KnaMapTreeNodeBaseMockNodeInfo, *mut *mut KnaMapTreeNodeBaseMockNodeInfo>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_13 = __exception_guard_noexceptions<
    UninitializedMoveClosure<
        *mut KnaMapLeafNodeValueNodeValueNodePtrPair,
        *mut *mut KnaMapLeafNodeValueNodeValueNodePtrPair,
    >,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_14 = __exception_guard_noexceptions<
    UninitializedMoveClosure<
        *mut KnaMapLeafNodeValueNodeValueNodePtrTuple,
        *mut *mut KnaMapLeafNodeValueNodeValueNodePtrTuple,
    >,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_15 =
    __exception_guard_noexceptions<UninitializedMoveClosure<OpIndex, *mut OpIndex>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_16 =
    __exception_guard_noexceptions<UninitializedMoveClosure<RegisterRepresentation, *mut RegisterRepresentation>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_17 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Float32, *const Float32>>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_18 =
    __exception_guard_noexceptions<UninitializedMoveClosure<f32, *mut f32>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_19 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*const Simd128ShuffleOp, *mut *const Simd128ShuffleOp>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_20 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut Instruction, *mut *mut Instruction>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_21 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*const Block, *mut *const Block>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_22 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut Label, *mut *mut Label>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_23 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut InlinedAllocation, *mut *mut InlinedAllocation>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_24 =
    __exception_guard_noexceptions<UninitializedMoveClosure<LiftoffVarState, *mut LiftoffVarState>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_25 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Interval, *mut Interval>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_26 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*const Operation, *mut *const Operation>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_27 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut BasicBlock, *const *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_28 =
    __exception_guard_noexceptions<UninitializedMoveClosure<LiftoffStackSlotsSlot, *mut LiftoffStackSlotsSlot>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_29 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut ControlNode, *mut *mut ControlNode>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_30 = __exception_guard_noexceptions<
    UninitializedMoveClosure<*mut KnaMapTreeNodeBaseI32KnaMap, *mut *mut KnaMapTreeNodeBaseI32KnaMap>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_31 =
    __exception_guard_noexceptions<UninitializedMoveClosure<MapRef, *mut MapRef>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_32 =
    __exception_guard_noexceptions<UninitializedMoveClosure<FuncNameInferrerName, *mut FuncNameInferrerName>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_33 =
    __exception_guard_noexceptions<UninitializedMoveClosure<FrameStateDataInstr, *mut FrameStateDataInstr>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_34 = __exception_guard_noexceptions<
    UninitializedMoveClosure<*mut KnaMapLeafNodeMockNodeInfo, *mut *mut KnaMapLeafNodeMockNodeInfo>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_35 =
    __exception_guard_noexceptions<UninitializedMoveClosure<LiftoffRegister, *mut LiftoffRegister>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_36 =
    __exception_guard_noexceptions<UninitializedMoveClosure<NonTrivial, *const NonTrivial>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_37 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut KnaMapLeafNodeI32, *mut *mut KnaMapLeafNodeI32>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_38 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut LocalHeap, *mut *mut LocalHeap>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_39 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut BasicBlock, *mut *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_40 = __exception_guard_noexceptions<
    UninitializedMoveClosure<*mut KnaMapLeafNodeI32KnaMap, *mut *mut KnaMapLeafNodeI32KnaMap>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_41 =
    __exception_guard_noexceptions<UninitializedMoveClosure<TranslatedValue, *mut TranslatedValue>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_42 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut ScheduleGraphNode, *mut *mut ScheduleGraphNode>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_43 =
    __exception_guard_noexceptions<UninitializedMoveClosure<ValueType, *mut ValueType>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_44 =
    __exception_guard_noexceptions<UninitializedMoveClosure<DotCandidate, *mut DotCandidate>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_45 =
    __exception_guard_noexceptions<UninitializedMoveClosure<InstructionOperand, *mut InstructionOperand>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_46 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut GCRootsProvider, *mut *mut GCRootsProvider>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_47 =
    __exception_guard_noexceptions<UninitializedMoveClosure<MachineType, *mut MachineType>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_48 =
    __exception_guard_noexceptions<UninitializedMoveClosure<SwitchOpCase, *mut SwitchOpCase>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_49 =
    __exception_guard_noexceptions<UninitializedMoveClosure<NarrowShuffleCandidate, *mut NarrowShuffleCandidate>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_50 =
    __exception_guard_noexceptions<UninitializedMoveClosure<ContinuationRecord, *mut ContinuationRecord>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_51 =
    __exception_guard_noexceptions<UninitializedMoveClosure<UseCounterFeature, *mut UseCounterFeature>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_52 = __exception_guard_noexceptions<
    UninitializedMoveClosure<ImplicitLifetimeNonTrivialConstructor, *mut ImplicitLifetimeNonTrivialConstructor>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_53 =
    __exception_guard_noexceptions<UninitializedMoveClosure<VNumber, *mut VNumber>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_54 =
    __exception_guard_noexceptions<UninitializedMoveClosure<VFixedArray, *mut VFixedArray>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_55 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut Block, *mut *mut Block>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_56 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*const BasicBlock, *mut *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_57 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Type, *mut Type>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_58 =
    __exception_guard_noexceptions<UninitializedMoveClosure<MapRef, *const MapRef>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_59 =
    __exception_guard_noexceptions<UninitializedMoveClosure<CallTarget, *mut CallTarget>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_60 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut Node, *mut *mut Node>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_61 =
    __exception_guard_noexceptions<UninitializedMoveClosure<TranslatedFrame, *mut TranslatedFrame>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_62 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Float32, *mut Float32>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_63 =
    __exception_guard_noexceptions<UninitializedMoveClosure<FrameSummary, *mut FrameSummary>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_64 =
    __exception_guard_noexceptions<UninitializedMoveClosure<JsonProperty, *mut JsonProperty>>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_65 =
    __exception_guard_noexceptions<UninitializedMoveClosure<bool, *mut bool>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_66 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut ValueNode, *mut *mut ValueNode>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_67 =
    __exception_guard_noexceptions<UninitializedMoveClosure<RegisterRepresentation, *const RegisterRepresentation>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_68 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut ParallelItem, *mut *mut ParallelItem>>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_69 =
    __exception_guard_noexceptions<UninitializedMoveClosure<i32, *const i32>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_70 =
    __exception_guard_noexceptions<UninitializedMoveClosure<OpIndex, *const OpIndex>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_71 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Value, *mut Value>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_72 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Edge, *mut Edge>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_73 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*const FrameStateOp, *mut *const FrameStateOp>>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_74 =
    __exception_guard_noexceptions<UninitializedMoveClosure<AddressRegion, *const AddressRegion>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_75 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut Tree, *mut *mut Tree>>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_76 =
    __exception_guard_noexceptions<UninitializedMoveClosure<i8, *mut i8>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_77 = __exception_guard_noexceptions<
    UninitializedMoveClosure<ExceptionHandlerTrampolineBuilderMove, *mut ExceptionHandlerTrampolineBuilderMove>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_78 =
    __exception_guard_noexceptions<UninitializedMoveClosure<VHeapNumber, *mut VHeapNumber>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_79 =
    __exception_guard_noexceptions<UninitializedMoveClosure<TaggedHeapObject, *mut TaggedHeapObject>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_80 =
    __exception_guard_noexceptions<UninitializedMoveClosure<MemoryRepresentation, *mut MemoryRepresentation>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_81 =
    __exception_guard_noexceptions<UninitializedMoveClosure<MemoryRepresentation, *const MemoryRepresentation>>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_82 =
    __exception_guard_noexceptions<UninitializedMoveClosure<f64, *mut f64>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_83 = __exception_guard_noexceptions<
    UninitializedMoveClosure<
        *mut KnaMapTreeNodeBaseMockAvailableExpression,
        *mut *mut KnaMapTreeNodeBaseMockAvailableExpression,
    >,
>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_84 =
    __exception_guard_noexceptions<UninitializedMoveClosure<u32, *const u32>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_85 = __exception_guard_noexceptions<
    UninitializedMoveClosure<WasmIntoJSInlinerImplValue, *mut WasmIntoJSInlinerImplValue>,
>;

#[cfg(feature = "testing")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_86 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut TaskRunner, *mut *mut TaskRunner>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_87 = __exception_guard_noexceptions<
    UninitializedMoveClosure<
        *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple,
        *mut *mut KnaMapTreeNodeBaseValueNodeValueNodePtrTuple,
    >,
>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_88 = __exception_guard_noexceptions<
    UninitializedMoveClosure<*mut KnaMapTreeNodeBaseI32, *mut *mut KnaMapTreeNodeBaseI32>,
>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_89 =
    __exception_guard_noexceptions<UninitializedMoveClosure<usize, *const usize>>;

#[cfg(feature = "testing")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_90 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut TaskRunner, *const *mut TaskRunner>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_91 =
    __exception_guard_noexceptions<UninitializedMoveClosure<CharacterRange, *mut CharacterRange>>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_92 =
    __exception_guard_noexceptions<UninitializedMoveClosure<i32, *mut i32>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_93 =
    __exception_guard_noexceptions<UninitializedMoveClosure<DeinterleaveLoadCandidate, *mut DeinterleaveLoadCandidate>>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_94 =
    __exception_guard_noexceptions<UninitializedMoveClosure<usize, *mut usize>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_95 =
    __exception_guard_noexceptions<UninitializedMoveClosure<ExportClauseData, *mut ExportClauseData>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_96 =
    __exception_guard_noexceptions<UninitializedMoveClosure<ReplacementPart, *mut ReplacementPart>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_97 =
    __exception_guard_noexceptions<UninitializedMoveClosure<NonTrivial, *mut NonTrivial>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_98 = __exception_guard_noexceptions<
    UninitializedMoveClosure<
        *mut KnaMapLeafNodeMockAvailableExpression,
        *mut *mut KnaMapLeafNodeMockAvailableExpression,
    >,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_99 =
    __exception_guard_noexceptions<UninitializedMoveClosure<*mut Block, *const *mut Block>>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_100 =
    __exception_guard_noexceptions<UninitializedMoveClosure<UniquePtrI32, *mut UniquePtrI32>>;

pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_101 =
    __exception_guard_noexceptions<UninitializedMoveClosure<AddressRegion, *mut AddressRegion>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure =
    __exception_guard_noexceptions<UninitializedCopyClosure<MachineType, *mut MachineType>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_2 =
    __exception_guard_noexceptions<UninitializedCopyClosure<CallTarget, *mut CallTarget>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_3 =
    __exception_guard_noexceptions<UninitializedCopyClosure<OpIndex, *const OpIndex>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_4 =
    __exception_guard_noexceptions<UninitializedCopyClosure<*const Block, *mut *const Block>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_5 =
    __exception_guard_noexceptions<UninitializedCopyClosure<OpIndex, *mut OpIndex>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_6 =
    __exception_guard_noexceptions<UninitializedCopyClosure<MachineRepresentation, *mut MachineRepresentation>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_7 =
    __exception_guard_noexceptions<UninitializedCopyClosure<*mut ValueNode, *mut *mut ValueNode>>;

pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_8 =
    __exception_guard_noexceptions<UninitializedCopyClosure<u8, *mut u8>>;

pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_9 =
    __exception_guard_noexceptions<UninitializedCopyClosure<u32, *mut u32>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_10 =
    __exception_guard_noexceptions<UninitializedCopyClosure<NonTrivial, *mut NonTrivial>>;

pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_11 =
    __exception_guard_noexceptions<UninitializedCopyClosure<u16, *const u16>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_12 =
    __exception_guard_noexceptions<UninitializedCopyClosure<ShuffleWindow, *mut ShuffleWindow>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_13 =
    __exception_guard_noexceptions<UninitializedCopyClosure<*mut ValueNode, *const *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_14 =
    __exception_guard_noexceptions<UninitializedCopyClosure<LiftoffVarState, *mut LiftoffVarState>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_15 =
    __exception_guard_noexceptions<UninitializedCopyClosure<ContinuationRecord, *mut ContinuationRecord>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_16 =
    __exception_guard_noexceptions<UninitializedCopyClosure<FrameStateDataInstr, *mut FrameStateDataInstr>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_17 =
    __exception_guard_noexceptions<UninitializedCopyClosure<ValueType, *const ValueType>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_18 =
    __exception_guard_noexceptions<UninitializedCopyClosure<SwitchOpCase, *mut SwitchOpCase>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_19 =
    __exception_guard_noexceptions<UninitializedCopyClosure<ValueType, *mut ValueType>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_20 =
    __exception_guard_noexceptions<UninitializedCopyClosure<*mut Node, *mut *mut Node>>;

pub type ExceptionGuardNoexceptionsUninitializedCopyClosure_21 =
    __exception_guard_noexceptions<UninitializedCopyClosure<i32, *mut i32>>;

pub type ExceptionGuardNoexceptionsInitWithSentinelClosure =
    __exception_guard_noexceptions<InitWithSentinelClosure<__wrap_iter<*const i8>>>;

pub type ExceptionGuardNoexceptionsInitWithSentinelClosure_2 =
    __exception_guard_noexceptions<InitWithSentinelClosure<__wrap_iter<*const u8>>>;

pub type ExceptionGuardNoexceptionsInitWithSentinelClosure_3 =
    __exception_guard_noexceptions<InitWithSentinelClosure<__wrap_iter<*const i16>>>;

pub type ExceptionGuardNoexceptionsInitWithSentinelClosure_4 =
    __exception_guard_noexceptions<InitWithSentinelClosure<__wrap_iter<*mut i8>>>;

impl<_Rollback: Copy> __exception_guard_noexceptions<_Rollback> {
    #[inline]
    pub unsafe fn new(p1: _Rollback) -> Self { Self { __completed: false, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed = true; }
}

impl<_Rollback: Copy> New_6<_Rollback> for __exception_guard_noexceptions<_Rollback> {
    #[inline(always)]
    unsafe fn new(p1: _Rollback) -> Self { __exception_guard_noexceptions::<_Rollback>::new(p1) }
}

#[inline]
pub unsafe fn __make_exception_guard<T: Copy, _Rollback: Copy>(ret: *mut T, __rollback: _Rollback)
where
    T: New_6<_Rollback>,
{
    *ret = <T as New_6<_Rollback>>::new(__rollback);
}

#[inline(always)]
pub unsafe fn __exchange_ptr<T: Copy>(__obj: *mut *mut T, __new_value: *mut *mut rt::c_void) -> *mut T {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<T>();
    old_value
}

pub trait Exchange<T, _T1, _T2>: Sized {
    unsafe fn __exchange(__obj: Self, __new_value: T) -> _T1;
}

#[inline(always)]
pub unsafe fn __exchange_ptr_2<T: Copy>(__obj: *mut *const T, __new_value: *mut *mut rt::c_void) -> *const T {
    let old_value = *__obj;
    *__obj = std::ptr::null::<T>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange<_T1: Copy>(__obj: *mut _T1, __new_value: _T1) -> _T1 {
    let old_value = *__obj;
    *__obj = __new_value;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_isize(__obj: *mut isize, __new_value: i32) -> isize {
    let old_value = *__obj;
    *__obj = __new_value as isize;
    old_value
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn __exchange_move<_T1: Copy>(ret: *mut _T1, __obj: *mut _T1, __new_value: *mut _T1)
where
    _T1: rt::Destroy + ConstructCopy<*mut _T1, 0, (), (), (), (), (), (), (), (), (), (), 0> + AssignMove,
{
    <_T1 as ConstructCopy<*mut _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(ret, __obj);
    let _old_value = rt::guard(ret);
    <_T1 as AssignMove>::assign_move(__obj, __new_value);
    core::mem::forget(_old_value);
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn __exchange_vector<T: Copy>(
    ret: *mut vector<T, allocator<T>>,
    __obj: *mut vector<T, allocator<T>>,
    __new_value: *mut vector<T, allocator<T>>,
) where
    vector<T, allocator<T>>: rt::Destroy,
{
    *ret = vector::<T, allocator<T>>::new_move(__obj);
    let _old_value = rt::guard(ret);
    vector::<T, allocator<T>>::assign_move(__obj, __new_value);
    core::mem::forget(_old_value);
}

#[inline(always)]
pub unsafe fn __exchange_usize(__obj: *mut usize, __new_value: i32) -> usize {
    let old_value = *__obj;
    *__obj = __new_value as usize;
    old_value
}

impl<T: Copy> Exchange<*mut *mut rt::c_void, *mut T, *mut rt::c_void> for *mut *mut T {
    #[inline(always)]
    unsafe fn __exchange(__obj: Self, __new_value: *mut *mut rt::c_void) -> *mut T {
        __exchange_ptr::<T>(__obj, __new_value)
    }
}

impl<T: Copy> Exchange<*mut *mut rt::c_void, *const T, *mut rt::c_void> for *mut *const T {
    #[inline(always)]
    unsafe fn __exchange(__obj: Self, __new_value: *mut *mut rt::c_void) -> *const T {
        __exchange_ptr_2::<T>(__obj, __new_value)
    }
}

impl Exchange<i32, isize, i32> for *mut isize {
    #[inline(always)]
    unsafe fn __exchange(__obj: Self, __new_value: i32) -> isize { __exchange_isize(__obj, __new_value) }
}

#[cfg(feature = "v8")]
impl Exchange<i32, u32, i32> for *mut u32 {
    #[inline(always)]
    unsafe fn __exchange(__obj: Self, __new_value: i32) -> u32 { __exchange_u32(__obj, __new_value) }
}

impl Exchange<i32, usize, i32> for *mut usize {
    #[inline(always)]
    unsafe fn __exchange(__obj: Self, __new_value: i32) -> usize { __exchange_usize(__obj, __new_value) }
}

#[inline]
pub unsafe fn exchange<_T1: Copy, T: Copy, _T2: Copy>(__obj: *mut _T1, __new_value: T) -> _T1
where
    *mut _T1: Exchange<T, _T1, _T2>,
{
    <*mut _T1 as Exchange<T, _T1, _T2>>::__exchange(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_2<_T1: Copy>(__obj: *mut _T1, __new_value: _T1) -> _T1 { __exchange::<_T1>(__obj, __new_value) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn exchange_move<_T1: Copy>(ret: *mut _T1, __obj: *mut _T1, __new_value: *mut _T1)
where
    _T1: rt::Destroy + ConstructCopy<*mut _T1, 0, (), (), (), (), (), (), (), (), (), (), 0> + AssignMove,
{
    __exchange_move::<_T1>(ret, __obj, __new_value);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn exchange_vector_move<T: Copy>(
    ret: *mut vector<T, allocator<T>>,
    __obj: *mut vector<T, allocator<T>>,
    __new_value: *mut vector<T, allocator<T>>,
) where
    vector<T, allocator<T>>: rt::Destroy,
{
    __exchange_vector::<T>(ret, __obj, __new_value);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_t {
    pub _empty: u8,
}

pub const IN_PLACE: in_place_t = in_place_t { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type InPlaceTypeTI32Array = in_place_type_t<array<i32, 4>>;

pub type InPlaceTypeTU8Array = in_place_type_t<array<u8, 16>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTSimd128_2 = in_place_type_t<array<Simd128, 2>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTSimd128_3 = in_place_type_t<array<Simd128, 3>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTSimd128_4 = in_place_type_t<array<Simd128, 4>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTCopyableAnyTuple = in_place_type_t<tuple_2<CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTElementOfImplCorpusTypeTupleCopyableAny =
    in_place_type_t<tuple_2<ElementOfImplCorpusType, CopyableAny>>;

pub type InPlaceTypeTElementOfImplCorpusTypeTupleU8 = in_place_type_t<tuple_2<ElementOfImplCorpusType, u8>>;

pub type InPlaceTypeTI32ListTuple = in_place_type_t<tuple_2<ListI32Allocator, ListI32Allocator>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTElementOfImplCorpusTypeTupleVariantTupleListTuple = in_place_type_t<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTTuple = in_place_type_t<tuple_2<ListVariant, ElementOfImplCorpusType>>;

pub type InPlaceTypeTI32SetTuple = in_place_type_t<tuple_2<SetI32Allocator, SetI32Allocator>>;

pub type InPlaceTypeTString = in_place_type_t<tuple<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTCopyableAnyTupleTuple = in_place_type_t<tuple<tuple<CopyableAny>>>;

pub type InPlaceTypeTElementOfImplCorpusTypeTupleTuple = in_place_type_t<tuple<tuple<usize>>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTElementOfImplCorpusTypeTupleVariantTupleVariantTuple =
    in_place_type_t<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type InPlaceTypeTI32VectorTuple = in_place_type_t<tuple_2<VectorI32Allocator, i32>>;

pub type InPlaceTypeTU8Tuple = in_place_type_t<tuple_2<u8, ElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTWasmOpcode = in_place_type_t<tuple_2<WasmOpcode, Float32>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTSharedFlag = in_place_type_t<StrongAlias<SharedFlagTag, bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_index_t<const IDX: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_2_5<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_2_3<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_2_4<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_2_2<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_3<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0_2<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_2<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequence0<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequenceUsize {
    pub _empty: u8,
}

#[inline]
pub unsafe fn __is_pointer_in_range<_Tp: Copy>(__begin: *const _Tp, __end: *const _Tp, __ptr: *const _Tp) -> bool {
    rt::check!(__is_valid_range::<_Tp>(__begin, __end), __libcpp_verbose_abort(c"%s".as_ptr(), c"is_pointer_in_range.h:38: libc++ Hardening assertion std::__is_valid_range(__begin, __end) failed: [__begin, __end) is not a valid range\n".as_ptr()));
    !rt::zeroed!(LessVoid).call::<_Tp>(__ptr, __begin) && rt::zeroed!(LessVoid).call::<_Tp>(__ptr, __end)
}

#[inline]
pub unsafe fn __is_pointer_in_range_str<_Up: Copy>(__begin: *const i8, __end: *const i8, __ptr: *const _Up) -> bool {
    __begin <= __ptr as *const i8 && (__ptr as *const i8) < __end
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result<_Comparator, _LHS> {
    pub __comp: *const _Comparator,
    pub __lhs: *const _LHS,
    pub __rhs: *const _LHS,
}

#[cfg(feature = "unittests")]
pub type LazyCompareResultString = __lazy_compare_result<LengthThenLex, basic_string<i8>>;

pub type LazyCompareResultStr = __lazy_compare_result<less<*const u8>, *const u8>;

#[cfg(feature = "v8")]
pub type LazyCompareResultMemoryChunk = __lazy_compare_result<less<*const MemoryChunk>, *const MemoryChunk>;

pub type LazyCompareResultVoidPtrPtr = __lazy_compare_result<less<*mut *const rt::c_void>, *mut *const rt::c_void>;

pub type LazyCompareResultVoidPtr = __lazy_compare_result<less<*const rt::c_void>, *const rt::c_void>;

#[cfg(feature = "unittests")]
pub type LazyCompareResultHeapObjectHeader = __lazy_compare_result<less<*mut HeapObjectHeader>, *mut HeapObjectHeader>;

#[cfg(feature = "v8")]
pub type LazyCompareResultBuiltin = __lazy_compare_result<less<i32>, Builtin>;

#[cfg(feature = "unittests")]
pub type LazyCompareResultNode = __lazy_compare_result<less<*mut Node>, *mut Node>;

#[cfg(feature = "v8")]
pub type LazyCompareResultOpIndex = __lazy_compare_result<less<OpIndex>, OpIndex>;

#[cfg(feature = "unittests")]
pub type LazyCompareResultNode_2 = __lazy_compare_result<less<*mut regexp_nodes::Node>, *mut regexp_nodes::Node>;

#[cfg(feature = "torque_base")]
pub type LazyCompareResultSourceId = __lazy_compare_result<less<SourceId>, SourceId>;

#[cfg(feature = "v8")]
pub type LazyCompareResultNativeModuleCacheKey =
    __lazy_compare_result<less<NativeModuleCacheKey>, NativeModuleCacheKey>;

pub type LazyCompareResultVoidPtr_2 = __lazy_compare_result<less<*mut rt::c_void>, *mut rt::c_void>;

pub type LazyCompareResultFn = __lazy_compare_result<functional::LessVoid, Option<unsafe fn(*mut *const i8) -> bool>>;

#[cfg(feature = "v8")]
pub type LazyCompareResultSegmentedTableSegment =
    __lazy_compare_result<functional::LessVoid, SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type LazyCompareResultSegmentedTableSegment_2 =
    __lazy_compare_result<functional::LessVoid, SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type LazyCompareResultSegmentedTableSegment_3 =
    __lazy_compare_result<functional::LessVoid, SegmentedTableSegment<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type LazyCompareResultSegmentedTableSegment_4 =
    __lazy_compare_result<functional::LessVoid, SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type LazyCompareResultAccessorPair = __lazy_compare_result<functional::LessVoid, Tagged<AccessorPair>>;

#[cfg(feature = "v8")]
pub type LazyCompareResultSourceTextModule =
    __lazy_compare_result<AsyncEvaluationOrdinalCompare, Handle<SourceTextModule>>;

#[cfg(feature = "v8")]
pub type LazyCompareResultParallelMove =
    __lazy_compare_result<DelayedInsertionMapCompare, pair<*mut ParallelMove, InstructionOperand>>;

#[cfg(feature = "v8")]
pub type LazyCompareResultStoreOp = __lazy_compare_result<StoreInfoCompare, StoreLoadInfo<StoreOp>>;

#[cfg(feature = "v8")]
pub type LazyCompareResultCapture =
    __lazy_compare_result<CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>, *mut Capture>;

#[cfg(feature = "v8")]
pub type LazyCompareResultCapture_2 =
    __lazy_compare_result<CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>, *mut Capture>;

#[cfg(feature = "v8")]
pub type LazyCompareResultCapture_3 =
    __lazy_compare_result<CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>, *mut Capture>;

#[cfg(feature = "v8")]
pub type LazyCompareResultCapture_4 =
    __lazy_compare_result<CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>, *mut Capture>;

#[cfg(feature = "v8")]
pub type LazyCompareResultU32 = __lazy_compare_result<CharacterClassStringLess, ConstVector<u32>>;

impl<_Comparator: Copy, _LHS: Copy> __lazy_compare_result<_Comparator, _LHS> {
    #[inline]
    pub unsafe fn new(__comp: *const _Comparator, __lhs: *const _LHS, __rhs: *const _LHS) -> Self {
        Self { __comp, __lhs, __rhs }
    }
}

impl<T: Copy> __lazy_compare_result<less<*const T>, *const T> {
    #[inline]
    pub unsafe fn __less_2(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_2(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_2(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_2(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl<T: Copy> __lazy_compare_result<less<*mut T>, *mut T> {
    #[inline]
    pub unsafe fn __less_3(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_3(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl<T: Copy> __lazy_compare_result<functional::LessVoid, *mut T> {
    #[inline]
    pub unsafe fn __less_4(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_ptr::<T>(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_4(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_ptr::<T>(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl<T: Copy> __lazy_compare_result<functional::LessVoid, *const T> {
    #[inline]
    pub unsafe fn __less_5(this: *const Self) -> bool {
        let result = (*(*this).__comp).call::<T>(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __less_6(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call::<T>(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_5(this: *const Self) -> bool {
        let result = (*(*this).__comp).call::<T>(*(*this).__rhs, *(*this).__lhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_6(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call::<T>(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl<_LHS: Copy> __lazy_compare_result<functional::LessVoid, _LHS> {
    #[inline]
    pub unsafe fn __less_7(this: *const Self) -> bool
    where
        _LHS: builtins::Lt,
    {
        let result = (*(*this).__comp).call_2::<_LHS>(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __less_9(this: *const Self) -> bool
    where
        _LHS: move_optimizer::Lt,
    {
        let result = (*(*this).__comp).call_3::<_LHS>((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_7(this: *const Self) -> bool
    where
        _LHS: builtins::Lt,
    {
        let result = (*(*this).__comp).call_2::<_LHS>(*(*this).__rhs, *(*this).__lhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_9(this: *const Self) -> bool
    where
        _LHS: move_optimizer::Lt,
    {
        let result = (*(*this).__comp).call_3::<_LHS>((*this).__rhs, (*this).__lhs);
        result
    }
}

impl<T: Copy, const N: usize> __lazy_compare_result<functional::LessVoid, SegmentedTableSegment<T, N>> {
    #[inline]
    pub unsafe fn __less_8(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_segmented_table_segment::<T, N>(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_8(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_segmented_table_segment::<T, N>(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<AddressEndOrder, *mut RegionAllocatorRegion> {
    #[inline]
    pub unsafe fn __less_region_allocator_region(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_region_allocator_region(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<SizeAddressOrder, *mut RegionAllocatorRegion> {
    #[inline]
    pub unsafe fn __less_region_allocator_region(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_region_allocator_region(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl<_Comparator: Copy, T: Copy> __lazy_compare_result<_Comparator, *const T> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool
    where
        _Comparator: modules::Call<T>,
    {
        let result = <_Comparator as modules::Call<T>>::call((*this).__comp, *(*this).__lhs, *(*this).__rhs);
        result
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool
    where
        _Comparator: modules::Call<T>,
    {
        let result = <_Comparator as modules::Call<T>>::call((*this).__comp, *(*this).__rhs, *(*this).__lhs);
        result
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32> __lazy_compare_result<CaptureNameLess<T, N>, *mut Capture> {
    #[inline]
    pub unsafe fn __less_10(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_10(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

pub trait Less: Sized {
    unsafe fn __less(this: *const Self) -> bool;
}

pub trait Less_2: Sized {
    unsafe fn __less(this: *const Self) -> bool;
}

pub trait Less_3: Sized {
    unsafe fn __less(this: *const Self) -> bool;
}

pub trait Less_4: Sized {
    unsafe fn __less(this: *const Self) -> bool;
}

#[cfg(feature = "v8")]
impl Less for __lazy_compare_result<TopLevelLiveRangeComparator, *mut TopLevelLiveRange> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<TopLevelLiveRangeComparator, *mut TopLevelLiveRange>::__less_top_level_live_range(this)
    }
}

#[cfg(feature = "unittests")]
impl Less for LazyCompareResultString {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { LazyCompareResultString::__less_string(this) }
}

impl<T: Copy> Less for __lazy_compare_result<less<*const T>, *const T> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { __lazy_compare_result::<less<*const T>, *const T>::__less_2(this) }
}

impl<T: Copy> Less for __lazy_compare_result<less<*mut T>, *mut T> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { __lazy_compare_result::<less<*mut T>, *mut T>::__less_3(this) }
}

#[cfg(feature = "v8")]
impl Less for LazyCompareResultNativeModuleCacheKey {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        LazyCompareResultNativeModuleCacheKey::__less_native_module_cache_key(this)
    }
}

impl<T: Copy> Less_2 for __lazy_compare_result<functional::LessVoid, *mut T> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *mut T>::__less_4(this)
    }
}

#[cfg(feature = "torque_base")]
impl Less_3 for LazyCompareResultFn {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { LazyCompareResultFn::__less_fn(this) }
}

impl<T: Copy> Less_2 for __lazy_compare_result<functional::LessVoid, *const T> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *const T>::__less_5(this)
    }
}

impl<T: Copy> Less_3 for __lazy_compare_result<functional::LessVoid, *const T> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *const T>::__less_6(this)
    }
}

#[cfg(feature = "unittests")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, UseCounterFeature> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, UseCounterFeature>::__less_use_counter_feature(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, Builtin> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, Builtin>::__less_7(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, RootIndex> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, RootIndex>::__less_7(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, ElementsKind> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, ElementsKind>::__less_elements_kind(this)
    }
}

#[cfg(feature = "unittests")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, MachineRepresentation> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, MachineRepresentation>::__less_machine_representation(this)
    }
}

impl<T: Copy, const N: usize> Less_2 for __lazy_compare_result<functional::LessVoid, SegmentedTableSegment<T, N>> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, SegmentedTableSegment<T, N>>::__less_8(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for LazyCompareResultAccessorPair {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { LazyCompareResultAccessorPair::__less_accessor_pair(this) }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, TaggedSmi> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, TaggedSmi>::__less_smi(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, MoveKey> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, MoveKey>::__less_9(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, NativeModuleCacheKey> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, NativeModuleCacheKey>::__less_9(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, String16> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, String16>::__less_9(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, HeapObjectRef> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, HeapObjectRef>::__less_heap_object_ref(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, MapRef> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, MapRef>::__less_map_ref(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, RpoNumber> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, RpoNumber>::__less_rpo_number(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, Variable> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, Variable>::__less_variable(this)
    }
}

#[cfg(feature = "unittests")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, InterpreterStateKey> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, InterpreterStateKey>::__less_interpreter_state_key(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, OpIndex> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, OpIndex>::__less_op_index(this)
    }
}

#[cfg(feature = "v8")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, PropertyKey> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, PropertyKey>::__less_property_key(this)
    }
}

#[cfg(feature = "torque_base")]
impl Less_3 for __lazy_compare_result<functional::LessVoid, CppInclude> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, CppInclude>::__less_cpp_include(this)
    }
}

#[cfg(feature = "torque_base")]
impl Less_3 for __lazy_compare_result<functional::LessVoid, DefinitionLocation> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, DefinitionLocation>::__less_definition_location(this)
    }
}

#[cfg(feature = "torque_base")]
impl Less_3 for __lazy_compare_result<functional::LessVoid, SourceId> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, SourceId>::__less_source_id(this)
    }
}

#[cfg(feature = "testing")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, WasmOpcode> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, WasmOpcode>::__less_wasm_opcode(this)
    }
}

#[cfg(feature = "unittests")]
impl Less_2 for __lazy_compare_result<functional::LessVoid, ShuffleKey> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, ShuffleKey>::__less_shuffle_key(this)
    }
}

#[cfg(feature = "testing")]
impl Less for __lazy_compare_result<ExpectationLess, Expectation> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<ExpectationLess, Expectation>::__less_expectation(this)
    }
}

#[cfg(feature = "v8")]
impl Less for __lazy_compare_result<StartAddressLess, AddressRegion> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<StartAddressLess, AddressRegion>::__less_address_region(this)
    }
}

impl Less for __lazy_compare_result<AddressEndOrder, *mut RegionAllocatorRegion> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<AddressEndOrder, *mut RegionAllocatorRegion>::__less_region_allocator_region(this)
    }
}

impl Less for __lazy_compare_result<SizeAddressOrder, *mut RegionAllocatorRegion> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<SizeAddressOrder, *mut RegionAllocatorRegion>::__less_region_allocator_region(this)
    }
}

#[cfg(feature = "v8")]
impl Less for __lazy_compare_result<ImportAttributesKeyComparer, *const AstRawString> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<ImportAttributesKeyComparer, *const AstRawString>::__less(this)
    }
}

#[cfg(feature = "v8")]
impl Less for __lazy_compare_result<AstRawStringComparer, *const AstRawString> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<AstRawStringComparer, *const AstRawString>::__less(this)
    }
}

#[cfg(feature = "v8")]
impl Less for __lazy_compare_result<ModuleRequestComparer, *const AstModuleRequest> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<ModuleRequestComparer, *const AstModuleRequest>::__less(this)
    }
}

#[cfg(feature = "v8")]
impl Less for LazyCompareResultSourceTextModule {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { LazyCompareResultSourceTextModule::__less_source_text_module(this) }
}

#[cfg(feature = "v8")]
impl Less for __lazy_compare_result<ImplComparator, *mut CodeAssemblerVariableImpl> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<ImplComparator, *mut CodeAssemblerVariableImpl>::__less_code_assembler_variable_impl(
            this,
        )
    }
}

#[cfg(feature = "unittests")]
impl Less for __lazy_compare_result<CompareOperandModuloType, InstructionOperand> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<CompareOperandModuloType, InstructionOperand>::__less_instruction_operand(this)
    }
}

#[cfg(feature = "v8")]
impl Less for LazyCompareResultParallelMove {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { LazyCompareResultParallelMove::__less_parallel_move(this) }
}

#[cfg(feature = "v8")]
impl Less for __lazy_compare_result<CandidateCompare, JSInliningHeuristicCandidate> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<CandidateCompare, JSInliningHeuristicCandidate>::__less_js_inlining_heuristic_candidate(
            this,
        )
    }
}

#[cfg(feature = "v8")]
impl Less for __lazy_compare_result<OperandAsKeyLess, InstructionOperand> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<OperandAsKeyLess, InstructionOperand>::__less_instruction_operand(this)
    }
}

#[cfg(feature = "v8")]
impl Less for __lazy_compare_result<BlockCmp, *const Block> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { __lazy_compare_result::<BlockCmp, *const Block>::__less_block(this) }
}

#[cfg(feature = "v8")]
impl Less for LazyCompareResultStoreOp {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { LazyCompareResultStoreOp::__less_store_op(this) }
}

#[cfg(feature = "unittests")]
impl Less for __lazy_compare_result<PositionTableEntryComparer, PositionTableEntry> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<PositionTableEntryComparer, PositionTableEntry>::__less_position_table_entry(this)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32> Less for __lazy_compare_result<CaptureNameLess<T, N>, *mut Capture> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<CaptureNameLess<T, N>, *mut Capture>::__less_10(this)
    }
}

#[cfg(feature = "v8")]
impl Less for LazyCompareResultU32 {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { LazyCompareResultU32::__less_u32(this) }
}

#[cfg(feature = "torque_base")]
impl Less_4 for __lazy_compare_result<CompareUnconstrainedTypes, *mut InstanceTypeTree> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<CompareUnconstrainedTypes, *mut InstanceTypeTree>::__less_instance_type_tree(this)
    }
}

#[cfg(feature = "torque_base")]
impl Less_4 for __lazy_compare_result<TypeLess, *const types::Type> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<TypeLess, *const types::Type>::__less_type(this)
    }
}

pub trait Greater: Sized {
    unsafe fn __greater(this: *const Self) -> bool;
}

pub trait Greater_2: Sized {
    unsafe fn __greater(this: *const Self) -> bool;
}

pub trait Greater_3: Sized {
    unsafe fn __greater(this: *const Self) -> bool;
}

pub trait Greater_4: Sized {
    unsafe fn __greater(this: *const Self) -> bool;
}

#[cfg(feature = "v8")]
impl Greater for __lazy_compare_result<TopLevelLiveRangeComparator, *mut TopLevelLiveRange> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<TopLevelLiveRangeComparator, *mut TopLevelLiveRange>::__greater_top_level_live_range(
            this,
        )
    }
}

#[cfg(feature = "unittests")]
impl Greater for LazyCompareResultString {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool { LazyCompareResultString::__greater_string(this) }
}

impl<T: Copy> Greater for __lazy_compare_result<less<*const T>, *const T> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<less<*const T>, *const T>::__greater_2(this)
    }
}

impl<T: Copy> Greater for __lazy_compare_result<less<*mut T>, *mut T> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool { __lazy_compare_result::<less<*mut T>, *mut T>::__greater_3(this) }
}

#[cfg(feature = "v8")]
impl Greater for LazyCompareResultNativeModuleCacheKey {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        LazyCompareResultNativeModuleCacheKey::__greater_native_module_cache_key(this)
    }
}

impl<T: Copy> Greater_2 for __lazy_compare_result<functional::LessVoid, *mut T> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *mut T>::__greater_4(this)
    }
}

#[cfg(feature = "torque_base")]
impl Greater_3 for LazyCompareResultFn {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool { LazyCompareResultFn::__greater_fn(this) }
}

impl<T: Copy> Greater_2 for __lazy_compare_result<functional::LessVoid, *const T> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *const T>::__greater_5(this)
    }
}

impl<T: Copy> Greater_3 for __lazy_compare_result<functional::LessVoid, *const T> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *const T>::__greater_6(this)
    }
}

#[cfg(feature = "unittests")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, UseCounterFeature> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, UseCounterFeature>::__greater_use_counter_feature(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, Builtin> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, Builtin>::__greater_7(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, RootIndex> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, RootIndex>::__greater_7(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, ElementsKind> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, ElementsKind>::__greater_elements_kind(this)
    }
}

#[cfg(feature = "unittests")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, MachineRepresentation> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, MachineRepresentation>::__greater_machine_representation(this)
    }
}

impl<T: Copy, const N: usize> Greater_2 for __lazy_compare_result<functional::LessVoid, SegmentedTableSegment<T, N>> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, SegmentedTableSegment<T, N>>::__greater_8(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for LazyCompareResultAccessorPair {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool { LazyCompareResultAccessorPair::__greater_accessor_pair(this) }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, TaggedSmi> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, TaggedSmi>::__greater_smi(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, MoveKey> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, MoveKey>::__greater_9(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, NativeModuleCacheKey> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, NativeModuleCacheKey>::__greater_9(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, String16> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, String16>::__greater_9(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, HeapObjectRef> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, HeapObjectRef>::__greater_heap_object_ref(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, MapRef> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, MapRef>::__greater_map_ref(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, RpoNumber> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, RpoNumber>::__greater_rpo_number(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, Variable> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, Variable>::__greater_variable(this)
    }
}

#[cfg(feature = "unittests")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, InterpreterStateKey> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, InterpreterStateKey>::__greater_interpreter_state_key(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, OpIndex> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, OpIndex>::__greater_op_index(this)
    }
}

#[cfg(feature = "v8")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, PropertyKey> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, PropertyKey>::__greater_property_key(this)
    }
}

#[cfg(feature = "torque_base")]
impl Greater_3 for __lazy_compare_result<functional::LessVoid, CppInclude> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, CppInclude>::__greater_cpp_include(this)
    }
}

#[cfg(feature = "torque_base")]
impl Greater_3 for __lazy_compare_result<functional::LessVoid, DefinitionLocation> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, DefinitionLocation>::__greater_definition_location(this)
    }
}

#[cfg(feature = "torque_base")]
impl Greater_3 for __lazy_compare_result<functional::LessVoid, SourceId> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, SourceId>::__greater_source_id(this)
    }
}

#[cfg(feature = "testing")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, WasmOpcode> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, WasmOpcode>::__greater_wasm_opcode(this)
    }
}

#[cfg(feature = "unittests")]
impl Greater_2 for __lazy_compare_result<functional::LessVoid, ShuffleKey> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, ShuffleKey>::__greater_shuffle_key(this)
    }
}

#[cfg(feature = "testing")]
impl Greater for __lazy_compare_result<ExpectationLess, Expectation> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<ExpectationLess, Expectation>::__greater_expectation(this)
    }
}

#[cfg(feature = "v8")]
impl Greater for __lazy_compare_result<StartAddressLess, AddressRegion> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<StartAddressLess, AddressRegion>::__greater_address_region(this)
    }
}

impl Greater for __lazy_compare_result<AddressEndOrder, *mut RegionAllocatorRegion> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<AddressEndOrder, *mut RegionAllocatorRegion>::__greater_region_allocator_region(this)
    }
}

impl Greater for __lazy_compare_result<SizeAddressOrder, *mut RegionAllocatorRegion> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<SizeAddressOrder, *mut RegionAllocatorRegion>::__greater_region_allocator_region(this)
    }
}

#[cfg(feature = "v8")]
impl Greater for __lazy_compare_result<ImportAttributesKeyComparer, *const AstRawString> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<ImportAttributesKeyComparer, *const AstRawString>::__greater(this)
    }
}

#[cfg(feature = "v8")]
impl Greater for __lazy_compare_result<AstRawStringComparer, *const AstRawString> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<AstRawStringComparer, *const AstRawString>::__greater(this)
    }
}

#[cfg(feature = "v8")]
impl Greater for __lazy_compare_result<ModuleRequestComparer, *const AstModuleRequest> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<ModuleRequestComparer, *const AstModuleRequest>::__greater(this)
    }
}

#[cfg(feature = "v8")]
impl Greater for LazyCompareResultSourceTextModule {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        LazyCompareResultSourceTextModule::__greater_source_text_module(this)
    }
}

#[cfg(feature = "v8")]
impl Greater for __lazy_compare_result<ImplComparator, *mut CodeAssemblerVariableImpl> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<ImplComparator, *mut CodeAssemblerVariableImpl>::__greater_code_assembler_variable_impl(
            this,
        )
    }
}

#[cfg(feature = "unittests")]
impl Greater for __lazy_compare_result<CompareOperandModuloType, InstructionOperand> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<CompareOperandModuloType, InstructionOperand>::__greater_instruction_operand(this)
    }
}

#[cfg(feature = "v8")]
impl Greater for LazyCompareResultParallelMove {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool { LazyCompareResultParallelMove::__greater_parallel_move(this) }
}

#[cfg(feature = "v8")]
impl Greater for __lazy_compare_result<CandidateCompare, JSInliningHeuristicCandidate> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<CandidateCompare, JSInliningHeuristicCandidate>::__greater_js_inlining_heuristic_candidate(this)
    }
}

#[cfg(feature = "v8")]
impl Greater for __lazy_compare_result<OperandAsKeyLess, InstructionOperand> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<OperandAsKeyLess, InstructionOperand>::__greater_instruction_operand(this)
    }
}

#[cfg(feature = "v8")]
impl Greater for __lazy_compare_result<BlockCmp, *const Block> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<BlockCmp, *const Block>::__greater_block(this)
    }
}

#[cfg(feature = "v8")]
impl Greater for LazyCompareResultStoreOp {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool { LazyCompareResultStoreOp::__greater_store_op(this) }
}

#[cfg(feature = "unittests")]
impl Greater for __lazy_compare_result<PositionTableEntryComparer, PositionTableEntry> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<PositionTableEntryComparer, PositionTableEntry>::__greater_position_table_entry(this)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32> Greater for __lazy_compare_result<CaptureNameLess<T, N>, *mut Capture> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<CaptureNameLess<T, N>, *mut Capture>::__greater_10(this)
    }
}

#[cfg(feature = "v8")]
impl Greater for LazyCompareResultU32 {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool { LazyCompareResultU32::__greater_u32(this) }
}

#[cfg(feature = "torque_base")]
impl Greater_4 for __lazy_compare_result<CompareUnconstrainedTypes, *mut InstanceTypeTree> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<CompareUnconstrainedTypes, *mut InstanceTypeTree>::__greater_instance_type_tree(this)
    }
}

#[cfg(feature = "torque_base")]
impl Greater_4 for __lazy_compare_result<TypeLess, *const types::Type> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<TypeLess, *const types::Type>::__greater_type(this)
    }
}

/// This class provides three way comparison between _LHS and _RHS as efficiently as possible. This can be specialized if
/// a comparator only compares part of the object, potentially allowing an efficient three way comparison between the
/// subobjects. The specialization should use the __lazy_synth_three_way_comparator for the subobjects to achieve this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator<_Comparator, _LHS> {
    pub __comp: *const _Comparator,
    pub _of: std::marker::PhantomData<_LHS>,
}

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorStringBasicStringLengthThenLex =
    __lazy_synth_three_way_comparator<LengthThenLex, basic_string<i8>>;

pub type LazySynthThreeWayComparatorStrStr = __lazy_synth_three_way_comparator<less<*const u8>, *const u8>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMemoryChunk =
    __lazy_synth_three_way_comparator<less<*const MemoryChunk>, *const MemoryChunk>;

pub type LazySynthThreeWayComparatorVoidPtrPtr =
    __lazy_synth_three_way_comparator<less<*mut *const rt::c_void>, *mut *const rt::c_void>;

pub type LazySynthThreeWayComparatorVoidPtr =
    __lazy_synth_three_way_comparator<less<*const rt::c_void>, *const rt::c_void>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorHeapObjectHeader =
    __lazy_synth_three_way_comparator<less<*mut HeapObjectHeader>, *mut HeapObjectHeader>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBuiltin = __lazy_synth_three_way_comparator<less<i32>, Builtin>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorNodePtr = __lazy_synth_three_way_comparator<less<*mut Node>, *mut Node>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorOpIndex = __lazy_synth_three_way_comparator<less<OpIndex>, OpIndex>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorNodePtr_2 =
    __lazy_synth_three_way_comparator<less<*mut regexp_nodes::Node>, *mut regexp_nodes::Node>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorSourceId = __lazy_synth_three_way_comparator<less<SourceId>, SourceId>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNativeModuleCacheKey =
    __lazy_synth_three_way_comparator<less<NativeModuleCacheKey>, NativeModuleCacheKey>;

pub type LazySynthThreeWayComparatorVoidPtr_2 =
    __lazy_synth_three_way_comparator<less<*mut rt::c_void>, *mut rt::c_void>;

pub type LazySynthThreeWayComparatorFn =
    __lazy_synth_three_way_comparator<functional::LessVoid, Option<unsafe fn(*mut *const i8) -> bool>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSegmentedTableSegment =
    __lazy_synth_three_way_comparator<functional::LessVoid, SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSegmentedTableSegment_2 = __lazy_synth_three_way_comparator<
    functional::LessVoid,
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSegmentedTableSegment_3 =
    __lazy_synth_three_way_comparator<functional::LessVoid, SegmentedTableSegment<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSegmentedTableSegment_4 =
    __lazy_synth_three_way_comparator<functional::LessVoid, SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAccessorPair =
    __lazy_synth_three_way_comparator<functional::LessVoid, Tagged<AccessorPair>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModule =
    __lazy_synth_three_way_comparator<AsyncEvaluationOrdinalCompare, Handle<SourceTextModule>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorParallelMove =
    __lazy_synth_three_way_comparator<DelayedInsertionMapCompare, pair<*mut ParallelMove, InstructionOperand>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorStoreOp =
    __lazy_synth_three_way_comparator<StoreInfoCompare, StoreLoadInfo<StoreOp>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCapture =
    __lazy_synth_three_way_comparator<CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>, *mut Capture>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCapture_2 =
    __lazy_synth_three_way_comparator<CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>, *mut Capture>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCapture_3 =
    __lazy_synth_three_way_comparator<CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>, *mut Capture>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCapture_4 =
    __lazy_synth_three_way_comparator<CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>, *mut Capture>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorU32Vector =
    __lazy_synth_three_way_comparator<CharacterClassStringLess, ConstVector<u32>>;

impl<_Comparator: Copy, _LHS: Copy> __lazy_synth_three_way_comparator<_Comparator, _LHS> {
    #[inline]
    pub unsafe fn new(__comp: *const _Comparator) -> Self { Self { __comp, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const _LHS,
        __rhs: *const _LHS,
    ) -> __lazy_compare_result<_Comparator, _LHS> {
        __lazy_compare_result::<_Comparator, _LHS>::new((*this).__comp, __lhs, __rhs)
    }
}

pub trait New<_Comparator>: Sized {
    unsafe fn new(__comp: *const _Comparator) -> Self;
}

impl<_Comparator: Copy, _LHS: Copy> New<_Comparator> for __lazy_synth_three_way_comparator<_Comparator, _LHS> {
    #[inline(always)]
    unsafe fn new(__comp: *const _Comparator) -> Self {
        __lazy_synth_three_way_comparator::<_Comparator, _LHS>::new(__comp)
    }
}

pub trait Call_2<_LHS, _RHS, T, U>: Sized {
    unsafe fn call(this: *const Self, __lhs: *const _LHS, __rhs: *const _RHS) -> __lazy_compare_result<T, U>;
}

impl<_LHS: Copy, _Comparator: Copy> Call_2<_LHS, _LHS, _Comparator, _LHS>
    for __lazy_synth_three_way_comparator<_Comparator, _LHS>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const _LHS,
        __rhs: *const _LHS,
    ) -> __lazy_compare_result<_Comparator, _LHS> {
        __lazy_synth_three_way_comparator::<_Comparator, _LHS>::call(this, __lhs, __rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __eager_compare_result {
    pub __res: i32,
}

impl __eager_compare_result {
    #[inline]
    pub unsafe fn new(__res: i32) -> Self { Self { __res } }

    #[inline]
    pub unsafe fn new_2(__res: i32) -> Self { Self { __res } }

    #[inline]
    pub unsafe fn __less_2(self) -> bool { self.__res < 0 }

    #[inline]
    pub unsafe fn __less(self) -> bool { self.__res < 0 }

    #[inline]
    pub unsafe fn __greater(self) -> bool { self.__res > 0 }

    #[inline]
    pub unsafe fn __greater_2(self) -> bool { self.__res > 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazySynthThreeWayComparatorLess<_Comparator, _LHS, _RHS> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Comparator, _LHS, _RHS)>,
}

pub type LazySynthThreeWayComparatorU16U16 = LazySynthThreeWayComparatorLess<less<u16>, u16, u16>;

pub type LazySynthThreeWayComparatorI32I32 = LazySynthThreeWayComparatorLess<less<i32>, i32, i32>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorStringPairString = LazySynthThreeWayComparatorLess<
    less<PairStringBasicStringModuleType>,
    PairStringBasicStringModuleType,
    PairStringBasicStringModuleType,
>;

pub type LazySynthThreeWayComparatorStringBasicStringString =
    LazySynthThreeWayComparatorLess<less<basic_string<i8>>, basic_string<i8>, basic_string<i8>>;

pub type LazySynthThreeWayComparatorStringViewStringView = LazySynthThreeWayComparatorLess<
    LessStringView,
    basic_string_view<i8, CharTraitsI8>,
    basic_string_view<i8, CharTraitsI8>,
>;

pub type LazySynthThreeWayComparatorU32U32 = LazySynthThreeWayComparatorLess<less<u32>, u32, u32>;

pub type LazySynthThreeWayComparatorUsizeUsize = LazySynthThreeWayComparatorLess<less<usize>, usize, usize>;

pub type LazySynthThreeWayComparatorU16Void = LazySynthThreeWayComparatorLess<functional::LessVoid, u16, u16>;

pub type LazySynthThreeWayComparatorI8Array =
    LazySynthThreeWayComparatorLess<functional::LessVoid, [i8; 10], basic_string<i8>>;

pub type LazySynthThreeWayComparatorI8Array_2 =
    LazySynthThreeWayComparatorLess<functional::LessVoid, [i8; 17], basic_string<i8>>;

pub type LazySynthThreeWayComparatorI8Array_3 =
    LazySynthThreeWayComparatorLess<functional::LessVoid, [i8; 19], basic_string<i8>>;

pub type LazySynthThreeWayComparatorI8Array_4 =
    LazySynthThreeWayComparatorLess<functional::LessVoid, [i8; 23], basic_string<i8>>;

pub type LazySynthThreeWayComparatorI8Array_5 =
    LazySynthThreeWayComparatorLess<functional::LessVoid, [i8; 3], basic_string<i8>>;

pub type LazySynthThreeWayComparatorI8Array_6 =
    LazySynthThreeWayComparatorLess<functional::LessVoid, [i8; 4], basic_string<i8>>;

pub type LazySynthThreeWayComparatorI8Array_7 =
    LazySynthThreeWayComparatorLess<functional::LessVoid, [i8; 5], basic_string<i8>>;

pub type LazySynthThreeWayComparatorI8Array_8 =
    LazySynthThreeWayComparatorLess<functional::LessVoid, [i8; 6], basic_string<i8>>;

pub type LazySynthThreeWayComparatorI8Array_9 =
    LazySynthThreeWayComparatorLess<functional::LessVoid, [i8; 7], basic_string<i8>>;

pub type LazySynthThreeWayComparatorI8Array_10 =
    LazySynthThreeWayComparatorLess<functional::LessVoid, [i8; 8], basic_string<i8>>;

pub type LazySynthThreeWayComparatorI8Array_11 =
    LazySynthThreeWayComparatorLess<functional::LessVoid, [i8; 9], basic_string<i8>>;

pub type LazySynthThreeWayComparatorStrVoid =
    LazySynthThreeWayComparatorLess<functional::LessVoid, *const i8, basic_string<i8>>;

pub type LazySynthThreeWayComparatorStringBasicStringConst =
    LazySynthThreeWayComparatorLess<functional::LessVoid, basic_string<i8>, basic_string<i8>>;

pub type LazySynthThreeWayComparatorF64 = LazySynthThreeWayComparatorLess<functional::LessVoid, f64, f64>;

pub type LazySynthThreeWayComparatorF32 = LazySynthThreeWayComparatorLess<functional::LessVoid, f32, f32>;

pub type LazySynthThreeWayComparatorI32Void = LazySynthThreeWayComparatorLess<functional::LessVoid, i32, i32>;

pub type LazySynthThreeWayComparatorI64 = LazySynthThreeWayComparatorLess<functional::LessVoid, i64, i64>;

pub type LazySynthThreeWayComparatorIsize = LazySynthThreeWayComparatorLess<functional::LessVoid, isize, isize>;

pub type LazySynthThreeWayComparatorI16 = LazySynthThreeWayComparatorLess<functional::LessVoid, i16, i16>;

pub type LazySynthThreeWayComparatorI8 = LazySynthThreeWayComparatorLess<functional::LessVoid, i8, i8>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32Pair =
    LazySynthThreeWayComparatorLess<functional::LessVoid, pair<i32, String16>, pair<i32, String16>>;

pub type LazySynthThreeWayComparatorIsizePair =
    LazySynthThreeWayComparatorLess<functional::LessVoid, pair<isize, isize>, pair<isize, isize>>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorStringPairVoidModuleType = LazySynthThreeWayComparatorLess<
    functional::LessVoid,
    PairStringBasicStringModuleType,
    PairStringBasicStringModuleType,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorStringPairVoidScriptType = LazySynthThreeWayComparatorLess<
    functional::LessVoid,
    PairStringBasicStringScriptType,
    PairStringBasicStringScriptType,
>;

pub type LazySynthThreeWayComparatorUsizePair =
    LazySynthThreeWayComparatorLess<functional::LessVoid, pair<usize, usize>, pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePtrPair =
    LazySynthThreeWayComparatorLess<functional::LessVoid, pair<*mut Node, usize>, pair<*mut Node, usize>>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorTorqueMacro = LazySynthThreeWayComparatorLess<
    functional::LessVoid,
    pair<*mut TorqueMacro, SourceId>,
    pair<*mut TorqueMacro, SourceId>,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorWorker =
    LazySynthThreeWayComparatorLess<functional::LessVoid, shared_ptr<Worker>, shared_ptr<Worker>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNativeModule =
    LazySynthThreeWayComparatorLess<functional::LessVoid, shared_ptr<NativeModule>, shared_ptr<NativeModule>>;

pub type LazySynthThreeWayComparatorStringViewVoidString =
    LazySynthThreeWayComparatorLess<functional::LessVoid, basic_string_view<i8, CharTraitsI8>, basic_string<i8>>;

pub type LazySynthThreeWayComparatorStringViewVoidStringView = LazySynthThreeWayComparatorLess<
    functional::LessVoid,
    basic_string_view<i8, CharTraitsI8>,
    basic_string_view<i8, CharTraitsI8>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSlotKind =
    LazySynthThreeWayComparatorLess<functional::LessVoid, TupleI32Void, TupleI32Void>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorValueNode =
    LazySynthThreeWayComparatorLess<functional::LessVoid, tuple_2<*mut ValueNode, i32>, tuple_2<*mut ValueNode, i32>>;

pub type LazySynthThreeWayComparatorU16Vector =
    LazySynthThreeWayComparatorLess<functional::LessVoid, VectorU16Allocator, VectorU16Allocator>;

pub type LazySynthThreeWayComparatorU8 = LazySynthThreeWayComparatorLess<functional::LessVoid, u8, u8>;

pub type LazySynthThreeWayComparatorU32Void = LazySynthThreeWayComparatorLess<functional::LessVoid, u32, u32>;

pub type LazySynthThreeWayComparatorU64 = LazySynthThreeWayComparatorLess<functional::LessVoid, u64, u64>;

pub type LazySynthThreeWayComparatorUsizeVoid = LazySynthThreeWayComparatorLess<functional::LessVoid, usize, usize>;

impl<_Comparator: Copy, _LHS: Copy, _RHS: Copy> LazySynthThreeWayComparatorLess<_Comparator, _LHS, _RHS> {
    /// This lifetimebound annotation is technically incorrect, but other specializations actually capture the lifetime of
    /// the comparator.
    #[inline]
    pub unsafe fn new(p1: _Comparator) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }

    /// Same comment as above.
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy>(__lhs: T, __rhs: U) -> __eager_compare_result
    where
        V: Call<T, U>,
    {
        __eager_compare_result::new_2(<V as Call<T, U>>::call(__lhs, __rhs))
    }
}

impl<_Comparator: Copy, _LHS: Copy> LazySynthThreeWayComparatorLess<_Comparator, _LHS, _LHS> {
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, V: Copy, W: Copy>(__lhs: T, __rhs: T) -> __eager_compare_result
    where
        T: Cmp<U, V, W>,
        U: Lt + Gt,
    {
        __eager_compare_result::new_2(__default_three_way_comparator_2::<_LHS, _LHS>::call_2::<T, U, V, W>(
            __lhs, __rhs,
        ))
    }

    #[inline]
    pub unsafe fn call_3<T: Copy, U: Copy, V: Copy>(__lhs: T, __rhs: T) -> __eager_compare_result
    where
        T: memory::Cmp<U, V>,
    {
        __eager_compare_result::new_2(__default_three_way_comparator_2::<_LHS, _LHS>::call_3::<T, U, V>(__lhs, __rhs))
    }
}

impl<_Comparator: Copy> LazySynthThreeWayComparatorLess<_Comparator, basic_string<i8>, basic_string<i8>> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_string(
        __lhs: *const basic_string<i8>,
        __rhs: *const basic_string<i8>,
    ) -> __eager_compare_result {
        __eager_compare_result::new(DefaultThreeWayComparatorString::call_string_basic_string(__lhs, __rhs))
    }
}

impl<const N: usize> LazySynthThreeWayComparatorLess<functional::LessVoid, [i8; N], basic_string<i8>> {
    #[inline]
    pub unsafe fn call_i8(__lhs: *const [i8; N], __rhs: *const basic_string<i8>) -> __eager_compare_result {
        __eager_compare_result::new(__default_three_way_comparator_2::<[i8; N], basic_string<i8>>::call_i8(
            __lhs, __rhs,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair<_T1, _T2> {
    pub first: _T1,
    pub second: _T2,
}

#[cfg(feature = "benchmarks")]
pub type PairWrapperTypeInfoPtrConst = pair<*mut WrapperTypeInfo, Global<ObjectTemplate>>;

impl<_T1: Copy, _T2: Copy> pair<_T1, _T2> {
    #[inline]
    pub unsafe fn destroy<T: Copy, const N: u32>(this: *mut Self)
    where
        _T2: Destroy<T, (), (), 0, 0, N>,
    {
        <_T2 as Destroy<T, (), (), 0, 0, N>>::destroy(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        _T1: Destroy<(), (), (), 0, 0, 0>,
    {
        <_T1 as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        _T2: Destroy<(), (), (), 0, 0, 0>,
        _T1: Destroy<(), (), (), 0, 0, 0>,
    {
        <_T2 as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).second);
        <_T1 as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn construct_copy_pair(this: *mut Self, p1: *const Self)
    where
        _T1: ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            &raw const (*p1).first,
        );
        (*this).second = (*p1).second;
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        _T1: ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: ConstructCopy<*const _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            &raw const (*p1).first,
        );
        <_T2 as ConstructCopy<*const _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            &raw const (*p1).second,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self
    where
        _T2: NewCopy,
    {
        Self { first: (*p1).first, second: <_T2 as NewCopy>::new_copy(&raw const (*p1).second) }
    }

    #[inline]
    pub unsafe fn new_move<const N: bool, T: Copy, U: Copy, V: Copy, const M: bool>(p1: *mut Self) -> Self
    where
        _T2: modules_fuzztest::New<*mut _T2, N, T, U, V, M>,
    {
        Self {
            first: (*p1).first,
            second: <_T2 as modules_fuzztest::New<*mut _T2, N, T, U, V, M>>::new(&raw mut (*p1).second),
        }
    }

    #[inline]
    pub unsafe fn construct_move_pair_move<const N: usize, const M: usize>(this: *mut Self, p1: *mut Self)
    where
        _T2: ConstructCopy<*mut _T2, N, (), (), (), (), (), (), (), (), (), (), M>,
    {
        (*this).first = (*p1).first;
        <_T2 as ConstructCopy<*mut _T2, N, (), (), (), (), (), (), (), (), (), (), M>>::construct_copy(
            &raw mut (*this).second,
            &raw mut (*p1).second,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        _T1: ConstructCopy<*mut _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<*mut _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            &raw mut (*p1).first,
        );
        (*this).second = (*p1).second;
    }

    #[inline]
    pub unsafe fn construct_move_pair_move_2(this: *mut Self, p1: *mut Self)
    where
        _T1: ConstructCopy<*mut _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: ConstructCopy<*mut _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<*mut _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            &raw mut (*p1).first,
        );
        <_T2 as ConstructCopy<*mut _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            &raw mut (*p1).second,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        _T1: scope::New,
        _T2: scope::New,
    {
        Self { first: <_T1 as scope::New>::new(), second: <_T2 as scope::New>::new() }
    }

    #[inline]
    pub unsafe fn with_t1(__t1: _T1, __t2: _T2) -> Self { Self { first: __t1, second: __t2 } }

    #[inline]
    pub unsafe fn with_t1_check_pair_construction(__t1: _T1, __t2: *const _T2) -> Self {
        Self { first: __t1, second: *__t2 }
    }

    #[inline]
    pub unsafe fn construct_with_t1(this: *mut Self, __t1: *const _T1, __t2: *const _T2)
    where
        _T1: ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: ConstructCopy<*const _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            __t1,
        );
        <_T2 as ConstructCopy<*const _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            __t2,
        );
    }

    #[inline]
    pub unsafe fn construct_with_u1_2<T: Copy, const N: usize>(this: *mut Self, __u1: _T1, __u2: T)
    where
        _T2: ConstructCopy<T, N, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        (*this).first = __u1;
        <_T2 as ConstructCopy<T, N, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            __u2,
        );
    }

    #[inline]
    pub unsafe fn with_u1(__u1: _T1, __u2: _T2) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn with_u1_2(__u1: _T1, __u2: *mut _T2) -> Self { Self { first: __u1, second: *__u2 } }

    #[inline]
    pub unsafe fn with_u1_3<T: Copy, const N: bool, U: Copy, V: Copy, W: Copy>(__u1: _T1, __u2: *mut T) -> Self
    where
        _T2: modules_fuzztest::New<*mut T, N, U, V, W, N>,
    {
        Self { first: __u1, second: <_T2 as modules_fuzztest::New<*mut T, N, U, V, W, N>>::new(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_ref_ref<T: Copy, U: Copy>(__u1: _T1, __u2: T) -> Self
    where
        _T2: memory::New_6<T, U, (), ()>,
    {
        Self { first: __u1, second: <_T2 as memory::New_6<T, U, (), ()>>::new(__u2) }
    }

    #[inline]
    pub unsafe fn construct_with_u1_3<T: Copy>(this: *mut Self, __u1: T, __u2: *mut _T2)
    where
        _T1: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            __u1,
        );
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn construct_with_u1_move<T: Copy>(this: *mut Self, __u1: T, __u2: *mut _T2)
    where
        _T1: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: modules_fuzztest::New<*mut _T2, false, (), (), (), false>,
    {
        <_T1 as ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            __u1,
        );
        (*this).second = <_T2 as modules_fuzztest::New<*mut _T2, false, (), (), (), false>>::new(__u2);
    }

    #[inline]
    pub unsafe fn construct_with_u1_ref(this: *mut Self, __u1: *mut _T1, __u2: *mut _T2)
    where
        _T1: ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            __u1,
        );
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn construct_with_u1_4<T: Copy, U: Copy>(this: *mut Self, __u1: T, __u2: U)
    where
        _T1: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            __u1,
        );
        <_T2 as ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            __u2,
        );
    }

    #[inline]
    pub unsafe fn construct_with_u1_ref_2<const N: usize>(this: *mut Self, __u1: _T1, __u2: *mut _T2)
    where
        _T2: ConstructCopy<*const _T2, N, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        (*this).first = __u1;
        <_T2 as ConstructCopy<*const _T2, N, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            __u2,
        );
    }

    #[inline]
    pub unsafe fn with_u1_5(__u1: *const _T1, __u2: _T2) -> Self { Self { first: *__u1, second: __u2 } }

    #[inline]
    pub unsafe fn with_u1_move_3<T: Copy>(__u1: T, __u2: *mut _T2) -> Self
    where
        _T1: modules_fuzztest::New<T, false, (), (), (), false>,
        _T2: modules_fuzztest::New<*mut _T2, false, (), (), (), false>,
    {
        Self {
            first: <_T1 as modules_fuzztest::New<T, false, (), (), (), false>>::new(__u1),
            second: <_T2 as modules_fuzztest::New<*mut _T2, false, (), (), (), false>>::new(__u2),
        }
    }

    #[inline]
    pub unsafe fn with_u1_move(__u1: *mut _T1, __u2: *mut _T2) -> Self
    where
        _T1: modules_fuzztest::New<*mut _T1, false, (), (), (), false>,
    {
        Self { first: <_T1 as modules_fuzztest::New<*mut _T1, false, (), (), (), false>>::new(__u1), second: *__u2 }
    }

    #[inline]
    pub unsafe fn construct_with_u1_ref_3(this: *mut Self, __u1: *mut _T1, __u2: *mut _T2)
    where
        _T1: ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: ConstructCopy<*const _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            __u1,
        );
        <_T2 as ConstructCopy<*const _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            __u2,
        );
    }

    #[inline]
    pub unsafe fn with_u1_move_4<T: Copy, U: Copy>(__u1: T, __u2: _T2) -> Self
    where
        _T1: v8_local_handle::New<T, U>,
    {
        Self { first: <_T1 as v8_local_handle::New<T, U>>::new(__u1), second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_ref<T: Copy, U: Copy>(__u1: _T1, __u2: T) -> Self
    where
        _T2: v8_local_handle::New<T, U>,
    {
        Self { first: __u1, second: <_T2 as v8_local_handle::New<T, U>>::new(__u2) }
    }

    #[inline]
    pub unsafe fn from_pair_2(__p: Self) -> Self { Self { first: __p.first, second: __p.second } }

    #[inline]
    pub unsafe fn from_pair_3(__p: *const Self) -> Self { Self { first: (*__p).first, second: (*__p).second } }

    #[inline]
    pub unsafe fn from_pair_move_2(__p: Self) -> Self { Self { first: __p.first, second: __p.second } }

    #[inline]
    pub unsafe fn from_pair_move_3(__p: *mut Self) -> Self
    where
        _T2: modules_fuzztest::New<*mut _T2, false, (), (), (), false>,
    {
        Self {
            first: (*__p).first,
            second: <_T2 as modules_fuzztest::New<*mut _T2, false, (), (), (), false>>::new(&raw mut (*__p).second),
        }
    }

    #[inline]
    pub unsafe fn from_pair_move_4(__p: *mut Self) -> Self { Self { first: (*__p).first, second: (*__p).second } }

    #[inline]
    pub unsafe fn construct_from_pair(this: *mut Self, __p: *mut Self)
    where
        _T1: ConstructCopy<*mut _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: ConstructCopy<*mut _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<*mut _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            &raw mut (*__p).first,
        );
        <_T2 as ConstructCopy<*mut _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            &raw mut (*__p).second,
        );
    }

    #[inline]
    pub unsafe fn construct_from_pair_2(this: *mut Self, __p: *mut Self)
    where
        _T2: ConstructCopy<*mut _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        (*this).first = (*__p).first;
        <_T2 as ConstructCopy<*mut _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            &raw mut (*__p).second,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_pair_move_6<_U1: Copy, _U2: Copy, T: Copy>(__p: pair<_U1, _U2>) -> Self
    where
        _T1: v8_local_handle::New<_U1, T>,
        _T2: v8_local_handle::New<_U2, String>,
    {
        Self {
            first: <_T1 as v8_local_handle::New<_U1, T>>::new(__p.first),
            second: <_T2 as v8_local_handle::New<_U2, String>>::new(__p.second),
        }
    }

    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t<_Args10: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        __second_args: tuple_5,
    ) -> Self
    where
        Self: New_2<_Args10>,
    {
        <Self as New_2<_Args10>>::new(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_2<_Args10: Copy, _Args20: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        mut __second_args: tuple<_Args20>,
    ) -> Self
    where
        Self: New_3<_Args10, _Args20>,
    {
        <Self as New_3<_Args10, _Args20>>::new(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(IntegerSequence0_3),
        )
    }

    #[inline]
    pub unsafe fn construct_with_pc<_Args10: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        __second_args: tuple_5,
    ) where
        Self: Construct_2<_Args10>,
    {
        <Self as Construct_2<_Args10>>::construct(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t_4<T: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const _T1>,
        __second_args: tuple_5,
    ) -> Self
    where
        _T2: New_7<T>,
    {
        Self::with_piecewise_construct_t_0_4::<T>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn construct_with_pc_tuple(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const _T1>,
        __second_args: tuple_5,
    ) where
        _T2: small_vector::Construct_2,
    {
        Self::construct_with_piecewise_construct_t_tuple_ref(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_pc_piecewise_construct_t<_Args10: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        mut __second_args: tuple<*mut _T2>,
    ) where
        _T1: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::construct_with_piecewise_construct_t_0::<_Args10>(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(IntegerSequence0_3),
        );
    }

    #[inline]
    pub unsafe fn construct_with_pc_tuple_4<_Args10: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        __second_args: tuple_5,
    ) where
        _T1: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: scope::New,
    {
        Self::construct_with_piecewise_construct_t_tuple_ref_4::<_Args10>(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_pc_tuple_10<_Args10: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        __second_args: tuple_5,
    ) where
        _T1: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: profile_data_reader::Construct,
    {
        Self::construct_with_piecewise_construct_t_tuple_ref_10::<_Args10>(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_pc_piecewise_construct_t_2<T: Copy, const N: usize>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const _T1>,
        mut __second_args: tuple<*mut T>,
    ) where
        _T2: ConstructCopy<T, N, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::construct_with_piecewise_construct_t_0_2::<T, N>(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(IntegerSequence0_3),
        );
    }

    #[inline]
    pub unsafe fn with_pc_move_3(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut _T1>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_move_3(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_pc_kna_map_pool<T: Copy, const N: usize, U: Copy, const M: usize>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const _T1>,
        mut __second_args: tuple<*mut *mut KnaMapPool<T, T, N, U, M>>,
    ) -> Self
    where
        _T2: maglev_kna_map::New<T, T, N, U, M>,
    {
        Self::with_piecewise_construct_t_kna_map_pool::<T, N, U, M>(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(IntegerSequence0_3),
        )
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }

    #[inline]
    pub unsafe fn assign_move_pair_move(this: *mut Self, __p: *mut Self) -> *mut Self
    where
        _T2: modules_fuzztest::AssignMove<*mut _T2, (), ()>,
    {
        (*this).first = (*__p).first;
        <_T2 as modules_fuzztest::AssignMove<*mut _T2, (), ()>>::assign_move(
            &raw mut (*this).second,
            &raw mut (*__p).second,
        );
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __p: *mut Self) {
        swap_ref::<_T1>(&raw mut (*this).first, &raw mut (*__p).first);
        swap_ref::<_T2>(&raw mut (*this).second, &raw mut (*__p).second);
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self
    where
        _T2: scope::New,
    {
        Self { first: *get_0::<*const _T1>(__first_args), second: <_T2 as scope::New>::new() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_2(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self
    where
        _T2: scope::New,
    {
        Self { first: *get_0::<*mut _T1>(__first_args), second: <_T2 as scope::New>::new() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_2(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: *mut tuple<*mut _T2>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) -> Self {
        Self { first: *get_0::<*const _T1>(__first_args), second: *get_0::<*mut _T2>(__second_args) }
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        _T2: json_parser::Construct,
    {
        (*this).first = *get_0::<*const _T1>(__first_args);
        <_T2 as json_parser::Construct>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_move_tuple_ref(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        _T2: json_parser::Construct,
    {
        (*this).first = *get_0::<*mut _T1>(__first_args);
        <_T2 as json_parser::Construct>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_4<T: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self
    where
        _T2: New_7<T>,
    {
        Self { first: *get_0::<*const _T1>(__first_args), second: <_T2 as New_7<T>>::new() }
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple_ref(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        _T2: small_vector::Construct_2,
    {
        (*this).first = *get_0::<*const _T1>(__first_args);
        (*this).second = rt::zeroed::<_T2>();
        <_T2 as small_vector::Construct_2>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_0<_Args10: Copy>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: *mut tuple<*mut _T2>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) where
        _T1: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            get_0::<_Args10>(__first_args),
        );
        (*this).second = *get_0::<*mut _T2>(__second_args);
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple_ref_4<_Args10: Copy>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        _T1: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: scope::New,
    {
        <_T1 as ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            get_0::<_Args10>(__first_args),
        );
        (*this).second = <_T2 as scope::New>::new();
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple_ref_10<_Args10: Copy>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        _T1: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: profile_data_reader::Construct,
    {
        <_T1 as ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            get_0::<_Args10>(__first_args),
        );
        (*this).second = rt::zeroed::<_T2>();
        <_T2 as profile_data_reader::Construct>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_0_2<T: Copy, const N: usize>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: *mut tuple<*mut T>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) where
        _T2: ConstructCopy<T, N, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        (*this).first = *get_0::<*const _T1>(__first_args);
        <_T2 as ConstructCopy<T, N, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            *get_0::<*mut T>(__second_args),
        );
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_move_3(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*mut _T1>(__first_args), second: rt::zeroed::<_T2>() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_3(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: *mut tuple<*const _T2>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) -> Self {
        Self { first: *get_0::<*const _T1>(__first_args), second: *get_0::<*const _T2>(__second_args) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_piecewise_construct_t_kna_map_pool<T: Copy, const N: usize, U: Copy, const M: usize>(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: *mut tuple<*mut *mut KnaMapPool<T, T, N, U, M>>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) -> Self
    where
        _T2: maglev_kna_map::New<T, T, N, U, M>,
    {
        Self {
            first: *get_0::<*const _T1>(__first_args),
            second: <_T2 as maglev_kna_map::New<T, T, N, U, M>>::new(*get_0::<*mut *mut KnaMapPool<T, T, N, U, M>>(
                __second_args,
            )),
        }
    }
}

#[cfg(feature = "unittests")]
pub type PairFastTypeIdType =
    pair<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>;

pub type PairFindInfo = pair<FindInfo, NonIterableBitMask<u32, 16>>;

#[cfg(feature = "v8")]
pub type PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNode =
    pair<btree_iterator<*mut PairU32ConstU8, *mut btree_node>, btree_iterator<*mut PairU32ConstU8, *mut btree_node>>;

#[cfg(feature = "v8")]
pub type PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImpl =
    pair<btree_iterator<*mut PairU32ConstU8, *mut btree_node>, bool>;

#[cfg(feature = "v8")]
pub type PairU32MapParamsImplBtreeNodeBtreeIteratorU32MapParamsImplBtreeNodeConst =
    pair<btree_iterator<*const PairU32ConstU8>, btree_iterator<*const PairU32ConstU8>>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHeader = pair<*mut map_slot_type<*const HeapObjectHeader, TraceDescriptor>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHeader_2 = pair<*mut map_slot_type<*const HeapObjectHeader, WrapperInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHeader_3 = pair<*mut map_slot_type<*const HeapObjectHeader, *mut HeapEntry>, bool>;

#[cfg(feature = "redline")]
pub type PairNodePtrMapSlotTypePtr = pair<*mut map_slot_type<*const ast::Node, *mut ast::Node>, bool>;

#[cfg(feature = "v8")]
pub type PairAstRawStringPtrMapSlotTypePtr = pair<*mut map_slot_type<*const AstRawString, i32>, bool>;

#[cfg(feature = "v8")]
pub type PairInstruction = pair<*mut map_slot_type<*const Instruction, SourcePosition>, bool>;

#[cfg(feature = "v8")]
pub type PairAllocateOp = pair<*mut map_slot_type<*const AllocateOp, *const AllocateOp>, bool>;

#[cfg(feature = "v8")]
pub type PairAllocateOp_2 = pair<*mut map_slot_type<*const AllocateOp, u32>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockPtrMapSlotTypePtr = pair<*mut map_slot_type<*const BasicBlock, *const BasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeBasePtrMapSlotTypePtr = pair<*mut map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairBasePagePtrMapSlotTypePtr = pair<*mut map_slot_type<*mut BasePage, isize>, bool>;

pub type PairI32MapSlotTypePtr = pair<*mut map_slot_type<i32, i32>, bool>;

#[cfg(feature = "unittests")]
pub type PairI32MapSlotTypePtr_2 = pair<*mut map_slot_type<i32, VectorASTNodePtrAllocator>, bool>;

#[cfg(feature = "v8")]
pub type PairI32MapSlotTypePtr_3 = pair<*mut map_slot_type<i32, *mut HeapEntry>, bool>;

#[cfg(feature = "v8")]
pub type PairI32MapSlotTypePtr_4 = pair<*mut map_slot_type<i32, GapMoveTargetsRegister>, bool>;

#[cfg(feature = "unittests")]
pub type PairDFAState = pair<*mut map_slot_type<*mut DFAState, i32>, bool>;

#[cfg(feature = "unittests")]
pub type PairRegexpPtrMapSlotTypePtr = pair<*mut map_slot_type<*mut Regexp, i32>, bool>;

#[cfg(feature = "redline")]
pub type PairScopePtrMapSlotTypePtr = pair<*mut map_slot_type<*mut Scope, FlatHashSetStringView>, bool>;

pub type PairU32MapSlotTypePtr = pair<*mut map_slot_type<u32, u32>, bool>;

#[cfg(feature = "v8")]
pub type PairU32MapSlotTypePtr_2 = pair<*mut map_slot_type<u32, *mut HeapEntry>, bool>;

#[cfg(feature = "v8")]
pub type PairU32MapSlotTypePtr_3 = pair<*mut map_slot_type<u32, RegallocLoopInfo>, bool>;

pub type PairUsizeMapSlotTypePtr = pair<*mut map_slot_type<usize, i32>, bool>;

#[cfg(feature = "unittests")]
pub type PairSnapshotScopeId = pair<*mut map_slot_type<SnapshotScopeId, *mut SnapshotSourceScopeData>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolatePtrMapSlotTypePtr = pair<*mut map_slot_type<*mut Isolate, VectorPooledVirtualMemory>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolatePtrMapSlotTypePtr_2 = pair<*mut map_slot_type<*mut Isolate, VectorPooledPage>, bool>;

#[cfg(feature = "v8")]
pub type PairMutablePagePtrMapSlotTypePtr = pair<*mut map_slot_type<*mut MutablePage, UniquePtrTypedSlots>, bool>;

pub type PairWasmCodePointer = pair<*mut map_slot_type<WasmCodePointer, u32>, bool>;

#[cfg(feature = "v8")]
pub type PairBlockPtrMapSlotTypePtr = pair<*mut map_slot_type<*mut Block, BlockPhis>, bool>;

#[cfg(feature = "v8")]
pub type PairMemoryAddress = pair<*mut map_slot_type<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexMapSlotTypePtr = pair<*mut map_slot_type<OpIndex, BaseData>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexMapSlotTypePtr_2 = pair<*mut map_slot_type<OpIndex, BlockIndex>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexMapSlotTypePtr_3 =
    pair<*mut map_slot_type<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockPtrMapSlotTypePtr_2 = pair<*mut map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockPtrMapSlotTypePtr_3 = pair<*mut map_slot_type<*mut BasicBlock, *mut BasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationPtrMapSlotTypePtr =
    pair<*mut map_slot_type<*mut InlinedAllocation, *mut BasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationPtrMapSlotTypePtr_2 =
    pair<*mut map_slot_type<*mut InlinedAllocation, CandidateStatus>, bool>;

#[cfg(feature = "v8")]
pub type PairLoadTaggedField = pair<*mut map_slot_type<*mut LoadTaggedField, *mut ValueNode>, bool>;

#[cfg(feature = "v8")]
pub type PairObjectField = pair<*mut map_slot_type<ObjectField, SnapshotTableKeyObjectField>, bool>;

#[cfg(feature = "v8")]
pub type PairPhiPtrMapSlotTypePtr = pair<*mut map_slot_type<*mut Phi, *mut Phi>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrMapSlotTypePtr = pair<*mut map_slot_type<*mut ValueNode, isize>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrMapSlotTypePtr_2 = pair<*mut map_slot_type<*mut ValueNode, *mut BasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrMapSlotTypePtr_3 = pair<*mut map_slot_type<*mut ValueNode, *mut ValueNode>, bool>;

#[cfg(feature = "unittests")]
pub type PairRawHashSetIterator = pair<raw_hash_set_iterator<FlatHashMapPolicyFn, MapSlotTypeFn>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIterator_2 =
    pair<raw_hash_set_iterator<FlatHashMapPolicyGapMoveTargets, MapSlotTypeGapMoveTargets>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIterator_3 =
    pair<raw_hash_set_iterator<FlatHashMapPolicyGapMoveTargets_2, MapSlotTypeGapMoveTargets_2>, bool>;

pub type PairRawHashSetIterator_4 = pair<raw_hash_set_iterator<FlatHashMapPolicyFnPair, MapSlotTypeFnPair>, bool>;

#[cfg(feature = "unittests")]
pub type PairRawHashSetIterator_5 =
    pair<raw_hash_set_iterator<FlatHashMapPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIterator_6 = pair<raw_hash_set_iterator<FlatHashMapPolicyHeapEntry, MapSlotTypeHeapEntry>, bool>;

#[cfg(feature = "redline")]
pub type PairRawHashSetIterator_7 = pair<raw_hash_set_iterator<FlatHashMapPolicyBinding, MapSlotTypeBinding>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIterator_8 =
    pair<raw_hash_set_iterator<FlatHashMapPolicySnapshotTableSnapshotU32, MapSlotTypeSnapshotTableSnapshotU32>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIterator_9 =
    pair<raw_hash_set_iterator<FlatHashMapPolicyHeapNumber, MapSlotTypeHeapNumber>, bool>;

#[cfg(feature = "torque_base")]
pub type PairFnConst = pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>;

#[cfg(feature = "v8")]
pub type PairBoolSharedFlag = pair<bool, StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "unittests")]
pub type PairBoolBigInt = pair<bool, V<BigInt>>;

#[cfg(feature = "unittests")]
pub type PairBoolSmi = pair<bool, V<Smi>>;

#[cfg(feature = "unittests")]
pub type PairBoolString = pair<bool, V<String>>;

#[cfg(feature = "unittests")]
pub type PairBoolUndefined = pair<bool, V<Undefined>>;

#[cfg(feature = "unittests")]
pub type PairStrBoolean = pair<*const i8, Handle<Boolean>>;

#[cfg(feature = "unittests")]
pub type PairStrHeapNumber = pair<*const i8, Handle<HeapNumber>>;

#[cfg(feature = "unittests")]
pub type PairStrNull = pair<*const i8, Handle<Null>>;

#[cfg(feature = "unittests")]
pub type PairStrObject = pair<*const i8, Handle<Object>>;

#[cfg(feature = "unittests")]
pub type PairStrSmi = pair<*const i8, Handle<Smi>>;

#[cfg(feature = "unittests")]
pub type PairStrString = pair<*const i8, Handle<String>>;

#[cfg(feature = "unittests")]
pub type PairStrTrue = pair<*const i8, Handle<True>>;

#[cfg(feature = "unittests")]
pub type PairStrUndefined = pair<*const i8, Handle<Undefined>>;

#[cfg(feature = "unittests")]
pub type PairStringDictionaryEntryPtrString =
    pair<*const DictionaryEntry<basic_string<i8>>, *const DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type PairI32VectorDictionaryEntryPtrI32 =
    pair<*const DictionaryEntry<VectorI32Allocator>, *const DictionaryEntry<VectorI32Allocator>>;

#[cfg(feature = "unittests")]
pub type PairU8VectorDictionaryEntryPtrU8 =
    pair<*const DictionaryEntry<VectorWasmType>, *const DictionaryEntry<VectorWasmType>>;

#[cfg(feature = "unittests")]
pub type PairU16VectorDictionaryEntryPtrU16 =
    pair<*const DictionaryEntry<VectorU16Allocator>, *const DictionaryEntry<VectorU16Allocator>>;

#[cfg(feature = "testing")]
pub type PairI32ConstDevToolsSession = pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type PairI32ConstWasmWrapperHandle = pair<i32, shared_ptr<WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type PairI32ConstInjectedScript = pair<i32, shared_ptr<InjectedScript>>;

#[cfg(feature = "v8")]
pub type PairI32ConstInspectedContext = pair<i32, shared_ptr<InspectedContext>>;

pub type PairI32ConstString = pair<i32, basic_string<i8>>;

impl<_T1: Copy, T: Copy> pair<_T1, unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        unique_ptr::<T, default_delete<T>>::destroy_2::<()>(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn destroy_8(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
        _T1: Destroy<(), (), (), 0, 0, 0>,
    {
        unique_ptr::<T, default_delete<T>>::destroy_2::<()>(&raw mut (*this).second);
        <_T1 as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn construct_move_pair_move_3(this: *mut Self, p1: *mut Self)
    where
        _T1: ConstructCopy<*mut _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<*mut _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            &raw mut (*p1).first,
        );
        (*this).second = unique_ptr::<T, default_delete<T>>::new_move(&raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn construct_with_pc_tuple_3<_Args10: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        __second_args: tuple_5,
    ) where
        _T1: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::construct_with_piecewise_construct_t_tuple_ref_3::<_Args10>(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple_ref_3<_Args10: Copy>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        _T1: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            get_0::<_Args10>(__first_args),
        );
        (*this).second = unique_ptr::<T, default_delete<T>>::new();
    }
}

impl<_T1: Copy, T: Copy> pair<_T1, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        vector::<T, allocator<T>>::destroy_2(&raw mut (*this).second);
    }
}

#[cfg(feature = "v8")]
pub type PairI32ConstAsyncStackTrace = pair<i32, weak_ptr<AsyncStackTrace>>;

#[cfg(feature = "v8")]
pub type PairI32ConstV8DebuggerBarrier = pair<i32, weak_ptr<V8DebuggerBarrier>>;

#[cfg(feature = "v8")]
pub type PairI32ConstValue = pair<i32, Global<v8_value::Value>>;

#[cfg(feature = "unittests")]
pub type PairI32ConstI32MoveOnlyType = pair<i32, MoveOnlyType<i32>>;

#[cfg(feature = "v8")]
pub type PairI32ConstOpIndex = pair<i32, DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex, OffsetListTraits>>;

#[cfg(feature = "v8")]
pub type PairI32ConstOpIndex_2 =
    pair<i32, DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex_2, wasm_load_elimination_reducer::OffsetListTraits>>;

pub type PairI32ConstI32SmallVector = pair<i32, SmallVector<i32, 32>>;

#[cfg(feature = "v8")]
pub type PairI32ConstObject = pair<i32, Handle<Object>>;

#[cfg(feature = "v8")]
pub type PairI32ConstScopeInfoHandle = pair<i32, Handle<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type PairI32ConstScript = pair<i32, Handle<Script>>;

#[cfg(feature = "v8")]
pub type PairI32ConstScopeInfoTagged = pair<i32, Tagged<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type PairI32ConstI32ZoneMapPtr = pair<i32, *mut ZoneMap<i32, *mut schedule::BasicBlock>>;

#[cfg(feature = "v8")]
pub type PairI32ConstNode = pair<i32, PersistentMap<*mut Node, FieldOrElementValue>>;

#[cfg(feature = "v8")]
pub type PairI32ConstValueNode = pair<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type PairI32ConstGapMoveTargets = pair<i32, GapMoveTargets<Register>>;

#[cfg(feature = "v8")]
pub type PairI32ConstGapMoveTargets_2 = pair<i32, GapMoveTargets<XMMRegister>>;

pub type PairF64ArrayPtr = pair<*const array<f64, 8>, *const array<f64, 8>>;

pub type PairF32ArrayPtr = pair<*const array<f32, 16>, *const array<f32, 16>>;

pub type PairF32ArrayPtr_2 = pair<*const array<f32, 8>, *const array<f32, 8>>;

pub type PairI32ArrayPtr = pair<*const array<i32, 4>, *const array<i32, 4>>;

pub type PairI16ArrayPtr = pair<*const array<i16, 16>, *const array<i16, 16>>;

pub type PairI8ArrayPtr = pair<*const array<i8, 32>, *const array<i8, 32>>;

pub type PairU8ArrayPtr = pair<*const array<u8, 16>, *const array<u8, 16>>;

#[cfg(feature = "v8")]
pub type PairU8ArrayConst = pair<array<u8, 16>, CanonicalShuffle>;

pub type PairU8ArrayPtr_2 = pair<*const array<u8, 32>, *const array<u8, 32>>;

pub type PairUsizeArrayPtr = pair<*const array<usize, 12>, *const array<usize, 12>>;

pub type PairUsizeArrayPtr_2 = pair<*const array<usize, 4>, *const array<usize, 4>>;

pub type PairUsizeArrayPtr_3 = pair<*const array<usize, 8>, *const array<usize, 8>>;

pub type PairU16ArrayPtr = pair<*const array<u16, 16>, *const array<u16, 16>>;

#[cfg(feature = "v8")]
pub type PairCsubMatch = pair<*const sub_match<*const i8>, *const sub_match<*const i8>>;

pub type PairStrPairPtr = pair<*const pair<*const i8, *const i8>, *const pair<*const i8, *const i8>>;

pub type PairStrPairPtr_2 = pair<*const pair<*const i8, i32>, *const pair<*const i8, i32>>;

#[cfg(feature = "unittests")]
pub type PairUseCounterFeature = pair<*const pair<UseCounterFeature, i32>, *const pair<UseCounterFeature, i32>>;

pub type PairF64PairPtr = pair<*const pair<f64, usize>, *const pair<f64, usize>>;

#[cfg(feature = "v8")]
pub type PairI32PairConstNode = pair<pair<i32, i8>, *mut Node>;

pub type PairI32PairPtrI32 = pair<*const pair<i32, i32>, *const pair<i32, i32>>;

pub type PairI32PairConstI32I32 = pair<pair<i32, i32>, i32>;

#[cfg(feature = "v8")]
pub type PairI32PairConstF64 = pair<pair<i32, String16>, f64>;

#[cfg(feature = "v8")]
pub type PairI32PairConstI32String16 = pair<pair<i32, String16>, i32>;

#[cfg(feature = "v8")]
pub type PairIsizePairConstNode = pair<pair<isize, i8>, *mut Node>;

pub type PairIsizePairConstI32 = pair<pair<isize, isize>, i32>;

#[cfg(feature = "shell")]
pub type PairStringPairConstModule = pair<PairStringBasicStringModuleType, Global<Module>>;

#[cfg(feature = "shell")]
impl<T: Copy> pair<PairStringBasicStringModuleType, Global<T>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self) {
        Global::<T>::destroy(&raw mut (*this).second);
        PairStringBasicStringModuleType::destroy_4(&raw mut (*this).first);
    }
}

#[cfg(feature = "shell")]
pub type PairStringPairConstObject = pair<PairStringBasicStringModuleType, Global<v8_object::Object>>;

pub type PairI32VectorPairPtr =
    pair<*const pair<VectorI32Allocator, VectorI32Allocator>, *const pair<VectorI32Allocator, VectorI32Allocator>>;

pub type PairU32PairPtrU32 = pair<*const pair<u32, f64>, *const pair<u32, f64>>;

pub type PairU32PairPtrU32_2 = pair<*const pair<u32, i32>, *const pair<u32, i32>>;

pub type PairU32PairPtrU32_3 = pair<*const pair<u32, u32>, *const pair<u32, u32>>;

pub type PairUsizePairPtrUsize = pair<*const pair<usize, *const i8>, *const pair<usize, *const i8>>;

pub type PairUsizePairConstBool = pair<pair<usize, usize>, bool>;

pub type PairUsizePairConstU32 = pair<pair<usize, usize>, u32>;

#[cfg(feature = "torque_base")]
pub type PairUsizePairConstItem = pair<pair<usize, *mut Symbol>, SetItem>;

#[cfg(feature = "v8")]
pub type PairNodePtrPairConstBranchCondition = pair<pair<*mut Node, usize>, BranchCondition>;

#[cfg(feature = "v8")]
pub type PairNodePtrPairConstNodeWithType = pair<pair<*mut Node, usize>, NodeWithType>;

#[cfg(feature = "v8")]
pub type PairParallelMovePtrPairConst = pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>;

#[cfg(feature = "v8")]
pub type PairOpIndexPairConst = pair<pair<OpIndex, i32>, SnapshotTableKeyMaybeRedundantStoresKeyData>;

#[cfg(feature = "testing")]
pub type PairWasmValue = pair<*const pair<WasmValue, WasmValue>, *const pair<WasmValue, WasmValue>>;

#[cfg(feature = "redline")]
pub type PairProgramPtr = pair<*const shared_ptr<Program, *const Program>, *const shared_ptr<Program, *const Program>>;

#[cfg(feature = "shell")]
pub type PairBackingStoreSharedPtrPtr = pair<*const shared_ptr<BackingStore>, *const shared_ptr<BackingStore>>;

#[cfg(feature = "v8")]
pub type PairValueGlobalSharedPtrPtr =
    pair<*const shared_ptr<Global<v8_value::Value>>, *const shared_ptr<Global<v8_value::Value>>>;

#[cfg(feature = "shell")]
pub type PairWorkerSharedPtrConst = pair<shared_ptr<Worker>, PairContextGlobalFunction>;

#[cfg(feature = "v8")]
pub type PairStackFrame = pair<*const shared_ptr<StackFrame>, *const shared_ptr<StackFrame>>;

pub type PairStringPtrString = pair<*const basic_string<i8>, *const basic_string<i8>>;

#[cfg(feature = "cctest")]
pub type PairStringBasicStringConstCcTest = pair<basic_string<i8>, *mut CcTest>;

#[cfg(feature = "benchmarks")]
pub type PairStringBasicStringConstCounterStat = pair<basic_string<i8>, CounterStat>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringConstValue = pair<basic_string<i8>, value::Value>;

#[cfg(feature = "unittests")]
impl PairStringBasicStringConstValue {
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        destroy_34(&raw mut (*this).second);
        <basic_string<i8>>::destroy(&raw mut (*this).first);
    }
}

#[cfg(feature = "benchmarks")]
pub type PairStringBasicStringConstCounter = pair<basic_string<i8>, Counter>;

pub type PairStringBasicStringConstBool = pair<basic_string<i8>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstJsonObject = pair<basic_string<i8>, *const MapJsonValue>;

pub type PairStringBasicStringConstStringBasicStringConst = pair<basic_string<i8>, basic_string<i8>>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstAggregateType = pair<basic_string<i8>, *const AggregateType>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstClassType = pair<basic_string<i8>, *const ClassType>;

pub type PairStringBasicStringConstF64 = pair<basic_string<i8>, f64>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringConstMeasureUnit = pair<basic_string<i8>, MeasureUnit>;

pub type PairStringBasicStringConstI32 = pair<basic_string<i8>, i32>;

#[cfg(feature = "redline")]
pub type PairStringBasicStringConstAction = pair<basic_string<i8>, Action>;

#[cfg(feature = "redline")]
pub type PairStringBasicStringConstSelectorRegistryEntry = pair<basic_string<i8>, SelectorRegistryEntry<Program>>;

#[cfg(feature = "redline")]
pub type PairStringBasicStringConstSelectorRegistryEntry_2 = pair<basic_string<i8>, SelectorRegistryEntry<Generator>>;

#[cfg(feature = "redline")]
pub type PairStringBasicStringConstSelectorRegistryEntry_3 = pair<basic_string<i8>, SelectorRegistryEntry<Mutator>>;

pub type PairStringBasicStringConstStringMapUsize = pair<basic_string<i8>, MapUsizeString>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstStringMapSourcePosition = pair<basic_string<i8>, MapSourcePosition>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstLocalLabel = pair<basic_string<i8>, optional<*mut Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstLocalValueBindingPtrOptional =
    pair<basic_string<i8>, optional<*mut Binding<LocalValue>>>;

pub type PairStringBasicStringConstUsizePair = pair<basic_string<i8>, pair<usize, usize>>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstAnnotationParameter =
    pair<basic_string<i8>, pair<AnnotationParameter, source_positions::SourcePosition>>;

pub type PairStringBasicStringConstFn = pair<basic_string<i8>, pair<Option<unsafe fn()>, Option<unsafe fn()>>>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringConstMoveOnlyAny = pair<basic_string<i8>, UniquePtrMoveOnlyAny>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringConstCalendar = pair<basic_string<i8>, UniquePtrCalendar>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringConstDateTimePatternGenerator = pair<basic_string<i8>, UniquePtrDateTimePatternGenerator>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringConstSimpleDateFormat = pair<basic_string<i8>, UniquePtrSimpleDateFormat>;

pub type PairStringBasicStringConstI32VectorUniquePtr = pair<basic_string<i8>, UniquePtrI32Vector>;

pub type PairStringBasicStringConstSyncPointState = pair<basic_string<i8>, UniquePtrSyncPointState>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringConstCrashKeyStoreEntry = pair<basic_string<i8>, UniquePtrCrashKeyStoreEntry>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringConstGcHistogram = pair<basic_string<i8>, UniquePtrGcHistogram>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstExternMacro = pair<basic_string<i8>, VectorExternMacro>;

impl<T: Copy> pair<basic_string<i8>, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_9(this: *mut Self) {
        vector::<T, allocator<T>>::destroy_3(&raw mut (*this).second);
        <basic_string<i8>>::destroy(&raw mut (*this).first);
    }
}

#[cfg(feature = "redline")]
pub type PairStringBasicStringConstHit = pair<basic_string<i8>, VectorHit>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringConstFlag = pair<basic_string<i8>, VectorFlagPtrAllocator>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstDeclarable = pair<basic_string<i8>, VectorDeclarablePtrAllocator>;

#[cfg(feature = "testing")]
pub type PairStringBasicStringConstTestSuite = pair<basic_string<i8>, *mut TestSuite>;

#[cfg(feature = "testing")]
pub type PairStringBasicStringConstTypeParameterizedTestSuiteInfo =
    pair<basic_string<i8>, TypeParameterizedTestSuiteInfo>;

pub type PairStringBasicStringConstUsize = pair<basic_string<i8>, usize>;

pub type PairStringBasicStringConstExportSnapshot = pair<basic_string<i8>, ExportSnapshot>;

#[cfg(feature = "shell")]
pub type PairStringBasicStringConstCounterPtr = pair<basic_string<i8>, *mut d8::Counter>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringConstModule = pair<basic_string<i8>, Global<Module>>;

pub type PairStringBasicStringConstTimeTicks = pair<basic_string<i8>, TimeTicks>;

pub type PairStringBasicStringConstProfileDataFromFileInternal = pair<basic_string<i8>, ProfileDataFromFileInternal>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringConstOrderedStats = pair<basic_string<i8>, OrderedStats>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringConstPhaseStats = pair<basic_string<i8>, PhaseStats>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringConstHeapEntry = pair<basic_string<i8>, *mut HeapEntry>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringConstInstanceType = pair<basic_string<i8>, InstanceType>;

#[cfg(feature = "cctest")]
pub type PairStringBasicStringConstSymbolInfo = pair<basic_string<i8>, SymbolInfo>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringConstCapturedOperation = pair<basic_string<i8>, CapturedOperation>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringConstCachedKey = pair<basic_string<i8>, CachedKey>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstBitFieldStructDeclaration = pair<basic_string<i8>, *mut BitFieldStructDeclaration>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstLocalValue = pair<basic_string<i8>, LocalValue>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstSourceId = pair<basic_string<i8>, SourceId>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstSourcePosition = pair<basic_string<i8>, source_positions::SourcePosition>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstSymbol = pair<basic_string<i8>, Symbol>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstVisitResult = pair<basic_string<i8>, VisitResult>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringConstJsonValue = pair<basic_string<i8>, JsonValue>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringConstCanonicalTypeIndex = pair<basic_string<i8>, CanonicalTypeIndex>;

pub type PairStringViewPtrStringView =
    pair<*const basic_string_view<i8, CharTraitsI8>, *const basic_string_view<i8, CharTraitsI8>>;

pub type PairStringViewBasicStringViewConstI32 = pair<basic_string_view<i8, CharTraitsI8>, i32>;

pub type PairStringViewBasicStringViewConstBindingInfo = pair<basic_string_view<i8, CharTraitsI8>, BindingInfo>;

#[cfg(feature = "redline")]
pub type PairStringViewBasicStringViewConstBinding = pair<basic_string_view<i8, CharTraitsI8>, *mut scope::Binding>;

pub type PairBoolTuplePtr = pair<*const tuple<bool>, *const tuple<bool>>;

pub type PairI8TuplePtr = pair<*const tuple<i8>, *const tuple<i8>>;

pub type PairStrTuplePtr = pair<*const tuple_2<*const i8, i32>, *const tuple_2<*const i8, i32>>;

pub type PairF64TuplePtr = pair<*const tuple<f64>, *const tuple<f64>>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyTuplePtr =
    pair<*const tuple_2<CopyableAny, CopyableAny>, *const tuple_2<CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyTuplePtr_2 = pair<*const tuple<CopyableAny>, *const tuple<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTuplePtr =
    pair<*const tuple_2<ElementOfImplCorpusType, CopyableAny>, *const tuple_2<ElementOfImplCorpusType, CopyableAny>>;

pub type PairElementOfImplCorpusTypeTuplePtr_2 =
    pair<*const tuple_2<ElementOfImplCorpusType, u8>, *const tuple_2<ElementOfImplCorpusType, u8>>;

pub type PairElementOfImplCorpusTypeTuplePtr_3 = pair<*const tuple<usize>, *const tuple<usize>>;

pub type PairI32TuplePtr = pair<*const tuple<i32>, *const tuple<i32>>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyListTuplePtr = pair<*const tuple<ListCopyableAny>, *const tuple<ListCopyableAny>>;

pub type PairI32ListTuplePtr =
    pair<*const tuple_2<ListI32Allocator, ListI32Allocator>, *const tuple_2<ListI32Allocator, ListI32Allocator>>;

#[cfg(feature = "unittests")]
pub type PairStringTupleListTuplePtr = pair<*const tuple<ListString>, *const tuple<ListString>>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleVariantTupleListTuplePtr = pair<
    *const tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
    *const tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
>;

#[cfg(feature = "unittests")]
pub type PairList =
    pair<*const tuple_2<ListVariant, ElementOfImplCorpusType>, *const tuple_2<ListVariant, ElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
pub type PairVariant = pair<
    *const tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    *const tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
>;

#[cfg(feature = "unittests")]
pub type PairTupleListTupleVariantListTuplePtr = pair<*const tuple<ListTuple>, *const tuple<ListTuple>>;

pub type PairStringTuplePtr = pair<*const tuple<basic_string<i8>>, *const tuple<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyTupleTuplePtr = pair<*const tuple<tuple<CopyableAny>>, *const tuple<tuple<CopyableAny>>>;

pub type PairElementOfImplCorpusTypeTupleTuplePtr = pair<*const tuple<tuple<usize>>, *const tuple<tuple<usize>>>;

pub type PairTupleListTupleListTupleTuplePtr =
    pair<*const tuple<TupleElementOfImplCorpusTypeListU8>, *const tuple<TupleElementOfImplCorpusTypeListU8>>;

#[cfg(feature = "unittests")]
pub type PairI8VariantTuplePtr =
    pair<*const tuple<VariantElementOfImplCorpusTypeI8>, *const tuple<VariantElementOfImplCorpusTypeI8>>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleVariantTuplePtr = pair<
    *const tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    *const tuple<VariantElementOfImplCorpusTypeVariantTuple>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleVariantTupleVariantTuplePtr = pair<
    *const tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    *const tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
>;

#[cfg(feature = "unittests")]
pub type PairFlag = pair<*const tuple<VariantFlag>, *const tuple<VariantFlag>>;

pub type PairI32VectorTuplePtr = pair<*const tuple_2<VectorI32Allocator, i32>, *const tuple_2<VectorI32Allocator, i32>>;

pub type PairU8TuplePtr =
    pair<*const tuple_2<u8, ElementOfImplCorpusType>, *const tuple_2<u8, ElementOfImplCorpusType>>;

pub type PairU32TuplePtr = pair<*const tuple<u32>, *const tuple<u32>>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrTupleConst = pair<tuple_2<*mut ValueNode, i32>, *mut maglev_ir::Node>;

#[cfg(feature = "torque_base")]
impl<_T2: Copy> pair<VectorTypePtrAllocator, _T2> {
    #[inline]
    pub unsafe fn destroy_10(this: *mut Self) { VectorTypePtrAllocator::destroy_3(&raw mut (*this).first); }
}

#[cfg(feature = "testing")]
pub type PairU16VectorConst = pair<VectorU16Allocator, Global<Module>>;

#[cfg(feature = "unittests")]
pub type PairNodePtrMatcherPtr = pair<*const Matcher<*mut Node>, *const Matcher<*mut Node>>;

pub type PairU32ConstString = pair<u32, basic_string<i8>>;

pub type PairU32ConstU8 = pair<u32, SmallVector<u8, 8>>;

#[cfg(feature = "v8")]
pub type PairU32ConstInliningTree = pair<u32, Vector<*mut InliningTree>>;

#[cfg(feature = "v8")]
pub type PairU32ConstCharacterRange = pair<u32, *mut ZoneList<CharacterRange>>;

#[cfg(feature = "v8")]
pub type PairU32ConstNode = pair<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

#[cfg(feature = "v8")]
pub type PairU32ConstSnapshotTableSnapshot = pair<u32, SnapshotTableSnapshot<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type PairU32ConstNameMap = pair<u32, AdaptiveMap<WireBytesRef>>;

#[cfg(feature = "v8")]
pub type PairUsizeConstUsizePair = pair<usize, pair<usize, *mut NativeModule>>;

pub type PairUsizeConstString = pair<usize, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type PairUsizeConstAsyncStackTrace = pair<usize, weak_ptr<AsyncStackTrace>>;

#[cfg(feature = "v8")]
pub type PairUsizeConstContext = pair<usize, Global<Context>>;

#[cfg(feature = "unittests")]
pub type PairUsizeConstUsizeMoveOnlyType = pair<usize, MoveOnlyType<usize>>;

#[cfg(feature = "v8")]
pub type PairUsizeConstHeapNumber = pair<usize, Handle<HeapNumber>>;

#[cfg(feature = "unittests")]
pub type PairCrashKeyId = pair<CrashKeyId, basic_string<i8>>;

#[cfg(feature = "shell")]
pub type PairModuleGlobalConst = pair<Global<Module>, basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type PairStringLocalPtr = pair<*const Local<v8_primitive::String>, *const Local<v8_primitive::String>>;

#[cfg(feature = "v8")]
pub type PairJSDispatchHandleStrongAliasConst = pair<StrongAlias<JSDispatchHandleAliasTag, u32>, u32>;

#[cfg(feature = "unittests")]
pub type PairSharedFlag = pair<*const StrongAlias<SharedFlagTag, bool>, *const StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type PairU32VectorConst = pair<ConstVector<u32>, *mut Tree>;

#[cfg(feature = "v8")]
pub type PairAstRawStringPtr = pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>;

#[cfg(feature = "v8")]
pub type PairJSMessageObject =
    pair<*const DirectHandleUnchecked<JSMessageObject>, *const DirectHandleUnchecked<JSMessageObject>>;

#[cfg(feature = "v8")]
pub type PairSourceTextModuleDirectHandleUncheckedPtr =
    pair<*const DirectHandleUnchecked<SourceTextModule>, *const DirectHandleUnchecked<SourceTextModule>>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHandleConst = pair<Handle<HeapObject>, usize>;

#[cfg(feature = "unittests")]
pub type PairJSArrayHandlePtr = pair<*const Handle<JSArray>, *const Handle<JSArray>>;

#[cfg(feature = "v8")]
pub type PairModuleHandleConst = pair<Handle<module::Module>, *mut UnorderedStringSet>;

#[cfg(feature = "v8")]
pub type PairStringHandleConst = pair<Handle<String>, Handle<Object>>;

#[cfg(feature = "v8")]
pub type PairMessage = pair<*const LocalUnchecked<Message>, *const LocalUnchecked<Message>>;

#[cfg(feature = "v8")]
pub type PairModuleLocalUncheckedPtr = pair<*const LocalUnchecked<Module>, *const LocalUnchecked<Module>>;

#[cfg(feature = "v8")]
pub type PairFunctionSigSignatureConst = pair<Signature<ValueType>, ModuleTypeIndex>;

#[cfg(feature = "v8")]
pub type PairContextTaggedPtr = pair<*const Tagged<contexts::Context>, *const Tagged<contexts::Context>>;

#[cfg(feature = "v8")]
pub type PairEphemeronHashTableTaggedConst = pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>;

#[cfg(feature = "v8")]
pub type PairHeapObjectTaggedConstHeapObject = pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>;

#[cfg(feature = "v8")]
pub type PairHeapObjectTaggedConstMap = pair<TaggedHeapObject, Tagged<Map>>;

#[cfg(feature = "v8")]
pub type PairMapTaggedConst = pair<Tagged<Map>, JSObjectFieldStats>;

#[cfg(feature = "v8")]
pub type PairMapRefConst = pair<MapRef, ZoneVector<MapRef>>;

#[cfg(feature = "v8")]
pub type PairRpoNumberConst = pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>;

#[cfg(feature = "v8")]
pub type PairBlockIndex = pair<BlockIndex, optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>>;

#[cfg(feature = "v8")]
impl PairBlockIndex {
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::destroy_8(&raw mut (*this).second);
    }
}

#[cfg(feature = "unittests")]
pub type PairFloat32Type = pair<*const FloatType<32>, *const FloatType<32>>;

#[cfg(feature = "unittests")]
pub type PairFloat64Type = pair<*const FloatType<64>, *const FloatType<64>>;

#[cfg(feature = "v8")]
pub type PairOpIndexConstOpIndex = pair<OpIndex, ZoneVector<OpIndex>>;

#[cfg(feature = "v8")]
pub type PairOpIndexConstPackNode = pair<OpIndex, ZoneVector<*mut PackNode>>;

#[cfg(feature = "v8")]
pub type PairOpIndexConstShufflePackNode = pair<OpIndex, ZoneVector<*mut ShufflePackNode>>;

#[cfg(feature = "v8")]
pub type PairOpIndexConstBool = pair<OpIndex, SnapshotTableKey<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type PairOpIndexConstMapMaskAndOr = pair<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>;

#[cfg(feature = "v8")]
pub type PairOpIndexConstValueType = pair<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>;

#[cfg(feature = "v8")]
pub type PairStringVConst = pair<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "unittests")]
pub type PairWord32Type = pair<*const WordType<32>, *const WordType<32>>;

#[cfg(feature = "unittests")]
pub type PairWord64Type = pair<*const WordType<64>, *const WordType<64>>;

pub type PairDefinitionLocationConst = pair<DefinitionLocation, basic_string<i8>>;

#[cfg(feature = "torque_base")]
pub type PairExternMacroPtrConst = pair<*const ExternMacro, basic_string<i8>>;

impl<_T1: Copy, T: Copy> pair<_T1, set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_11(this: *mut Self) {
        set::<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>::destroy_7(&raw mut (*this).second);
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> pair<SourceId, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_12(this: *mut Self) { vector::<T, allocator<T>>::destroy_3(&raw mut (*this).second); }
}

#[cfg(feature = "torque_base")]
pub type PairSourceId = pair<SourceId, RequestVtable<PublishDiagnosticsParams>>;

#[cfg(feature = "v8")]
pub type PairImportWrapperCacheKey = pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type PairStackEntryWrapperCacheKey = pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type PairWasmCodePtrConst = pair<*const WasmCode, UniqueArray<u8>>;

#[cfg(feature = "unittests")]
pub type PairShuffleKey = pair<ShuffleKey, array<i8, 16>>;

#[cfg(feature = "v8")]
pub type PairString16Const = pair<String16, shared_ptr<V8DebuggerScript>>;

#[cfg(feature = "v8")]
pub type PairCachedStackFrameKeyConst = pair<CachedStackFrameKey, weak_ptr<StackFrame>>;

#[cfg(feature = "v8")]
pub type PairVoidPtrConstBackingStore = pair<*const rt::c_void, weak_ptr<backing_store::BackingStore>>;

#[cfg(feature = "v8")]
pub type PairMicrotaskQueue = pair<
    *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type PairStringDictionaryEntryPtrBool = pair<*mut DictionaryEntry<basic_string<i8>>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringDictionaryEntryPtrString_2 =
    pair<*mut DictionaryEntry<basic_string<i8>>, *mut DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type PairI32VectorDictionaryEntryPtrBool = pair<*mut DictionaryEntry<VectorI32Allocator>, bool>;

#[cfg(feature = "unittests")]
pub type PairI32VectorDictionaryEntryPtrI32_2 =
    pair<*mut DictionaryEntry<VectorI32Allocator>, *mut DictionaryEntry<VectorI32Allocator>>;

#[cfg(feature = "unittests")]
pub type PairU8VectorDictionaryEntryPtrBool = pair<*mut DictionaryEntry<VectorWasmType>, bool>;

#[cfg(feature = "unittests")]
pub type PairU8VectorDictionaryEntryPtrU8_2 =
    pair<*mut DictionaryEntry<VectorWasmType>, *mut DictionaryEntry<VectorWasmType>>;

#[cfg(feature = "unittests")]
pub type PairU16VectorDictionaryEntryPtrBool = pair<*mut DictionaryEntry<VectorU16Allocator>, bool>;

#[cfg(feature = "unittests")]
pub type PairU16VectorDictionaryEntryPtrU16_2 =
    pair<*mut DictionaryEntry<VectorU16Allocator>, *mut DictionaryEntry<VectorU16Allocator>>;

#[cfg(feature = "v8")]
pub type PairI32ExecuteBackgroundThreadWhileParkedClosure_2 =
    pair<i32, *mut ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>>;

#[cfg(feature = "v8")]
pub type PairI32ExecuteBackgroundThreadWhileParkedClosure =
    pair<i32, *mut ExecuteBackgroundThreadWhileParkedClosure<InterpreterCompilationJobExecuteJobImplClosure>>;

#[cfg(feature = "unittests")]
pub type PairI32ExecuteWhileParkedClosure_6 =
    pair<i32, *mut ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>>;

#[cfg(feature = "unittests")]
pub type PairI32ExecuteWhileParkedClosure =
    pair<i32, *mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>>;

#[cfg(feature = "cctest")]
pub type PairI32ExecuteWhileParkedClosure_9 =
    pair<i32, *mut ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>>;

#[cfg(feature = "unittests")]
pub type PairI32ExecuteWhileParkedClosure_5 =
    pair<i32, *mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>>;

#[cfg(feature = "v8")]
pub type PairI32ExecuteWhileParkedClosure_2 = pair<i32, *mut ExecuteWhileParkedClosure<LockMutexClosure>>;

#[cfg(feature = "v8")]
pub type PairI32ExecuteWhileParkedClosure_8 = pair<i32, *mut ExecuteWhileParkedClosure<ParkedJoinClosure>>;

#[cfg(feature = "unittests")]
pub type PairI32ExecuteWhileParkedClosure_4 =
    pair<i32, *mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>>;

#[cfg(feature = "v8")]
pub type PairI32ExecuteWhileParkedClosure_11 = pair<i32, *mut ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>>;

#[cfg(feature = "unittests")]
pub type PairI32ExecuteWhileParkedClosure_14 =
    pair<i32, *mut ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>>;

#[cfg(feature = "testing")]
pub type PairI32ExecuteWhileParkedClosure_17 = pair<i32, *mut ExecuteWhileParkedClosure<GetNextClosure>>;

#[cfg(feature = "v8")]
pub type PairI32ExecuteWhileParkedClosure_15 =
    pair<i32, *mut ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>>;

#[cfg(feature = "unittests")]
pub type PairI32ExecuteWhileParkedClosure_3 =
    pair<i32, *mut ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>>;

#[cfg(feature = "unittests")]
pub type PairI32ExecuteWhileParkedClosure_7 = pair<i32, *mut ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>>;

#[cfg(feature = "v8")]
pub type PairI32ExecuteWhileParkedClosure_12 = pair<i32, *mut ExecuteWhileParkedClosure<ParkedWaitClosure>>;

#[cfg(feature = "v8")]
pub type PairI32ExecuteWhileParkedClosure_16 =
    pair<i32, *mut ExecuteWhileParkedClosure<GlobalSafepointEnterGlobalSafepointScopeClosure>>;

#[cfg(feature = "v8")]
pub type PairI32ExecuteWhileParkedClosure_13 = pair<i32, *mut ExecuteWhileParkedClosure<ParkedMutexGuardClosure>>;

#[cfg(feature = "v8")]
pub type PairI32ExecuteWhileParkedClosure_10 =
    pair<i32, *mut ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>>;

#[cfg(feature = "unittests")]
pub type PairIndexValueBool = pair<*mut IndexValue<i32>, bool>;

#[cfg(feature = "unittests")]
pub type PairIndexValueIndexValue = pair<*mut IndexValue<i32>, *mut IndexValue<i32>>;

#[cfg(feature = "unittests")]
pub type PairIndexValueIndexValue_2 = pair<*mut IndexValue<*mut NFAThread>, *mut IndexValue<*mut NFAThread>>;

#[cfg(feature = "unittests")]
pub type PairBoolWalkStatePtrPtr = pair<*mut *mut WalkState<bool>, *mut *mut WalkState<bool>>;

#[cfg(feature = "unittests")]
pub type PairI32WalkStatePtrPtr = pair<*mut *mut WalkState<i32>, *mut *mut WalkState<i32>>;

#[cfg(feature = "unittests")]
pub type PairFrag = pair<*mut *mut WalkState<Frag>, *mut *mut WalkState<Frag>>;

#[cfg(feature = "unittests")]
pub type PairPrefilterInfo = pair<*mut *mut WalkState<*mut PrefilterInfo>, *mut *mut WalkState<*mut PrefilterInfo>>;

#[cfg(feature = "unittests")]
pub type PairRegexpPtrWalkStatePtrPtr = pair<*mut *mut WalkState<*mut Regexp>, *mut *mut WalkState<*mut Regexp>>;

#[cfg(feature = "unittests")]
pub type PairBoolVectorBitIterator =
    pair<__bit_iterator<VectorBoolAllocator, true>, __bit_iterator<VectorBoolAllocator, true>>;

#[cfg(feature = "shell")]
pub type PairWorkerSharedPtrHashNodePtrHashConstIterator = pair<__hash_const_iterator<*mut HashNodeWorker>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmWrapperHandleSharedPtrHashNodePtrHashConstIterator =
    pair<__hash_const_iterator<*mut HashNodeWasmWrapperHandle>, bool>;

#[cfg(feature = "v8")]
pub type PairEvaluateCallbackSharedPtrHashNodePtrHashConstIterator =
    pair<__hash_const_iterator<*mut HashNodeEvaluateCallback>, bool>;

pub type PairStringHashNodePtrHashConstIterator = pair<__hash_const_iterator<*mut HashNodeI8CharTraits>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHandleHashNodePtrHashConstIterator = pair<__hash_const_iterator<*mut HashNodeHeapObject>, bool>;

#[cfg(feature = "v8")]
pub type PairModuleHandleHashNodePtrHashConstIterator = pair<__hash_const_iterator<*mut HashNodeModule>, bool>;

#[cfg(feature = "v8")]
pub type PairStringHandleHashNodePtrHashConstIterator = pair<__hash_const_iterator<*mut HashNodeString_2>, bool>;

#[cfg(feature = "v8")]
pub type PairSourceTextModuleTaggedHashNodePtrHashConstIterator =
    pair<__hash_const_iterator<*mut HashNodeSourceTextModule>, bool>;

#[cfg(feature = "v8")]
pub type PairBlockPtrHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeIterationCount>, bool>;

#[cfg(feature = "v8")]
pub type PairBlockPtrHashValueTypeHashNodePtrHashIterator_2 = pair<__hash_iterator<*mut HashNodeLoopInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairLoadOp = pair<__hash_iterator<*mut HashNodeSimd128ReplaceLaneOp>, bool>;

#[cfg(feature = "v8")]
pub type PairSimd128ReplaceLaneOp = pair<__hash_iterator<*mut HashNodeOpIndexSimd128ReplaceLaneOp>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockPtrHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeBasicBlockBasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockPtrHashValueTypeHashNodePtrHashIterator_2 = pair<__hash_iterator<*mut HashNodeNodeBase>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockPtrHashValueTypeHashNodePtrHashIterator_3 =
    pair<__hash_iterator<*mut HashNodeGeneratorSplitEdge>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockPtrHashValueTypeHashNodePtrHashIterator_4 = pair<__hash_iterator<*mut HashNodeBlock>, bool>;

#[cfg(feature = "v8")]
pub type PairDeoptFramePtrHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeI32DeoptFrame>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeBasePtrHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeBasicBlockNodeBase>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeBasePtrHashValueTypeHashNodePtrHashIterator_2 =
    pair<__hash_iterator<*mut HashNodeOpIndexNodeBase>, bool>;

#[cfg(feature = "v8")]
pub type PairVirtualObject = pair<__hash_iterator<*mut HashNodeI32VirtualObject>, bool>;

#[cfg(feature = "torque_base")]
pub type PairClassType = pair<__hash_iterator<*mut HashNodeInstanceTypeTree>, bool>;

#[cfg(feature = "torque_base")]
pub type PairDeclarablePtrHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeUsizeDeclarable>, bool>;

#[cfg(feature = "torque_base")]
pub type PairExpression = pair<__hash_iterator<*mut HashNodeIdentifier>, bool>;

#[cfg(feature = "torque_base")]
pub type PairFieldPtrHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeUsizeField>, bool>;

#[cfg(feature = "torque_base")]
pub type PairValuePtrHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeUsizeValue>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmCodePtrHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeDebugSideTable>, bool>;

pub type PairVoidPtrHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeVoidPtrPtr>, bool>;

pub type PairVoidPtrHashValueTypeHashNodePtrHashIterator_2 = pair<__hash_iterator<*mut HashNodeUsizeVoid>, bool>;

#[cfg(feature = "v8")]
pub type PairPageMemoryRegionPtrHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodePageMemoryRegion>, bool>;

pub type PairI32HashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeI32I32>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIterator_2 = pair<__hash_iterator<*mut HashNodeI32Map>, bool>;

pub type PairI32HashValueTypeHashNodePtrHashIterator_3 = pair<__hash_iterator<*mut HashNodeBuiltin>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIterator_4 =
    pair<__hash_iterator<*mut HashNodeI32UnorderedMapUniquePtr>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIterator_5 =
    pair<__hash_iterator<*mut HashNodeV8ConsoleMessageStorage>, bool>;

pub type PairI32HashValueTypeHashNodePtrHashIterator_6 = pair<__hash_iterator<*mut HashNodeI32VectorI32>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIterator_7 = pair<__hash_iterator<*mut HashNodeProfileStackTrace>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIterator_8 = pair<__hash_iterator<*mut HashNodeSampler>, bool>;

pub type PairI32HashValueTypeHashNodePtrHashIterator_9 = pair<__hash_iterator<*mut HashNodeUsizeI32>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIterator_10 = pair<__hash_iterator<*mut HashNodeScriptData>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIterator_11 = pair<__hash_iterator<*mut HashNodeConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIterator_12 = pair<__hash_iterator<*mut HashNodeScheduleGraphNode>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIterator_13 = pair<__hash_iterator<*mut HashNodeNodeI32>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIterator_14 = pair<__hash_iterator<*mut HashNodeVariable>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIterator_15 = pair<__hash_iterator<*mut HashNodeString16>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIterator_16 = pair<__hash_iterator<*mut HashNodeV8DebuggerId>, bool>;

#[cfg(feature = "v8")]
pub type PairIsizeHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeNodeIsize>, bool>;

#[cfg(feature = "torque_base")]
pub type PairTypePtrVectorHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeType>, bool>;

#[cfg(feature = "torque_base")]
pub type PairTypePtrVectorHashValueTypeHashNodePtrHashIterator_2 = pair<__hash_iterator<*mut HashNodeCallable>, bool>;

pub type PairU32HashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeI32U32>, bool>;

pub type PairU32HashValueTypeHashNodePtrHashIterator_2 = pair<__hash_iterator<*mut HashNodeU32Vector>, bool>;

pub type PairU32HashValueTypeHashNodePtrHashIterator_3 = pair<__hash_iterator<*mut HashNodeUsizeVectorU32>, bool>;

pub type PairU32HashValueTypeHashNodePtrHashIterator_4 = pair<__hash_iterator<*mut HashNodeU32U32>, bool>;

pub type PairU32HashValueTypeHashNodePtrHashIterator_5 = pair<__hash_iterator<*mut HashNodeUsizePtr>, bool>;

pub type PairU32HashValueTypeHashNodePtrHashIterator_6 = pair<__hash_iterator<*mut HashNodeBranchHint>, bool>;

#[cfg(feature = "v8")]
pub type PairU32HashValueTypeHashNodePtrHashIterator_7 = pair<__hash_iterator<*mut HashNodeFixedUInt16Array>, bool>;

#[cfg(feature = "v8")]
pub type PairU32HashValueTypeHashNodePtrHashIterator_8 = pair<__hash_iterator<*mut HashNodeVariableTrackerState>, bool>;

#[cfg(feature = "v8")]
pub type PairU32HashValueTypeHashNodePtrHashIterator_9 = pair<__hash_iterator<*mut HashNodeVirtualObjectU32>, bool>;

#[cfg(feature = "v8")]
pub type PairU32HashValueTypeHashNodePtrHashIterator_10 = pair<__hash_iterator<*mut HashNodeBranchHintMap>, bool>;

#[cfg(feature = "v8")]
pub type PairU32HashValueTypeHashNodePtrHashIterator_11 =
    pair<__hash_iterator<*mut HashNodeFunctionTypeFeedback>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeStrUsize>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIterator_2 = pair<__hash_iterator<*mut HashNodeU16>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIterator_3 = pair<__hash_iterator<*mut HashNodeI8ArrayUniquePtr>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIterator_4 = pair<__hash_iterator<*mut HashNodeUsizeVectorUsize>, bool>;

#[cfg(feature = "testing")]
pub type PairUsizeHashValueTypeHashNodePtrHashIterator_5 = pair<__hash_iterator<*mut HashNodeCallReaction>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIterator_6 = pair<__hash_iterator<*mut HashNodeU32Usize>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIterator_7 = pair<__hash_iterator<*mut HashNodeUsizeUsize>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeHashValueTypeHashNodePtrHashIterator_8 = pair<__hash_iterator<*mut HashNodeCancelable>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIterator_9 = pair<__hash_iterator<*mut HashNodeVoidPtrUsize>, bool>;

#[cfg(feature = "v8")]
pub type PairThreadIdHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodePerIsolateThreadData>, bool>;

#[cfg(feature = "v8")]
pub type PairBasePagePtrHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>, bool>;

#[cfg(feature = "v8")]
pub type PairBuiltinHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeI32UnorderedMap>, bool>;

#[cfg(feature = "v8")]
pub type PairBuiltinHashValueTypeHashNodePtrHashIterator_2 =
    pair<__hash_iterator<*mut HashNodeCallProbabilities>, bool>;

#[cfg(feature = "v8")]
pub type PairBuiltinHashValueTypeHashNodePtrHashIterator_3 = pair<__hash_iterator<*mut HashNodeU32Builtin>, bool>;

#[cfg(feature = "v8")]
pub type PairBuiltinHashValueTypeHashNodePtrHashIterator_4 = pair<__hash_iterator<*mut HashNodeCallProbability>, bool>;

#[cfg(feature = "v8")]
pub type PairBuiltinHashValueTypeHashNodePtrHashIterator_5 = pair<__hash_iterator<*mut HashNodeCluster>, bool>;

#[cfg(feature = "v8")]
pub type PairCodeEntryAndPosition = pair<__hash_iterator<*mut HashNodeProfileNode>, bool>;

#[cfg(feature = "v8")]
pub type PairInstanceTypeHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeString>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolatePtrHashValueTypeHashNodePtrHashIteratorBool = pair<__hash_iterator<*mut HashNodeIsolateInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolatePtrHashValueTypeHashNodePtrHashIteratorIsolate =
    pair<__hash_iterator<*mut HashNodeCpuProfiler>, __hash_iterator<*mut HashNodeCpuProfiler>>;

#[cfg(feature = "v8")]
pub type PairIsolatePtrHashValueTypeHashNodePtrHashIteratorBool_2 =
    pair<__hash_iterator<*mut HashNodeWasmGCForegroundTask>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolatePtrHashValueTypeHashNodePtrHashIteratorBool_3 =
    pair<__hash_iterator<*mut HashNodePerIsolateDebugData>, bool>;

#[cfg(feature = "v8")]
pub type PairMemoryChunk = pair<__hash_iterator<*mut HashNodeUsizePairVector>, bool>;

#[cfg(feature = "v8")]
pub type PairMutablePagePtrHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeIsize>, bool>;

#[cfg(feature = "v8")]
pub type PairMutablePagePtrHashValueTypeHashNodePtrHashIterator_2 =
    pair<__hash_iterator<*mut HashNodeTypedSlots>, bool>;

#[cfg(feature = "v8")]
pub type PairSamplingHeapProfilerSamplePtrHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeSamplingHeapProfilerSample>, bool>;

#[cfg(feature = "v8")]
pub type PairScopePtrHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeI32Scope>, bool>;

#[cfg(feature = "unittests")]
pub type PairScriptType = pair<__hash_iterator<*mut HashNodeI32ScriptType>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectTaggedHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeStrHeapObject>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectTaggedHashValueTypeHashNodePtrHashIterator_2 =
    pair<__hash_iterator<*mut HashNodeHeapObjectTagged>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectTaggedHashValueTypeHashNodePtrHashIterator_3 =
    pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairFeedbackSourceHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeProcessedFeedback>, bool>;

#[cfg(feature = "v8")]
pub type PairNodePtrHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeBool>, bool>;

#[cfg(feature = "v8")]
pub type PairNodePtrHashValueTypeHashNodePtrHashIterator_2 = pair<__hash_iterator<*mut HashNodeI32Node>, bool>;

#[cfg(feature = "v8")]
pub type PairPropertyAccessTargetHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodePropertyAccessInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodePackNode>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexHashValueTypeHashNodePtrHashIterator_2 = pair<__hash_iterator<*mut HashNodeBaseData>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexHashValueTypeHashNodePtrHashIterator_3 = pair<__hash_iterator<*mut HashNodeValueType>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmMemoryAddressHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeOpIndexSnapshotTableKey>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationPtrHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeInlinedAllocation>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeVirtualObjectValueNode>, bool>;

#[cfg(feature = "v8")]
pub type PairBytecode = pair<__hash_iterator<*mut HashNodeBytecodeSequenceNode>, bool>;

#[cfg(feature = "torque_base")]
pub type PairCallablePtrHashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeUsizeCallable>, bool>;

#[cfg(feature = "v8")]
pub type PairAsyncCompileJob = pair<__hash_iterator<*mut HashNodeAsyncCompileJob>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModulePtrHashValueTypeHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeNativeModuleInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModulePtrHashValueTypeHashNodePtrHashIterator_2 =
    pair<__hash_iterator<*mut HashNodeWeakScriptHandle>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModulePtrHashValueTypeHashNodePtrHashIterator_3 = pair<__hash_iterator<*mut HashNodeWasmCode>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModulePtrHashValueTypeHashNodePtrHashIterator_4 =
    pair<__hash_iterator<*mut HashNodeCodeToLogPerModule>, bool>;

#[cfg(feature = "testing")]
pub type PairWasmOpcode = pair<__hash_iterator<*mut HashNodeInstructionStatisticsEntry>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashValueTypeHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeScript>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashValueTypeHashNodePtrHashIterator_2 = pair<__hash_iterator<*mut HashNodeValue>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashValueTypeHashNodePtrHashIterator_3 = pair<__hash_iterator<*mut HashNodeI32UnorderedSet>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashValueTypeHashNodePtrHashIterator_4 =
    pair<__hash_iterator<*mut HashNodeI32VectorString16>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashValueTypeHashNodePtrHashIterator_5 = pair<__hash_iterator<*mut HashNodeI32PairVector>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashValueTypeHashNodePtrHashIterator_6 = pair<__hash_iterator<*mut HashNodePropertyPreview>, bool>;

#[cfg(feature = "v8")]
pub type PairV8DebuggerAgentImpl = pair<__hash_iterator<*mut HashNodeI32V8DebuggerAgentImpl>, bool>;

#[cfg(feature = "v8")]
pub type PairV8RuntimeAgentImpl = pair<__hash_iterator<*mut HashNodeI32V8RuntimeAgentImpl>, bool>;

pub type PairVoidPtrHashValueTypeHashNodePtrHashIterator_3 = pair<__hash_iterator<*mut HashNodeUsizeVoid_2>, bool>;

#[cfg(feature = "v8")]
pub type PairVoidPtrHashValueTypeHashNodePtrHashIterator_4 =
    pair<__hash_iterator<*mut HashNodeSerializerReference>, bool>;

pub type PairVoidPtrHashValueTypeHashNodePtrHashIterator_5 = pair<__hash_iterator<*mut HashNodeVoidPtrVoid>, bool>;

#[cfg(feature = "shell")]
pub type PairWorkerSharedPtrHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeWorker>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmWrapperHandleSharedPtrHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeWasmWrapperHandle>, bool>;

#[cfg(feature = "v8")]
pub type PairEvaluateCallbackSharedPtrHashNodePtrHashIterator =
    pair<__hash_iterator<*mut HashNodeEvaluateCallback>, bool>;

pub type PairStringHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeI8CharTraits>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHandleHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeHeapObject>, bool>;

#[cfg(feature = "v8")]
pub type PairModuleHandleHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeModule>, bool>;

#[cfg(feature = "v8")]
pub type PairStringHandleHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeString_2>, bool>;

#[cfg(feature = "v8")]
pub type PairSourceTextModuleTaggedHashNodePtrHashIterator = pair<__hash_iterator<*mut HashNodeSourceTextModule>, bool>;

#[cfg(feature = "v8")]
pub type PairBlockPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeIterationCount>>, bool>;

#[cfg(feature = "v8")]
pub type PairBlockPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator_2 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeLoopInfo>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeBlock>>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeBasePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeOpIndexNodeBase>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairDeclarablePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizeDeclarable>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairFieldPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizeField>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairValuePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizeValue>>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmCodePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeDebugSideTable>>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmCodePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator_2 =
    pair<__hash_map_iterator<HashIteratorWasmCodePtrHashValueTypeHashNodePtr>, bool>;

pub type PairPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeVoidPtrPtr>>, bool>;

#[cfg(feature = "v8")]
pub type PairPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator_2 =
    pair<__hash_map_iterator<HashIteratorVoidPtrHashValueTypeHashNodePtr>, bool>;

pub type PairPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator_3 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizeVoid>>, bool>;

#[cfg(feature = "v8")]
pub type PairPageMemoryRegionPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodePageMemoryRegion>>, bool>;

pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>, bool>;

pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_2 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeBuiltin>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_3 =
    pair<__hash_map_iterator<HashIteratorI32HashValueTypeHashNodePtr>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_4 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeI32UnorderedMapUniquePtr>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_5 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeV8ConsoleMessageStorage>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_6 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeProfileStackTrace>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_7 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeSampler>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_8 =
    pair<__hash_map_iterator<HashIteratorI32HashValueTypeHashNodePtr_4>, bool>;

pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_9 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizeI32>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_10 =
    pair<__hash_map_iterator<HashIteratorI32HashValueTypeHashNodePtr_7>, bool>;

pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_11 =
    pair<__hash_map_iterator<HashIteratorI32HashValueTypeHashNodePtr_8>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_12 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeScriptData>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_13 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeConstant>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_14 =
    pair<__hash_map_iterator<HashIteratorI32HashValueTypeHashNodePtr_12>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_15 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeVariable>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator_16 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeV8DebuggerId>>, bool>;

pub type PairStringHashValueTypeHashNodePtrHashIteratorHashMapIteratorBool =
    pair<__hash_map_iterator<HashIteratorString>, bool>;

pub type PairStringHashValueTypeHashNodePtrHashIteratorHashMapIteratorBool_2 =
    pair<__hash_map_iterator<HashIteratorString_3>, bool>;

pub type PairStringHashValueTypeHashNodePtrHashIteratorHashMapIteratorBool_3 =
    pair<__hash_map_iterator<HashIteratorString_7>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringHashValueTypeHashNodePtrHashIteratorHashMapIteratorBool_4 =
    pair<__hash_map_iterator<HashIteratorString_8>, bool>;

#[cfg(feature = "testing")]
pub type PairStringHashValueTypeHashNodePtrHashIteratorHashMapIteratorBool_5 =
    pair<__hash_map_iterator<HashIteratorString_11>, bool>;

pub type PairStringHashValueTypeHashNodePtrHashIteratorHashMapIteratorBool_6 =
    pair<__hash_map_iterator<HashIteratorString_12>, bool>;

#[cfg(feature = "shell")]
pub type PairStringHashValueTypeHashNodePtrHashIteratorHashMapIteratorString =
    pair<__hash_map_iterator<HashIteratorString_13>, __hash_map_iterator<HashIteratorString_13>>;

pub type PairStringViewHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<HashIteratorStringView>, bool>;

pub type PairU32HashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeU32Vector>>, bool>;

pub type PairU32HashValueTypeHashNodePtrHashIteratorHashMapIterator_2 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeU32U32>>, bool>;

pub type PairU32HashValueTypeHashNodePtrHashIteratorHashMapIterator_3 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizePtr>>, bool>;

pub type PairU32HashValueTypeHashNodePtrHashIteratorHashMapIterator_4 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeBranchHint>>, bool>;

#[cfg(feature = "v8")]
pub type PairU32HashValueTypeHashNodePtrHashIteratorHashMapIterator_5 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeFixedUInt16Array>>, bool>;

#[cfg(feature = "v8")]
pub type PairU32HashValueTypeHashNodePtrHashIteratorHashMapIterator_6 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeVariableTrackerState>>, bool>;

#[cfg(feature = "v8")]
pub type PairU32HashValueTypeHashNodePtrHashIteratorHashMapIterator_7 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeVirtualObjectU32>>, bool>;

#[cfg(feature = "v8")]
pub type PairU32HashValueTypeHashNodePtrHashIteratorHashMapIterator_8 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeBranchHintMap>>, bool>;

#[cfg(feature = "v8")]
pub type PairU32HashValueTypeHashNodePtrHashIteratorHashMapIterator_9 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeFunctionTypeFeedback>>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeStrUsize>>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_2 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeU16>>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_3 =
    pair<__hash_map_iterator<HashIteratorUsizeHashValueTypeHashNodePtr>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_4 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeI8ArrayUniquePtr>>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_5 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeU32Usize>>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_6 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizeUsize>>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_7 =
    pair<__hash_map_iterator<HashIteratorUsizeHashValueTypeHashNodePtr_3>, bool>;

pub type PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_8 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeVoidPtrUsize>>, bool>;

#[cfg(feature = "shell")]
pub type PairModuleGlobalHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<HashIteratorModuleGlobalHashValueTypeHashNodePtr>, bool>;

#[cfg(feature = "v8")]
pub type PairJSDispatchHandleHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<HashIteratorJSDispatchHandle>, bool>;

#[cfg(feature = "v8")]
pub type PairThreadIdHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodePerIsolateThreadData>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasePagePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>>, bool>;

#[cfg(feature = "v8")]
pub type PairBuiltinHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeI32UnorderedMap>>, bool>;

#[cfg(feature = "v8")]
pub type PairBuiltinHashValueTypeHashNodePtrHashIteratorHashMapIterator_2 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeCallProbabilities>>, bool>;

#[cfg(feature = "v8")]
pub type PairBuiltinHashValueTypeHashNodePtrHashIteratorHashMapIterator_3 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeU32Builtin>>, bool>;

#[cfg(feature = "v8")]
pub type PairBuiltinHashValueTypeHashNodePtrHashIteratorHashMapIterator_4 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeCallProbability>>, bool>;

#[cfg(feature = "v8")]
pub type PairBuiltinHashValueTypeHashNodePtrHashIteratorHashMapIterator_5 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeCluster>>, bool>;

#[cfg(feature = "v8")]
pub type PairModuleHandleHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<HashIteratorModuleHandleHashValueTypeHashNodePtr>, bool>;

#[cfg(feature = "v8")]
pub type PairStringHandleHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<HashIteratorString_17>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolatePtrHashValueTypeHashNodePtrHashIteratorHashMapIteratorBool =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeIsolateInfo>>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolatePtrHashValueTypeHashNodePtrHashIteratorHashMapIteratorIsolate = pair<
    __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>>,
    __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>>,
>;

#[cfg(feature = "v8")]
pub type PairSamplingHeapProfilerSamplePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeSamplingHeapProfilerSample>>, bool>;

#[cfg(feature = "v8")]
pub type PairScopePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeI32Scope>>, bool>;

#[cfg(feature = "v8")]
pub type PairFunctionSigHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<HashIteratorFunctionSig>, bool>;

#[cfg(feature = "v8")]
pub type PairEphemeronHashTableTaggedHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<HashIteratorEphemeronHashTable>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectTaggedHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeStrHeapObject>>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectTaggedHashValueTypeHashNodePtrHashIteratorHashMapIterator_2 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeHeapObjectTagged>>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectTaggedHashValueTypeHashNodePtrHashIteratorHashMapIterator_3 =
    pair<__hash_map_iterator<HashIteratorHeapObjectTaggedHashValueTypeHashNodePtr>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectTaggedHashValueTypeHashNodePtrHashIteratorHashMapIterator_4 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeNativeContextTagInfo>>, bool>;

#[cfg(feature = "v8")]
pub type PairMapTaggedHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<HashIteratorMap>, bool>;

#[cfg(feature = "v8")]
pub type PairFeedbackSourceHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeProcessedFeedback>>, bool>;

#[cfg(feature = "v8")]
pub type PairNodePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<HashIteratorNodePtrHashValueTypeHashNodePtr>, bool>;

#[cfg(feature = "v8")]
pub type PairPropertyAccessTargetHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodePropertyAccessInfo>>, bool>;

#[cfg(feature = "v8")]
pub type PairRpoNumberHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<HashIteratorRpoNumber>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<HashIteratorOpIndexHashValueTypeHashNodePtr>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexHashValueTypeHashNodePtrHashIteratorHashMapIterator_2 =
    pair<__hash_map_iterator<HashIteratorOpIndexHashValueTypeHashNodePtr_2>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexHashValueTypeHashNodePtrHashIteratorHashMapIterator_3 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeBaseData>>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmMemoryAddressHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeOpIndexSnapshotTableKey>>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeInlinedAllocation>>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeVirtualObjectValueNode>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairCallablePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizeCallable>>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModulePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeNativeModuleInfo>>, bool>;

#[cfg(feature = "v8")]
pub type PairCachedStackFrameKeyHashValueTypeHashNodePtrHashIteratorHashMapIterator =
    pair<__hash_map_iterator<HashIteratorCachedStackFrameKey>, bool>;

pub type PairPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator_4 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizeVoid_2>>, bool>;

#[cfg(feature = "v8")]
pub type PairPtrHashValueTypeHashNodePtrHashIteratorHashMapIterator_5 =
    pair<__hash_map_iterator<__hash_iterator<*mut HashNodeSerializerReference>>, bool>;

#[cfg(feature = "unittests")]
pub type PairAstRawStringPtrValueTypeTreeConstIteratorMapConstIterator = pair<
    __map_const_iterator<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2>,
    __map_const_iterator<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2>,
>;

#[cfg(feature = "benchmarks")]
pub type PairWrapperTypeInfoPtrValueTypeTreeIteratorMapIterator =
    pair<__map_iterator<TreeIteratorObjectTemplate>, bool>;

pub type PairStringValueTypeTreeIteratorMapIteratorString =
    pair<__map_iterator<TreeIteratorStringBasicStringConst>, bool>;

#[cfg(feature = "v8")]
pub type PairStrValueTypeTreeIteratorMapIterator = pair<__map_iterator<TreeIteratorPageMemoryRegion>, bool>;

#[cfg(feature = "v8")]
pub type PairAstRawStringPtrValueTypeTreeIteratorMapIteratorSourceTextModuleDescriptorEntry =
    pair<__map_iterator<TreeIteratorSourceTextModuleDescriptorEntry>, bool>;

#[cfg(feature = "v8")]
pub type PairAstRawStringPtrValueTypeTreeIteratorMapIteratorAstRawString =
    pair<__map_iterator<TreeIteratorAstRawString>, bool>;

#[cfg(feature = "v8")]
pub type PairAstRawStringPtrValueTypeTreeIteratorMapIteratorSourceTextModuleDescriptorEntry_2 =
    pair<__map_iterator<TreeIteratorSourceTextModuleDescriptorEntry_2>, bool>;

pub type PairVoidPtrPtrValueTypeTreeIteratorMapIterator = pair<__map_iterator<TreeIteratorU8Ptr>, bool>;

#[cfg(feature = "cctest")]
pub type PairVoidPtrValueTypeTreeIteratorMapIteratorCodeEventEntry =
    pair<__map_iterator<TreeIteratorCodeEventEntry>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeTreeIteratorMapIteratorOsrScopeState = pair<__map_iterator<TreeIteratorOsrScopeState>, bool>;

pub type PairI32ValueTypeTreeIteratorMapIteratorI32 = pair<__map_iterator<TreeIteratorI32I32ValueType>, bool>;

pub type PairI32ValueTypeTreeIteratorMapIteratorU32 = pair<__map_iterator<TreeIteratorU32I32>, bool>;

pub type PairI32ValueTypeTreeIteratorMapIteratorUsize = pair<__map_iterator<TreeIteratorUsizeI32>, bool>;

#[cfg(feature = "unittests")]
pub type PairI32ValueTypeTreeIteratorMapIteratorI32MoveOnlyType =
    pair<__map_iterator<TreeIteratorI32MoveOnlyType>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeTreeIteratorMapIteratorCaseClause = pair<__map_iterator<TreeIteratorCaseClause>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeTreeIteratorMapIteratorBasicBlock = pair<__map_iterator<TreeIteratorBasicBlock>, bool>;

#[cfg(feature = "unittests")]
pub type PairI32ValueTypeTreeIteratorMapIteratorConstant = pair<__map_iterator<TreeIteratorConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeTreeIteratorMapIteratorNode = pair<__map_iterator<TreeIteratorNodePtrPersistentMapI32>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeTreeIteratorMapIteratorPhiMapValue = pair<__map_iterator<TreeIteratorPhiMapValue>, bool>;

#[cfg(feature = "unittests")]
pub type PairI32ValueTypeTreeIteratorMapIteratorBlock = pair<__map_iterator<TreeIteratorBlock_2>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeTreeIteratorMapIteratorContextScopeInfo =
    pair<__map_iterator<TreeIteratorContextScopeInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeTreeIteratorMapIteratorInt32Constant = pair<__map_iterator<TreeIteratorInt32Constant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeTreeIteratorMapIteratorSmiConstant = pair<__map_iterator<TreeIteratorSmiConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeTreeIteratorMapIteratorTaggedIndexConstant =
    pair<__map_iterator<TreeIteratorTaggedIndexConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairIsizeValueTypeTreeIteratorMapIteratorProtocolPromiseHandler =
    pair<__map_iterator<TreeIteratorProtocolPromiseHandler>, bool>;

#[cfg(feature = "v8")]
pub type PairIsizeValueTypeTreeIteratorMapIteratorIntPtrConstant =
    pair<__map_iterator<TreeIteratorIntPtrConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32PairValueTypeTreeIteratorMapIterator = pair<__map_iterator<TreeIteratorF64_2>, bool>;

pub type PairIsizePairValueTypeTreeIteratorMapIterator = pair<__map_iterator<TreeIteratorI32Isize>, bool>;

#[cfg(feature = "shell")]
pub type PairStringPairValueTypeTreeIteratorMapIteratorModule =
    pair<__map_iterator<TreeIteratorModuleStringPairValueType>, bool>;

#[cfg(feature = "shell")]
pub type PairStringPairValueTypeTreeIteratorMapIteratorObject = pair<__map_iterator<TreeIteratorObject>, bool>;

pub type PairUsizePairValueTypeTreeIteratorMapIterator = pair<__map_iterator<TreeIteratorBoolUsizePairValueType>, bool>;

#[cfg(feature = "v8")]
pub type PairNodePtrPairValueTypeTreeIteratorMapIteratorBranchCondition =
    pair<__map_iterator<TreeIteratorBranchCondition>, bool>;

#[cfg(feature = "v8")]
pub type PairNodePtrPairValueTypeTreeIteratorMapIteratorNodeWithType =
    pair<__map_iterator<TreeIteratorNodeWithType>, bool>;

#[cfg(feature = "v8")]
pub type PairParallelMovePtrPairValueTypeTreeIteratorMapIterator =
    pair<__map_iterator<TreeIteratorInstructionOperand>, bool>;

#[cfg(feature = "shell")]
pub type PairWorkerSharedPtrValueTypeTreeIteratorMapIterator =
    pair<__map_iterator<TreeIteratorContextGlobalPair>, bool>;

#[cfg(feature = "cctest")]
pub type PairStringValueTypeTreeIteratorMapIteratorCcTest = pair<__map_iterator<TreeIteratorCcTest>, bool>;

#[cfg(feature = "benchmarks")]
pub type PairStringValueTypeTreeIteratorMapIteratorCounterStat = pair<__map_iterator<TreeIteratorCounterStat>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeTreeIteratorMapIteratorValue = pair<__map_iterator<TreeIteratorValue>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeTreeIteratorMapIteratorJsonObject = pair<__map_iterator<TreeIteratorJsonObject>, bool>;

pub type PairStringValueTypeTreeIteratorMapIteratorI32 = pair<__map_iterator<TreeIteratorI32String>, bool>;

#[cfg(feature = "redline")]
pub type PairStringValueTypeTreeIteratorMapIteratorSelectorRegistryEntry =
    pair<__map_iterator<TreeIteratorSelectorRegistryEntry>, bool>;

#[cfg(feature = "redline")]
pub type PairStringValueTypeTreeIteratorMapIteratorSelectorRegistryEntry_2 =
    pair<__map_iterator<TreeIteratorSelectorRegistryEntry_2>, bool>;

#[cfg(feature = "redline")]
pub type PairStringValueTypeTreeIteratorMapIteratorSelectorRegistryEntry_3 =
    pair<__map_iterator<TreeIteratorSelectorRegistryEntry_3>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeTreeIteratorMapIteratorAnnotationParameter =
    pair<__map_iterator<TreeIteratorAnnotationParameter>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeTreeIteratorMapIteratorCalendar = pair<__map_iterator<TreeIteratorCalendar>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeTreeIteratorMapIteratorDateTimePatternGenerator =
    pair<__map_iterator<TreeIteratorDateTimePatternGenerator>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeTreeIteratorMapIteratorSimpleDateFormat =
    pair<__map_iterator<TreeIteratorSimpleDateFormat>, bool>;

#[cfg(feature = "testing")]
pub type PairStringValueTypeTreeIteratorMapIteratorTypeParameterizedTestSuiteInfo =
    pair<__map_iterator<TreeIteratorTypeParameterizedTestSuiteInfo>, bool>;

pub type PairStringValueTypeTreeIteratorMapIteratorUsize = pair<__map_iterator<TreeIteratorUsizeString>, bool>;

pub type PairStringValueTypeTreeIteratorMapIteratorExportSnapshot =
    pair<__map_iterator<TreeIteratorExportSnapshot>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeTreeIteratorMapIteratorModule =
    pair<__map_iterator<TreeIteratorModuleStringValueType>, bool>;

pub type PairStringValueTypeTreeIteratorMapIteratorTimeTicks = pair<__map_iterator<TreeIteratorTimeTicks>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeTreeIteratorMapIteratorOrderedStats = pair<__map_iterator<TreeIteratorOrderedStats>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeTreeIteratorMapIteratorPhaseStats = pair<__map_iterator<TreeIteratorPhaseStats>, bool>;

#[cfg(feature = "cctest")]
pub type PairStringValueTypeTreeIteratorMapIteratorSymbolInfo = pair<__map_iterator<TreeIteratorSymbolInfo>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeTreeIteratorMapIteratorCapturedOperation =
    pair<__map_iterator<TreeIteratorCapturedOperation>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeTreeIteratorMapIteratorBitFieldStructDeclaration =
    pair<__map_iterator<TreeIteratorBitFieldStructDeclaration>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeTreeIteratorMapIteratorLocalValue = pair<__map_iterator<TreeIteratorLocalValue>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeTreeIteratorMapIteratorSourceId = pair<__map_iterator<TreeIteratorSourceIdString>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeTreeIteratorMapIteratorSourcePosition =
    pair<__map_iterator<TreeIteratorSourcePosition>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeTreeIteratorMapIteratorJsonValue = pair<__map_iterator<TreeIteratorJsonValue>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeTreeIteratorMapIteratorCanonicalTypeIndex =
    pair<__map_iterator<TreeIteratorCanonicalTypeIndex>, bool>;

#[cfg(feature = "v8")]
pub type PairSlotKind = pair<__map_iterator<TreeIteratorI32SlotKind>, bool>;

pub type PairU8ValueTypeTreeIteratorMapIterator = pair<__map_iterator<TreeIteratorU8>, bool>;

pub type PairU32ValueTypeTreeIteratorMapIteratorBool = pair<__map_iterator<TreeIteratorBoolU32>, bool>;

pub type PairU32ValueTypeTreeIteratorMapIteratorI32 = pair<__map_iterator<TreeIteratorI32U32>, bool>;

pub type PairU32ValueTypeTreeIteratorMapIteratorI8 = pair<__map_iterator<TreeIteratorI8UniqueArrayVector>, bool>;

pub type PairU32ValueTypeTreeIteratorMapIteratorU32 = pair<__map_iterator<TreeIteratorU32U32>, bool>;

pub type PairU32ValueTypeTreeIteratorMapIteratorU32ValueType =
    pair<__map_iterator<TreeIteratorU32U32>, __map_iterator<TreeIteratorU32U32>>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeTreeIteratorMapIteratorInliningTree = pair<__map_iterator<TreeIteratorInliningTree>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeTreeIteratorMapIteratorNode = pair<__map_iterator<TreeIteratorNodePtrPersistentMapU32>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeTreeIteratorMapIteratorUint32Constant = pair<__map_iterator<TreeIteratorUint32Constant>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeTreeIteratorMapIteratorMovableLabel = pair<__map_iterator<TreeIteratorMovableLabel>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeTreeIteratorMapIteratorNameMap = pair<__map_iterator<TreeIteratorNameMap>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeTreeIteratorMapIteratorCompilationPriority =
    pair<__map_iterator<TreeIteratorCompilationPriority>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeTreeIteratorMapIteratorWireBytesRef = pair<__map_iterator<TreeIteratorWireBytesRef>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeTreeIteratorMapIteratorUsizePair = pair<__map_iterator<TreeIteratorUsizePairUsize>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeTreeIteratorMapIteratorAllocationNode =
    pair<__map_iterator<TreeIteratorAllocationNode>, bool>;

pub type PairUsizeValueTypeTreeIteratorMapIteratorUsize = pair<__map_iterator<TreeIteratorUsizeUsize>, bool>;

#[cfg(feature = "unittests")]
pub type PairUsizeValueTypeTreeIteratorMapIteratorUsizeMoveOnlyType =
    pair<__map_iterator<TreeIteratorUsizeMoveOnlyType>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeTreeIteratorMapIteratorRangeStack = pair<__map_iterator<TreeIteratorRangeStack>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeTreeIteratorMapIteratorUsizeValueType =
    pair<__map_iterator<TreeIteratorCodeEntryMapInfo>, __map_iterator<TreeIteratorCodeEntryMapInfo>>;

pub type PairUsizeValueTypeTreeIteratorMapIteratorJitAllocation = pair<__map_iterator<TreeIteratorJitAllocation>, bool>;

pub type PairUsizeValueTypeTreeIteratorMapIteratorJitPage = pair<__map_iterator<TreeIteratorJitPage>, bool>;

pub type PairUsizeValueTypeTreeIteratorMapIteratorWasmCodePointer =
    pair<__map_iterator<TreeIteratorWasmCodePointer>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeTreeIteratorMapIteratorFloat64Constant =
    pair<__map_iterator<TreeIteratorFloat64Constant>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeTreeIteratorMapIteratorHeapConstant =
    pair<__map_iterator<TreeIteratorHeapConstantUsize>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeTreeIteratorMapIteratorHoleyFloat64Constant =
    pair<__map_iterator<TreeIteratorHoleyFloat64Constant>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolatePtrValueTypeTreeIteratorMapIteratorDefaultForegroundTaskRunner =
    pair<__map_iterator<TreeIteratorDefaultForegroundTaskRunner>, bool>;

#[cfg(feature = "v8")]
pub type PairU32VectorValueTypeTreeIteratorMapIterator = pair<__map_iterator<TreeIteratorTree>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolatePtrValueTypeTreeIteratorMapIteratorHeadAndTail =
    pair<__map_iterator<TreeIteratorHeadAndTailIsolate>, bool>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationI32 = pair<__map_iterator<TreeIteratorI32MachineRepresentation>, bool>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationAllocatedOperand = pair<__map_iterator<TreeIteratorAllocatedOperandVector>, bool>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationConstantOperand = pair<__map_iterator<TreeIteratorConstantOperand>, bool>;

#[cfg(feature = "v8")]
pub type PairRootIndex = pair<__map_iterator<TreeIteratorRootConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairSmi = pair<__map_iterator<TreeIteratorU32Smi>, bool>;

#[cfg(feature = "v8")]
pub type PairZone = pair<__map_iterator<TreeIteratorUsizeZone>, bool>;

#[cfg(feature = "v8")]
pub type PairZoneObject = pair<__map_iterator<TreeIteratorAstNodeSourceRanges>, bool>;

#[cfg(feature = "v8")]
pub type PairMoveKeyMigrateMovesDummy = pair<__map_iterator<TreeIteratorMigrateMovesDummy>, bool>;

#[cfg(feature = "v8")]
pub type PairMoveKeyUsize = pair<__map_iterator<TreeIteratorUsizeMoveKey>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectRefHeapConstant = pair<__map_iterator<TreeIteratorHeapConstantHeapObjectRef>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectRefTrustedConstant = pair<__map_iterator<TreeIteratorTrustedConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandPtrValueTypeTreeIteratorMapIterator =
    pair<__map_iterator<TreeIteratorUsePosition>, bool>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandValueTypeTreeIteratorMapIteratorI32 =
    pair<__map_iterator<TreeIteratorI32InstructionOperand>, bool>;

#[cfg(feature = "unittests")]
pub type PairInstructionOperandValueTypeTreeIteratorMapIteratorMachineRepresentation =
    pair<__map_iterator<TreeIteratorMachineRepresentation>, bool>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandValueTypeTreeIteratorMapIteratorAssessment =
    pair<__map_iterator<TreeIteratorAssessment>, bool>;

#[cfg(feature = "v8")]
pub type PairMapRefValueTypeTreeIteratorMapIterator = pair<__map_iterator<TreeIteratorMapRefZoneVector>, bool>;

#[cfg(feature = "v8")]
pub type PairNodePtrValueTypeTreeIteratorMapIteratorMapRef =
    pair<__map_iterator<TreeIteratorMapRefZoneCompactSet>, bool>;

#[cfg(feature = "v8")]
pub type PairNodePtrValueTypeTreeIteratorMapIteratorNodePtrZoneVector =
    pair<__map_iterator<TreeIteratorNodePtrZoneVector>, bool>;

#[cfg(feature = "v8")]
pub type PairNodePtrValueTypeTreeIteratorMapIteratorFieldInfo = pair<__map_iterator<TreeIteratorFieldInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairNodePtrValueTypeTreeIteratorMapIteratorFieldInfo_2 = pair<__map_iterator<TreeIteratorFieldInfo_2>, bool>;

#[cfg(feature = "v8")]
pub type PairNodePtrValueTypeTreeIteratorMapIteratorNodePtrPersistentMap =
    pair<__map_iterator<TreeIteratorNodePtrPersistentMapNode>, bool>;

#[cfg(feature = "v8")]
pub type PairNodePtrValueTypeTreeIteratorMapIteratorFieldOrElementValue =
    pair<__map_iterator<TreeIteratorFieldOrElementValue>, bool>;

#[cfg(feature = "v8")]
pub type PairRpoNumberValueTypeTreeIteratorMapIterator = pair<__map_iterator<TreeIteratorDelayedAssessments>, bool>;

#[cfg(feature = "v8")]
pub type PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy =
    pair<__map_iterator<TreeIteratorChooseOneOfTwoPredecessorStatesDummy>, bool>;

#[cfg(feature = "v8")]
pub type PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote =
    pair<__map_iterator<TreeIteratorComputeStateFromManyPredecessorsVote>, bool>;

#[cfg(feature = "v8")]
pub type PairTopLevelLiveRangeI32 = pair<__map_iterator<TreeIteratorI32TopLevelLiveRange>, bool>;

#[cfg(feature = "v8")]
pub type PairTopLevelLiveRangeAllocatedOperand = pair<__map_iterator<TreeIteratorAllocatedOperandPtr>, bool>;

#[cfg(feature = "v8")]
pub type PairVariable = pair<__map_iterator<TreeIteratorNodePtrVariable>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexValueTypeTreeIteratorMapIteratorUsize = pair<__map_iterator<TreeIteratorUsizeOpIndex>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexValueTypeTreeIteratorMapIteratorOpIndex = pair<__map_iterator<TreeIteratorOpIndex>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationPtrValueTypeTreeIteratorMapIterator =
    pair<__map_iterator<TreeIteratorInlinedAllocation>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrValueTypeTreeIteratorMapIteratorBoundsCheckInfo =
    pair<__map_iterator<TreeIteratorBoundsCheckInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrValueTypeTreeIteratorMapIteratorNodeUse = pair<__map_iterator<TreeIteratorNodeUse>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrValueTypeTreeIteratorMapIteratorRange = pair<__map_iterator<TreeIteratorRange>, bool>;

#[cfg(feature = "v8")]
pub type PairCapturePtrValueTypeTreeIteratorMapIterator = pair<__map_iterator<TreeIteratorI32ZoneListPtr>, bool>;

#[cfg(feature = "torque_base")]
pub type PairInstanceTypeTree = pair<__map_iterator<TreeIteratorInstanceTypeTreeInstanceTypeTree>, bool>;

pub type PairDefinitionLocationValueTypeTreeIteratorMapIterator =
    pair<__map_iterator<TreeIteratorStringBasicStringDefinitionLocation>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModuleCacheKey = pair<__map_iterator<TreeIteratorNativeModule>, bool>;

#[cfg(feature = "v8")]
pub type PairString16ValueTypeTreeIteratorMapIterator = pair<__map_iterator<TreeIteratorLocation>, bool>;

#[cfg(feature = "v8")]
pub type PairVoidPtrValueTypeTreeIteratorMapIteratorHeadAndTail =
    pair<__map_iterator<TreeIteratorHeadAndTailVoid>, bool>;

pub type PairI8PtrWrapIter = pair<__wrap_iter<*mut i8>, __wrap_iter<*mut i8>>;

pub type PairStrWrapIter = pair<__wrap_iter<*const i8>, __wrap_iter<*const i8>>;

pub type PairI32PtrWrapIter = pair<__wrap_iter<*const i32>, __wrap_iter<*const i32>>;

pub type PairStrWrapIter_2 = pair<__wrap_iter<*const u8>, __wrap_iter<*const u8>>;

pub type PairU16PtrWrapIter = pair<__wrap_iter<*const u16>, __wrap_iter<*const u16>>;

#[cfg(feature = "torque_base")]
pub type PairExternMacroPtrPtrWrapIter =
    pair<__wrap_iter<*mut *const ExternMacro>, __wrap_iter<*mut *const ExternMacro>>;

pub type PairF64PtrWrapIter = pair<__wrap_iter<*mut f64>, __wrap_iter<*mut f64>>;

pub type PairF32PtrWrapIter = pair<__wrap_iter<*mut f32>, __wrap_iter<*mut f32>>;

pub type PairI32PtrWrapIter_2 = pair<__wrap_iter<*mut i32>, __wrap_iter<*mut i32>>;

pub type PairU8SpanPairPtrWrapIter = pair<__wrap_iter<*mut PairU8SpanU8>, __wrap_iter<*mut PairU8SpanU8>>;

#[cfg(feature = "v8")]
pub type PairU8SpanPairPtrWrapIter_2 =
    pair<__wrap_iter<*mut PairU8SpanDomainDispatcher>, __wrap_iter<*mut PairU8SpanDomainDispatcher>>;

pub type PairStringPtrWrapIter = pair<__wrap_iter<*mut basic_string<i8>>, __wrap_iter<*mut basic_string<i8>>>;

#[cfg(feature = "testing")]
pub type PairTestInfoPtrPtrWrapIter = pair<__wrap_iter<*mut *mut TestInfo>, __wrap_iter<*mut *mut TestInfo>>;

pub type PairU8PtrWrapIter = pair<__wrap_iter<*mut u8>, __wrap_iter<*mut u8>>;

pub type PairU32PtrWrapIter = pair<__wrap_iter<*mut u32>, __wrap_iter<*mut u32>>;

pub type PairUsizePtrWrapIter = pair<__wrap_iter<*mut usize>, __wrap_iter<*mut usize>>;

#[cfg(feature = "v8")]
pub type PairCaseInfoPtrWrapIter = pair<__wrap_iter<*mut CaseInfo>, __wrap_iter<*mut CaseInfo>>;

#[cfg(feature = "v8")]
pub type PairWasmExportPtrWrapIter = pair<__wrap_iter<*mut WasmExport>, __wrap_iter<*mut WasmExport>>;

pub type PairTask =
    pair<move_iterator<__wrap_iter<*mut UniquePtrTask>>, move_iterator<__wrap_iter<*mut UniquePtrTask>>>;

#[cfg(feature = "v8")]
pub type PairPooledVirtualMemory =
    pair<move_iterator<__wrap_iter<*mut PooledVirtualMemory>>, move_iterator<__wrap_iter<*mut PooledVirtualMemory>>>;

#[cfg(feature = "v8")]
pub type PairPooledPage =
    pair<move_iterator<__wrap_iter<*mut PooledPage>>, move_iterator<__wrap_iter<*mut PooledPage>>>;

#[cfg(feature = "v8")]
pub type PairDeserializationUnit =
    pair<move_iterator<__wrap_iter<*mut DeserializationUnit>>, move_iterator<__wrap_iter<*mut DeserializationUnit>>>;

#[cfg(feature = "v8")]
pub type PairUnpublishedWasmCode =
    pair<move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>, move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>>;

#[cfg(feature = "v8")]
pub type PairPendingAssessment =
    pair<*mut *mut pair<*const PendingAssessment, i32>, *mut *mut pair<*const PendingAssessment, i32>>;

pub type PairVoidPtrPairPtr = pair<*mut pair<*const rt::c_void, *const rt::c_void>, bool>;

pub type PairI32PairPtrBool = pair<*mut pair<i32, i32>, bool>;

pub type PairI32PairPtrI32_2 = pair<*mut pair<i32, usize>, *mut pair<i32, usize>>;

#[cfg(feature = "unittests")]
pub type PairI32PairPtrBool_2 = pair<*mut pair<i32, MockNodeInfo>, bool>;

#[cfg(feature = "unittests")]
pub type PairI32PairPtrBool_3 = pair<*mut pair<i32, KnaMapI32_4>, bool>;

#[cfg(feature = "v8")]
pub type PairI32PairPtrIsize = pair<*mut pair<i32, *mut maglev_ir::Node>, isize>;

#[cfg(feature = "v8")]
pub type PairI32PairPtrI32_3 = pair<*mut pair<i32, *mut maglev_ir::Node>, *mut pair<i32, *mut maglev_ir::Node>>;

#[cfg(feature = "v8")]
pub type PairI32PairPtrPtr = pair<*mut *mut pair<i32, V8StackTraceId>, *mut *mut pair<i32, V8StackTraceId>>;

#[cfg(feature = "redline")]
pub type PairBuilderSlotIsize = pair<*mut pair<BuilderSlot, *mut Statement>, isize>;

#[cfg(feature = "redline")]
pub type PairBuilderSlotBuilderSlot =
    pair<*mut pair<BuilderSlot, *mut Statement>, *mut pair<BuilderSlot, *mut Statement>>;

pub type PairU32PairPtrBool = pair<*mut pair<u32, u32>, bool>;

#[cfg(feature = "unittests")]
pub type PairU32PairPtrBool_2 = pair<*mut pair<u32, MockAvailableExpression>, bool>;

#[cfg(feature = "v8")]
pub type PairU32PairPtrBool_3 = pair<*mut pair<u32, AvailableExpression>, bool>;

pub type PairUsizePairPtrIsize = pair<*mut pair<usize, i32>, isize>;

pub type PairUsizePairPtrUsize_2 = pair<*mut pair<usize, i32>, *mut pair<usize, i32>>;

pub type PairUsizePairPtrBool = pair<*mut pair<usize, u32>, bool>;

pub type PairUsizePairPtrPtr = pair<*mut *mut pair<usize, usize>, *mut *mut pair<usize, usize>>;

pub type PairUsizePairPtrBool_2 = pair<*mut pair<usize, usize>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizePairPtrBool_3 = pair<*mut pair<usize, *mut NormalPage>, bool>;

#[cfg(feature = "v8")]
pub type PairInstanceTypePair = pair<pair<InstanceType, InstanceType>, pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type PairInstanceTypePairPtr = pair<*mut pair<InstanceType, MapRef>, *mut pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type PairPropertyKey = pair<*mut pair<PropertyKey, KnaMapValueNodePtrValueNodePtr>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrPairPtr = pair<*mut pair<*mut ValueNode, NodeInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrPairPtr_2 = pair<*mut pair<*mut ValueNode, *mut ValueNode>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrPair = pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>;

#[cfg(feature = "v8")]
pub type PairDefaultForegroundTaskRunnerNestabilityPairPtrPtr = pair<
    *mut *mut pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
    *mut *mut pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
>;

#[cfg(feature = "v8")]
pub type PairDefaultForegroundTaskRunnerNestabilityPairPtr = pair<
    *mut pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
    *mut pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
>;

#[cfg(feature = "torque_base")]
pub type PairExternMacroPtrPtrReverseIterator =
    pair<reverse_iterator<*mut *const ExternMacro>, reverse_iterator<*mut *const ExternMacro>>;

pub type PairU8SpanPairPtrReverseIterator =
    pair<reverse_iterator<*mut PairU8SpanU8>, reverse_iterator<*mut PairU8SpanU8>>;

#[cfg(feature = "v8")]
pub type PairU8SpanPairPtrReverseIterator_2 =
    pair<reverse_iterator<*mut PairU8SpanDomainDispatcher>, reverse_iterator<*mut PairU8SpanDomainDispatcher>>;

#[cfg(feature = "testing")]
pub type PairTestInfoPtrPtrReverseIterator =
    pair<reverse_iterator<*mut *mut TestInfo>, reverse_iterator<*mut *mut TestInfo>>;

pub type PairU32PtrReverseIterator = pair<reverse_iterator<*mut u32>, reverse_iterator<*mut u32>>;

#[cfg(feature = "v8")]
pub type PairCaseInfoPtrReverseIterator = pair<reverse_iterator<*mut CaseInfo>, reverse_iterator<*mut CaseInfo>>;

#[cfg(feature = "v8")]
pub type PairSwitchOpCase = pair<reverse_iterator<*mut SwitchOpCase>, reverse_iterator<*mut SwitchOpCase>>;

#[cfg(feature = "v8")]
pub type PairTree = pair<reverse_iterator<*mut *mut Tree>, reverse_iterator<*mut *mut Tree>>;

#[cfg(feature = "v8")]
pub type PairWasmExportPtrReverseIterator = pair<reverse_iterator<*mut WasmExport>, reverse_iterator<*mut WasmExport>>;

#[cfg(feature = "v8")]
pub type PairTaskRunnerSharedPtr = pair<shared_ptr<v8_platform::TaskRunner>, UniquePtrLogCodesTask>;

#[cfg(feature = "v8")]
pub type PairNativeModuleSharedPtr = pair<shared_ptr<NativeModule>, bool>;

#[cfg(feature = "v8")]
pub type PairStackFrame_2 = pair<*mut shared_ptr<StackFrame>, *mut shared_ptr<StackFrame>>;

pub type PairU8SpanU8 = pair<span<u8, *const u8>, span<u8, *const u8>>;

#[cfg(feature = "unittests")]
pub type PairU8SpanTestObject = pair<span<u8, *const u8>, UniquePtrTestObject>;

#[cfg(feature = "v8")]
pub type PairU8SpanDomainDispatcher = pair<span<u8, *const u8>, UniquePtrDomainDispatcher>;

pub type PairU8SpanMember = pair<span<u8, *const u8>, rt::MemberFn>;

pub type PairStringPtrPtr = pair<*mut *mut basic_string<i8>, *mut *mut basic_string<i8>>;

pub type PairStringPtrBool = pair<*mut basic_string<i8>, bool>;

pub type PairStringPtrString_2 = pair<*mut basic_string<i8>, *mut basic_string<i8>>;

pub type PairStringBasicStringIsize = pair<basic_string<i8>, isize>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringRegexp = pair<basic_string<i8>, *mut Regexp>;

pub type PairStringBasicStringJsonValue = pair<basic_string<i8>, json_parser::JsonValue>;

#[cfg(feature = "debug_helper")]
pub type PairStringBasicStringObjectProperty = pair<basic_string<i8>, VectorObjectPropertyUniquePtrAllocator>;

#[cfg(feature = "shell")]
pub type PairStringBasicStringModuleType = pair<basic_string<i8>, ModuleType>;

#[cfg(feature = "shell")]
pub type PairStringBasicStringScriptType = pair<basic_string<i8>, ScriptType>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringByteSize = pair<basic_string<i8>, StrongAlias<ByteSizeTag, usize>>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringObject = pair<basic_string<i8>, Handle<Object>>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringSmi = pair<basic_string<i8>, Handle<Smi>>;

pub type PairStringViewPtrBool = pair<*mut basic_string_view<i8, CharTraitsI8>, bool>;

pub type PairStringViewPtrStringView_2 =
    pair<*mut basic_string_view<i8, CharTraitsI8>, *mut basic_string_view<i8, CharTraitsI8>>;

pub type PairStringViewBasicStringViewBool = pair<basic_string_view<i8, CharTraitsI8>, bool>;

pub type PairStringViewBasicStringViewStr = pair<basic_string_view<i8, CharTraitsI8>, *const i8>;

#[cfg(feature = "redline")]
pub type PairStringViewBasicStringViewExpression = pair<basic_string_view<i8, CharTraitsI8>, *mut Expression>;

pub type PairStringViewBasicStringViewStringView =
    pair<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>;

pub type PairStringViewBasicStringViewSectionCode = pair<basic_string_view<i8, CharTraitsI8>, SectionCode>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrTuplePtr = pair<*mut tuple_2<*mut ValueNode, i32>, *mut tuple_2<*mut ValueNode, i32>>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrTuple = pair<tuple_2<*mut ValueNode, i32>, *mut ValueNode>;

#[cfg(feature = "v8")]
pub type PairSandboxChars = pair<unique_ptr<u8, SandboxFreeDeleter>, u32>;

#[cfg(feature = "v8")]
pub type PairBackingStoreUniquePtr = pair<UniquePtrBackingStore_2, optional<MessageTemplate>>;

impl<T: Copy, _T2: Copy> pair<unique_ptr<T, default_delete<T>>, _T2> {
    #[inline]
    pub unsafe fn destroy_13(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        unique_ptr::<T, default_delete<T>>::destroy_2::<()>(&raw mut (*this).first);
    }
}

#[cfg(feature = "unittests")]
pub type PairStringHasSubstrMatcherPolymorphicMatcher = pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>;

#[cfg(feature = "v8")]
pub type PairU32MachineType = pair<u32, *const ZoneVector<MachineType>>;

#[cfg(feature = "v8")]
pub type PairU32CallTargetVector = pair<u32, SmallVector<CallTarget, 4>>;

#[cfg(feature = "v8")]
pub type PairU32UnresolvedForwardRef = pair<u32, UnresolvedForwardRef<Isolate>>;

#[cfg(feature = "v8")]
pub type PairU32UnresolvedForwardRef_2 = pair<u32, UnresolvedForwardRef<LocalIsolate>>;

pub type PairFn = pair<Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>, *mut rt::c_void>;

#[cfg(feature = "v8")]
pub type PairUsize = pair<usize, btree_iterator<*mut PairU32ConstU8, *mut btree_node>>;

#[cfg(feature = "v8")]
pub type PairFn_2 = pair<
    Option<unsafe fn(*mut v8_isolate::Isolate, *const Local<v8_value::Value>, u16, *mut rt::c_void) -> u8>,
    *mut rt::c_void,
>;

#[cfg(feature = "testing")]
pub type PairContextGlobalPtr = pair<*mut Global<Context>, *mut Global<Context>>;

#[cfg(feature = "v8")]
pub type PairContextGlobalStr = pair<Global<Context>, *const i8>;

#[cfg(feature = "shell")]
pub type PairContextGlobalFunction = pair<Global<Context>, Global<Function>>;

#[cfg(feature = "shell")]
pub type PairFunction = pair<Global<Function>, Global<Context>>;

#[cfg(feature = "shell")]
pub type PairStringGlobal = pair<Global<v8_primitive::String>, Global<Module>>;

#[cfg(feature = "v8")]
pub type PairIsolatePtr = pair<*mut v8_isolate::Isolate, shared_ptr<DefaultForegroundTaskRunner>>;

#[cfg(feature = "shell")]
pub type PairContextLocal = pair<Local<Context>, Local<Function>>;

#[cfg(feature = "unittests")]
pub type PairPromise = pair<Local<Promise>, shared_ptr<WasmStreaming>>;

#[cfg(feature = "v8")]
pub type PairModuleLocalVector = pair<LocalVector<Module>, LocalVector<Message>>;

#[cfg(feature = "unittests")]
pub type PairValuePersistentPtr = pair<*mut Persistent<v8_value::Value>, i32>;

#[cfg(feature = "shell")]
pub type PairTaskRunnerPtrConst = pair<*mut v8_platform::TaskRunner, weak_ptr<DelayedTaskRunner>>;

#[cfg(feature = "v8")]
pub type PairJSDispatchHandleStrongAlias = pair<StrongAlias<JSDispatchHandleAliasTag, u32>, u16>;

#[cfg(feature = "v8")]
pub type PairU8VectorPtr = pair<*mut ConstVector<u8>, *mut ConstVector<u8>>;

#[cfg(feature = "v8")]
pub type PairU8Vector = pair<Vector<u8>, JumpTablesRef>;

#[cfg(feature = "v8")]
pub type PairJSObjectDirectHandle = pair<DirectHandle<JSObject>, Builtin>;

#[cfg(feature = "v8")]
pub type PairMapDirectHandle = pair<DirectHandle<Map>, MaybeObjectDirectHandle>;

#[cfg(feature = "v8")]
pub type PairStringDirectHandleF64 = pair<DirectHandle<String>, *mut f64>;

#[cfg(feature = "v8")]
pub type PairStringDirectHandleMap = pair<DirectHandle<String>, DirectHandle<Map>>;

#[cfg(feature = "unittests")]
pub type PairStringDirectHandleString = pair<DirectHandle<String>, MaybeDirectHandle<String>>;

#[cfg(feature = "v8")]
pub type PairSourceTextModuleDirectHandleVector =
    pair<DirectHandleVector<SourceTextModule>, DirectHandleVector<JSMessageObject>>;

#[cfg(feature = "v8")]
pub type PairAccessorPair = pair<Handle<AccessorPair>, Handle<NativeContext>>;

#[cfg(feature = "unittests")]
pub type PairFixedArray = pair<*mut Handle<FixedArray>, *mut Handle<FixedArray>>;

#[cfg(feature = "v8")]
pub type PairJSFunctionHandleStringDirectHandle = pair<Handle<JSFunction>, DirectHandle<String>>;

#[cfg(feature = "v8")]
pub type PairJSFunctionHandleStringHandle = pair<Handle<JSFunction>, Handle<String>>;

#[cfg(feature = "v8")]
pub type PairSourceTextModuleInStateHandlePtrPtr = pair<
    *mut *mut Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>,
    *mut *mut Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>,
>;

#[cfg(feature = "unittests")]
pub type PairObjectHandlePtr = pair<*mut Handle<Object>, i32>;

#[cfg(feature = "v8")]
pub type PairObjectHandleFixedArray = pair<Handle<Object>, Handle<FixedArray>>;

#[cfg(feature = "v8")]
pub type PairObjectHandleObject = pair<Handle<Object>, Handle<Object>>;

#[cfg(feature = "v8")]
pub type PairObjectHandleObjectTwoHashTable = pair<Handle<Object>, Handle<ObjectTwoHashTable>>;

#[cfg(feature = "unittests")]
pub type PairObjectHandleLiteralFlag = pair<Handle<Object>, LiteralFlag>;

#[cfg(feature = "v8")]
pub type PairSharedFunctionInfoHandle = pair<Handle<SharedFunctionInfo>, Handle<AbstractCode>>;

#[cfg(feature = "v8")]
pub type PairStringHandlePtr = pair<*mut Handle<String>, bool>;

#[cfg(feature = "v8")]
pub type PairStringHandleCell = pair<Handle<String>, Handle<Cell>>;

#[cfg(feature = "v8")]
pub type PairStringHandleMap = pair<Handle<String>, Handle<Map>>;

#[cfg(feature = "unittests")]
pub type PairStringHandleString = pair<Handle<String>, MaybeHandle<String>>;

#[cfg(feature = "v8")]
pub type PairTrustedObject = pair<*mut *mut Handle<TrustedObject>, *mut *mut Handle<TrustedObject>>;

#[cfg(feature = "v8")]
pub type PairLiteralClassLiteralProperty = pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>;

#[cfg(feature = "v8")]
pub type PairLiteralObjectLiteralProperty = pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeAtomRegExpData = pair<MachineType, TNode<AtomRegExpData>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeBigInt = pair<MachineType, TNode<BigInt>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeContext = pair<MachineType, TNode<contexts::Context>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeExternalOneByteString = pair<MachineType, TNode<ExternalOneByteString>>;

#[cfg(feature = "v8")]
pub type PairMachineTypeExternalReference = pair<MachineType, TNode<ExternalReference>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeExternalTwoByteString = pair<MachineType, TNode<ExternalTwoByteString>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeFixedArray = pair<MachineType, TNode<FixedArray>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeFixedDoubleArray = pair<MachineType, TNode<FixedDoubleArray>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeHeapObject = pair<MachineType, TNode<HeapObject>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeInt32T = pair<MachineType, TNode<Int32T>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeIntPtrT = pair<MachineType, TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeIrRegExpData = pair<MachineType, TNode<IrRegExpData>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeJSArray = pair<MachineType, TNode<JSArray>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeJSArrayBuffer = pair<MachineType, TNode<JSArrayBuffer>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeJSDate = pair<MachineType, TNode<JSDate>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeJSRegExp = pair<MachineType, TNode<JSRegExp>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeJSTypedArray = pair<MachineType, TNode<JSTypedArray>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeMap = pair<MachineType, TNode<Map>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeMicrotask = pair<MachineType, TNode<Microtask>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeNativeContext = pair<MachineType, TNode<NativeContext>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeObject = pair<MachineType, TNode<Object>>;

#[cfg(feature = "v8")]
pub type PairMachineTypeRawPtrT = pair<MachineType, TNode<RawPtrT>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeSharedFunctionInfo = pair<MachineType, TNode<SharedFunctionInfo>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeSmi = pair<MachineType, TNode<Smi>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeString = pair<MachineType, TNode<String>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeUint32T = pair<MachineType, TNode<Uint32T>>;

#[cfg(feature = "builtins")]
pub type PairMachineTypeUintPtrT = pair<MachineType, TNode<UintPtrT>>;

#[cfg(feature = "v8")]
pub type PairJSFunctionMaybeDirectHandle = pair<MaybeDirectHandle<JSFunction>, DirectHandle<String>>;

#[cfg(feature = "v8")]
pub type PairStringMaybeDirectHandle = pair<MaybeDirectHandle<String>, bool>;

#[cfg(feature = "v8")]
pub type PairCodeMaybeHandle = pair<MaybeHandle<Code>, BailoutReason>;

#[cfg(feature = "v8")]
pub type PairJSFunctionMaybeHandle = pair<MaybeHandle<JSFunction>, Handle<String>>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegmentFreelistHead =
    pair<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>, FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegmentCompactionResult =
    pair<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, CompactionResult>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegmentFreelistHead_2 = pair<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    FreelistHead<ExternalPointerTableEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegmentFreelistHead_3 =
    pair<SegmentedTableSegment<JSDispatchEntry, 536870912>, FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegmentFreelistHead_4 =
    pair<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>, FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegmentFreelistHead_5 = pair<
    SegmentedTableSegment<WasmCodePointerTableEntry, 134217728>,
    FreelistHead<WasmCodePointerTableEntry, 134217728>,
>;

#[cfg(feature = "builtins")]
pub type PairJSArrayTNode = pair<TNode<JSArray>, TNode<FixedArrayBase>>;

#[cfg(feature = "builtins")]
pub type PairJSFunctionTNode = pair<TNode<JSFunction>, TNode<JSFunction>>;

#[cfg(feature = "builtins")]
pub type PairObjectTNodeStr = pair<TNode<Object>, *const i8>;

#[cfg(feature = "builtins")]
pub type PairObjectTNodeBoolean = pair<TNode<Object>, TNode<Boolean>>;

#[cfg(feature = "builtins")]
pub type PairObjectTNodeObjectTNode = pair<TNode<Object>, TNode<Object>>;

#[cfg(feature = "builtins")]
pub type PairObjectTNodeObjectCheckedNode = pair<TNode<Object>, CodeAssemblerCheckedNode<Object, true>>;

#[cfg(feature = "builtins")]
pub type PairOrderedHashMap = pair<TNode<OrderedHashMap>, TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type PairOrderedHashSet = pair<TNode<OrderedHashSet>, TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type PairRawPtrT = pair<TNode<RawPtrT>, TNode<BoolT>>;

#[cfg(feature = "v8")]
pub type PairNumber = pair<TNodeNumber, TNode<Object>>;

#[cfg(feature = "v8")]
pub type PairCodeTagged = pair<Tagged<Code>, i32>;

#[cfg(feature = "v8")]
pub type PairContextTaggedPtr_2 = pair<*mut Tagged<contexts::Context>, *mut Tagged<contexts::Context>>;

#[cfg(feature = "v8")]
pub type PairGcSafeCode = pair<Tagged<GcSafeCode>, i32>;

#[cfg(feature = "v8")]
pub type PairHeapObjectTagged = pair<TaggedHeapObject, StrongAlias<HeapObjectSizeTag, u32>>;

#[cfg(feature = "v8")]
pub type PairMapTagged = pair<Tagged<Map>, StrongAlias<HeapObjectSizeTag, u32>>;

#[cfg(feature = "v8")]
pub type PairNativeContext = pair<*mut Tagged<NativeContext>, *mut Tagged<NativeContext>>;

#[cfg(feature = "v8")]
pub type PairScript = pair<Tagged<Script>, Tagged<SharedFunctionInfo>>;

#[cfg(feature = "v8")]
pub type PairSharedFunctionInfoTagged = pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>;

#[cfg(feature = "v8")]
pub type PairStringTaggedPtr = pair<*mut Tagged<String>, bool>;

#[cfg(feature = "v8")]
pub type PairStringTagged = pair<Tagged<String>, i32>;

#[cfg(feature = "v8")]
pub type PairJSObjectUnionTaggedPtr = pair<*mut TaggedUnion<UnionCppHeapExternalObject>, bool>;

#[cfg(feature = "v8")]
pub type PairF64UnalignedSlot = pair<UnalignedSlot<f64>, bool>;

#[cfg(feature = "v8")]
pub type PairF32UnalignedSlot = pair<UnalignedSlot<f32>, bool>;

#[cfg(feature = "v8")]
pub type PairI32UnalignedSlot = pair<UnalignedSlot<i32>, bool>;

#[cfg(feature = "v8")]
pub type PairIsizeUnalignedSlot = pair<UnalignedSlot<isize>, bool>;

#[cfg(feature = "v8")]
pub type PairI16UnalignedSlot = pair<UnalignedSlot<i16>, bool>;

#[cfg(feature = "v8")]
pub type PairI8UnalignedSlot = pair<UnalignedSlot<i8>, bool>;

#[cfg(feature = "v8")]
pub type PairU8UnalignedSlot = pair<UnalignedSlot<u8>, bool>;

#[cfg(feature = "v8")]
pub type PairU32UnalignedSlot = pair<UnalignedSlot<u32>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeUnalignedSlot = pair<UnalignedSlot<usize>, bool>;

#[cfg(feature = "v8")]
pub type PairU16UnalignedSlot = pair<UnalignedSlot<u16>, bool>;

#[cfg(feature = "v8")]
pub type PairNodePtr = pair<*mut Node, ZoneCompactSet<MapRef>>;

#[cfg(feature = "v8")]
pub type PairNodePtrFieldInfo = pair<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

#[cfg(feature = "v8")]
pub type PairNodePtrFieldOrElementValue = pair<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>>;

#[cfg(feature = "v8")]
pub type PairNodePtrConst = pair<*mut Node, ZoneVector<*mut Node>>;

#[cfg(feature = "unittests")]
pub type PairCanonicalShuffle16 = pair<CanonicalShuffle, array<u8, 16>>;

#[cfg(feature = "unittests")]
pub type PairCanonicalShuffle8 = pair<CanonicalShuffle, array<u8, 8>>;

#[cfg(feature = "v8")]
pub type PairOperationStateLiveness =
    pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>;

#[cfg(feature = "v8")]
pub type PairOpIndex = pair<OpIndex, V<WordWithBits<32>>>;

#[cfg(feature = "unittests")]
pub type PairSnapshotData = pair<
    *mut *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
    *mut *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_2 =
    pair<*mut *mut SnapshotTableSnapshotData<bool>, *mut *mut SnapshotTableSnapshotData<bool>>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_3 =
    pair<*mut *mut SnapshotTableSnapshotData<*const ValueNode>, *mut *mut SnapshotTableSnapshotData<*const ValueNode>>;

#[cfg(feature = "unittests")]
pub type PairSnapshotData_4 = pair<
    *mut *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "unittests")]
pub type PairSnapshotData_5 = pair<*mut *mut SnapshotTableSnapshotData<i32>, *mut *mut SnapshotTableSnapshotData<i32>>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_6 =
    pair<*mut *mut SnapshotTableSnapshotData<MapMaskAndOr>, *mut *mut SnapshotTableSnapshotData<MapMaskAndOr>>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_7 =
    pair<*mut *mut SnapshotTableSnapshotData<OpIndex, KeyData>, *mut *mut SnapshotTableSnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_8 = pair<
    *mut *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_9 = pair<
    *mut *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_10 = pair<
    *mut *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_11 =
    pair<*mut *mut SnapshotTableSnapshotData<Type>, *mut *mut SnapshotTableSnapshotData<Type>>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_12 =
    pair<*mut *mut SnapshotTableSnapshotData<*mut ValueNode>, *mut *mut SnapshotTableSnapshotData<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_13 = pair<
    *mut *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_14 =
    pair<*mut *mut SnapshotTableSnapshotData<ValueType>, *mut *mut SnapshotTableSnapshotData<ValueType>>;

#[cfg(feature = "unittests")]
pub type PairBoolSnapshotTableEntryPtrPtr =
    pair<*mut *mut SnapshotTableEntry<bool, TestBodyKeyData>, *mut *mut SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "v8")]
pub type PairBoolSnapshotTableEntryPtrPtr_2 =
    pair<*mut *mut SnapshotTableEntryNoKeyData<bool>, *mut *mut SnapshotTableEntryNoKeyData<bool>>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrSnapshotTableEntryPtrPtr = pair<
    *mut *mut SnapshotTableEntryNoKeyData<*const ValueNode>,
    *mut *mut SnapshotTableEntryNoKeyData<*const ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type PairI32SnapshotTableEntryPtrPtr = pair<
    *mut *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "unittests")]
pub type PairI32SnapshotTableEntryPtrPtr_2 =
    pair<*mut *mut SnapshotTableEntryNoKeyData<i32>, *mut *mut SnapshotTableEntryNoKeyData<i32>>;

#[cfg(feature = "v8")]
pub type PairMapMaskAndOr =
    pair<*mut *mut SnapshotTableEntryNoKeyData<MapMaskAndOr>, *mut *mut SnapshotTableEntryNoKeyData<MapMaskAndOr>>;

#[cfg(feature = "v8")]
pub type PairOpIndexSnapshotTableEntryPtrPtr =
    pair<*mut *mut SnapshotTableEntry<OpIndex, KeyData>, *mut *mut SnapshotTableEntry<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type PairOpIndexSnapshotTableEntryPtrPtr_2 =
    pair<*mut *mut SnapshotTableEntry<OpIndex, VariableData>, *mut *mut SnapshotTableEntry<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type PairOpIndexSnapshotTableEntryPtrPtr_3 = pair<
    *mut *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type PairStoreObservability = pair<
    *mut *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type PairTypeSnapshotTableEntryPtrPtr =
    pair<*mut *mut SnapshotTableEntryNoKeyData<Type>, *mut *mut SnapshotTableEntryNoKeyData<Type>>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrSnapshotTableEntryPtrPtr_2 =
    pair<*mut *mut SnapshotTableEntryNoKeyData<*mut ValueNode>, *mut *mut SnapshotTableEntryNoKeyData<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type PairValueNodePtrSnapshotTableEntryPtrPtr_3 = pair<
    *mut *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type PairValueType =
    pair<*mut *mut SnapshotTableEntryNoKeyData<ValueType>, *mut *mut SnapshotTableEntryNoKeyData<ValueType>>;

#[cfg(feature = "v8")]
pub type PairObjectVPtr = pair<*mut V<Object>, *mut V<Object>>;

#[cfg(feature = "v8")]
pub type PairNone = pair<*mut V<None_>, bool>;

#[cfg(feature = "v8")]
pub type PairWord32ExposedTrustedObject = pair<V<WordWithBits<32>>, V<ExposedTrustedObject>>;

#[cfg(feature = "v8")]
pub type PairWord32HeapObject = pair<V<WordWithBits<32>>, V<HeapObject>>;

#[cfg(feature = "v8")]
pub type PairWord64EffectHandler = pair<V<WordWithBits<64>>, Vector<EffectHandler>>;

#[cfg(feature = "v8")]
pub type PairWord64BoundsCheckResult = pair<V<WordWithBits<64>>, BoundsCheckResult>;

#[cfg(feature = "v8")]
pub type PairWord64Object = pair<V<WordWithBits<64>>, V<Object>>;

#[cfg(feature = "v8")]
pub type PairWord64Word64 = pair<V<WordWithBits<64>>, V<WordWithBits<64>>>;

#[cfg(feature = "v8")]
pub type PairBasicBlockPtr = pair<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type PairDeoptFramePtr = pair<*mut DeoptFrame, pair<bytecode_register::Register, i32>>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationPtrConst = pair<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>;

#[cfg(feature = "unittests")]
pub type PairKnaMapIterator = pair<KnaMapIterator<i32, i32>, bool>;

#[cfg(feature = "v8")]
pub type PairKnaMapIterator_2 = pair<KnaMapIterator<u32, AvailableExpression>, bool>;

#[cfg(feature = "v8")]
pub type PairKnaMapIterator_3 = pair<KnaMapIterator<PropertyKey, KnaMapValueNodePtrValueNodePtr>, bool>;

#[cfg(feature = "v8")]
pub type PairKnaMapIterator_4 = pair<KnaMapIterator<*mut ValueNode, NodeInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairKnaMapIterator_5 = pair<KnaMapIterator<*mut ValueNode, *mut ValueNode>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeBasePtr = pair<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type PairPhiPtr = pair<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type PairReduceResult = pair<ReduceResult, Vector<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type PairSubgraphBaseVariable = pair<
    *const *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    *const *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

#[cfg(feature = "v8")]
pub type PairCapturePtrConst = pair<*mut Capture, *mut ZoneList<i32>>;

#[cfg(feature = "torque_base")]
pub type PairLocalLabel = pair<*const *mut Binding<LocalLabel>, *const *mut Binding<LocalLabel>>;

#[cfg(feature = "torque_base")]
pub type PairGenericCallable = pair<*mut GenericCallable, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type PairCompilationPhase = pair<CompilationPhase, Vector<WasmCompilationUnit>>;

#[cfg(feature = "v8")]
pub type PairWasmModuleSignatureStorage = pair<WasmModuleSignatureStorage, *const Signature<ValueType>>;

#[cfg(feature = "unittests")]
pub type PairFn_3 = pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>;

#[cfg(feature = "v8")]
pub type PairFn_4 =
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>;

#[cfg(feature = "v8")]
pub type PairFn_5 = pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>;

#[cfg(feature = "v8")]
pub type PairVoidPtrConstAsyncStackTrace = pair<*mut rt::c_void, weak_ptr<AsyncStackTrace>>;

impl<_T1: Copy, _T2: Copy, T: Copy, const N: u32> Destroy<T, (), (), 0, 0, N> for pair<_T1, _T2>
where
    _T2: Destroy<T, (), (), 0, 0, N>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { pair::<_T1, _T2>::destroy::<T, N>(this) }
}

impl PairStringBasicStringConstStringBasicStringConst {
    #[inline]
    pub unsafe fn construct_copy_string(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, &raw const (*p1).first);

        <basic_string<i8>>::construct_copy(&raw mut (*this).second, &raw const (*p1).second);
    }

    #[inline]
    pub unsafe fn construct_with_u1_i8_i8<const N: usize, const M: usize>(
        this: *mut Self,
        __u1: *const [i8; N],
        __u2: *const [i8; M],
    ) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator<i8>));

        <basic_string<i8>>::construct_with_s(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn construct_with_u1_i8_i8_2<const N: usize, const M: usize>(
        this: *mut Self,
        __u1: *const [i8; N],
        __u2: *const [i8; M],
    ) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn construct_with_u1_str<const N: usize>(this: *mut Self, __u1: *const [i8; N], __u2: *mut *const i8) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(&raw mut (*this).second, *__u2, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn construct_with_u1_i8_string<T: Copy, const N: usize>(this: *mut Self, __u1: T, __u2: *const [i8; N])
    where
        basic_string<i8>: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <basic_string<i8> as ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            __u1,
        );

        <basic_string<i8>>::construct_with_s(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator<i8>));
    }
}

impl<_T1: Copy> pair<_T1, basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_copy_pair_2(this: *mut Self, p1: *const Self) {
        (*this).first = (*p1).first;
        <basic_string<i8>>::construct_copy(&raw mut (*this).second, &raw const (*p1).second);
    }
}

impl<_T2: Copy> pair<basic_string<i8>, _T2> {
    #[inline]
    pub unsafe fn construct_move_string_pair_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = (*p1).second;
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_string_pair_move_2(this: *mut Self, p1: *mut Self)
    where
        _T2: ConstructCopy<*mut _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, &raw const (*p1).first);

        <_T2 as ConstructCopy<*mut _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            &raw mut (*p1).second,
        );
    }

    #[inline]
    pub unsafe fn construct_move_string_pair_move_3(this: *mut Self, p1: *mut Self)
    where
        _T2: ConstructCopy<*mut _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, &raw const (*p1).first);
        <_T2 as ConstructCopy<*mut _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            &raw mut (*p1).second,
        );
    }

    #[inline]
    pub unsafe fn construct_with_t1_string(this: *mut Self, __t1: *const basic_string<i8>, __t2: *const _T2) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, __t1);
        (*this).second = *__t2;
    }

    #[inline]
    pub unsafe fn construct_with_u1_move_2(this: *mut Self, __u1: *const i8, __u2: *mut _T2) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, __u1, rt::zeroed!(allocator<i8>));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn construct_with_u1_string(this: *mut Self, __u1: *mut basic_string<i8>, __u2: *mut _T2)
    where
        _T2: ConstructCopy<*mut _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, __u1);
        <_T2 as ConstructCopy<*mut _T2, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).second,
            __u2,
        );
    }

    #[inline]
    pub unsafe fn construct_with_u1<const N: usize>(this: *mut Self, __u1: *const [i8; N], __u2: *mut _T2) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator<i8>));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn construct_from_pair_string(this: *mut Self, __p: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = (*__p).second;
    }

    #[inline]
    pub unsafe fn construct_with_pc_tuple_7<_Args10: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        __second_args: tuple_5,
    ) where
        basic_string<i8>: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: json_parser::Construct,
    {
        Self::construct_with_piecewise_construct_t_tuple_ref_7::<_Args10>(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_with_pc_tuple_8<_Args10: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        __second_args: tuple_5,
    ) where
        basic_string<i8>: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: json_parser::Construct,
    {
        Self::construct_with_piecewise_construct_t_tuple_ref_8::<_Args10>(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_with_pc_string_2(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const basic_string<i8>>,
        __second_args: tuple_5,
    ) where
        _T2: scope::New,
    {
        Self::construct_with_piecewise_construct_t_string_2(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn assign_string(this: *mut Self, __p: *const Self) -> *mut Self
    where
        _T2: modules_fuzztest::AssignMove<*const _T2, (), ()>,
    {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).first, &raw const (*__p).first);
        <_T2 as modules_fuzztest::AssignMove<*const _T2, (), ()>>::assign_move(
            &raw mut (*this).second,
            &raw const (*__p).second,
        );
        this
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple_ref_7<_Args10: Copy>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        basic_string<i8>: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: json_parser::Construct,
    {
        <basic_string<i8> as ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            get_0::<_Args10>(__first_args),
        );
        <_T2 as json_parser::Construct>::construct(&raw mut (*this).second);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple_ref_8<_Args10: Copy>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        basic_string<i8>: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        _T2: json_parser::Construct,
    {
        <basic_string<i8> as ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            get_0::<_Args10>(__first_args),
        );

        <_T2 as json_parser::Construct>::construct(&raw mut (*this).second);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_string_2(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const basic_string<i8>>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        _T2: scope::New,
    {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, get_0::<*const basic_string<i8>>(__first_args));

        (*this).second = <_T2 as scope::New>::new();
    }
}

impl<T: Copy> pair<basic_string<i8>, unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn construct_move_string_pair_move_4(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = unique_ptr::<T, default_delete<T>>::new_move(&raw mut (*p1).second);
    }
}

impl<T: Copy> pair<*const T, *const i8> {
    #[inline]
    pub unsafe fn new_check_pair_construction() -> Self {
        Self { first: std::ptr::null::<T>(), second: std::ptr::null::<i8>() }
    }
}

impl pair<usize, usize> {
    #[inline]
    pub unsafe fn new_check_pair_construction_2() -> Self { Self { first: 0, second: 0 } }
}

impl<T: Copy> pair<*mut T, usize> {
    #[inline]
    pub unsafe fn new_ptr___check_pair_construction() -> Self { Self { first: std::ptr::null_mut::<T>(), second: 0 } }
}

impl<_T1: Copy> pair<_T1, usize> {
    #[inline]
    pub unsafe fn with_u1_i32(__u1: _T1, __u2: i32) -> Self { Self { first: __u1, second: __u2 as usize } }

    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t_8(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const _T1>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_0_9(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_9(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*const _T1>(__first_args), second: 0 }
    }
}

impl<T: Copy, _T2: Copy> pair<*const T, _T2> {
    #[inline]
    pub unsafe fn with_u1_move_2<U: Copy>(__u1: *const U, __u2: _T2) -> Self {
        Self { first: __u1 as *const T, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_6<U: Copy>(__u1: *mut T, __u2: U) -> Self
    where
        _T2: modules_fuzztest::New<U, false, (), (), (), false>,
    {
        Self { first: __u1, second: <_T2 as modules_fuzztest::New<U, false, (), (), (), false>>::new(__u2) }
    }
}

impl<_T1: Copy, T: Copy> pair<_T1, *mut T> {
    #[inline]
    pub unsafe fn with_u1_ref_mutrtcvoid(__u1: _T1, __u2: *mut *mut rt::c_void) -> Self {
        Self { first: __u1, second: std::ptr::null_mut::<T>() }
    }

    #[inline]
    pub unsafe fn with_pc(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const _T1>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_0_5(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t_5(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut _T1>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_0_6(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn construct_with_pc_tuple_9<_Args10: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        __second_args: tuple_5,
    ) where
        _T1: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::construct_with_piecewise_construct_t_tuple_ref_9::<_Args10>(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn assign_move_pair_move_2(this: *mut Self, __p: *mut Self) -> *mut Self
    where
        _T1: modules_fuzztest::AssignMove<*mut _T1, (), ()>,
    {
        <_T1 as modules_fuzztest::AssignMove<*mut _T1, (), ()>>::assign_move(
            &raw mut (*this).first,
            &raw mut (*__p).first,
        );
        (*this).second = (*__p).second;
        this
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_5(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*const _T1>(__first_args), second: std::ptr::null_mut::<T>() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_6(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*mut _T1>(__first_args), second: std::ptr::null_mut::<T>() }
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple_ref_9<_Args10: Copy>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        _T1: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            get_0::<_Args10>(__first_args),
        );
        (*this).second = std::ptr::null_mut::<T>();
    }
}

#[cfg(feature = "unittests")]
impl PairStrObject {
    #[inline]
    pub unsafe fn with_u1_i8_2<const N: usize, T: Copy>(__u1: *const [i8; N], __u2: Handle<T>) -> Self {
        Self { first: __u1 as *const i8, second: Handle::<Object>::from_handle::<T>(__u2) }
    }
}

impl<T: Copy, U: Copy> pair<*const T, *mut U> {
    #[inline]
    pub unsafe fn with_u1_ptr(__u1: *mut T, __u2: *mut U) -> Self { Self { first: __u1, second: __u2 } }
}

impl<_T2: Copy> pair<u32, _T2> {
    #[inline]
    pub unsafe fn with_u1_i32_i32(__u1: i32, __u2: _T2) -> Self { Self { first: __u1 as u32, second: __u2 } }
}

#[cfg(feature = "v8")]
impl PairU32VectorConst {
    #[inline]
    pub unsafe fn with_u1_u32_vector(__u1: Vector<u32>, __u2: *mut Tree) -> Self {
        Self { first: __u1.to_u32_vector(), second: __u2 }
    }
}

impl<_T1: Copy> pair<_T1, u32> {
    #[inline]
    pub unsafe fn with_u1_4(__u1: _T1, __u2: i32) -> Self { Self { first: __u1, second: __u2 as u32 } }

    #[inline]
    pub unsafe fn from_pair(__p: pair<_T1, i32>) -> Self { Self { first: __p.first, second: __p.second as u32 } }

    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t_2(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const _T1>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t_6(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut _T1>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_0_7(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*const _T1>(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_7(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*mut _T1>(__first_args), second: 0 }
    }
}

#[cfg(feature = "v8")]
impl pair<*const Operation, DemandedBytes> {
    #[inline]
    pub unsafe fn with_u1_demanded_bytes(__u1: *const Simd128ShuffleOp, __u2: DemandedBytes) -> Self {
        Self { first: &raw const (*__u1).base.base.base, second: __u2 }
    }
}

#[cfg(feature = "v8")]
impl<_T1: Copy> pair<_T1, OpIndex> {
    #[inline]
    pub unsafe fn with_u1_any(__u1: _T1, __u2: V<Any>) -> Self { Self { first: __u1, second: __u2.base } }
}

#[cfg(feature = "unittests")]
impl PairStringBasicStringObject {
    #[inline]
    pub unsafe fn construct_with_u1_handle<T: Copy>(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *mut Handle<T>,
    ) {
        <basic_string<i8>>::construct_move(&raw mut (*this).first, __u1);
        (*this).second = Handle::<Object>::from_handle::<T>(*__u2);
    }
}

impl PairStringViewBasicStringViewConstI32 {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn with_u1_i8_2<const N: usize>(__u1: *const [i8; N], __u2: GenIntlOpsEnum) -> Self {
        Self { first: basic_string_view::<i8, CharTraitsI8>::from_s(__u1 as *const i8), second: __u2 as i32 }
    }
}

impl PairStringViewBasicStringViewStringView {
    #[inline]
    pub unsafe fn with_u1_i8_2<const N: usize, const M: usize>(__u1: *const [i8; N], __u2: *const [i8; M]) -> Self {
        Self {
            first: basic_string_view::<i8, CharTraitsI8>::from_s(__u1 as *const i8),
            second: basic_string_view::<i8, CharTraitsI8>::from_s(__u2 as *const i8),
        }
    }
}

impl<_T2: Copy> pair<usize, _T2> {
    #[inline]
    pub unsafe fn with_u1_i32_i32_ref(__u1: i32, __u2: _T2) -> Self { Self { first: __u1 as usize, second: __u2 } }
}

impl<_T1: Copy> pair<_T1, *const i8> {
    #[inline]
    pub unsafe fn with_u1_i8<const N: usize>(__u1: _T1, __u2: *const [i8; N]) -> Self {
        Self { first: __u1, second: __u2 as *const i8 }
    }
}

#[cfg(feature = "v8")]
impl pair<ParallelWorkItem, *mut MutablePage> {
    #[inline]
    pub unsafe fn with_u1_parallel_work_item<T: Copy>(__u1: ParallelWorkItem, __u2: *mut T) -> Self {
        Self { first: __u1, second: __u2 as *mut MutablePage }
    }
}

#[cfg(feature = "v8")]
impl pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    #[inline]
    pub unsafe fn with_u1_ptr_ref<T: Copy, U: Copy>(__u1: *mut T, __u2: *mut U) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: __u2 as *mut AstNodeSourceRanges }
    }
}

#[cfg(feature = "v8")]
impl<_T2: Copy> pair<OpIndex, _T2> {
    #[inline]
    pub unsafe fn with_u1_7<T: Copy>(__u1: V<T>, __u2: _T2) -> Self { Self { first: __u1.base, second: __u2 } }
}

impl<_T1: Copy> pair<_T1, _T1> {
    #[inline]
    pub unsafe fn with_u1_8(__u1: *mut _T1, __u2: *mut _T1) -> Self { Self { first: *__u1, second: *__u2 } }

    #[inline]
    pub unsafe fn from_pair_move_5<_U1: Copy>(__p: pair<_U1, _U1>) -> Self
    where
        _T1: hash_table::New<_U1>,
    {
        Self {
            first: <_T1 as hash_table::New<_U1>>::new(__p.first),
            second: <_T1 as hash_table::New<_U1>>::new(__p.second),
        }
    }
}

#[cfg(feature = "v8")]
impl PairWord64Word64 {
    #[inline]
    pub unsafe fn with_u1_word64<T: Copy>(
        __u1: *mut ScopedVar<WordWithBits<64>, T>,
        __u2: *mut ScopedVar<WordWithBits<64>, T>,
    ) -> Self
    where
        Var<WordWithBits<64>, T>: Get_2<WordWithBits<64>>,
    {
        Self {
            first: Var::<WordWithBits<64>, T>::to_word64_v(__u1 as *const Var<WordWithBits<64>, T>),
            second: Var::<WordWithBits<64>, T>::to_word64_v(__u2 as *const Var<WordWithBits<64>, T>),
        }
    }
}

#[cfg(feature = "v8")]
impl PairNodeBasePtr {
    #[inline]
    pub unsafe fn with_u1_abort(__u1: *mut Abort, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_allocate_elements_array(
        __u1: *mut AllocateElementsArray,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_allocation_block(
        __u1: *mut AllocationBlock,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_arguments_elements(
        __u1: *mut ArgumentsElements,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_arguments_length(
        __u1: *mut ArgumentsLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_assert_int32(
        __u1: *mut AssertInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_assert_peeled(
        __u1: *mut AssertPeeled,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_assert_range_float64(
        __u1: *mut AssertRangeFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_assert_range_int32(
        __u1: *mut AssertRangeInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_assume_map(
        __u1: *mut AssumeMap,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_assume_type(
        __u1: *mut AssumeType,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_bigint_binary_operation(
        __u1: *mut BigIntBinaryOperation,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_bigint_compare(
        __u1: *mut BigIntCompare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_bigint_negate(
        __u1: *mut BigIntNegate,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_float64_compare(
        __u1: *mut BranchIfFloat64Compare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_float64_is_hole(
        __u1: *mut BranchIfFloat64IsHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_float64_is_undefined_or_hole(
        __u1: *mut BranchIfFloat64IsUndefinedOrHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_float64_to_boolean_true(
        __u1: *mut BranchIfFloat64ToBooleanTrue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_holey_float64_to_boolean_true(
        __u1: *mut BranchIfHoleyFloat64ToBooleanTrue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_int32_bitwise_and_non_zero(
        __u1: *mut BranchIfInt32BitwiseAndNonZero,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_int32_compare(
        __u1: *mut BranchIfInt32Compare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_int32_to_boolean_true(
        __u1: *mut BranchIfInt32ToBooleanTrue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_int_ptr_to_boolean_true(
        __u1: *mut BranchIfIntPtrToBooleanTrue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_js_receiver(
        __u1: *mut BranchIfJSReceiver,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_reference_equal(
        __u1: *mut BranchIfReferenceEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_root_constant(
        __u1: *mut BranchIfRootConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_smi(
        __u1: *mut BranchIfSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_to_boolean_true(
        __u1: *mut BranchIfToBooleanTrue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_typed_array_bounds(
        __u1: *mut BranchIfTypedArrayBounds,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_uint32_compare(
        __u1: *mut BranchIfUint32Compare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_undefined_or_null(
        __u1: *mut BranchIfUndefinedOrNull,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_undetectable(
        __u1: *mut BranchIfUndetectable,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_builtin_string_from_char_code(
        __u1: *mut BuiltinStringFromCharCode,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_builtin_string_prototype_char_code_or_code_point_at(
        __u1: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call(
        __u1: *mut maglev_ir::Call,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_builtin(
        __u1: *mut CallBuiltin,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_forward_varargs(
        __u1: *mut CallForwardVarargs,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_known_api_function(
        __u1: *mut CallKnownApiFunction,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_known_builtin(
        __u1: *mut CallKnownBuiltin,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_known_js_function(
        __u1: *mut CallKnownJSFunction,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_runtime(
        __u1: *mut CallRuntime,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_self(
        __u1: *mut CallSelf,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_with_array_like(
        __u1: *mut CallWithArrayLike,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_with_spread(
        __u1: *mut CallWithSpread,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_change_float64_to_holey_float64(
        __u1: *mut ChangeFloat64ToHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_change_int32_to_float64(
        __u1: *mut ChangeInt32ToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_change_int32_to_holey_float64(
        __u1: *mut ChangeInt32ToHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_change_int_ptr_to_float64(
        __u1: *mut ChangeIntPtrToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_change_uint32_to_float64(
        __u1: *mut ChangeUint32ToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_change_uint32_to_holey_float64(
        __u1: *mut ChangeUint32ToHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_cache_indices_not_cleared(
        __u1: *mut CheckCacheIndicesNotCleared,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_construct_result(
        __u1: *mut CheckConstructResult,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_derived_construct_result(
        __u1: *mut CheckDerivedConstructResult,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_detectable_callable(
        __u1: *mut CheckDetectableCallable,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_dynamic_value(
        __u1: *mut CheckDynamicValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_float64_is_smi(
        __u1: *mut CheckFloat64IsSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_float64_same_value(
        __u1: *mut CheckFloat64SameValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_heap_object(
        __u1: *mut CheckHeapObject,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_holey_float64_is_smi(
        __u1: *mut CheckHoleyFloat64IsSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_holey_float64_not_hole_or_undefined(
        __u1: *mut CheckHoleyFloat64NotHoleOrUndefined,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_homomorphic_map(
        __u1: *mut CheckHomomorphicMap,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_instance_type(
        __u1: *mut CheckInstanceType,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_int32_condition(
        __u1: *mut CheckInt32Condition,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_int32_is_smi(
        __u1: *mut CheckInt32IsSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_int_ptr_is_smi(
        __u1: *mut CheckIntPtrIsSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_js_data_view_bounds(
        __u1: *mut CheckJSDataViewBounds,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_js_receiver_or_null_or_undefined(
        __u1: *mut CheckJSReceiverOrNullOrUndefined,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_maglev_type(
        __u1: *mut CheckMaglevType,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_maps(
        __u1: *mut CheckMaps,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_maps_with_already_loaded_map(
        __u1: *mut CheckMapsWithAlreadyLoadedMap,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_maps_with_migration(
        __u1: *mut CheckMapsWithMigration,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_maps_with_migration_and_deopt(
        __u1: *mut CheckMapsWithMigrationAndDeopt,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_not_hole(
        __u1: *mut CheckNotHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_not_undefined(
        __u1: *mut CheckNotUndefined,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_number(
        __u1: *mut CheckNumber,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_smi(
        __u1: *mut CheckSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_string(
        __u1: *mut CheckString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_string_or_oddball(
        __u1: *mut CheckStringOrOddball,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_string_or_string_wrapper(
        __u1: *mut CheckStringOrStringWrapper,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_symbol(
        __u1: *mut CheckSymbol,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_typed_array_bounds(
        __u1: *mut CheckTypedArrayBounds,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_typed_array_valid(
        __u1: *mut CheckTypedArrayValid,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_uint32_is_smi(
        __u1: *mut CheckUint32IsSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_value(
        __u1: *mut CheckValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_value_equals_int32(
        __u1: *mut CheckValueEqualsInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_value_equals_string(
        __u1: *mut CheckValueEqualsString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_float64_to_int32(
        __u1: *mut CheckedFloat64ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_float64_to_smi_sized_int32(
        __u1: *mut CheckedFloat64ToSmiSizedInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_float64_to_uint32(
        __u1: *mut CheckedFloat64ToUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_holey_float64_to_float64(
        __u1: *mut CheckedHoleyFloat64ToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_holey_float64_to_int32(
        __u1: *mut CheckedHoleyFloat64ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_holey_float64_to_smi_sized_int32(
        __u1: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_holey_float64_to_uint32(
        __u1: *mut CheckedHoleyFloat64ToUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_int32_to_uint32(
        __u1: *mut CheckedInt32ToUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_int_ptr_to_int32(
        __u1: *mut CheckedIntPtrToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_int_ptr_to_uint32(
        __u1: *mut CheckedIntPtrToUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_internalized_string(
        __u1: *mut CheckedInternalizedString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_number_or_oddball_to_float64(
        __u1: *mut CheckedNumberOrOddballToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_number_or_oddball_to_holey_float64(
        __u1: *mut CheckedNumberOrOddballToHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_number_or_oddball_to_uint8_clamped(
        __u1: *mut CheckedNumberOrOddballToUint8Clamped,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_number_to_float64(
        __u1: *mut CheckedNumberToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_number_to_int32(
        __u1: *mut CheckedNumberToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_object_to_index(
        __u1: *mut CheckedObjectToIndex,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_decrement(
        __u1: *mut CheckedSmiDecrement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_increment(
        __u1: *mut CheckedSmiIncrement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_sized_int32(
        __u1: *mut CheckedSmiSizedInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_tag_float64(
        __u1: *mut CheckedSmiTagFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_tag_holey_float64(
        __u1: *mut CheckedSmiTagHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_tag_int32(
        __u1: *mut CheckedSmiTagInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_tag_int_ptr(
        __u1: *mut CheckedSmiTagIntPtr,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_tag_uint32(
        __u1: *mut CheckedSmiTagUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_untag(
        __u1: *mut CheckedSmiUntag,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_uint32_to_int32(
        __u1: *mut CheckedUint32ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checkpointed_jump(
        __u1: *mut CheckpointedJump,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_cons_string_map(
        __u1: *mut ConsStringMap,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_constant_gap_move(
        __u1: *mut ConstantGapMove,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_construct(
        __u1: *mut maglev_ir::Construct,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_construct_forward_varargs(
        __u1: *mut ConstructForwardVarargs,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_construct_with_spread(
        __u1: *mut ConstructWithSpread,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_convert_hole_to_undefined(
        __u1: *mut ConvertHoleToUndefined,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_convert_receiver(
        __u1: *mut ConvertReceiver,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_array_literal(
        __u1: *mut CreateArrayLiteral,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_closure(
        __u1: *mut CreateClosure,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_fast_array_elements(
        __u1: *mut CreateFastArrayElements,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_function_context(
        __u1: *mut CreateFunctionContext,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_object_literal(
        __u1: *mut CreateObjectLiteral,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_regexp_literal(
        __u1: *mut CreateRegExpLiteral,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_shallow_array_literal(
        __u1: *mut CreateShallowArrayLiteral,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_shallow_object_literal(
        __u1: *mut CreateShallowObjectLiteral,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_dead(__u1: *mut Dead, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_dead_value(
        __u1: *mut DeadValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_debug_break(
        __u1: *mut DebugBreak,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_define_keyed_own_generic(
        __u1: *mut DefineKeyedOwnGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_define_named_own_generic(
        __u1: *mut DefineNamedOwnGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_delete_property(
        __u1: *mut DeleteProperty,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_deopt(__u1: *mut Deopt, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_ensure_writable_fast_elements(
        __u1: *mut EnsureWritableFastElements,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_extend_properties_backing_store(
        __u1: *mut ExtendPropertiesBackingStore,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_fast_create_closure(
        __u1: *mut FastCreateClosure,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_abs(
        __u1: *mut Float64Abs,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_add(
        __u1: *mut Float64Add,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_compare(
        __u1: *mut Float64Compare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_constant(
        __u1: *mut Float64Constant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_count_leading_zeros(
        __u1: *mut Float64CountLeadingZeros,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_divide(
        __u1: *mut Float64Divide,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_exponentiate(
        __u1: *mut Float64Exponentiate,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_ieee754_binary(
        __u1: *mut Float64Ieee754Binary,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_ieee754_unary(
        __u1: *mut Float64Ieee754Unary,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_max(
        __u1: *mut Float64Max,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_min(
        __u1: *mut Float64Min,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_modulus(
        __u1: *mut Float64Modulus,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_multiply(
        __u1: *mut Float64Multiply,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_negate(
        __u1: *mut Float64Negate,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_round(
        __u1: *mut Float64Round,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_round_to_float32(
        __u1: *mut Float64RoundToFloat32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_same_value(
        __u1: *mut Float64SameValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_speculate_safe_add(
        __u1: *mut Float64SpeculateSafeAdd,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_sqrt(
        __u1: *mut Float64Sqrt,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_subtract(
        __u1: *mut Float64Subtract,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_to_boolean(
        __u1: *mut Float64ToBoolean,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_to_silenced_float64(
        __u1: *mut Float64ToSilencedFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_to_string(
        __u1: *mut Float64ToString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_to_tagged(
        __u1: *mut Float64ToTagged,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_to_uint8_clamped(
        __u1: *mut Float64ToUint8Clamped,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_for_in_next(
        __u1: *mut ForInNext,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_for_in_prepare(
        __u1: *mut ForInPrepare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_fulfill_promise(
        __u1: *mut FulfillPromise,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_function_entry_stack_check(
        __u1: *mut FunctionEntryStackCheck,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_gap_move(
        __u1: *mut GapMove,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generator_restore_register(
        __u1: *mut GeneratorRestoreRegister,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generator_store(
        __u1: *mut GeneratorStore,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_add(
        __u1: *mut GenericAdd,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_bitwise_and(
        __u1: *mut GenericBitwiseAnd,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_bitwise_not(
        __u1: *mut GenericBitwiseNot,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_bitwise_or(
        __u1: *mut GenericBitwiseOr,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_bitwise_xor(
        __u1: *mut GenericBitwiseXor,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_decrement(
        __u1: *mut GenericDecrement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_divide(
        __u1: *mut GenericDivide,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_equal(
        __u1: *mut GenericEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_exponentiate(
        __u1: *mut GenericExponentiate,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_greater_than(
        __u1: *mut GenericGreaterThan,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_greater_than_or_equal(
        __u1: *mut GenericGreaterThanOrEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_increment(
        __u1: *mut GenericIncrement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_less_than(
        __u1: *mut GenericLessThan,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_less_than_or_equal(
        __u1: *mut GenericLessThanOrEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_modulus(
        __u1: *mut GenericModulus,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_multiply(
        __u1: *mut GenericMultiply,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_negate(
        __u1: *mut GenericNegate,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_shift_left(
        __u1: *mut GenericShiftLeft,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_shift_right(
        __u1: *mut GenericShiftRight,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_shift_right_logical(
        __u1: *mut GenericShiftRightLogical,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_strict_equal(
        __u1: *mut GenericStrictEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_subtract(
        __u1: *mut GenericSubtract,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_get_continuation_preserved_embedder_data(
        __u1: *mut GetContinuationPreservedEmbedderData,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_get_iterator(
        __u1: *mut GetIterator,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_get_keyed_generic(
        __u1: *mut GetKeyedGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_get_second_returned_value(
        __u1: *mut GetSecondReturnedValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_get_template_object(
        __u1: *mut GetTemplateObject,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_handle_no_heap_writes_interrupt(
        __u1: *mut HandleNoHeapWritesInterrupt,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_has_in_prototype_chain(
        __u1: *mut HasInPrototypeChain,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_heap_constant(
        __u1: *mut HeapConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_holey_float64_constant(
        __u1: *mut HoleyFloat64Constant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_holey_float64_is_undefined_or_hole(
        __u1: *mut HoleyFloat64IsUndefinedOrHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_holey_float64_to_tagged(
        __u1: *mut HoleyFloat64ToTagged,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_identity(
        __u1: *mut Identity,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_initial_value(
        __u1: *mut InitialValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_abs_with_overflow(
        __u1: *mut Int32AbsWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_add(
        __u1: *mut Int32Add,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_add_with_overflow(
        __u1: *mut Int32AddWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_bitwise_and(
        __u1: *mut Int32BitwiseAnd,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_bitwise_not(
        __u1: *mut Int32BitwiseNot,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_bitwise_or(
        __u1: *mut Int32BitwiseOr,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_bitwise_xor(
        __u1: *mut Int32BitwiseXor,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_compare(
        __u1: *mut Int32Compare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_constant(
        __u1: *mut Int32Constant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_count_leading_zeros(
        __u1: *mut Int32CountLeadingZeros,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_decrement(
        __u1: *mut Int32Decrement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_decrement_with_overflow(
        __u1: *mut Int32DecrementWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_divide(
        __u1: *mut Int32Divide,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_divide_with_overflow(
        __u1: *mut Int32DivideWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_increment(
        __u1: *mut Int32Increment,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_increment_with_overflow(
        __u1: *mut Int32IncrementWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_modulus_with_overflow(
        __u1: *mut Int32ModulusWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_multiply(
        __u1: *mut Int32Multiply,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_multiply_overflown_bits(
        __u1: *mut Int32MultiplyOverflownBits,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_multiply_with_overflow(
        __u1: *mut Int32MultiplyWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_negate_with_overflow(
        __u1: *mut Int32NegateWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_shift_left(
        __u1: *mut Int32ShiftLeft,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_shift_right(
        __u1: *mut Int32ShiftRight,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_shift_right_logical(
        __u1: *mut Int32ShiftRightLogical,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_subtract(
        __u1: *mut Int32Subtract,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_subtract_with_overflow(
        __u1: *mut Int32SubtractWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_to_boolean(
        __u1: *mut Int32ToBoolean,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_to_number(
        __u1: *mut Int32ToNumber,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_to_string(
        __u1: *mut Int32ToString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_to_uint8_clamped(
        __u1: *mut Int32ToUint8Clamped,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int_ptr_constant(
        __u1: *mut IntPtrConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int_ptr_to_boolean(
        __u1: *mut IntPtrToBoolean,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int_ptr_to_number(
        __u1: *mut IntPtrToNumber,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_jump(__u1: *mut Jump, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_jump_loop(
        __u1: *mut JumpLoop,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_context_slot(
        __u1: *mut LoadContextSlot,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_context_slot_no_cells(
        __u1: *mut LoadContextSlotNoCells,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_data_view_byte_length(
        __u1: *mut LoadDataViewByteLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_data_view_data_pointer(
        __u1: *mut LoadDataViewDataPointer,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_dictionary_field(
        __u1: *mut LoadDictionaryField,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_double_constant_typed_array_element(
        __u1: *mut LoadDoubleConstantTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_double_data_view_element(
        __u1: *mut LoadDoubleDataViewElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_double_typed_array_element(
        __u1: *mut LoadDoubleTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_enum_cache_length(
        __u1: *mut LoadEnumCacheLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_fixed_array_element(
        __u1: *mut LoadFixedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_fixed_double_array_element(
        __u1: *mut LoadFixedDoubleArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_float64(
        __u1: *mut LoadFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_global(
        __u1: *mut LoadGlobal,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_holey_fixed_double_array_element(
        __u1: *mut LoadHoleyFixedDoubleArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_int32(
        __u1: *mut LoadInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_int32_data_view_element(
        __u1: *mut LoadInt32DataViewElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_named_from_super_generic(
        __u1: *mut LoadNamedFromSuperGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_named_generic(
        __u1: *mut LoadNamedGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_signed_int_constant_typed_array_element(
        __u1: *mut LoadSignedIntConstantTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_signed_int_typed_array_element(
        __u1: *mut LoadSignedIntTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_tagged_field(
        __u1: *mut LoadTaggedField,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_tagged_field_by_field_index(
        __u1: *mut LoadTaggedFieldByFieldIndex,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_typed_array_length(
        __u1: *mut LoadTypedArrayLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_uint32_data_view_element(
        __u1: *mut LoadUint32DataViewElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_unsigned_int_constant_typed_array_element(
        __u1: *mut LoadUnsignedIntConstantTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_unsigned_int_typed_array_element(
        __u1: *mut LoadUnsignedIntTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_logical_not(
        __u1: *mut LogicalNot,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_major_gc_for_compiler_testing(
        __u1: *mut MajorGCForCompilerTesting,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_map_prototype_get(
        __u1: *mut MapPrototypeGet,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_map_prototype_get_int32_key(
        __u1: *mut MapPrototypeGetInt32Key,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_maybe_grow_fast_elements(
        __u1: *mut MaybeGrowFastElements,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_migrate_map_if_needed(
        __u1: *mut MigrateMapIfNeeded,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_new_cons_string(
        __u1: *mut NewConsString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_number_to_string(
        __u1: *mut NumberToString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_object_is_array(
        __u1: *mut ObjectIsArray,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_process_wasm_argument(
        __u1: *mut ProcessWasmArgument,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_reduce_interrupt_budget_for_loop(
        __u1: *mut ReduceInterruptBudgetForLoop,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_reduce_interrupt_budget_for_return(
        __u1: *mut ReduceInterruptBudgetForReturn,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_register_input(
        __u1: *mut RegisterInput,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_rest_length(
        __u1: *mut RestLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_retain(__u1: *mut Retain, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_return(__u1: *mut Return, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_returned_value(
        __u1: *mut ReturnedValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_root_constant(
        __u1: *mut RootConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_set_continuation_preserved_embedder_data(
        __u1: *mut SetContinuationPreservedEmbedderData,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_set_keyed_generic(
        __u1: *mut SetKeyedGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_set_named_generic(
        __u1: *mut SetNamedGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_set_pending_message(
        __u1: *mut SetPendingMessage,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_set_prototype_has(
        __u1: *mut SetPrototypeHas,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_smi_constant(
        __u1: *mut SmiConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_smi_to_string(
        __u1: *mut SmiToString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_context_slot_with_write_barrier(
        __u1: *mut StoreContextSlotWithWriteBarrier,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_double_constant_typed_array_element(
        __u1: *mut StoreDoubleConstantTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_double_data_view_element(
        __u1: *mut StoreDoubleDataViewElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_double_typed_array_element(
        __u1: *mut StoreDoubleTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_fixed_array_element_no_write_barrier(
        __u1: *mut StoreFixedArrayElementNoWriteBarrier,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_fixed_array_element_with_write_barrier(
        __u1: *mut StoreFixedArrayElementWithWriteBarrier,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_fixed_double_array_element(
        __u1: *mut StoreFixedDoubleArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_fixed_double_array_hole(
        __u1: *mut StoreFixedDoubleArrayHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_fixed_holey_double_array_element(
        __u1: *mut StoreFixedHoleyDoubleArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_float64(
        __u1: *mut StoreFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_float64_context_cell(
        __u1: *mut StoreFloat64ContextCell,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_global(
        __u1: *mut StoreGlobal,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_in_array_literal_generic(
        __u1: *mut StoreInArrayLiteralGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_int32(
        __u1: *mut StoreInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_int32_context_cell(
        __u1: *mut StoreInt32ContextCell,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_int32_data_view_element(
        __u1: *mut StoreInt32DataViewElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_int_constant_typed_array_element(
        __u1: *mut StoreIntConstantTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_int_typed_array_element(
        __u1: *mut StoreIntTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_map(
        __u1: *mut StoreMap,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_smi_context_cell(
        __u1: *mut StoreSmiContextCell,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_tagged_field_no_write_barrier(
        __u1: *mut StoreTaggedFieldNoWriteBarrier,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_tagged_field_with_write_barrier(
        __u1: *mut StoreTaggedFieldWithWriteBarrier,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_trusted_pointer_field_with_write_barrier(
        __u1: *mut StoreTrustedPointerFieldWithWriteBarrier,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_at(
        __u1: *mut StringAt,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_concat(
        __u1: *mut StringConcat,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_equal(
        __u1: *mut StringEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_index_of(
        __u1: *mut StringIndexOf,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_length(
        __u1: *mut StringLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_locale_compare_intl(
        __u1: *mut StringLocaleCompareIntl,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_slice(
        __u1: *mut StringSlice,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_substring(
        __u1: *mut StringSubstring,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_switch(__u1: *mut Switch, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_tagged_count_leading_zeros(
        __u1: *mut TaggedCountLeadingZeros,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_tagged_equal(
        __u1: *mut TaggedEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_tagged_index_constant(
        __u1: *mut TaggedIndexConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_tagged_not_equal(
        __u1: *mut TaggedNotEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_test_instance_of(
        __u1: *mut TestInstanceOf,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_test_type_of(
        __u1: *mut TestTypeOf,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_test_undetectable(
        __u1: *mut TestUndetectable,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_throw(__u1: *mut Throw, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_throw_if_not_callable(
        __u1: *mut ThrowIfNotCallable,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_throw_if_not_super_constructor(
        __u1: *mut ThrowIfNotSuperConstructor,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_throw_reference_error_if_tdz_hole(
        __u1: *mut ThrowReferenceErrorIfTdzHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_throw_super_already_called_if_not_tdz_hole(
        __u1: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_throw_super_not_called_if_tdz_hole(
        __u1: *mut ThrowSuperNotCalledIfTdzHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_to_boolean(
        __u1: *mut ToBoolean,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_to_boolean_logical_not(
        __u1: *mut ToBooleanLogicalNot,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_to_name(__u1: *mut ToName, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_to_number_or_numeric(
        __u1: *mut ToNumberOrNumeric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_to_object(
        __u1: *mut ToObject,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_to_string(
        __u1: *mut ToString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_transition_and_store_array_element(
        __u1: *mut TransitionAndStoreArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_transition_elements_kind(
        __u1: *mut TransitionElementsKind,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_transition_elements_kind_or_check_map(
        __u1: *mut TransitionElementsKindOrCheckMap,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_trap(__u1: *mut Trap, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_checked_number_as_safe_int_to_int32(
        __u1: *mut TruncateCheckedNumberAsSafeIntToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_checked_number_or_oddball_to_int32(
        __u1: *mut TruncateCheckedNumberOrOddballToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_float64_as_safe_int_to_int32(
        __u1: *mut TruncateFloat64AsSafeIntToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_float64_to_int32(
        __u1: *mut TruncateFloat64ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_holey_float64_as_safe_int_to_int32(
        __u1: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_holey_float64_to_int32(
        __u1: *mut TruncateHoleyFloat64ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_uint32_to_int32(
        __u1: *mut TruncateUint32ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_unsafe_number_as_safe_int_to_int32(
        __u1: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_unsafe_number_or_oddball_to_int32(
        __u1: *mut TruncateUnsafeNumberOrOddballToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_trusted_constant(
        __u1: *mut TrustedConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_turbofan_static_assert(
        __u1: *mut TurbofanStaticAssert,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_uint32_constant(
        __u1: *mut Uint32Constant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_uint32_to_number(
        __u1: *mut Uint32ToNumber,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_uint32_to_uint8_clamped(
        __u1: *mut Uint32ToUint8Clamped,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_float64_to_holey_float64(
        __u1: *mut UnsafeFloat64ToHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_float64_to_int32(
        __u1: *mut UnsafeFloat64ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_holey_float64_to_float64(
        __u1: *mut UnsafeHoleyFloat64ToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_holey_float64_to_int32(
        __u1: *mut UnsafeHoleyFloat64ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_int32_to_uint32(
        __u1: *mut UnsafeInt32ToUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_number_or_oddball_to_float64(
        __u1: *mut UnsafeNumberOrOddballToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_number_or_oddball_to_holey_float64(
        __u1: *mut UnsafeNumberOrOddballToHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_number_to_float64(
        __u1: *mut UnsafeNumberToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_smi_tag_float64(
        __u1: *mut UnsafeSmiTagFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_smi_tag_holey_float64(
        __u1: *mut UnsafeSmiTagHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_smi_tag_int32(
        __u1: *mut UnsafeSmiTagInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_smi_tag_int_ptr(
        __u1: *mut UnsafeSmiTagIntPtr,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_smi_tag_uint32(
        __u1: *mut UnsafeSmiTagUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_smi_untag(
        __u1: *mut UnsafeSmiUntag,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unwrap_string_wrapper(
        __u1: *mut UnwrapStringWrapper,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_update_js_array_length(
        __u1: *mut UpdateJSArrayLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_virtual_object(
        __u1: *mut VirtualObject,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: __u1 as *mut NodeBase, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_weak_map_prototype_get(
        __u1: *mut WeakMapPrototypeGet,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }
}

#[cfg(feature = "v8")]
impl pair<MachineType, *mut Node> {
    #[inline]
    pub unsafe fn from_pair_t_node<T: Copy>(__p: pair<MachineType, TNode<T>>) -> Self {
        Self { first: __p.first, second: __p.second.to_node_ptr() }
    }
}

#[cfg(feature = "v8")]
impl pair<InstructionOperand, *mut Assessment> {
    #[inline]
    pub unsafe fn from_pair_move_ptr<T: Copy>(__p: pair<InstructionOperand, *mut T>) -> Self {
        Self { first: __p.first, second: __p.second as *mut Assessment }
    }
}

impl<_T1: Copy> pair<_T1, bool> {
    #[inline]
    pub unsafe fn from_pair_move<_U1: Copy>(__p: pair<_U1, bool>) -> Self
    where
        _T1: hash_table::New<_U1>,
    {
        Self { first: <_T1 as hash_table::New<_U1>>::new(__p.first), second: __p.second }
    }

    #[inline]
    pub unsafe fn with_pc_move_2(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut _T1>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_move_2(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t_7(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const _T1>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_0_8(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_move_2(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*mut _T1>(__first_args), second: false }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_8(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*const _T1>(__first_args), second: false }
    }
}

impl<_T1: Copy> pair<_T1, i32> {
    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t_3(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const _T1>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_0_3(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_move(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut _T1>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_move(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn construct_with_pc_tuple_2<_Args10: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        __second_args: tuple_5,
    ) where
        _T1: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::construct_with_piecewise_construct_t_tuple_ref_2::<_Args10>(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_3(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*const _T1>(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_move(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*mut _T1>(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple_ref_2<_Args10: Copy>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        _T1: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            get_0::<_Args10>(__first_args),
        );
        (*this).second = 0;
    }
}

#[cfg(feature = "benchmarks")]
impl PairStringBasicStringConstCounter {
    #[inline]
    pub unsafe fn construct_with_pc_tuple_5<_Args10: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        __second_args: tuple_5,
    ) where
        basic_string<i8>: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::construct_with_piecewise_construct_t_tuple_ref_5::<_Args10>(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple_ref_5<_Args10: Copy>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        basic_string<i8>: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <basic_string<i8> as ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            get_0::<_Args10>(__first_args),
        );
        (*this).second = Counter::new(0.0, CounterFlags::Defaults, Counter::IS1000);
    }
}

impl<_T1: Copy, T: Copy> pair<_T1, *const T> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_with_pc_tuple_6(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const _T1>,
        __second_args: tuple_5,
    ) where
        _T1: ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::construct_with_piecewise_construct_t_tuple_ref_6(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple_ref_6(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        _T1: ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_T1 as ConstructCopy<*const _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            get_0::<*const _T1>(__first_args),
        );
        (*this).second = std::ptr::null::<T>();
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> pair<basic_string<i8>, optional<*mut Binding<T>>> {
    #[inline]
    pub unsafe fn construct_with_pc_string(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const basic_string<i8>>,
        __second_args: tuple_5,
    ) {
        Self::construct_with_piecewise_construct_t_string(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_string(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const basic_string<i8>>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, get_0::<*const basic_string<i8>>(__first_args));

        (*this).second = optional::<*mut Binding<T>>::new_4();
    }
}

impl PairStringBasicStringConstFn {
    #[inline]
    pub unsafe fn construct_with_pc_fn(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut basic_string<i8>>,
        mut __second_args: tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
    ) {
        Self::construct_with_piecewise_construct_t_0_string(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(IntegerSequence0_1),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_0_string(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut basic_string<i8>>,
        __second_args: *mut tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_1,
    ) {
        <basic_string<i8>>::construct_move(&raw mut (*this).first, get_0::<*mut basic_string<i8>>(__first_args));
        (*this).second = pair::<Option<unsafe fn()>, Option<unsafe fn()>>::with_u1(
            *get_0_tuple_ref_2::<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>(__second_args),
            *get_1_tuple_ref_2::<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>(__second_args),
        );
    }
}

#[cfg(feature = "unittests")]
impl PairStringBasicStringConstMoveOnlyAny {
    #[inline]
    pub unsafe fn construct_with_pc_string_view(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: TupleStringViewMove,
        __second_args: tuple_5,
    ) {
        Self::construct_with_piecewise_construct_t_string_view(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_string_view(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut TupleStringViewMove,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) {
        <basic_string<i8>>::construct_with_t(
            &raw mut (*this).first,
            *get_0::<*mut basic_string_view<i8, CharTraitsI8>>(__first_args),
            rt::zeroed!(allocator<i8>),
        );
        (*this).second = UniquePtrMoveOnlyAny::new();
    }
}

impl PairStringBasicStringConstUsize {
    #[inline]
    pub unsafe fn construct_with_pc_string_3(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const basic_string<i8>>,
        __second_args: tuple_5,
    ) {
        Self::construct_with_piecewise_construct_t_string_3(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_string_3(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const basic_string<i8>>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, get_0::<*const basic_string<i8>>(__first_args));
        (*this).second = 0;
    }
}

#[cfg(feature = "torque_base")]
impl PairStringBasicStringConstJsonValue {
    #[inline]
    pub unsafe fn construct_with_pc_tuple_5<_Args10: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<_Args10>,
        __second_args: tuple_5,
    ) where
        basic_string<i8>: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::construct_with_piecewise_construct_t_tuple_ref_5::<_Args10>(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple_ref_5<_Args10: Copy>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) where
        basic_string<i8>: ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <basic_string<i8> as ConstructCopy<_Args10, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).first,
            get_0::<_Args10>(__first_args),
        );

        (*this).second = rt::zeroed!(JsonValue);
        JsonValue::construct(&raw mut (*this).second);
    }
}

impl PairU32ConstU8 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_with_pc_u32(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut u32>,
        __second_args: tuple_5,
    ) {
        Self::construct_with_piecewise_construct_t_u32(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_u32(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut u32>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) {
        (*this).first = *get_0::<*mut u32>(__first_args);
        (*this).second = rt::zeroed!(SmallVector<u8, 8>);
        <SmallVector<u8, 8>>::construct_3(&raw mut (*this).second);
    }
}

impl<T: Copy, U: Copy> pair<*const T, *const U> {
    #[inline]
    pub unsafe fn with_pc_ptr_move(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut *const T>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_ptr_move(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_ptr(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const *const T>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_ptr(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_ptr_move(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut *const T>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*mut *const T>(__first_args), second: std::ptr::null::<U>() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_ptr(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const *const T>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*const *const T>(__first_args), second: std::ptr::null::<U>() }
    }
}

#[cfg(feature = "v8")]
impl pair<*mut InlinedAllocation, CandidateStatus> {
    #[inline]
    pub unsafe fn with_pc_inlined_allocation(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut *mut InlinedAllocation>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_inlined_allocation(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_inlined_allocation(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut *mut InlinedAllocation>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*mut *mut InlinedAllocation>(__first_args), second: CandidateStatus::CanMaybeElide }
    }
}

#[cfg(feature = "v8")]
impl pair<*mut ValueNode, *mut ValueNode> {
    #[inline]
    pub unsafe fn with_pc_phi(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut *mut Phi>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_phi(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_phi(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut *mut Phi>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: *get_0::<*mut *mut Phi>(__first_args) as *mut ValueNode,
            second: std::ptr::null_mut::<ValueNode>(),
        }
    }
}

impl<A0: Copy, A1: Copy> pair<A0, A1> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __p: *const Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl<T: Copy> pair<basic_string<i8>, *mut T> {
    #[inline]
    pub unsafe fn swap_string(this: *mut Self, __p: *mut Self) {
        string::swap(&raw mut (*this).first, &raw mut (*__p).first);
        swap_ref::<*mut T>(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl rt::Destroy for PairStringBasicStringConstStringBasicStringConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstStringBasicStringConst) {
        PairStringBasicStringConstStringBasicStringConst::destroy_6(this)
    }
}

#[cfg(feature = "benchmarks")]
impl ConstructCopy<*const PairStringBasicStringConstCounter, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringConstCounter
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        PairStringBasicStringConstCounter::construct_copy_pair(this, p1)
    }
}

impl ConstructCopy<*const PairStringBasicStringConstUsize, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringConstUsize
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        PairStringBasicStringConstUsize::construct_copy_pair(this, p1)
    }
}

#[cfg(feature = "shell")]
impl ConstructCopy<*const PairStringBasicStringScriptType, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringScriptType
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        PairStringBasicStringScriptType::construct_copy_pair(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const PairStringBasicStringByteSize, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringByteSize
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        PairStringBasicStringByteSize::construct_copy_pair(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const PairStringHasSubstrMatcherPolymorphicMatcher, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringHasSubstrMatcherPolymorphicMatcher
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        PairStringHasSubstrMatcherPolymorphicMatcher::construct_copy_pair(this, p1)
    }
}

#[cfg(feature = "torque_base")]
impl
    ConstructCopy<
        *const pair<AnnotationParameter, source_positions::SourcePosition>,
        0,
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
        0,
    > for pair<AnnotationParameter, source_positions::SourcePosition>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        pair::<AnnotationParameter, source_positions::SourcePosition>::construct_copy_pair(this, p1)
    }
}

impl
    ConstructCopy<*const PairStringBasicStringConstStringBasicStringConst, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringConstStringBasicStringConst
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        PairStringBasicStringConstStringBasicStringConst::construct_copy(this, p1)
    }
}

#[cfg(feature = "testing")]
impl
    ConstructCopy<
        *const PairStringBasicStringConstTypeParameterizedTestSuiteInfo,
        0,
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
        0,
    > for PairStringBasicStringConstTypeParameterizedTestSuiteInfo
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        PairStringBasicStringConstTypeParameterizedTestSuiteInfo::construct_copy(this, p1)
    }
}

#[cfg(feature = "redline")]
impl ConstructCopy<*const PairStringBasicStringJsonValue, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringJsonValue
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        PairStringBasicStringJsonValue::construct_copy(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*const pair<VectorI32Allocator, VectorI32Allocator>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for pair<VectorI32Allocator, VectorI32Allocator>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        pair::<VectorI32Allocator, VectorI32Allocator>::construct_copy(this, p1)
    }
}

impl ConstructCopy<*const PairUsizeConstString, 0, (), (), (), (), (), (), (), (), (), (), 0> for PairUsizeConstString {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { PairUsizeConstString::construct_copy_pair_2(this, p1) }
}

#[cfg(feature = "torque_base")]
impl ConstructCopy<*const PairGenericCallable, 0, (), (), (), (), (), (), (), (), (), (), 0> for PairGenericCallable {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { PairGenericCallable::construct_copy_pair_2(this, p1) }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*const pair<MeasureUnit, MeasureUnit>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for pair<MeasureUnit, MeasureUnit>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        pair::<MeasureUnit, MeasureUnit>::construct_copy_measure_unit(this, p1)
    }
}

impl<T: Copy, U: Copy> modules_fuzztest::New<*mut pair<T, vector<U, allocator<U>>>, false, (), (), (), false>
    for pair<T, vector<U, allocator<U>>>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self {
        pair::<T, vector<U, allocator<U>>>::new_move::<false, (), (), (), false>(p1)
    }
}

impl<T: Copy, U: Copy> modules_fuzztest::New<*mut pair<T, weak_ptr<U>>, false, (), (), (), false>
    for pair<T, weak_ptr<U>>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { pair::<T, weak_ptr<U>>::new_move::<false, (), (), (), false>(p1) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: bool>
    modules_fuzztest::New<
        *mut pair<T, flat_hash_set<U, V, W, allocator<U>, raw_hash_set<FlatHashSetPolicy<U>>>>,
        N,
        (),
        (),
        (),
        false,
    > for pair<T, flat_hash_set<U, V, W, allocator<U>, raw_hash_set<FlatHashSetPolicy<U>>>>
where
    CommonFields: CreateDefault<N>,
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self {
        pair::<T, flat_hash_set<U, V, W, allocator<U>, raw_hash_set<FlatHashSetPolicy<U>>>>::new_move::<true, U, V, W, N>(
            p1,
        )
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut pair<i32, KnaMapI32_4>, false, (), (), (), false> for pair<i32, KnaMapI32_4> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { pair::<i32, KnaMapI32_4>::new_move::<false, (), (), (), false>(p1) }
}

impl<T: Copy, U: Copy> modules_fuzztest::New<*mut pair<T, unique_ptr<U, default_delete<U>>>, false, (), (), (), false>
    for pair<T, unique_ptr<U, default_delete<U>>>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self {
        pair::<T, unique_ptr<U, default_delete<U>>>::new_move::<false, (), (), (), false>(p1)
    }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<*mut pair<PropertyKey, KnaMapValueNodePtrValueNodePtr>, false, (), (), (), false>
    for pair<PropertyKey, KnaMapValueNodePtrValueNodePtr>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self {
        pair::<PropertyKey, KnaMapValueNodePtrValueNodePtr>::new_move::<false, (), (), (), false>(p1)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ConstructCopy<*mut pair<T, MoveOnlyType<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for pair<T, MoveOnlyType<T>>
where
    MoveOnlyType<T>: smallmap_unittest::AssignMove,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<T, MoveOnlyType<T>>::construct_move_pair_move::<0, 0>(this, p1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    ConstructCopy<
        *mut pair<i32, DoublyThreadedList<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>, U>>,
        0,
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
        0,
    > for pair<i32, DoublyThreadedList<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>, U>>
where
    U: NonEmpty<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>
        + Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<i32, DoublyThreadedList<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>, U>>::construct_move_pair_move::<0, 0>(this, p1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ConstructCopy<*mut pair<i32, GapMoveTargets<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for pair<i32, GapMoveTargets<T>>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<i32, GapMoveTargets<T>>::construct_move_pair_move::<0, 0>(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut pair<i32, GapMoveTargetsRegister>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for pair<i32, GapMoveTargetsRegister>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<i32, GapMoveTargetsRegister>::construct_move_pair_move::<0, 0>(this, p1)
    }
}

impl<T: Copy, U: Copy, const N: usize, const M: usize, const K: usize>
    ConstructCopy<*mut pair<T, SmallVector<U, N>>, M, (), (), (), (), (), (), (), (), (), (), K>
    for pair<T, SmallVector<U, N>>
where
    SmallVector<U, N>: small_vector::AssignMove<M>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<T, SmallVector<U, N>>::construct_move_pair_move::<K, M>(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut pair<u32, RegallocLoopInfo>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for pair<u32, RegallocLoopInfo>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<u32, RegallocLoopInfo>::construct_move_pair_move::<0, 0>(this, p1)
    }
}

impl ConstructCopy<*mut PairUsizeConstString, 0, (), (), (), (), (), (), (), (), (), (), 0> for PairUsizeConstString {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        PairUsizeConstString::construct_move_pair_move::<0, 0>(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*mut PairCrashKeyId, 0, (), (), (), (), (), (), (), (), (), (), 0> for PairCrashKeyId {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        PairCrashKeyId::construct_move_pair_move::<0, 0>(this, p1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructCopy<*mut pair<T, ZoneVector<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for pair<T, ZoneVector<U>>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<T, ZoneVector<U>>::construct_move_pair_move::<0, 0>(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut pair<PropertyAccessTarget, PropertyAccessInfo>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for pair<PropertyAccessTarget, PropertyAccessInfo>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<PropertyAccessTarget, PropertyAccessInfo>::construct_move_pair_move::<0, 0>(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut PairBlockIndex, 0, (), (), (), (), (), (), (), (), (), (), 0> for PairBlockIndex {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        PairBlockIndex::construct_move_pair_move::<0, 0>(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut pair<OpIndex, BaseData>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for pair<OpIndex, BaseData>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<OpIndex, BaseData>::construct_move_pair_move::<0, 0>(this, p1)
    }
}

#[cfg(feature = "v8")]
impl
    ConstructCopy<
        *mut pair<OpIndex, wasm_load_elimination_reducer::BaseData>,
        0,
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
        0,
    > for pair<OpIndex, wasm_load_elimination_reducer::BaseData>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<OpIndex, wasm_load_elimination_reducer::BaseData>::construct_move_pair_move::<0, 0>(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut pair<i32, String16>, 0, (), (), (), (), (), (), (), (), (), (), 0> for pair<i32, String16> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<i32, String16>::construct_move_pair_move::<0, 0>(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut pair<*mut Block, BlockPhis>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for pair<*mut Block, BlockPhis>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<*mut Block, BlockPhis>::construct_move_pair_move::<0, 0>(this, p1)
    }
}

#[cfg(feature = "torque_base")]
impl ConstructCopy<*mut PairGenericCallable, 0, (), (), (), (), (), (), (), (), (), (), 0> for PairGenericCallable {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        PairGenericCallable::construct_move_pair_move::<0, 0>(this, p1)
    }
}

impl<T: Copy>
    ConstructCopy<
        *mut pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>,
        0,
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
        0,
    > for pair<basic_string<i8>, unique_ptr<T, default_delete<T>>>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<basic_string<i8>, unique_ptr<T, default_delete<T>>>::construct_move_string_pair_move_4(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*mut PairStringBasicStringConstValue, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringConstValue
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        PairStringBasicStringConstValue::construct_move_string_basic_string(this, p1)
    }
}

impl ConstructCopy<*mut PairStringBasicStringConstF64, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringConstF64
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { PairStringBasicStringConstF64::construct_move(this, p1) }
}

impl<T: Copy> ConstructCopy<*mut pair<basic_string<i8>, *mut T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for pair<basic_string<i8>, *mut T>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<basic_string<i8>, *mut T>::construct_move(this, p1)
    }
}

impl ConstructCopy<*mut PairStringBasicStringConstFn, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringConstFn
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { PairStringBasicStringConstFn::construct_move(this, p1) }
}

#[cfg(feature = "shell")]
impl ConstructCopy<*mut PairStringBasicStringModuleType, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringModuleType
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        PairStringBasicStringModuleType::construct_move(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut PairContextGlobalStr, 0, (), (), (), (), (), (), (), (), (), (), 0> for PairContextGlobalStr {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { PairContextGlobalStr::construct_move(this, p1) }
}

#[cfg(feature = "torque_base")]
impl
    ConstructCopy<
        *mut pair<AnnotationParameter, source_positions::SourcePosition>,
        0,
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
        0,
    > for pair<AnnotationParameter, source_positions::SourcePosition>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<AnnotationParameter, source_positions::SourcePosition>::construct_move(this, p1)
    }
}

#[cfg(feature = "redline")]
impl ConstructCopy<*mut PairStringBasicStringJsonValue, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringJsonValue
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        PairStringBasicStringJsonValue::construct_move_pair_move_2(this, p1)
    }
}

impl ConstructCopy<*mut PairStringBasicStringConstStringBasicStringConst, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringConstStringBasicStringConst
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        PairStringBasicStringConstStringBasicStringConst::construct_move_pair_move_2(this, p1)
    }
}

#[cfg(feature = "torque_base")]
impl ConstructCopy<*mut PairStringBasicStringConstJsonValue, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PairStringBasicStringConstJsonValue
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        PairStringBasicStringConstJsonValue::construct_move_pair_move_2(this, p1)
    }
}

#[cfg(feature = "shell")]
impl<T: Copy, U: Copy> ConstructCopy<*mut pair<Global<T>, Global<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for pair<Global<T>, Global<U>>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        pair::<Global<T>, Global<U>>::construct_move_pair_move_2(this, p1)
    }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<*mut pair<JitPageReference, JitPageReference>, false, (), (), (), false>
    for pair<JitPageReference, JitPageReference>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { pair::<JitPageReference, JitPageReference>::new_move_jit_page_reference(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<*mut PairWasmModuleSignatureStorage, false, (), (), (), false>
    for PairWasmModuleSignatureStorage
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { PairWasmModuleSignatureStorage::new_move_wasm_module_signature_storage(p1) }
}

#[cfg(feature = "v8")]
impl json_parser::Construct for pair<MeasureUnit, MeasureUnit> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { pair::<MeasureUnit, MeasureUnit>::construct(this) }
}

#[cfg(feature = "v8")]
impl scope::New for pair<i32, i32> {
    #[inline(always)]
    unsafe fn new() -> Self { pair::<i32, i32>::new_i32() }
}

impl scope::New for pair<usize, usize> {
    #[inline(always)]
    unsafe fn new() -> Self { pair::<usize, usize>::new_check_pair_construction_2() }
}

#[cfg(feature = "v8")]
impl scope::New for pair<usize, *const i8> {
    #[inline(always)]
    unsafe fn new() -> Self { pair::<usize, *const i8>::new_usize() }
}

impl<T: Copy> scope::New for pair<*mut T, usize> {
    #[inline(always)]
    unsafe fn new() -> Self { pair::<*mut T, usize>::new_ptr___check_pair_construction() }
}

#[cfg(feature = "v8")]
impl scope::New for pair<*mut crate::src::ast::ast::Call, *mut scopes::Scope> {
    #[inline(always)]
    unsafe fn new() -> Self { pair::<*mut crate::src::ast::ast::Call, *mut scopes::Scope>::new_call() }
}

#[cfg(feature = "v8")]
impl scope::New for pair<*mut VariableProxy, i32> {
    #[inline(always)]
    unsafe fn new() -> Self { pair::<*mut VariableProxy, i32>::new_variable_proxy() }
}

#[cfg(feature = "v8")]
impl scope::New for PairWasmModuleSignatureStorage {
    #[inline(always)]
    unsafe fn new() -> Self { PairWasmModuleSignatureStorage::new_wasm_module_signature_storage() }
}

impl<_T1: Copy, _T2: Copy> address_region::New<_T1, _T2> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(__t1: _T1, __t2: _T2) -> Self { pair::<_T1, _T2>::with_t1(__t1, __t2) }
}

pub trait New_5<T, U, _U1, _U2>: Sized {
    unsafe fn new(__u1: T, __u2: U) -> Self;
}

impl<_T1: Copy, _T2: Copy, T: Copy, U: Copy> New_5<_T1, _T2, T, U> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(__u1: _T1, __u2: _T2) -> Self { pair::<_T1, _T2>::with_u1(__u1, __u2) }
}

#[cfg(feature = "unittests")]
impl
    New_5<
        *const VariantTupleListTupleVariantTupleListTuple,
        *const VariantTupleListTupleVariantTupleListTuple,
        *const VariantTupleListTupleVariantTupleListTuple,
        *const VariantTupleListTupleVariantTupleListTuple,
    > for PairTupleVariantTupleListTupleVariantPtr
{
    #[inline(always)]
    unsafe fn new(
        __u1: *const VariantTupleListTupleVariantTupleListTuple,
        __u2: *const VariantTupleListTupleVariantTupleListTuple,
    ) -> Self {
        PairTupleVariantTupleListTupleVariantPtr::new(__u1, __u2)
    }
}

pub trait Construct<T, _U1, _U2>: Sized {
    unsafe fn construct(this: *mut Self, __p: T);
}

#[cfg(feature = "shell")]
impl Construct<*const PairStringBasicStringConstCounterPtr, basic_string<i8>, *mut d8::Counter>
    for PairStringBasicStringConstCounterPtr
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *const PairStringBasicStringConstCounterPtr) {
        PairStringBasicStringConstCounterPtr::construct_from_string(this, __p)
    }
}

pub trait New_4<T>: Sized {
    unsafe fn new(__p: T) -> Self;
}

impl<_T1: Copy, _T2: Copy> New_4<pair<_T1, _T2>> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(__p: pair<_T1, _T2>) -> Self { pair::<_T1, _T2>::from_pair_move_2(__p) }
}

impl<_T1: Copy, _T2: Copy> New_4<*mut pair<_T1, _T2>> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(__p: *mut pair<_T1, _T2>) -> Self { pair::<_T1, _T2>::from_pair_move_4(__p) }
}

#[cfg(feature = "shell")]
impl<T: Copy>
    Construct<*mut pair<PairStringBasicStringModuleType, Global<T>>, PairStringBasicStringModuleType, Global<T>>
    for pair<PairStringBasicStringModuleType, Global<T>>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut pair<PairStringBasicStringModuleType, Global<T>>) {
        pair::<PairStringBasicStringModuleType, Global<T>>::construct_from_pair(this, __p)
    }
}

impl Construct<*mut PairStringBasicStringConstStringBasicStringConst, basic_string<i8>, basic_string<i8>>
    for PairStringBasicStringConstStringBasicStringConst
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut PairStringBasicStringConstStringBasicStringConst) {
        PairStringBasicStringConstStringBasicStringConst::construct_from_pair(this, __p)
    }
}

#[cfg(feature = "v8")]
impl Construct<*mut PairStringBasicStringConstOrderedStats, basic_string<i8>, OrderedStats>
    for PairStringBasicStringConstOrderedStats
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut PairStringBasicStringConstOrderedStats) {
        PairStringBasicStringConstOrderedStats::construct_from_pair(this, __p)
    }
}

#[cfg(feature = "v8")]
impl Construct<*mut PairStringBasicStringConstPhaseStats, basic_string<i8>, PhaseStats>
    for PairStringBasicStringConstPhaseStats
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut PairStringBasicStringConstPhaseStats) {
        PairStringBasicStringConstPhaseStats::construct_from_pair(this, __p)
    }
}

#[cfg(feature = "torque_base")]
impl Construct<*mut PairStringBasicStringConstJsonValue, basic_string<i8>, JsonValue>
    for PairStringBasicStringConstJsonValue
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut PairStringBasicStringConstJsonValue) {
        PairStringBasicStringConstJsonValue::construct_from_pair(this, __p)
    }
}

#[cfg(feature = "shell")]
impl Construct<*mut PairModuleGlobalConst, Global<Module>, basic_string<i8>> for PairModuleGlobalConst {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut PairModuleGlobalConst) {
        PairModuleGlobalConst::construct_from_pair(this, __p)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*mut PairStringBasicStringConstValue, basic_string<i8>, value::Value>
    for PairStringBasicStringConstValue
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut PairStringBasicStringConstValue) {
        PairStringBasicStringConstValue::construct_from_pair_value(this, __p)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*mut pair<*mut i8, bool>, *mut i8, bool> for PairStringBasicStringConstBool {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut pair<*mut i8, bool>) {
        PairStringBasicStringConstBool::construct_from_pair_bool(this, __p)
    }
}

#[cfg(feature = "v8")]
impl Construct<*mut pair<*const i8, *const i8>, *const i8, *const i8>
    for PairStringBasicStringConstStringBasicStringConst
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut pair<*const i8, *const i8>) {
        PairStringBasicStringConstStringBasicStringConst::construct_from_pair_str(this, __p)
    }
}

#[cfg(feature = "mksnapshot")]
impl Construct<*mut pair<*const i8, i32>, *const i8, i32> for PairStringBasicStringConstI32 {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut pair<*const i8, i32>) {
        PairStringBasicStringConstI32::construct_from_pair_i32(this, __p)
    }
}

impl Construct<*mut PairStringBasicStringConstUsize, basic_string<i8>, usize> for PairStringBasicStringConstUsize {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut PairStringBasicStringConstUsize) {
        PairStringBasicStringConstUsize::construct_from_pair_string(this, __p)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*mut PairStringBasicStringConstCanonicalTypeIndex, basic_string<i8>, CanonicalTypeIndex>
    for PairStringBasicStringConstCanonicalTypeIndex
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut PairStringBasicStringConstCanonicalTypeIndex) {
        PairStringBasicStringConstCanonicalTypeIndex::construct_from_pair_string(this, __p)
    }
}

#[cfg(feature = "v8")]
impl Construct<*mut PairU32ConstNameMap, u32, AdaptiveMap<WireBytesRef>> for PairU32ConstNameMap {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut PairU32ConstNameMap) {
        PairU32ConstNameMap::construct_from_pair_2(this, __p)
    }
}

impl Construct<*mut PairDefinitionLocationConst, DefinitionLocation, basic_string<i8>> for PairDefinitionLocationConst {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut PairDefinitionLocationConst) {
        PairDefinitionLocationConst::construct_from_pair_2(this, __p)
    }
}

#[cfg(feature = "cctest")]
impl Construct<*mut pair<*const rt::c_void, CodeEventEntry>, *const rt::c_void, CodeEventEntry>
    for pair<*const rt::c_void, CodeEventEntry>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut pair<*const rt::c_void, CodeEventEntry>) {
        pair::<*const rt::c_void, CodeEventEntry>::construct_from_pair_2(this, __p)
    }
}

pub trait Construct_3<_Args10, T, const N: usize>: Sized {
    unsafe fn construct(this: *mut Self, __pc: piecewise_construct_t, __first_args: tuple<_Args10>, __second_args: T);
}

#[cfg(feature = "v8")]
impl<_Args10: Copy, _Args20: Copy, _T1: Copy, _T2: Copy>
    v8_profiler::New<piecewise_construct_t, tuple<_Args10>, tuple<_Args20>> for pair<_T1, _T2>
where
    Self: New_3<_Args10, _Args20>,
{
    #[inline(always)]
    unsafe fn new(__pc: piecewise_construct_t, __first_args: tuple<_Args10>, __second_args: tuple<_Args20>) -> Self {
        pair::<_T1, _T2>::with_pc_2::<_Args10, _Args20>(__pc, __first_args, __second_args)
    }
}

#[cfg(feature = "v8")]
impl Construct_3<*mut i32, TupleIsolatePtrRef, 0> for pair<i32, AllocationTrackerScriptData> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __pc: piecewise_construct_t,
        __first_args: tuple<*mut i32>,
        __second_args: TupleIsolatePtrRef,
    ) {
        pair::<i32, AllocationTrackerScriptData>::construct_with_pc_isolate(this, __pc, __first_args, __second_args)
    }
}

impl Construct_3<*mut basic_string<i8>, tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>, 0>
    for PairStringBasicStringConstFn
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __pc: piecewise_construct_t,
        __first_args: tuple<*mut basic_string<i8>>,
        __second_args: tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
    ) {
        PairStringBasicStringConstFn::construct_with_pc_fn(this, __pc, __first_args, __second_args)
    }
}

impl<_T1: Copy, T: Copy, _T2: Copy, const N: usize> Construct_3<*const _T1, tuple<*mut T>, N> for pair<_T1, _T2>
where
    _T2: ConstructCopy<T, N, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __pc: piecewise_construct_t,
        __first_args: tuple<*const _T1>,
        __second_args: tuple<*mut T>,
    ) {
        pair::<_T1, _T2>::construct_with_pc_piecewise_construct_t_2::<T, N>(this, __pc, __first_args, __second_args)
    }
}

#[cfg(feature = "v8")]
impl v8_profiler::New<piecewise_construct_t, tuple<*mut usize>, TupleContextLocalMove> for PairUsizeConstContext {
    #[inline(always)]
    unsafe fn new(
        __pc: piecewise_construct_t,
        __first_args: tuple<*mut usize>,
        __second_args: TupleContextLocalMove,
    ) -> Self {
        PairUsizeConstContext::with_pc_usize_ref(__pc, __first_args, __second_args)
    }
}

impl<A0: Copy, A1: Copy> modules_fuzztest::AssignMove<*const pair<A0, A1>, (), ()> for pair<A0, A1> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, __p: *const Self) -> *mut Self { pair::<A0, A1>::assign(this, __p) }
}

impl<_T1: Copy, _T2: Copy> modules_fuzztest::AssignMove<*mut pair<_T1, _T2>, (), ()> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, __p: *mut Self) -> *mut Self { pair::<_T1, _T2>::assign_move(this, __p) }
}

pub trait New_2<_Args10>: Sized {
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self;
}

pub trait New_3<_Args10, _Args20>: Sized {
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: *mut tuple<_Args20>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) -> Self;
}

pub trait Construct_2<_Args10>: Sized {
    unsafe fn construct(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<_Args10>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    );
}

impl<_T1: Copy, _T2: Copy> New_2<*const _T1> for pair<_T1, _T2>
where
    _T2: scope::New,
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        pair::<_T1, _T2>::with_piecewise_construct_t(p1, __first_args, __second_args, p4, p5)
    }
}

impl<_T1: Copy, _T2: Copy> New_2<*mut _T1> for pair<_T1, _T2>
where
    _T2: scope::New,
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        pair::<_T1, _T2>::with_piecewise_construct_t_0_2(p1, __first_args, __second_args, p4, p5)
    }
}

impl<_T1: Copy, _T2: Copy> New_3<*const _T1, *mut _T2> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: *mut tuple<*mut _T2>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) -> Self {
        pair::<_T1, _T2>::with_piecewise_construct_t_2(p1, __first_args, __second_args, p4, p5)
    }
}

#[cfg(feature = "unittests")]
impl New_3<*mut i32, *const i32> for pair<i32, i32> {
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut i32>,
        __second_args: *mut tuple<*const i32>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) -> Self {
        pair::<i32, i32>::with_piecewise_construct_t_i32_move(p1, __first_args, __second_args, p4, p5)
    }
}

impl<_T1: Copy, _T2: Copy> Construct_2<*const _T1> for pair<_T1, _T2>
where
    _T2: json_parser::Construct,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) {
        pair::<_T1, _T2>::construct_with_piecewise_construct_t(this, p1, __first_args, __second_args, p4, p5)
    }
}

impl<_T1: Copy, _T2: Copy> Construct_2<*mut _T1> for pair<_T1, _T2>
where
    _T2: json_parser::Construct,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut _T1>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) {
        pair::<_T1, _T2>::construct_with_piecewise_construct_t_move_tuple_ref(
            this,
            p1,
            __first_args,
            __second_args,
            p4,
            p5,
        )
    }
}

#[cfg(feature = "redline")]
impl New_3<*mut basic_string_view<i8, CharTraitsI8>, *mut BindingInfo>
    for PairStringViewBasicStringViewConstBindingInfo
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut TupleStringViewMove,
        __second_args: *mut tuple<*mut BindingInfo>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) -> Self {
        PairStringViewBasicStringViewConstBindingInfo::with_piecewise_construct_t_string_view(
            p1,
            __first_args,
            __second_args,
            p4,
            p5,
        )
    }
}

impl<_T1: Copy, _T2: Copy> New_3<*const _T1, *const _T2> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const _T1>,
        __second_args: *mut tuple<*const _T2>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) -> Self {
        pair::<_T1, _T2>::with_piecewise_construct_t_3(p1, __first_args, __second_args, p4, p5)
    }
}

// [pairs.spec], specialized algorithms

#[inline]
pub unsafe fn eq(__x: pair<i32, i32>, __y: pair<i32, i32>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

pub trait Eq<_T1, _T2>: Sized {
    unsafe fn eq(__x: Self, __y: Self) -> bool;
}

pub trait Eq_2: Sized {
    unsafe fn eq(__x: Self, __y: Self) -> bool;
}

#[inline]
pub unsafe fn eq_fn<T: Copy>(__x: pair<Option<T>, *mut rt::c_void>, __y: pair<Option<T>, *mut rt::c_void>) -> bool {
    rt::fn_address(__x.first) == rt::fn_address(__y.first) && __x.second == __y.second
}

impl Eq<i32, i32> for pair<i32, i32> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq(__x, __y) }
}

#[cfg(feature = "unittests")]
impl Eq<InterpreterStateKey, InterpreterStateKey> for *const pair<InterpreterStateKey, InterpreterStateKey> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_interpreter_state_key(__x, __y) }
}

#[cfg(feature = "v8")]
impl Eq<i32, i8> for pair<i32, i8> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_i32(__x, __y) }
}

#[cfg(feature = "v8")]
impl Eq<isize, i8> for pair<isize, i8> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_isize_i8(__x, __y) }
}

#[cfg(feature = "unittests")]
impl Eq_2 for pair<u32, u8> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_u32(__x, __y) }
}

#[cfg(feature = "torque_base")]
impl Eq<usize, *mut Symbol> for pair<usize, *mut Symbol> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { utility::eq(__x, __y) }
}

#[cfg(feature = "v8")]
impl Eq<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>> for PairSharedFunctionInfoTagged {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_shared_function_info(__x, __y) }
}

#[cfg(feature = "unittests")]
impl Eq_2 for pair<VariableAllocationInfo, i32> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_variable_allocation_info(__x, __y) }
}

#[cfg(feature = "v8")]
impl Eq<*mut Node, ZoneCompactSet<MapRef>> for PairNodePtr {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_node_ptr_const_map_ref(__x, __y) }
}

#[cfg(feature = "v8")]
impl Eq<*mut Node, LoadEliminationFieldInfo> for *const pair<*mut Node, LoadEliminationFieldInfo> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_node_ptr_const_field_info(__x, __y) }
}

#[cfg(feature = "v8")]
impl Eq<OpIndex, i32> for pair<OpIndex, i32> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_op_index(__x, __y) }
}

pub trait Cmp<T, _T1, _T2>: Sized {
    unsafe fn cmp(__x: Self, __y: Self) -> T;
}

#[inline]
pub unsafe fn cmp<_T1: Copy, _T2: Copy>(__x: pair<_T1, _T2>, __y: pair<_T1, _T2>) -> strong_ordering
where
    Closure: compare::Call<_T1> + compare::Call<_T2>,
{
    let c = <Closure as compare::Call<_T1>>::call(SYNTH_THREE_WAY_STATIC.p(), __x.first, __y.first);
    if !eq_strong_ordering_2(c, CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    <Closure as compare::Call<_T2>>::call(SYNTH_THREE_WAY_STATIC.p(), __x.second, __y.second)
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn cmp_string<_T2: Copy>(
    __x: *const pair<basic_string<i8>, _T2>,
    __y: *const pair<basic_string<i8>, _T2>,
) -> strong_ordering
where
    Closure: compare::Call<_T2>,
{
    let c = Closure::call_string(SYNTH_THREE_WAY_STATIC.p(), &raw const (*__x).first, &raw const (*__y).first);
    if !eq_strong_ordering_2(c, CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    <Closure as compare::Call<_T2>>::call(SYNTH_THREE_WAY_STATIC.p(), (*__x).second, (*__y).second)
}

#[cfg(feature = "v8")]
impl Cmp<weak_ordering, i32, String16> for *const pair<i32, String16> {
    #[inline(always)]
    unsafe fn cmp(__x: Self, __y: Self) -> weak_ordering { cmp_i32(__x, __y) }
}

impl<_T1: Copy, _T2: Copy> Cmp<strong_ordering, _T1, _T2> for pair<_T1, _T2>
where
    Closure: compare::Call<_T1> + compare::Call<_T2>,
{
    #[inline(always)]
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering { cmp::<_T1, _T2>(__x, __y) }
}

#[cfg(feature = "shell")]
impl<_T2: Copy> Cmp<strong_ordering, basic_string<i8>, _T2> for *const pair<basic_string<i8>, _T2>
where
    Closure: compare::Call<_T2>,
{
    #[inline(always)]
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering { cmp_string::<_T2>(__x, __y) }
}

#[inline]
pub unsafe fn swap<_T1: Copy, _T2: Copy>(__x: *mut pair<_T1, _T2>, __y: *mut pair<_T1, _T2>) {
    pair::<_T1, _T2>::swap(__x, __y);
}

#[inline]
pub unsafe fn swap_string<T: Copy>(__x: *mut pair<basic_string<i8>, *mut T>, __y: *mut pair<basic_string<i8>, *mut T>) {
    pair::<basic_string<i8>, *mut T>::swap_string(__x, __y);
}

impl<_T1: Copy, _T2: Copy> Swap<_T1, _T2> for *mut pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn swap(__x: Self, __y: Self) { swap::<_T1, _T2>(__x, __y) }
}

#[inline]
pub unsafe fn make_pair<T: Copy, U: Copy>(__t1: T, __t2: U) -> pair<T, U> { pair::<T, U>::with_u1(__t1, __t2) }

#[inline]
pub unsafe fn make_pair_2<T: Copy, U: Copy>(__t1: T, __t2: U) -> pair<T, U> { pair::<T, U>::with_t1(__t1, __t2) }

#[inline]
pub unsafe fn make_pair_i8<const N: usize, _T2: Copy>(__t1: *const [i8; N], __t2: _T2) -> pair<*const i8, _T2> {
    pair::<*const i8, _T2>::with_u1_move_2::<[i8; N]>(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i8_i8<const N: usize, const M: usize>(
    __t1: *const [i8; N],
    __t2: *const [i8; M],
) -> pair<*const i8, *const i8> {
    pair::<*const i8, *const i8>::with_t1(__t1 as *const i8, __t2 as *const i8)
}

#[inline]
pub unsafe fn make_pair_move<T: Copy, _T2: Copy>(__t1: T, __t2: *mut _T2) -> pair<T, _T2>
where
    _T2: modules_fuzztest::New<*mut _T2, false, (), (), (), false>,
{
    pair::<T, _T2>::with_u1_3::<_T2, false, (), (), ()>(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_3<T: Copy, U: Copy, V: Copy>(ret: *mut pair<T, U>, __t1: V, __t2: *mut U)
where
    T: ConstructCopy<V, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    pair::<T, U>::construct_with_u1_3::<V>(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_unique_ptr_move<T: Copy, U: Copy, V: Copy>(
    ret: *mut pair<T, unique_ptr<U, default_delete<U>>>,
    __t1: V,
    __t2: *mut unique_ptr<U, default_delete<U>>,
) where
    T: ConstructCopy<V, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    pair::<T, unique_ptr<U, default_delete<U>>>::construct_with_u1_move::<V>(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_ref<T: Copy, U: Copy, V: Copy>(ret: *mut pair<T, U>, __t1: T, __t2: V)
where
    U: ConstructCopy<V, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    pair::<T, U>::construct_with_u1_2::<V, 0>(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_4<T: Copy, U: Copy>(__t1: T, __t2: *mut U) -> pair<T, U> { pair::<T, U>::with_u1_2(__t1, __t2) }

#[inline]
pub unsafe fn make_pair_move_2<_T1: Copy, T: Copy, U: Copy>(ret: *mut pair<_T1, T>, __t1: *mut _T1, __t2: U)
where
    _T1: ConstructCopy<*mut _T1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    T: ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    pair::<_T1, T>::construct_with_u1_4::<*mut _T1, U>(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string<T: Copy>(
    ret: *mut pair<basic_string<i8>, T>,
    __t1: *mut basic_string<i8>,
    __t2: *mut T,
) {
    pair::<basic_string<i8>, T>::construct_with_u1_ref(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string_ref<T: Copy>(
    ret: *mut pair<basic_string<i8>, T>,
    __t1: *mut basic_string<i8>,
    __t2: *mut T,
) where
    T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    pair::<basic_string<i8>, T>::construct_with_u1_ref_3(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_move_i8<_T1: Copy, const N: usize>(__t1: _T1, __t2: *const [i8; N]) -> pair<_T1, *const i8> {
    pair::<_T1, *const i8>::with_u1_i8::<N>(__t1, __t2)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __get_pair {
    pub _empty: u8,
}

impl __get_pair {
    #[inline]
    pub unsafe fn get<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *const _T1 { &raw const (*__p).first }
}

#[inline]
pub unsafe fn get<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *const _T1 { __get_pair::get::<_T1, _T2>(__p) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct piecewise_construct_t {
    pub _empty: u8,
}

pub const PIECEWISE_CONSTRUCT: piecewise_construct_t = piecewise_construct_t { _empty: 0 };

pub static PIECEWISE_CONSTRUCT_STATIC: rt::Const<piecewise_construct_t> = rt::Const::new(PIECEWISE_CONSTRUCT);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PriorityTag1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PriorityTag0 {
    pub _empty: u8,
}

/// This tag allows defining non-standard exposition-only constructors while
/// preventing users from being able to use them, since this reserved-name tag
/// needs to be used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __private_constructor_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __scope_guard<_Func> {
    pub __func: _Func,
}

impl<_Func: Copy> __scope_guard<_Func> {
    #[inline]
    pub unsafe fn new(__func: _Func) -> Self { Self { __func } }
}

#[inline]
pub unsafe fn __make_scope_guard<_Func: Copy>(ret: *mut __scope_guard<_Func>, __func: _Func) {
    *ret = __scope_guard::<_Func>::new(__func);
}

#[inline]
pub unsafe fn swap_ref<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ref_2<_Tp: Copy, const N: bool, T: Copy, U: Copy, V: Copy>(__x: *mut _Tp, __y: *mut _Tp)
where
    _Tp: rt::Destroy + modules_fuzztest::New<*mut _Tp, N, T, U, V, N> + modules_fuzztest::AssignMove<*mut _Tp, (), ()>,
{
    rt::scoped!(_Tp, t = <_Tp as modules_fuzztest::New<*mut _Tp, N, T, U, V, N>>::new(__x));
    <_Tp as modules_fuzztest::AssignMove<*mut _Tp, (), ()>>::assign_move(__x, __y);
    <_Tp as modules_fuzztest::AssignMove<*mut _Tp, (), ()>>::assign_move(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_ref_3<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp)
where
    _Tp: modules_fuzztest::AssignMove<*mut _Tp, (), ()>,
{
    let mut t = *__x;
    <_Tp as modules_fuzztest::AssignMove<*mut _Tp, (), ()>>::assign_move(__x, __y);
    <_Tp as modules_fuzztest::AssignMove<*mut _Tp, (), ()>>::assign_move(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_ref_4<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp) {}

#[inline]
pub unsafe fn swap_ref_5<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp)
where
    _Tp: functional::AssignMove,
{
    let t = *__x;
    <_Tp as functional::AssignMove>::assign_move(__x, *__y);
    <_Tp as functional::AssignMove>::assign_move(__y, t);
}

#[inline]
pub unsafe fn swap_ref_6<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp)
where
    _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0> + zone_containers::AssignMove,
{
    rt::local!(
        _Tp,
        t = <_Tp as ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(__x)
    );
    <_Tp as zone_containers::AssignMove>::assign_move(__x, __y);
    <_Tp as zone_containers::AssignMove>::assign_move(__y, t);
}

pub unsafe fn __try_key_extraction_impl_priority_tag<_WithKey: Copy, _WithoutKey: Copy, T: Copy, U: Copy>(
    p1: PriorityTag0,
    p2: _WithKey,
    __without_key: _WithoutKey,
    __args: T,
) -> pair<U, bool>
where
    _WithoutKey: Call_5<T, U>,
{
    <_WithoutKey as Call_5<T, U>>::call(&raw const __without_key, __args)
}

pub unsafe fn __try_key_extraction_impl<
    _WithKey: Copy,
    _WithoutKey: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>(
    p1: PriorityTag0,
    p2: _WithKey,
    __without_key: _WithoutKey,
    __args: T,
    __args_5: U,
) -> pair<V, bool>
where
    _WithoutKey: Call_6<T, U, V, W, X>,
{
    <_WithoutKey as Call_6<T, U, V, W, X>>::call(&raw const __without_key, __args, __args_5)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_tree_iterator_pair<_KeyT: Copy, _Arg: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<
        _KeyT,
        less<_KeyT>,
        allocator<_KeyT>,
        _Arg,
        __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>,
    >,
    p3: TreeEmplaceUniqueClosure_2<
        _KeyT,
        less<_KeyT>,
        allocator<_KeyT>,
        _Arg,
        __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>,
    >,
    __arg: *mut _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut __tree_node_2<_KeyT>>, bool>
where
    unique_ptr_2<__tree_node_2<_KeyT>, __tree_node_destructor<allocator<__tree_node_2<_KeyT>>>>: rt::Destroy,
    __default_three_way_comparator<_KeyT>: Call<_KeyT, _KeyT>,
    __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>: ConstructNode<
            _KeyT,
            unique_ptr_2<__tree_node_2<_KeyT>, __tree_node_destructor<allocator<__tree_node_2<_KeyT>>>>,
            _Arg,
        >,
{
    TreeEmplaceUniqueClosure::<_KeyT, less<_KeyT>, allocator<_KeyT>, _Arg, __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>>::call_2(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_void<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    p1: PriorityTag1,
    __with_key: TreeInsertRangeUniqueClosure<_KeyT, T, U, V, W, X>,
    p3: TreeInsertRangeUniqueClosure_2<_KeyT, T, U, V, W, X>,
    __arg: *const _KeyT,
) where
    TreeInsertRangeUniqueClosure<_KeyT, T, U, V, W, X>: tree::Call<_KeyT>,
{
    <TreeInsertRangeUniqueClosure<_KeyT, T, U, V, W, X> as tree::Call<_KeyT>>::call(
        &raw const __with_key,
        __arg,
        __arg,
    );
}

pub trait TryKeyExtractionImpl_4<T, U, V, W, X, Y, _Arg, _KeyT, _WithKey, _WithoutKey>: Sized {
    unsafe fn __try_key_extraction_impl(p1: PriorityTag1, __with_key: _WithKey, p3: _WithoutKey, __arg: _Arg);
}

pub unsafe fn __try_key_extraction_impl_with_key_pair<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
    U: Copy,
>(
    p1: PriorityTag1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __arg: *mut _KeyT,
) -> pair<T, bool>
where
    _WithKey: hash_table::Call<_KeyT, *mut _KeyT, T, (), (), U>,
{
    <_WithKey as hash_table::Call<_KeyT, *mut _KeyT, T, (), (), U>>::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key<_WithKey: Copy, _WithoutKey: Copy, _KeyT: Copy, T: Copy, U: Copy>(
    p1: PriorityTag1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __arg: *const _KeyT,
) -> pair<T, bool>
where
    _WithKey: hash_table::Call<_KeyT, *const _KeyT, T, (), (), U>,
{
    <_WithKey as hash_table::Call<_KeyT, *const _KeyT, T, (), (), U>>::call(&raw const __with_key, __arg, __arg)
}

pub trait TryKeyExtractionImpl_2<_WithKey, _WithoutKey, T, U, _KeyT, _Ret, _Arg, V, W, X>: Sized {
    unsafe fn __try_key_extraction_impl(p1: PriorityTag1, __with_key: _WithKey, p3: _WithoutKey, __arg: T) -> _Ret;
}

pub unsafe fn __try_key_extraction_impl_with_key_tree_iterator_pair_2<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<_KeyT, T, allocator<_KeyT>, *const _KeyT, __tree<_KeyT, T, allocator<_KeyT>>>,
    p3: TreeEmplaceUniqueClosure_2<_KeyT, T, allocator<_KeyT>, *const _KeyT, __tree<_KeyT, T, allocator<_KeyT>>>,
    __arg: *const _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut U>, bool>
where
    unique_ptr_2<U, __tree_node_destructor<allocator<U>>>: rt::Destroy,
    __tree<_KeyT, T, allocator<_KeyT>>: FindEqual<_KeyT, V, W>
        + ConstructNode<_KeyT, unique_ptr_2<U, __tree_node_destructor<allocator<U>>>, *const _KeyT>,
{
    TreeEmplaceUniqueClosure::<_KeyT, T, allocator<_KeyT>, *const _KeyT, __tree<_KeyT, T, allocator<_KeyT>>>::call::<
        _KeyT,
        U,
        V,
        W,
    >(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_tree_iterator_pair_3<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    _Arg: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<_KeyT, T, U, _Arg, __tree<_KeyT, T, U>>,
    p3: TreeEmplaceUniqueClosure_2<_KeyT, T, U, _Arg, __tree<_KeyT, T, U>>,
    __arg: *mut _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut V>, bool>
where
    unique_ptr_2<V, __tree_node_destructor<Y>>: rt::Destroy,
    __tree<_KeyT, T, U>:
        FindEqual<_KeyT, W, X> + ConstructNode<_KeyT, unique_ptr_2<V, __tree_node_destructor<Y>>, _Arg>,
{
    TreeEmplaceUniqueClosure::<_KeyT, T, U, _Arg, __tree<_KeyT, T, U>>::call_3::<_KeyT, _KeyT, V, W, X, Y>(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_tree_iterator_pair_move<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<
        _KeyT,
        T,
        ZoneAllocator<_KeyT>,
        _KeyT,
        __tree_2<_KeyT, T, ZoneAllocator<_KeyT>, ZoneAllocator<U>>,
    >,
    p3: TreeEmplaceUniqueClosure_2<
        _KeyT,
        T,
        ZoneAllocator<_KeyT>,
        _KeyT,
        __tree_2<_KeyT, T, ZoneAllocator<_KeyT>, ZoneAllocator<U>>,
    >,
    __arg: *mut _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut U>, bool>
where
    unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>: rt::Destroy,
    __tree_2<_KeyT, T, ZoneAllocator<_KeyT>, ZoneAllocator<U>>: FindEqual<_KeyT, V, W>,
    U: tree::Construct<*mut ZoneAllocator<U>, _KeyT, ZoneAllocator<U>, _KeyT>,
{
    TreeEmplaceUniqueClosure::<
        _KeyT,
        T,
        ZoneAllocator<_KeyT>,
        _KeyT,
        __tree_2<_KeyT, T, ZoneAllocator<_KeyT>, ZoneAllocator<U>>,
    >::call_4::<_KeyT, V, W>(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_tree_iterator_pair_4<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<_KeyT, T, U, *const _KeyT, __tree_2<_KeyT, T, U, V>>,
    p3: TreeEmplaceUniqueClosure_2<_KeyT, T, U, *const _KeyT, __tree_2<_KeyT, T, U, V>>,
    __arg: *const _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut W>, bool>
where
    unique_ptr_2<W, __tree_node_destructor<V>>: rt::Destroy,
    __tree_2<_KeyT, T, U, V>: FindEqual<_KeyT, X, Y>,
    V: Allocate<W>,
    W: tree::Construct<*mut V, _KeyT, V, *const _KeyT>,
{
    TreeEmplaceUniqueClosure::<_KeyT, T, U, *const _KeyT, __tree_2<_KeyT, T, U, V>>::call_5::<_KeyT, W, X, Y>(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_with_key_ptr___tree_iterator_pair<T: Copy, U: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<
        *const T,
        U,
        allocator<*const T>,
        *const T,
        __tree<*const T, U, allocator<*const T>>,
    >,
    p3: TreeEmplaceUniqueClosure_2<
        *const T,
        U,
        allocator<*const T>,
        *const T,
        __tree<*const T, U, allocator<*const T>>,
    >,
    __arg: *mut *const T,
) -> pair<__tree_iterator<*const T, *mut __tree_node<*const T, *const T>>, bool>
where
    unique_ptr_2<__tree_node<*const T, *const T>, __tree_node_destructor<allocator<__tree_node<*const T, *const T>>>>:
        rt::Destroy,
    __tree<*const T, U, allocator<*const T>>: FindEqual<*const T, (), ()>,
{
    TreeEmplaceUniqueClosure::<*const T, U, allocator<*const T>, *const T, __tree<*const T, U, allocator<*const T>>>::call_ptr_move(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_with_key_tree_iterator_pair_5<_KeyT: Copy, T: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<_KeyT, T, allocator<_KeyT>, *const _KeyT, __tree<_KeyT, T, allocator<_KeyT>>>,
    p3: TreeEmplaceUniqueClosure_2<_KeyT, T, allocator<_KeyT>, *const _KeyT, __tree<_KeyT, T, allocator<_KeyT>>>,
    __arg: *const _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut __tree_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__tree_node<_KeyT, _KeyT>, __tree_node_destructor<allocator<__tree_node<_KeyT, _KeyT>>>>: rt::Destroy,
    __tree<_KeyT, T, allocator<_KeyT>>: FindEqual<_KeyT, (), ()>,
{
    TreeEmplaceUniqueClosure::<_KeyT, T, allocator<_KeyT>, *const _KeyT, __tree<_KeyT, T, allocator<_KeyT>>>::call_6(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_tree_iterator_pair_6<_KeyT: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<
        _KeyT,
        less<_KeyT>,
        allocator<_KeyT>,
        *const _KeyT,
        __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>,
    >,
    p3: TreeEmplaceUniqueClosure_2<
        _KeyT,
        less<_KeyT>,
        allocator<_KeyT>,
        *const _KeyT,
        __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>,
    >,
    __arg: *const _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut __tree_node_2<_KeyT>>, bool>
where
    unique_ptr_2<__tree_node_2<_KeyT>, __tree_node_destructor<allocator<__tree_node_2<_KeyT>>>>: rt::Destroy,
    __default_three_way_comparator<_KeyT>: Call<_KeyT, _KeyT>,
    __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>: ConstructNode<
            _KeyT,
            unique_ptr_2<__tree_node_2<_KeyT>, __tree_node_destructor<allocator<__tree_node_2<_KeyT>>>>,
            *const _KeyT,
        >,
{
    TreeEmplaceUniqueClosure::<
        _KeyT,
        less<_KeyT>,
        allocator<_KeyT>,
        *const _KeyT,
        __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>,
    >::call_7(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_hash_node_ptr___hash_iterator_pair<_KeyT: Copy>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosure<
        _KeyT,
        hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        *mut _KeyT,
        __hash_table<_KeyT, hash<_KeyT>, equal_to<_KeyT>>,
    >,
    p3: HashTableEmplaceUniqueClosure_2<
        _KeyT,
        hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        *mut _KeyT,
        __hash_table<_KeyT, hash<_KeyT>, equal_to<_KeyT>>,
    >,
    __arg: *mut _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__hash_node<_KeyT, _KeyT>, __hash_node_destructor<allocator<__hash_node<_KeyT, _KeyT>>>>: rt::Destroy,
    _KeyT: HashValue + signature::Eq,
{
    HashTableEmplaceUniqueClosure::<
        _KeyT,
        hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        *mut _KeyT,
        __hash_table<_KeyT, hash<_KeyT>, equal_to<_KeyT>>,
    >::call_ref(&raw const __with_key, __arg, __arg)
}

impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    TryKeyExtractionImpl_4<
        _KeyT,
        T,
        U,
        V,
        W,
        X,
        *const _KeyT,
        _KeyT,
        TreeInsertRangeUniqueClosure<_KeyT, T, U, V, W, X>,
        TreeInsertRangeUniqueClosure_2<_KeyT, T, U, V, W, X>,
    > for PriorityTag1
where
    TreeInsertRangeUniqueClosure<_KeyT, T, U, V, W, X>: tree::Call<_KeyT>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: TreeInsertRangeUniqueClosure<_KeyT, T, U, V, W, X>,
        p3: TreeInsertRangeUniqueClosure_2<_KeyT, T, U, V, W, X>,
        __arg: *const _KeyT,
    ) {
        __try_key_extraction_impl_with_key_void::<_KeyT, T, U, V, W, X>(p1, __with_key, p3, __arg)
    }
}

impl<_WithKey: Copy, _WithoutKey: Copy, _KeyT: Copy, T: Copy, U: Copy>
    TryKeyExtractionImpl_2<_WithKey, _WithoutKey, *const _KeyT, T, _KeyT, pair<T, bool>, *const _KeyT, U, (), ()>
    for PriorityTag1
where
    _WithKey: hash_table::Call<_KeyT, *const _KeyT, T, (), (), U>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __arg: *const _KeyT,
    ) -> pair<T, bool> {
        __try_key_extraction_impl_with_key::<_WithKey, _WithoutKey, _KeyT, T, U>(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "redline")]
impl
    TryKeyExtractionImpl_4<
        u32,
        less<u32>,
        allocator<u32>,
        __wrap_iter<*mut u32>,
        TreeU32U32Allocator,
        __tree_node_2<u32>,
        *mut u32,
        u32,
        TreeInsertRangeUniqueClosureU32PtrWrapIter,
        TreeInsertRangeUniqueClosureU32PtrWrapIter_2,
    > for PriorityTag1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: TreeInsertRangeUniqueClosureU32PtrWrapIter,
        p3: TreeInsertRangeUniqueClosureU32PtrWrapIter_2,
        __arg: *mut u32,
    ) {
        crate::experimental::redline::copies::lib::utility::__try_key_extraction_impl(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_pair_move<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosure_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >,
    __arg: *mut pair<_KeyT, T>,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __tree_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
    >: FindEqual<_KeyT, V, W>,
{
    TreeEmplaceUniqueClosure::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >::call_pair_move::<V, W>(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_2<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>(
    p1: PriorityTag1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __arg: *mut pair<_KeyT, T>,
) -> pair<U, bool>
where
    _WithKey: hash_table::Call<_KeyT, *mut pair<_KeyT, T>, U, V, W, X>,
{
    <_WithKey as hash_table::Call<_KeyT, *mut pair<_KeyT, T>, U, V, W, X>>::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_with_key_pair_pair<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>(
    p1: PriorityTag1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __arg: *const pair<_KeyT, T>,
) -> pair<U, bool>
where
    _WithKey: hash_table::Call<_KeyT, *const pair<_KeyT, T>, U, V, W, X>,
{
    <_WithKey as hash_table::Call<_KeyT, *const pair<_KeyT, T>, U, V, W, X>>::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_i32<T: Copy>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
        __unordered_map_hasher<i32, pair<i32, unique_ptr<T, default_delete<T>>>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, unique_ptr<T, default_delete<T>>>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, unique_ptr<T, default_delete<T>>>>,
        pair<i32, unique_ptr<T, default_delete<T>>>,
        __hash_table<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
        __unordered_map_hasher<i32, pair<i32, unique_ptr<T, default_delete<T>>>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, unique_ptr<T, default_delete<T>>>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, unique_ptr<T, default_delete<T>>>>,
        pair<i32, unique_ptr<T, default_delete<T>>>,
        __hash_table<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
    >,
    __arg: *mut pair<i32, unique_ptr<T, default_delete<T>>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
                    pair<i32, unique_ptr<T, default_delete<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    HashTableEmplaceUniqueClosure::<
        __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
        __unordered_map_hasher<i32, pair<i32, unique_ptr<T, default_delete<T>>>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, unique_ptr<T, default_delete<T>>>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, unique_ptr<T, default_delete<T>>>>,
        pair<i32, unique_ptr<T, default_delete<T>>>,
        __hash_table<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
    >::call_i32_pair_move(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_value_type___tree_iterator_pair<
    _KeyT: Copy,
    T: Copy,
    _Arg: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        _Arg,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<U>,
        >,
    >,
    p3: TreeEmplaceUniqueClosure_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        _Arg,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<U>,
        >,
    >,
    __arg: *mut pair<_KeyT, T>,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut U>, bool>
where
    unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>: rt::Destroy,
    __tree_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        ZoneAllocator<U>,
    >: FindEqual<_KeyT, V, W>,
    U: tree::Construct<*mut ZoneAllocator<U>, pair<_KeyT, T>, ZoneAllocator<U>, _Arg>,
{
    TreeEmplaceUniqueClosure::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        _Arg,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<U>,
        >,
    >::call_4::<_KeyT, V, W>(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_pair_move_2<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, allocator<pair<_KeyT, T>>>,
    >,
    p3: TreeEmplaceUniqueClosure_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, allocator<pair<_KeyT, T>>>,
    >,
    __arg: *mut pair<_KeyT, T>,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut V>, bool>
where
    unique_ptr_2<V, __tree_node_destructor<allocator<V>>>: rt::Destroy,
    __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, allocator<pair<_KeyT, T>>>:
        FindEqual<_KeyT, W, ()>
            + ConstructNode<pair<_KeyT, T>, unique_ptr_2<V, __tree_node_destructor<allocator<V>>>, pair<_KeyT, T>>,
{
    TreeEmplaceUniqueClosure::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, allocator<pair<_KeyT, T>>>,
    >::call_3::<_KeyT, pair<_KeyT, T>, V, W, (), allocator<V>>(
        &raw const __with_key, &raw const (*__arg).first, __arg
    )
}

pub unsafe fn __try_key_extraction_impl_with_key_pair_void<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    p1: PriorityTag1,
    __with_key: TreeInsertRangeUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        V,
        W,
        X,
        Y,
    >,
    p3: TreeInsertRangeUniqueClosure_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        V,
        W,
        X,
        Y,
    >,
    __arg: *const pair<_KeyT, T>,
) where
    TreeInsertRangeUniqueClosure<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, V, W, X, Y>:
        Call_3<_KeyT, T>,
{
    <TreeInsertRangeUniqueClosure<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, V, W, X, Y> as Call_3<_KeyT, T>>::call(&raw const __with_key, &raw const (*__arg).first, __arg);
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_with_key_string<T: Copy, U: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        pair<basic_string<i8>, T>,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosure_2<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        pair<basic_string<i8>, T>,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __arg: *mut pair<basic_string<i8>, T>,
) -> pair<
    __tree_iterator<
        __value_type<basic_string<i8>, T>,
        *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
    >,
    bool,
>
where
    U: rt::Destroy
        + memory::New_3<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Deref<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        > + GetDeleter<
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Get<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>
        + Release<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
    T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    TreeEmplaceUniqueClosure::<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        pair<basic_string<i8>, T>,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >::call_string_pair_move::<U>(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_string_2<T: Copy, U: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        pair<basic_string<i8>, T>,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosure_2<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        pair<basic_string<i8>, T>,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __arg: *mut pair<basic_string<i8>, T>,
) -> pair<
    __tree_iterator<
        __value_type<basic_string<i8>, T>,
        *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
    >,
    bool,
>
where
    U: rt::Destroy
        + memory::New_3<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Deref<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        > + GetDeleter<
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Get<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>
        + Release<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
    T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    TreeEmplaceUniqueClosure::<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        pair<basic_string<i8>, T>,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >::call_string_pair_move_2::<U>(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_pair_ref<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    p1: PriorityTag1,
    __with_key: TreeInsertRangeUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        V,
        __map_iterator<
            __tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
        W,
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
    >,
    p3: TreeInsertRangeUniqueClosure_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        V,
        __map_iterator<
            __tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
        W,
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
    >,
    __arg: *mut pair<_KeyT, T>,
) where
    TreeInsertRangeUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        V,
        __map_iterator<
            __tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
        W,
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
    >: Call_4<_KeyT, T>,
{
    <TreeInsertRangeUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        V,
        __map_iterator<
            __tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
        W,
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
    > as Call_4<_KeyT, T>>::call(&raw const __with_key, &raw const (*__arg).first, __arg);
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_instruction_operand<T: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<InstructionOperand, *mut Assessment>,
        MapValueCompareAssessment,
        ZoneAllocatorInstructionOperandPairAssessment,
        pair<InstructionOperand, *mut T>,
        TreeAssessment,
    >,
    p3: TreeEmplaceUniqueClosure_2<
        __value_type<InstructionOperand, *mut Assessment>,
        MapValueCompareAssessment,
        ZoneAllocatorInstructionOperandPairAssessment,
        pair<InstructionOperand, *mut T>,
        TreeAssessment,
    >,
    __arg: *mut pair<InstructionOperand, *mut T>,
) -> pair<TreeIteratorAssessment, bool> {
    TreeEmplaceUniqueClosure::<
        __value_type<InstructionOperand, *mut Assessment>,
        MapValueCompareAssessment,
        ZoneAllocatorInstructionOperandPairAssessment,
        pair<InstructionOperand, *mut T>,
        TreeAssessment,
    >::call_instruction_operand(&raw const __with_key, &raw const (*__arg).first, __arg)
}

impl<_WithKey: Copy, _WithoutKey: Copy, _KeyT: Copy, T: Copy, U: Copy, V: Copy, V_2: Copy, W: Copy, X: Copy>
    TryKeyExtractionImpl_2<_WithKey, _WithoutKey, *mut pair<_KeyT, T>, U, _KeyT, pair<U, bool>, V, V_2, W, X>
    for PriorityTag1
where
    _WithKey: hash_table::Call<_KeyT, *mut pair<_KeyT, T>, U, V_2, W, X>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __arg: *mut pair<_KeyT, T>,
    ) -> pair<U, bool> {
        __try_key_extraction_impl_with_key_2::<_WithKey, _WithoutKey, _KeyT, T, U, V_2, W, X>(p1, __with_key, p3, __arg)
    }
}

impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    TryKeyExtractionImpl_4<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        V,
        __map_iterator<
            __tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
        W,
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        *mut pair<_KeyT, T>,
        _KeyT,
        TreeInsertRangeUniqueClosure<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
            V,
            __map_iterator<
                __tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
            >,
            W,
            __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        >,
        TreeInsertRangeUniqueClosure_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
            V,
            __map_iterator<
                __tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
            >,
            W,
            __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        >,
    > for PriorityTag1
where
    TreeInsertRangeUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        V,
        __map_iterator<
            __tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
        W,
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
    >: Call_4<_KeyT, T>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: TreeInsertRangeUniqueClosure<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
            V,
            __map_iterator<
                __tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
            >,
            W,
            __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        >,
        p3: TreeInsertRangeUniqueClosure_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
            V,
            __map_iterator<
                __tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
            >,
            W,
            __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        >,
        __arg: *mut pair<_KeyT, T>,
    ) {
        __try_key_extraction_impl_with_key_pair_ref::<_KeyT, T, U, V, W>(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_and_arg2_value_type___tree_iterator_pair_move<
    _KeyT: Copy,
    _Arg2: Copy,
    T: Copy,
>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<_KeyT, _Arg2>,
        __map_value_compare<_KeyT, pair<_KeyT, _Arg2>, less<_KeyT>>,
        allocator<pair<_KeyT, _Arg2>>,
        *mut T,
        _Arg2,
        __tree<
            __value_type<_KeyT, _Arg2>,
            __map_value_compare<_KeyT, pair<_KeyT, _Arg2>, less<_KeyT>>,
            allocator<pair<_KeyT, _Arg2>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosureValueType_2<
        __value_type<_KeyT, _Arg2>,
        __map_value_compare<_KeyT, pair<_KeyT, _Arg2>, less<_KeyT>>,
        allocator<pair<_KeyT, _Arg2>>,
        *mut T,
        _Arg2,
        __tree<
            __value_type<_KeyT, _Arg2>,
            __map_value_compare<_KeyT, pair<_KeyT, _Arg2>, less<_KeyT>>,
            allocator<pair<_KeyT, _Arg2>>,
        >,
    >,
    __arg1: *mut _KeyT,
    __arg2: *mut _Arg2,
) -> pair<
    __tree_iterator<__value_type<_KeyT, _Arg2>, *mut __tree_node<__value_type<_KeyT, _Arg2>, pair<_KeyT, _Arg2>>>,
    bool,
>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, _Arg2>, pair<_KeyT, _Arg2>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, _Arg2>, pair<_KeyT, _Arg2>>>>,
    >: rt::Destroy,
    __tree<
        __value_type<_KeyT, _Arg2>,
        __map_value_compare<_KeyT, pair<_KeyT, _Arg2>, less<_KeyT>>,
        allocator<pair<_KeyT, _Arg2>>,
    >: FindEqual<_KeyT, (), ()>,
    allocator_traits<allocator<__tree_node<__value_type<_KeyT, _Arg2>, pair<_KeyT, _Arg2>>>>: memory::Construct<
            allocator<__tree_node<__value_type<_KeyT, _Arg2>, pair<_KeyT, _Arg2>>>,
            pair<_KeyT, _Arg2>,
            _KeyT,
            *mut _Arg2,
            *mut T,
            _Arg2,
        >,
{
    TreeEmplaceUniqueClosureValueType::<
        __value_type<_KeyT, _Arg2>,
        __map_value_compare<_KeyT, pair<_KeyT, _Arg2>, less<_KeyT>>,
        allocator<pair<_KeyT, _Arg2>>,
        *mut T,
        _Arg2,
        __tree<
            __value_type<_KeyT, _Arg2>,
            __map_value_compare<_KeyT, pair<_KeyT, _Arg2>, less<_KeyT>>,
            allocator<pair<_KeyT, _Arg2>>,
        >,
    >::call_move(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_key_and_arg2_pair<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    p1: PriorityTag1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __arg1: *const _KeyT,
    __arg2: T,
) -> pair<U, bool>
where
    _WithKey: hash_table::Call_3<_KeyT, *const _KeyT, T, U, V, W, X, Y>,
{
    <_WithKey as hash_table::Call_3<_KeyT, *const _KeyT, T, U, V, W, X, Y>>::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub trait TryKeyExtractionImpl<_WithKey, _WithoutKey, T, U, V, _KeyT, _Ret, _Arg1, _Arg2, W, X, Y, Z>: Sized {
    unsafe fn __try_key_extraction_impl(
        p1: PriorityTag1,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __arg1: T,
        __arg2: U,
    ) -> _Ret;
}

pub unsafe fn __try_key_extraction_impl_with_key_and_arg2<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    p1: PriorityTag1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __arg1: *mut _KeyT,
    __arg2: T,
) -> pair<U, bool>
where
    _WithKey: hash_table::Call_3<_KeyT, *mut _KeyT, T, U, V, W, X, Y>,
{
    <_WithKey as hash_table::Call_3<_KeyT, *mut _KeyT, T, U, V, W, X, Y>>::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_and_arg2_ref_move<_KeyT: Copy, T: Copy, _Arg2: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Arg2,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosureValueType_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Arg2,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    __arg1: *mut _KeyT,
    __arg2: *mut _Arg2,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>, allocator<pair<_KeyT, T>>>:
        FindEqual<_KeyT, (), ()>,
    allocator_traits<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>: memory::Construct<
            allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
            pair<_KeyT, T>,
            _KeyT,
            *mut _Arg2,
            *mut _KeyT,
            _Arg2,
        >,
{
    TreeEmplaceUniqueClosureValueType::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Arg2,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >::call_ref_move(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_and_arg2_ref<_KeyT: Copy, T: Copy, _Arg2: Copy, U: Copy, V: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Arg2,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosureValueType_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Arg2,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >,
    __arg1: *mut _KeyT,
    __arg2: _Arg2,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __tree_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
    >: FindEqual<_KeyT, U, V>,
    allocator_traits<ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>: memory::Construct<
            *mut ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
            pair<_KeyT, T>,
            _KeyT,
            _Arg2,
            *mut _KeyT,
            _Arg2,
        >,
{
    TreeEmplaceUniqueClosureValueType::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Arg2,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >::call_ref::<U, V>(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_and_arg2_ref_2<_KeyT: Copy, T: Copy, _Arg2: Copy, U: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Arg2,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosureValueType_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Arg2,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    __arg1: *mut _KeyT,
    __arg2: *mut T,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut U>, bool>
where
    unique_ptr_2<U, __tree_node_destructor<allocator<U>>>: rt::Destroy,
    __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>, allocator<pair<_KeyT, T>>>:
        FindEqual<_KeyT, (), ()>,
    U: tree::Construct_3<allocator<U>, _KeyT, T, allocator<U>, *mut _KeyT, _Arg2>,
{
    TreeEmplaceUniqueClosureValueType::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Arg2,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >::call_ref_2::<U>(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_and_arg2_value_type___tree_iterator_pair<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *const _KeyT,
        *const T,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosureValueType_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *const _KeyT,
        *const T,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >,
    __arg1: *const _KeyT,
    __arg2: *const T,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __tree_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
    >: FindEqual<_KeyT, U, V>,
    allocator_traits<ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>: memory::Construct<
            *mut ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
            pair<_KeyT, T>,
            _KeyT,
            *const T,
            *const _KeyT,
            *const T,
        >,
{
    TreeEmplaceUniqueClosureValueType::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *const _KeyT,
        *const T,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >::call_3::<U, V>(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_and_arg2_value_type___tree_iterator_pair_2<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    _Arg1: Copy,
    _Arg2: Copy,
    V: Copy,
    W: Copy,
>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        U,
        _Arg1,
        _Arg2,
        __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>, U>,
    >,
    p3: TreeEmplaceUniqueClosureValueType_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        U,
        _Arg1,
        _Arg2,
        __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>, U>,
    >,
    __arg1: *mut _KeyT,
    __arg2: *mut V,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>, __tree_node_destructor<W>>: rt::Destroy,
    __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>, U>:
        FindEqual<_KeyT, (), ()>,
    W: Allocate<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
    allocator_traits<W>: memory::Construct<W, pair<_KeyT, T>, _KeyT, V, _Arg1, _Arg2>,
{
    TreeEmplaceUniqueClosureValueType::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        U,
        _Arg1,
        _Arg2,
        __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>, U>,
    >::call_4::<V, W>(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_with_key_and_arg2_string<T: Copy, _Arg2: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        *const basic_string<i8>,
        _Arg2,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosureValueType_2<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        *const basic_string<i8>,
        _Arg2,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __arg1: *const basic_string<i8>,
    __arg2: *mut T,
) -> pair<
    __tree_iterator<
        __value_type<basic_string<i8>, T>,
        *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
    >,
    bool,
>
where
    unique_ptr_2<
        __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>>:
        memory::Construct<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
                pair<basic_string<i8>, T>,
                *const basic_string<i8>,
                *mut T,
                *const basic_string<i8>,
                _Arg2,
            >,
{
    TreeEmplaceUniqueClosureValueType::<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        *const basic_string<i8>,
        _Arg2,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >::call::<
        *mut T,
        unique_ptr_2<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        >,
    >(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_with_key_and_arg2_string_ref<T: Copy, _Arg2: Copy, U: Copy, V: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        *mut basic_string<i8>,
        _Arg2,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosureValueType_2<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        *mut basic_string<i8>,
        _Arg2,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __arg1: *mut basic_string<i8>,
    __arg2: U,
) -> pair<
    __tree_iterator<
        __value_type<basic_string<i8>, T>,
        *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
    >,
    bool,
>
where
    V: rt::Destroy
        + memory::New_3<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Deref<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        > + GetDeleter<
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Get<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>
        + Release<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
    allocator_traits<allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>>:
        memory::Construct<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
                pair<basic_string<i8>, T>,
                *mut basic_string<i8>,
                U,
                *mut basic_string<i8>,
                _Arg2,
            >,
{
    TreeEmplaceUniqueClosureValueType::<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        *mut basic_string<i8>,
        _Arg2,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >::call::<U, V>(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_and_arg2_u32<_Arg2: Copy>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosure_3<
        __hash_value_type<u32, _Arg2>,
        __unordered_map_hasher<u32, pair<u32, _Arg2>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, _Arg2>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, _Arg2>>,
        *mut u32,
        _Arg2,
        __hash_table<
            __hash_value_type<u32, _Arg2>,
            __unordered_map_hasher<u32, pair<u32, _Arg2>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, _Arg2>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, _Arg2>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosure_4<
        __hash_value_type<u32, _Arg2>,
        __unordered_map_hasher<u32, pair<u32, _Arg2>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, _Arg2>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, _Arg2>>,
        *mut u32,
        _Arg2,
        __hash_table<
            __hash_value_type<u32, _Arg2>,
            __unordered_map_hasher<u32, pair<u32, _Arg2>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, _Arg2>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, _Arg2>,
        >,
    >,
    __arg1: *mut u32,
    __arg2: *mut _Arg2,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, _Arg2>, pair<u32, _Arg2>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<u32, _Arg2>, pair<u32, _Arg2>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, _Arg2>, pair<u32, _Arg2>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<u32, _Arg2>, pair<u32, _Arg2>>>>: memory::Construct<
            allocator<__hash_node<__hash_value_type<u32, _Arg2>, pair<u32, _Arg2>>>,
            pair<u32, _Arg2>,
            u32,
            *mut _Arg2,
            *mut u32,
            _Arg2,
        >,
{
    HashTableEmplaceUniqueClosure_3::<
        __hash_value_type<u32, _Arg2>,
        __unordered_map_hasher<u32, pair<u32, _Arg2>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, _Arg2>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, _Arg2>>,
        *mut u32,
        _Arg2,
        __hash_table<
            __hash_value_type<u32, _Arg2>,
            __unordered_map_hasher<u32, pair<u32, _Arg2>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, _Arg2>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, _Arg2>,
        >,
    >::call_u32_ref_move(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_and_arg2_builtin_unordered_map<T: Copy>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosure_3<
        __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            functional::hash<i32>,
            equal_to<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            equal_to<i32>,
            functional::hash<i32>,
        >,
        allocator<pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>>,
        *mut Builtin,
        unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
        __hash_table<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosure_4<
        __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            functional::hash<i32>,
            equal_to<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            equal_to<i32>,
            functional::hash<i32>,
        >,
        allocator<pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>>,
        *mut Builtin,
        unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
        __hash_table<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
    >,
    __arg1: *mut Builtin,
    __arg2: *mut unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                    pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    HashTableEmplaceUniqueClosure_3::<
        __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            functional::hash<i32>,
            equal_to<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            equal_to<i32>,
            functional::hash<i32>,
        >,
        allocator<pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>>,
        *mut Builtin,
        unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
        __hash_table<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
    >::call_builtin_move(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_key_and_arg2_builtin<T: Copy, U: Copy, V: Copy>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosure_3<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        *mut Builtin,
        *mut U,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosure_4<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        *mut Builtin,
        *mut U,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >,
    __arg1: *mut Builtin,
    __arg2: *mut V,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>>: memory::Construct<
            allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>,
            pair<Builtin, T>,
            Builtin,
            V,
            *mut Builtin,
            *mut U,
        >,
{
    HashTableEmplaceUniqueClosure_3::<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        *mut Builtin,
        *mut U,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >::call_builtin::<V>(&raw const __with_key, __arg1, __arg1, __arg2)
}

impl<_WithKey: Copy, _WithoutKey: Copy, _KeyT: Copy, T: Copy, U: Copy, V: Copy, V_2: Copy, W: Copy, X: Copy, Y: Copy>
    TryKeyExtractionImpl<_WithKey, _WithoutKey, *const _KeyT, T, U, _KeyT, pair<U, bool>, *const _KeyT, V, V_2, W, X, Y>
    for PriorityTag1
where
    _WithKey: hash_table::Call_3<_KeyT, *const _KeyT, T, U, V_2, W, X, Y>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __arg1: *const _KeyT,
        __arg2: T,
    ) -> pair<U, bool> {
        __try_key_extraction_impl_with_key_and_arg2_pair::<_WithKey, _WithoutKey, _KeyT, T, U, V_2, W, X, Y>(
            p1, __with_key, p3, __arg1, __arg2,
        )
    }
}

impl<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    V_2: Copy,
    W_2: Copy,
    X: Copy,
    Y: Copy,
> TryKeyExtractionImpl<_WithKey, _WithoutKey, *mut _KeyT, T, U, _KeyT, pair<U, bool>, V, W, V_2, W_2, X, Y>
    for PriorityTag1
where
    _WithKey: hash_table::Call_3<_KeyT, *mut _KeyT, T, U, V_2, W_2, X, Y>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __arg1: *mut _KeyT,
        __arg2: T,
    ) -> pair<U, bool> {
        __try_key_extraction_impl_with_key_and_arg2::<_WithKey, _WithoutKey, _KeyT, T, U, V_2, W_2, X, Y>(
            p1, __with_key, p3, __arg1, __arg2,
        )
    }
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_value_type___tree_iterator_pair<_KeyT: Copy, T: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureTuple<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple<*const _KeyT>,
        tuple_5,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosureTuple_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple<*const _KeyT>,
        tuple_5,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const _KeyT>,
    __tuple2: *mut tuple_5,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __lazy_compare_result<functional::LessVoid, _KeyT>: Less_3 + Greater_3,
    T: scope::New,
{
    TreeEmplaceUniqueClosureTuple::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple<*const _KeyT>,
        tuple_5,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >::call_tuple(&raw const __with_key, get_0::<*const _KeyT>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t<
    _WithKey: Copy,
    _WithoutKey: Copy,
    T: Copy,
    _KeyT: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    p1: PriorityTag1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __pc: T,
    __tuple1: *mut tuple<*const _KeyT>,
    __tuple2: U,
) -> pair<V, bool>
where
    _WithKey: hash_table::Call_2<_KeyT, T, *const _KeyT, U, V, W, X, Y>,
{
    <_WithKey as hash_table::Call_2<_KeyT, T, *const _KeyT, U, V, W, X, Y>>::call(
        &raw const __with_key,
        get_0::<*const _KeyT>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub trait TryKeyExtractionImpl_3<_WithKey, _WithoutKey, T, U, V, W, _KeyT, _Ret, _Tuple1, _Tuple2, X, Y, Z>:
    Sized
{
    unsafe fn __try_key_extraction_impl(
        p1: PriorityTag1,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __pc: T,
        __tuple1: *mut _Tuple1,
        __tuple2: V,
    ) -> _Ret;
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_basic_block<T: Copy>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            HashPtr<*const BasicBlock>,
            equal_to<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            equal_to<*const BasicBlock>,
            HashPtr<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, vector<T, allocator<T>>>>,
        tuple<*const *const BasicBlock>,
        tuple_5,
        __hash_table<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                HashPtr<*const BasicBlock>,
                equal_to<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                equal_to<*const BasicBlock>,
                HashPtr<*const BasicBlock>,
            >,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            HashPtr<*const BasicBlock>,
            equal_to<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            equal_to<*const BasicBlock>,
            HashPtr<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, vector<T, allocator<T>>>>,
        tuple<*const *const BasicBlock>,
        tuple_5,
        __hash_table<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                HashPtr<*const BasicBlock>,
                equal_to<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                equal_to<*const BasicBlock>,
                HashPtr<*const BasicBlock>,
            >,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const *const BasicBlock>,
    __tuple2: *mut tuple_5,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            HashPtr<*const BasicBlock>,
            equal_to<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            equal_to<*const BasicBlock>,
            HashPtr<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, vector<T, allocator<T>>>>,
        tuple<*const *const BasicBlock>,
        tuple_5,
        __hash_table<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                HashPtr<*const BasicBlock>,
                equal_to<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                equal_to<*const BasicBlock>,
                HashPtr<*const BasicBlock>,
            >,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >::call_piecewise_construct_t_basic_block(
        &raw const __with_key,
        get_0::<*const *const BasicBlock>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_pair<
    _WithKey: Copy,
    _WithoutKey: Copy,
    T: Copy,
    _KeyT: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    p1: PriorityTag1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __pc: T,
    __tuple1: *mut tuple<*mut _KeyT>,
    __tuple2: U,
) -> pair<V, bool>
where
    _WithKey: hash_table::Call_2<_KeyT, T, *mut _KeyT, U, V, (), (), W>,
{
    <_WithKey as hash_table::Call_2<_KeyT, T, *mut _KeyT, U, V, (), (), W>>::call(
        &raw const __with_key,
        get_0::<*mut _KeyT>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_ptr___hash_value_type___hash_node_ptr___hash_iterator_pair<
    T: Copy,
    U: Copy,
>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*const T, U>,
        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
        allocator<pair<*const T, U>>,
        tuple<*const *const T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*const T, U>,
            __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
            __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
            pair<*const T, U>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<*const T, U>,
        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
        allocator<pair<*const T, U>>,
        tuple<*const *const T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*const T, U>,
            __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
            __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
            pair<*const T, U>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const *const T>,
    __tuple2: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>>,
    >: rt::Destroy,
    __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>: hash_table::Construct<
            *const *const T,
            allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>,
            tuple<*const *const T>,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<*const T, U>,
        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
        allocator<pair<*const T, U>>,
        tuple<*const *const T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*const T, U>,
            __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
            __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
            pair<*const T, U>,
        >,
    >::call_piecewise_construct_t_ptr_tuple_move_2(
        &raw const __with_key,
        get_0::<*const *const T>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_value_type___tree_iterator_pair_2<_KeyT: Copy, T: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureTuple<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple<*const _KeyT>,
        tuple_5,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosureTuple_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple<*const _KeyT>,
        tuple_5,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const _KeyT>,
    __tuple2: *mut tuple_5,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __lazy_compare_result<functional::LessVoid, _KeyT>: Less_3 + Greater_3,
    __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>:
        tree::Construct_2<_KeyT, allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, tuple<*const _KeyT>>,
{
    TreeEmplaceUniqueClosureTuple::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple<*const _KeyT>,
        tuple_5,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >::call_tuple_2(&raw const __with_key, get_0::<*const _KeyT>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_i32_tuple<T: Copy>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple<*const i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple<*const i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const i32>,
    __tuple2: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<i32, T>, pair<i32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>>: memory::Construct_2<
            allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>,
            pair<i32, T>,
            piecewise_construct_t,
            tuple<*const i32>,
            tuple_5,
            *const piecewise_construct_t,
            tuple<*const i32>,
            tuple_5,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple<*const i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >::call(&raw const __with_key, get_0::<*const i32>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_i32_move_tuple<T: Copy>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple<*mut i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple<*mut i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*mut i32>,
    __tuple2: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<i32, T>, pair<i32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>>: memory::Construct_2<
            allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>,
            pair<i32, T>,
            piecewise_construct_t,
            tuple<*mut i32>,
            tuple_5,
            *const piecewise_construct_t,
            tuple<*mut i32>,
            tuple_5,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple<*mut i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >::call(&raw const __with_key, get_0::<*mut i32>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string___hash_value_type___hash_node_ptr___hash_iterator_pair<
    T: Copy,
>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<basic_string<i8>, T>,
        __unordered_map_hasher<basic_string<i8>, pair<basic_string<i8>, T>, HashString, equal_to<basic_string<i8>>>,
        __unordered_map_equal<basic_string<i8>, pair<basic_string<i8>, T>, equal_to<basic_string<i8>>, HashString>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __hash_table<
            __hash_value_type<basic_string<i8>, T>,
            __unordered_map_hasher<basic_string<i8>, pair<basic_string<i8>, T>, HashString, equal_to<basic_string<i8>>>,
            __unordered_map_equal<basic_string<i8>, pair<basic_string<i8>, T>, equal_to<basic_string<i8>>, HashString>,
            pair<basic_string<i8>, T>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<basic_string<i8>, T>,
        __unordered_map_hasher<basic_string<i8>, pair<basic_string<i8>, T>, HashString, equal_to<basic_string<i8>>>,
        __unordered_map_equal<basic_string<i8>, pair<basic_string<i8>, T>, equal_to<basic_string<i8>>, HashString>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __hash_table<
            __hash_value_type<basic_string<i8>, T>,
            __unordered_map_hasher<basic_string<i8>, pair<basic_string<i8>, T>, HashString, equal_to<basic_string<i8>>>,
            __unordered_map_equal<basic_string<i8>, pair<basic_string<i8>, T>, equal_to<basic_string<i8>>, HashString>,
            pair<basic_string<i8>, T>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const basic_string<i8>>,
    __tuple2: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
        >,
    >: rt::Destroy,
    __hash_node<__hash_value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>: hash_table::Construct<
            *const basic_string<i8>,
            allocator<__hash_node<__hash_value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            tuple<*const basic_string<i8>>,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<basic_string<i8>, T>,
        __unordered_map_hasher<basic_string<i8>, pair<basic_string<i8>, T>, HashString, equal_to<basic_string<i8>>>,
        __unordered_map_equal<basic_string<i8>, pair<basic_string<i8>, T>, equal_to<basic_string<i8>>, HashString>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __hash_table<
            __hash_value_type<basic_string<i8>, T>,
            __unordered_map_hasher<basic_string<i8>, pair<basic_string<i8>, T>, HashString, equal_to<basic_string<i8>>>,
            __unordered_map_equal<basic_string<i8>, pair<basic_string<i8>, T>, equal_to<basic_string<i8>>, HashString>,
            pair<basic_string<i8>, T>,
        >,
    >::call_piecewise_construct_t_string(
        &raw const __with_key,
        get_0::<*const basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string___value_type___tree_iterator_pair<T: Copy>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureTuple<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosureTuple_2<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const basic_string<i8>>,
    __tuple2: *mut tuple_5,
) -> pair<
    __tree_iterator<
        __value_type<basic_string<i8>, T>,
        *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
    >,
    bool,
>
where
    unique_ptr_2<
        __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>>,
    >: rt::Destroy,
    __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>: tree::Construct_2<
            basic_string<i8>,
            allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            tuple<*const basic_string<i8>>,
        >,
{
    TreeEmplaceUniqueClosureTuple::<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >::call_string_string(
        &raw const __with_key, get_0::<*const basic_string<i8>>(__tuple1), __pc, __tuple1, __tuple2
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string___value_type___tree_iterator_pair_2<
    T: Copy,
    U: Copy,
>(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureTuple<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    p3: TreeEmplaceUniqueClosureTuple_2<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const basic_string<i8>>,
    __tuple2: *mut tuple_5,
) -> pair<
    __tree_iterator<
        __value_type<basic_string<i8>, T>,
        *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
    >,
    bool,
>
where
    U: rt::Destroy
        + memory::New_3<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Deref<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        > + GetDeleter<
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Get<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>
        + Release<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
    T: json_parser::Construct,
{
    TreeEmplaceUniqueClosureTuple::<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >::call::<U>(&raw const __with_key, get_0::<*const basic_string<i8>>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "redline")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_u32<T: Copy>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, T>>,
        tuple<*const u32>,
        tuple_5,
        __hash_table<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, T>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, T>>,
        tuple<*const u32>,
        tuple_5,
        __hash_table<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, T>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const u32>,
    __tuple2: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>: memory::Construct_2<
            allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
            pair<u32, T>,
            piecewise_construct_t,
            tuple<*const u32>,
            tuple_5,
            *const piecewise_construct_t,
            tuple<*const u32>,
            tuple_5,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, T>>,
        tuple<*const u32>,
        tuple_5,
        __hash_table<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, T>,
        >,
    >::call_piecewise_construct_t_u32(&raw const __with_key, get_0::<*const u32>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_usize<T: Copy>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        allocator<pair<usize, T>>,
        tuple<*const usize>,
        tuple_5,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        allocator<pair<usize, T>>,
        tuple<*const usize>,
        tuple_5,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const usize>,
    __tuple2: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
    >: rt::Destroy,
    __hash_table<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        pair<usize, T>,
    >: ConstructNodeHash<*const usize, tuple_5, usize, T, tuple<*const usize>>,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        allocator<pair<usize, T>>,
        tuple<*const usize>,
        tuple_5,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >,
    >::call_piecewise_construct_t_usize_tuple_move(
        &raw const __with_key,
        get_0::<*const usize>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_builtin<T: Copy>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        tuple<*const i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        tuple<*const i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const i32>,
    __tuple2: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>>: memory::Construct_2<
            allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>,
            pair<Builtin, T>,
            piecewise_construct_t,
            tuple<*const i32>,
            tuple_5,
            *const piecewise_construct_t,
            tuple<*const i32>,
            tuple_5,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        tuple<*const i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >::call_piecewise_construct_t_builtin(
        &raw const __with_key,
        get_0::<*const Builtin>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_ptr___hash_value_type___hash_node_ptr___hash_iterator_pair_2<
    T: Copy,
    U: Copy,
>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            HashPtr<*mut T>,
            equal_to<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            equal_to<*mut T>,
            HashPtr<*mut T>,
        >,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        tuple<*const *mut T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                HashPtr<*mut T>,
                equal_to<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                equal_to<*mut T>,
                HashPtr<*mut T>,
            >,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            HashPtr<*mut T>,
            equal_to<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            equal_to<*mut T>,
            HashPtr<*mut T>,
        >,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        tuple<*const *mut T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                HashPtr<*mut T>,
                equal_to<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                equal_to<*mut T>,
                HashPtr<*mut T>,
            >,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const *mut T>,
    __tuple2: *mut tuple_5,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            HashPtr<*mut T>,
            equal_to<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            equal_to<*mut T>,
            HashPtr<*mut T>,
        >,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        tuple<*const *mut T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                HashPtr<*mut T>,
                equal_to<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                equal_to<*mut T>,
                HashPtr<*mut T>,
            >,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >::call_piecewise_construct_t_ptr_ptr_tuple_move_2(
        &raw const __with_key,
        get_0::<*const *mut T>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_ptr___hash_value_type___hash_node_ptr___hash_iterator_pair_3<
    T: Copy,
    U: Copy,
>(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
        allocator<pair<*mut T, U>>,
        tuple<*const *mut T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
        allocator<pair<*mut T, U>>,
        tuple<*const *mut T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const *mut T>,
    __tuple2: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>: memory::Construct_2<
            allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>,
            pair<*mut T, U>,
            piecewise_construct_t,
            tuple<*const *mut T>,
            tuple_5,
            *const piecewise_construct_t,
            tuple<*const *mut T>,
            tuple_5,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
        allocator<pair<*mut T, U>>,
        tuple<*const *mut T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
            pair<*mut T, U>,
        >,
    >::call_piecewise_construct_t_ptr_ptr_tuple_move_3(
        &raw const __with_key,
        get_0::<*const *mut T>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

impl<_WithKey: Copy, _WithoutKey: Copy, T: Copy, _KeyT: Copy, U: Copy, V: Copy, W: Copy, W_2: Copy, X: Copy, Y: Copy>
    TryKeyExtractionImpl_3<
        _WithKey,
        _WithoutKey,
        T,
        *const _KeyT,
        U,
        V,
        _KeyT,
        pair<V, bool>,
        tuple<*const _KeyT>,
        W,
        W_2,
        X,
        Y,
    > for PriorityTag1
where
    _WithKey: hash_table::Call_2<_KeyT, T, *const _KeyT, U, V, W_2, X, Y>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __pc: T,
        __tuple1: *mut tuple<*const _KeyT>,
        __tuple2: U,
    ) -> pair<V, bool> {
        __try_key_extraction_impl_piecewise_construct_t::<_WithKey, _WithoutKey, T, _KeyT, U, V, W_2, X, Y>(
            p1, __with_key, p3, __pc, __tuple1, __tuple2,
        )
    }
}

impl<_WithKey: Copy, _WithoutKey: Copy, T: Copy, _KeyT: Copy, U: Copy, V: Copy, W: Copy, W_2: Copy>
    TryKeyExtractionImpl_3<
        _WithKey,
        _WithoutKey,
        T,
        *mut _KeyT,
        U,
        V,
        _KeyT,
        pair<V, bool>,
        tuple<*mut _KeyT>,
        W,
        W_2,
        (),
        (),
    > for PriorityTag1
where
    _WithKey: hash_table::Call_2<_KeyT, T, *mut _KeyT, U, V, (), (), W_2>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __pc: T,
        __tuple1: *mut tuple<*mut _KeyT>,
        __tuple2: U,
    ) -> pair<V, bool> {
        __try_key_extraction_impl_piecewise_construct_t_pair::<_WithKey, _WithoutKey, T, _KeyT, U, V, W_2>(
            p1, __with_key, p3, __pc, __tuple1, __tuple2,
        )
    }
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure<_KeyT: Copy, _Args1: Copy, T: Copy>(
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<_KeyT, _Args1>,
        __map_value_compare<_KeyT, pair<_KeyT, _Args1>, less<_KeyT>>,
        allocator<pair<_KeyT, _Args1>>,
        *mut T,
        _Args1,
        __tree<
            __value_type<_KeyT, _Args1>,
            __map_value_compare<_KeyT, pair<_KeyT, _Args1>, less<_KeyT>>,
            allocator<pair<_KeyT, _Args1>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosureValueType_2<
        __value_type<_KeyT, _Args1>,
        __map_value_compare<_KeyT, pair<_KeyT, _Args1>, less<_KeyT>>,
        allocator<pair<_KeyT, _Args1>>,
        *mut T,
        _Args1,
        __tree<
            __value_type<_KeyT, _Args1>,
            __map_value_compare<_KeyT, pair<_KeyT, _Args1>, less<_KeyT>>,
            allocator<pair<_KeyT, _Args1>>,
        >,
    >,
    __args: *mut _KeyT,
    __args_4: *mut _Args1,
) -> pair<
    __tree_iterator<__value_type<_KeyT, _Args1>, *mut __tree_node<__value_type<_KeyT, _Args1>, pair<_KeyT, _Args1>>>,
    bool,
>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, _Args1>, pair<_KeyT, _Args1>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, _Args1>, pair<_KeyT, _Args1>>>>,
    >: rt::Destroy,
    __tree<
        __value_type<_KeyT, _Args1>,
        __map_value_compare<_KeyT, pair<_KeyT, _Args1>, less<_KeyT>>,
        allocator<pair<_KeyT, _Args1>>,
    >: FindEqual<_KeyT, (), ()>,
    allocator_traits<allocator<__tree_node<__value_type<_KeyT, _Args1>, pair<_KeyT, _Args1>>>>: memory::Construct<
            allocator<__tree_node<__value_type<_KeyT, _Args1>, pair<_KeyT, _Args1>>>,
            pair<_KeyT, _Args1>,
            _KeyT,
            *mut _Args1,
            *mut T,
            _Args1,
        >,
{
    __try_key_extraction_impl_with_key_and_arg2_value_type___tree_iterator_pair_move::<_KeyT, _Args1, T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_tuple_tuple<_KeyT: Copy, T: Copy>(
    __with_key: TreeEmplaceUniqueClosureTuple<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple<*const _KeyT>,
        tuple_5,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosureTuple_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple<*const _KeyT>,
        tuple_5,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const _KeyT>,
    __args_5: *mut tuple_5,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __lazy_compare_result<functional::LessVoid, _KeyT>: Less_3 + Greater_3,
    T: scope::New,
{
    __try_key_extraction_impl_piecewise_construct_t_value_type___tree_iterator_pair::<_KeyT, T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_5<_KeyT: Copy, _Args0: Copy>(
    __with_key: TreeEmplaceUniqueClosure<
        _KeyT,
        less<_KeyT>,
        allocator<_KeyT>,
        _Args0,
        __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>,
    >,
    __without_key: TreeEmplaceUniqueClosure_2<
        _KeyT,
        less<_KeyT>,
        allocator<_KeyT>,
        _Args0,
        __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>,
    >,
    __args: *mut _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut __tree_node_2<_KeyT>>, bool>
where
    unique_ptr_2<__tree_node_2<_KeyT>, __tree_node_destructor<allocator<__tree_node_2<_KeyT>>>>: rt::Destroy,
    __default_three_way_comparator<_KeyT>: Call<_KeyT, _KeyT>,
    __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>: ConstructNode<
            _KeyT,
            unique_ptr_2<__tree_node_2<_KeyT>, __tree_node_destructor<allocator<__tree_node_2<_KeyT>>>>,
            _Args0,
        >,
{
    __try_key_extraction_impl_with_key_tree_iterator_pair::<_KeyT, _Args0>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_insert_range_unique_closure<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    _Args0: Copy,
    _KeyT: Copy,
>(
    __with_key: TreeInsertRangeUniqueClosure<T, U, V, W, X, Y>,
    __without_key: TreeInsertRangeUniqueClosure_2<T, U, V, W, X, Y>,
    __args: _Args0,
) where
    PriorityTag1: TryKeyExtractionImpl_4<
            T,
            U,
            V,
            W,
            X,
            Y,
            _Args0,
            _KeyT,
            TreeInsertRangeUniqueClosure<T, U, V, W, X, Y>,
            TreeInsertRangeUniqueClosure_2<T, U, V, W, X, Y>,
        >,
{
    <PriorityTag1 as TryKeyExtractionImpl_4<
        T,
        U,
        V,
        W,
        X,
        Y,
        _Args0,
        _KeyT,
        TreeInsertRangeUniqueClosure<T, U, V, W, X, Y>,
        TreeInsertRangeUniqueClosure_2<T, U, V, W, X, Y>,
    >>::__try_key_extraction_impl(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args);
}

pub trait TryKeyExtraction<T, U, V, W, X, Y, _Args0, _KeyT, _WithoutKey>: Sized {
    unsafe fn __try_key_extraction(__with_key: Self, __without_key: _WithoutKey, __args: _Args0);
}

pub unsafe fn __try_key_extraction_3<_WithKey: Copy, _WithoutKey: Copy, _KeyT: Copy, T: Copy, U: Copy>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: *mut _KeyT,
) -> pair<T, bool>
where
    _WithKey: hash_table::Call<_KeyT, *mut _KeyT, T, (), (), U>,
{
    __try_key_extraction_impl_with_key_pair::<_WithKey, _WithoutKey, _KeyT, T, U>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction<
    _WithKey: Copy,
    _WithoutKey: Copy,
    T: Copy,
    U: Copy,
    _KeyT: Copy,
    _Args0: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: T,
) -> pair<U, bool>
where
    PriorityTag1: TryKeyExtractionImpl_2<_WithKey, _WithoutKey, T, U, _KeyT, pair<U, bool>, _Args0, V, W, X>,
{
    <PriorityTag1 as TryKeyExtractionImpl_2<_WithKey, _WithoutKey, T, U, _KeyT, pair<U, bool>, _Args0, V, W, X>>::__try_key_extraction_impl(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_6<_WithKey: Copy, _WithoutKey: Copy, T: Copy, U: Copy>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: T,
) -> pair<U, bool>
where
    _WithoutKey: Call_5<T, U>,
{
    __try_key_extraction_impl_priority_tag::<_WithKey, _WithoutKey, T, U>(
        PriorityTag0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_2<
    _WithKey: Copy,
    _WithoutKey: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: T,
    __args_4: U,
) -> pair<V, bool>
where
    _WithoutKey: Call_6<T, U, V, W, X>,
{
    __try_key_extraction_impl::<_WithKey, _WithoutKey, T, U, V, W, X>(
        PriorityTag0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

pub unsafe fn __try_key_extraction_2<
    _WithKey: Copy,
    _WithoutKey: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    _KeyT: Copy,
    _Args0: Copy,
    _Args1: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: T,
    __args_4: U,
) -> pair<V, bool>
where
    PriorityTag1:
        TryKeyExtractionImpl<_WithKey, _WithoutKey, T, U, V, _KeyT, pair<V, bool>, _Args0, _Args1, W, X, Y, Z>,
{
    <PriorityTag1 as TryKeyExtractionImpl<
        _WithKey,
        _WithoutKey,
        T,
        U,
        V,
        _KeyT,
        pair<V, bool>,
        _Args0,
        _Args1,
        W,
        X,
        Y,
        Z,
    >>::__try_key_extraction_impl(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args, __args_4)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_pair_move<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosure_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >,
    __args: *mut pair<_KeyT, T>,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __tree_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
    >: FindEqual<_KeyT, V, W>,
{
    __try_key_extraction_impl_with_key_pair_move::<_KeyT, T, U, V, W>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_7<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __with_key: TreeEmplaceUniqueClosure<_KeyT, T, allocator<_KeyT>, *const _KeyT, __tree<_KeyT, T, allocator<_KeyT>>>,
    __without_key: TreeEmplaceUniqueClosure_2<
        _KeyT,
        T,
        allocator<_KeyT>,
        *const _KeyT,
        __tree<_KeyT, T, allocator<_KeyT>>,
    >,
    __args: *const _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut U>, bool>
where
    unique_ptr_2<U, __tree_node_destructor<allocator<U>>>: rt::Destroy,
    __tree<_KeyT, T, allocator<_KeyT>>: FindEqual<_KeyT, V, W>
        + ConstructNode<_KeyT, unique_ptr_2<U, __tree_node_destructor<allocator<U>>>, *const _KeyT>,
{
    __try_key_extraction_impl_with_key_tree_iterator_pair_2::<_KeyT, T, U, V, W>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_8<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    _Args0: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    __with_key: TreeEmplaceUniqueClosure<_KeyT, T, U, _Args0, __tree<_KeyT, T, U>>,
    __without_key: TreeEmplaceUniqueClosure_2<_KeyT, T, U, _Args0, __tree<_KeyT, T, U>>,
    __args: *mut _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut V>, bool>
where
    unique_ptr_2<V, __tree_node_destructor<Y>>: rt::Destroy,
    __tree<_KeyT, T, U>:
        FindEqual<_KeyT, W, X> + ConstructNode<_KeyT, unique_ptr_2<V, __tree_node_destructor<Y>>, _Args0>,
{
    __try_key_extraction_impl_with_key_tree_iterator_pair_3::<_KeyT, T, U, _Args0, V, W, X, Y>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_move<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __with_key: TreeEmplaceUniqueClosure<
        _KeyT,
        T,
        ZoneAllocator<_KeyT>,
        _KeyT,
        __tree_2<_KeyT, T, ZoneAllocator<_KeyT>, ZoneAllocator<U>>,
    >,
    __without_key: TreeEmplaceUniqueClosure_2<
        _KeyT,
        T,
        ZoneAllocator<_KeyT>,
        _KeyT,
        __tree_2<_KeyT, T, ZoneAllocator<_KeyT>, ZoneAllocator<U>>,
    >,
    __args: *mut _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut U>, bool>
where
    unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>: rt::Destroy,
    __tree_2<_KeyT, T, ZoneAllocator<_KeyT>, ZoneAllocator<U>>: FindEqual<_KeyT, V, W>,
    U: tree::Construct<*mut ZoneAllocator<U>, _KeyT, ZoneAllocator<U>, _KeyT>,
{
    __try_key_extraction_impl_with_key_tree_iterator_pair_move::<_KeyT, T, U, V, W>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_9<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    __with_key: TreeEmplaceUniqueClosure<_KeyT, T, U, *const _KeyT, __tree_2<_KeyT, T, U, V>>,
    __without_key: TreeEmplaceUniqueClosure_2<_KeyT, T, U, *const _KeyT, __tree_2<_KeyT, T, U, V>>,
    __args: *const _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut W>, bool>
where
    unique_ptr_2<W, __tree_node_destructor<V>>: rt::Destroy,
    __tree_2<_KeyT, T, U, V>: FindEqual<_KeyT, X, Y>,
    V: Allocate<W>,
    W: tree::Construct<*mut V, _KeyT, V, *const _KeyT>,
{
    __try_key_extraction_impl_with_key_tree_iterator_pair_4::<_KeyT, T, U, V, W, X, Y>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_tuple<
    _WithKey: Copy,
    _WithoutKey: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    _KeyT: Copy,
    _Args2: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: T,
    __args_4: *mut tuple<U>,
    __args_5: V,
) -> pair<W, bool>
where
    PriorityTag1:
        TryKeyExtractionImpl_3<_WithKey, _WithoutKey, T, U, V, W, _KeyT, pair<W, bool>, tuple<U>, _Args2, X, Y, Z>,
{
    <PriorityTag1 as TryKeyExtractionImpl_3<
        _WithKey,
        _WithoutKey,
        T,
        U,
        V,
        W,
        _KeyT,
        pair<W, bool>,
        tuple<U>,
        _Args2,
        X,
        Y,
        Z,
    >>::__try_key_extraction_impl(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args, __args_4, __args_5)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_basic_block<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            HashPtr<*const BasicBlock>,
            equal_to<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            equal_to<*const BasicBlock>,
            HashPtr<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, vector<T, allocator<T>>>>,
        tuple<*const *const BasicBlock>,
        tuple_5,
        __hash_table<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                HashPtr<*const BasicBlock>,
                equal_to<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                equal_to<*const BasicBlock>,
                HashPtr<*const BasicBlock>,
            >,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            HashPtr<*const BasicBlock>,
            equal_to<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            equal_to<*const BasicBlock>,
            HashPtr<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, vector<T, allocator<T>>>>,
        tuple<*const *const BasicBlock>,
        tuple_5,
        __hash_table<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                HashPtr<*const BasicBlock>,
                equal_to<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                equal_to<*const BasicBlock>,
                HashPtr<*const BasicBlock>,
            >,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const *const BasicBlock>,
    __args_5: *mut tuple_5,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    __try_key_extraction_impl_piecewise_construct_t_basic_block::<T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_ptr_tuple<T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*const T, U>,
        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
        allocator<pair<*const T, U>>,
        tuple<*const *const T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*const T, U>,
            __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
            __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
            pair<*const T, U>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<*const T, U>,
        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
        allocator<pair<*const T, U>>,
        tuple<*const *const T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*const T, U>,
            __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
            __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
            pair<*const T, U>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const *const T>,
    __args_5: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>>,
    >: rt::Destroy,
    __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>: hash_table::Construct<
            *const *const T,
            allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>,
            tuple<*const *const T>,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_ptr___hash_value_type___hash_node_ptr___hash_iterator_pair::<T, U>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_tuple_tuple_2<_KeyT: Copy, T: Copy>(
    __with_key: TreeEmplaceUniqueClosureTuple<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple<*const _KeyT>,
        tuple_5,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosureTuple_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple<*const _KeyT>,
        tuple_5,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const _KeyT>,
    __args_5: *mut tuple_5,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __lazy_compare_result<functional::LessVoid, _KeyT>: Less_3 + Greater_3,
    __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>:
        tree::Construct_2<_KeyT, allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, tuple<*const _KeyT>>,
{
    __try_key_extraction_impl_piecewise_construct_t_value_type___tree_iterator_pair_2::<_KeyT, T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_ptr_move<T: Copy, U: Copy>(
    __with_key: TreeEmplaceUniqueClosure<
        *const T,
        U,
        allocator<*const T>,
        *const T,
        __tree<*const T, U, allocator<*const T>>,
    >,
    __without_key: TreeEmplaceUniqueClosure_2<
        *const T,
        U,
        allocator<*const T>,
        *const T,
        __tree<*const T, U, allocator<*const T>>,
    >,
    __args: *mut *const T,
) -> pair<__tree_iterator<*const T, *mut __tree_node<*const T, *const T>>, bool>
where
    unique_ptr_2<__tree_node<*const T, *const T>, __tree_node_destructor<allocator<__tree_node<*const T, *const T>>>>:
        rt::Destroy,
    __tree<*const T, U, allocator<*const T>>: FindEqual<*const T, (), ()>,
{
    __try_key_extraction_impl_with_key_ptr___tree_iterator_pair::<T, U>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_10<_KeyT: Copy, T: Copy>(
    __with_key: TreeEmplaceUniqueClosure<_KeyT, T, allocator<_KeyT>, *const _KeyT, __tree<_KeyT, T, allocator<_KeyT>>>,
    __without_key: TreeEmplaceUniqueClosure_2<
        _KeyT,
        T,
        allocator<_KeyT>,
        *const _KeyT,
        __tree<_KeyT, T, allocator<_KeyT>>,
    >,
    __args: *const _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut __tree_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__tree_node<_KeyT, _KeyT>, __tree_node_destructor<allocator<__tree_node<_KeyT, _KeyT>>>>: rt::Destroy,
    __tree<_KeyT, T, allocator<_KeyT>>: FindEqual<_KeyT, (), ()>,
{
    __try_key_extraction_impl_with_key_tree_iterator_pair_5::<_KeyT, T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_ref_move<_KeyT: Copy, T: Copy, _Args1: Copy>(
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Args1,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosureValueType_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Args1,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    __args: *mut _KeyT,
    __args_4: *mut _Args1,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>, allocator<pair<_KeyT, T>>>:
        FindEqual<_KeyT, (), ()>,
    allocator_traits<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>: memory::Construct<
            allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
            pair<_KeyT, T>,
            _KeyT,
            *mut _Args1,
            *mut _KeyT,
            _Args1,
        >,
{
    __try_key_extraction_impl_with_key_and_arg2_ref_move::<_KeyT, T, _Args1>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_11<_KeyT: Copy>(
    __with_key: TreeEmplaceUniqueClosure<
        _KeyT,
        less<_KeyT>,
        allocator<_KeyT>,
        *const _KeyT,
        __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>,
    >,
    __without_key: TreeEmplaceUniqueClosure_2<
        _KeyT,
        less<_KeyT>,
        allocator<_KeyT>,
        *const _KeyT,
        __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>,
    >,
    __args: *const _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut __tree_node_2<_KeyT>>, bool>
where
    unique_ptr_2<__tree_node_2<_KeyT>, __tree_node_destructor<allocator<__tree_node_2<_KeyT>>>>: rt::Destroy,
    __default_three_way_comparator<_KeyT>: Call<_KeyT, _KeyT>,
    __tree<_KeyT, less<_KeyT>, allocator<_KeyT>>: ConstructNode<
            _KeyT,
            unique_ptr_2<__tree_node_2<_KeyT>, __tree_node_destructor<allocator<__tree_node_2<_KeyT>>>>,
            *const _KeyT,
        >,
{
    __try_key_extraction_impl_with_key_tree_iterator_pair_6::<_KeyT>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_pair<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: *const pair<_KeyT, T>,
) -> pair<U, bool>
where
    _WithKey: hash_table::Call<_KeyT, *const pair<_KeyT, T>, U, V, W, X>,
{
    __try_key_extraction_impl_with_key_pair_pair::<_WithKey, _WithoutKey, _KeyT, T, U, V, W, X>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_i32_tuple<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple<*const i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple<*const i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const i32>,
    __args_5: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<i32, T>, pair<i32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>>: memory::Construct_2<
            allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>,
            pair<i32, T>,
            piecewise_construct_t,
            tuple<*const i32>,
            tuple_5,
            *const piecewise_construct_t,
            tuple<*const i32>,
            tuple_5,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_i32_i32_tuple::<T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_i32_move_tuple<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple<*mut i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple<*mut i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*mut i32>,
    __args_5: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<i32, T>, pair<i32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>>: memory::Construct_2<
            allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>,
            pair<i32, T>,
            piecewise_construct_t,
            tuple<*mut i32>,
            tuple_5,
            *const piecewise_construct_t,
            tuple<*mut i32>,
            tuple_5,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_i32_i32_move_tuple::<T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_i32<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
        __unordered_map_hasher<i32, pair<i32, unique_ptr<T, default_delete<T>>>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, unique_ptr<T, default_delete<T>>>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, unique_ptr<T, default_delete<T>>>>,
        pair<i32, unique_ptr<T, default_delete<T>>>,
        __hash_table<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
        __unordered_map_hasher<i32, pair<i32, unique_ptr<T, default_delete<T>>>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, unique_ptr<T, default_delete<T>>>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, unique_ptr<T, default_delete<T>>>>,
        pair<i32, unique_ptr<T, default_delete<T>>>,
        __hash_table<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
    >,
    __args: *mut pair<i32, unique_ptr<T, default_delete<T>>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
                    pair<i32, unique_ptr<T, default_delete<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    __try_key_extraction_impl_with_key_i32::<T>(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_3<_KeyT: Copy, T: Copy, U: Copy, V: Copy>(
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *const _KeyT,
        *const T,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosureValueType_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *const _KeyT,
        *const T,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >,
    __args: *const _KeyT,
    __args_4: *const T,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __tree_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
    >: FindEqual<_KeyT, U, V>,
    allocator_traits<ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>: memory::Construct<
            *mut ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
            pair<_KeyT, T>,
            _KeyT,
            *const T,
            *const _KeyT,
            *const T,
        >,
{
    __try_key_extraction_impl_with_key_and_arg2_value_type___tree_iterator_pair::<_KeyT, T, U, V>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_ref<_KeyT: Copy, T: Copy, _Args1: Copy, U: Copy, V: Copy>(
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Args1,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosureValueType_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Args1,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
        >,
    >,
    __args: *mut _KeyT,
    __args_4: _Args1,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __tree_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
    >: FindEqual<_KeyT, U, V>,
    allocator_traits<ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>: memory::Construct<
            *mut ZoneAllocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
            pair<_KeyT, T>,
            _KeyT,
            _Args1,
            *mut _KeyT,
            _Args1,
        >,
{
    __try_key_extraction_impl_with_key_and_arg2_ref::<_KeyT, T, _Args1, U, V>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_ref_2<_KeyT: Copy, T: Copy, _Args1: Copy, U: Copy>(
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Args1,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosureValueType_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        *mut _KeyT,
        _Args1,
        __tree<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            allocator<pair<_KeyT, T>>,
        >,
    >,
    __args: *mut _KeyT,
    __args_4: *mut T,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut U>, bool>
where
    unique_ptr_2<U, __tree_node_destructor<allocator<U>>>: rt::Destroy,
    __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>, allocator<pair<_KeyT, T>>>:
        FindEqual<_KeyT, (), ()>,
    U: tree::Construct_3<allocator<U>, _KeyT, T, allocator<U>, *mut _KeyT, _Args1>,
{
    __try_key_extraction_impl_with_key_and_arg2_ref_2::<_KeyT, T, _Args1, U>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_12<
    _KeyT: Copy,
    T: Copy,
    _Args0: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        _Args0,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<U>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosure_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        _Args0,
        __tree_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
            ZoneAllocator<pair<_KeyT, T>>,
            ZoneAllocator<U>,
        >,
    >,
    __args: *mut pair<_KeyT, T>,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut U>, bool>
where
    unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>: rt::Destroy,
    __tree_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        ZoneAllocator<U>,
    >: FindEqual<_KeyT, V, W>,
    U: tree::Construct<*mut ZoneAllocator<U>, pair<_KeyT, T>, ZoneAllocator<U>, _Args0>,
{
    __try_key_extraction_impl_with_key_value_type___tree_iterator_pair::<_KeyT, T, _Args0, U, V, W>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_pair_move_2<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, allocator<pair<_KeyT, T>>>,
    >,
    __without_key: TreeEmplaceUniqueClosure_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, allocator<pair<_KeyT, T>>>,
    >,
    __args: *mut pair<_KeyT, T>,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut V>, bool>
where
    unique_ptr_2<V, __tree_node_destructor<allocator<V>>>: rt::Destroy,
    __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, allocator<pair<_KeyT, T>>>:
        FindEqual<_KeyT, W, ()>
            + ConstructNode<pair<_KeyT, T>, unique_ptr_2<V, __tree_node_destructor<allocator<V>>>, pair<_KeyT, T>>,
{
    __try_key_extraction_impl_with_key_pair_move_2::<_KeyT, T, U, V, W>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_insert_range_unique_closure_pair<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    __with_key: TreeInsertRangeUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        V,
        W,
        X,
        Y,
    >,
    __without_key: TreeInsertRangeUniqueClosure_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        V,
        W,
        X,
        Y,
    >,
    __args: *const pair<_KeyT, T>,
) where
    TreeInsertRangeUniqueClosure<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, V, W, X, Y>:
        Call_3<_KeyT, T>,
{
    __try_key_extraction_impl_with_key_pair_void::<_KeyT, T, U, V, W, X, Y>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_4<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    _Args0: Copy,
    _Args1: Copy,
    V: Copy,
    W: Copy,
>(
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        U,
        _Args0,
        _Args1,
        __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>, U>,
    >,
    __without_key: TreeEmplaceUniqueClosureValueType_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        U,
        _Args0,
        _Args1,
        __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>, U>,
    >,
    __args: *mut _KeyT,
    __args_4: *mut V,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>, __tree_node_destructor<W>>: rt::Destroy,
    __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>, U>:
        FindEqual<_KeyT, (), ()>,
    W: Allocate<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>,
    allocator_traits<W>: memory::Construct<W, pair<_KeyT, T>, _KeyT, V, _Args0, _Args1>,
{
    __try_key_extraction_impl_with_key_and_arg2_value_type___tree_iterator_pair_2::<_KeyT, T, U, _Args0, _Args1, V, W>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_string_2<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<basic_string<i8>, T>,
        __unordered_map_hasher<basic_string<i8>, pair<basic_string<i8>, T>, HashString, equal_to<basic_string<i8>>>,
        __unordered_map_equal<basic_string<i8>, pair<basic_string<i8>, T>, equal_to<basic_string<i8>>, HashString>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __hash_table<
            __hash_value_type<basic_string<i8>, T>,
            __unordered_map_hasher<basic_string<i8>, pair<basic_string<i8>, T>, HashString, equal_to<basic_string<i8>>>,
            __unordered_map_equal<basic_string<i8>, pair<basic_string<i8>, T>, equal_to<basic_string<i8>>, HashString>,
            pair<basic_string<i8>, T>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<basic_string<i8>, T>,
        __unordered_map_hasher<basic_string<i8>, pair<basic_string<i8>, T>, HashString, equal_to<basic_string<i8>>>,
        __unordered_map_equal<basic_string<i8>, pair<basic_string<i8>, T>, equal_to<basic_string<i8>>, HashString>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __hash_table<
            __hash_value_type<basic_string<i8>, T>,
            __unordered_map_hasher<basic_string<i8>, pair<basic_string<i8>, T>, HashString, equal_to<basic_string<i8>>>,
            __unordered_map_equal<basic_string<i8>, pair<basic_string<i8>, T>, equal_to<basic_string<i8>>, HashString>,
            pair<basic_string<i8>, T>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const basic_string<i8>>,
    __args_5: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
        >,
    >: rt::Destroy,
    __hash_node<__hash_value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>: hash_table::Construct<
            *const basic_string<i8>,
            allocator<__hash_node<__hash_value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            tuple<*const basic_string<i8>>,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_string___hash_value_type___hash_node_ptr___hash_iterator_pair::<T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_string_3<T: Copy>(
    __with_key: TreeEmplaceUniqueClosureTuple<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosureTuple_2<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const basic_string<i8>>,
    __args_5: *mut tuple_5,
) -> pair<
    __tree_iterator<
        __value_type<basic_string<i8>, T>,
        *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
    >,
    bool,
>
where
    unique_ptr_2<
        __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>>,
    >: rt::Destroy,
    __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>: tree::Construct_2<
            basic_string<i8>,
            allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            tuple<*const basic_string<i8>>,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_string___value_type___tree_iterator_pair::<T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_string_4<T: Copy, U: Copy>(
    __with_key: TreeEmplaceUniqueClosureTuple<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosureTuple_2<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        tuple<*const basic_string<i8>>,
        tuple_5,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const basic_string<i8>>,
    __args_5: *mut tuple_5,
) -> pair<
    __tree_iterator<
        __value_type<basic_string<i8>, T>,
        *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
    >,
    bool,
>
where
    U: rt::Destroy
        + memory::New_3<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Deref<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        > + GetDeleter<
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Get<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>
        + Release<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
    T: json_parser::Construct,
{
    __try_key_extraction_impl_piecewise_construct_t_string___value_type___tree_iterator_pair_2::<T, U>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_string<T: Copy, _Args1: Copy>(
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        *const basic_string<i8>,
        _Args1,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosureValueType_2<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        *const basic_string<i8>,
        _Args1,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __args: *const basic_string<i8>,
    __args_4: *mut T,
) -> pair<
    __tree_iterator<
        __value_type<basic_string<i8>, T>,
        *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
    >,
    bool,
>
where
    unique_ptr_2<
        __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>>:
        memory::Construct<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
                pair<basic_string<i8>, T>,
                *const basic_string<i8>,
                *mut T,
                *const basic_string<i8>,
                _Args1,
            >,
{
    __try_key_extraction_impl_with_key_and_arg2_string::<T, _Args1>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_string<T: Copy, U: Copy>(
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        pair<basic_string<i8>, T>,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosure_2<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        pair<basic_string<i8>, T>,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __args: *mut pair<basic_string<i8>, T>,
) -> pair<
    __tree_iterator<
        __value_type<basic_string<i8>, T>,
        *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
    >,
    bool,
>
where
    U: rt::Destroy
        + memory::New_3<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Deref<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        > + GetDeleter<
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Get<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>
        + Release<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
    T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    __try_key_extraction_impl_with_key_string::<T, U>(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_string_2<T: Copy, U: Copy>(
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        pair<basic_string<i8>, T>,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosure_2<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        pair<basic_string<i8>, T>,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __args: *mut pair<basic_string<i8>, T>,
) -> pair<
    __tree_iterator<
        __value_type<basic_string<i8>, T>,
        *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
    >,
    bool,
>
where
    U: rt::Destroy
        + memory::New_3<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Deref<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        > + GetDeleter<
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Get<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>
        + Release<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
    T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    __try_key_extraction_impl_with_key_string_2::<T, U>(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_string_ref<T: Copy, _Args1: Copy, U: Copy, V: Copy>(
    __with_key: TreeEmplaceUniqueClosureValueType<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        *mut basic_string<i8>,
        _Args1,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __without_key: TreeEmplaceUniqueClosureValueType_2<
        __value_type<basic_string<i8>, T>,
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
        allocator<pair<basic_string<i8>, T>>,
        *mut basic_string<i8>,
        _Args1,
        __tree<
            __value_type<basic_string<i8>, T>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, T>>,
        >,
    >,
    __args: *mut basic_string<i8>,
    __args_4: U,
) -> pair<
    __tree_iterator<
        __value_type<basic_string<i8>, T>,
        *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
    >,
    bool,
>
where
    V: rt::Destroy
        + memory::New_3<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Deref<
            __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            *mut __tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
        > + GetDeleter<
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
            >,
        > + Get<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>
        + Release<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
    allocator_traits<allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>>:
        memory::Construct<
                allocator<__tree_node<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
                pair<basic_string<i8>, T>,
                *mut basic_string<i8>,
                U,
                *mut basic_string<i8>,
                _Args1,
            >,
{
    __try_key_extraction_impl_with_key_and_arg2_string_ref::<T, _Args1, U, V>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "redline")]
pub unsafe fn __try_key_extraction_u32_2<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, T>>,
        tuple<*const u32>,
        tuple_5,
        __hash_table<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, T>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, T>>,
        tuple<*const u32>,
        tuple_5,
        __hash_table<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, T>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const u32>,
    __args_5: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>: memory::Construct_2<
            allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
            pair<u32, T>,
            piecewise_construct_t,
            tuple<*const u32>,
            tuple_5,
            *const piecewise_construct_t,
            tuple<*const u32>,
            tuple_5,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_u32::<T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_u32<_Args1: Copy>(
    __with_key: HashTableEmplaceUniqueClosure_3<
        __hash_value_type<u32, _Args1>,
        __unordered_map_hasher<u32, pair<u32, _Args1>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, _Args1>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, _Args1>>,
        *mut u32,
        _Args1,
        __hash_table<
            __hash_value_type<u32, _Args1>,
            __unordered_map_hasher<u32, pair<u32, _Args1>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, _Args1>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, _Args1>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosure_4<
        __hash_value_type<u32, _Args1>,
        __unordered_map_hasher<u32, pair<u32, _Args1>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, _Args1>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, _Args1>>,
        *mut u32,
        _Args1,
        __hash_table<
            __hash_value_type<u32, _Args1>,
            __unordered_map_hasher<u32, pair<u32, _Args1>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, _Args1>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, _Args1>,
        >,
    >,
    __args: *mut u32,
    __args_4: *mut _Args1,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, _Args1>, pair<u32, _Args1>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<u32, _Args1>, pair<u32, _Args1>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, _Args1>, pair<u32, _Args1>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<u32, _Args1>, pair<u32, _Args1>>>>: memory::Construct<
            allocator<__hash_node<__hash_value_type<u32, _Args1>, pair<u32, _Args1>>>,
            pair<u32, _Args1>,
            u32,
            *mut _Args1,
            *mut u32,
            _Args1,
        >,
{
    __try_key_extraction_impl_with_key_and_arg2_u32::<_Args1>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_usize<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        allocator<pair<usize, T>>,
        tuple<*const usize>,
        tuple_5,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        allocator<pair<usize, T>>,
        tuple<*const usize>,
        tuple_5,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const usize>,
    __args_5: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
    >: rt::Destroy,
    __hash_table<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        pair<usize, T>,
    >: ConstructNodeHash<*const usize, tuple_5, usize, T, tuple<*const usize>>,
{
    __try_key_extraction_impl_piecewise_construct_t_usize::<T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_builtin_2<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        tuple<*const i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        tuple<*const i32>,
        tuple_5,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const i32>,
    __args_5: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>>: memory::Construct_2<
            allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>,
            pair<Builtin, T>,
            piecewise_construct_t,
            tuple<*const i32>,
            tuple_5,
            *const piecewise_construct_t,
            tuple<*const i32>,
            tuple_5,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_builtin::<T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_builtin<T: Copy, U: Copy, V: Copy>(
    __with_key: HashTableEmplaceUniqueClosure_3<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        *mut Builtin,
        *mut U,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosure_4<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        *mut Builtin,
        *mut U,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >,
    __args: *mut Builtin,
    __args_4: *mut V,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>>: memory::Construct<
            allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>,
            pair<Builtin, T>,
            Builtin,
            V,
            *mut Builtin,
            *mut U,
        >,
{
    __try_key_extraction_impl_with_key_and_arg2_builtin::<T, U, V>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_unordered_map<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosure_3<
        __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            functional::hash<i32>,
            equal_to<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            equal_to<i32>,
            functional::hash<i32>,
        >,
        allocator<pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>>,
        *mut Builtin,
        unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
        __hash_table<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosure_4<
        __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            functional::hash<i32>,
            equal_to<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            equal_to<i32>,
            functional::hash<i32>,
        >,
        allocator<pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>>,
        *mut Builtin,
        unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
        __hash_table<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
    >,
    __args: *mut Builtin,
    __args_4: *mut unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                    pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    __try_key_extraction_impl_with_key_and_arg2_builtin_unordered_map::<T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_ptr_tuple_3<T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            HashPtr<*mut T>,
            equal_to<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            equal_to<*mut T>,
            HashPtr<*mut T>,
        >,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        tuple<*const *mut T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                HashPtr<*mut T>,
                equal_to<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                equal_to<*mut T>,
                HashPtr<*mut T>,
            >,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            HashPtr<*mut T>,
            equal_to<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            equal_to<*mut T>,
            HashPtr<*mut T>,
        >,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        tuple<*const *mut T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                HashPtr<*mut T>,
                equal_to<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                equal_to<*mut T>,
                HashPtr<*mut T>,
            >,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const *mut T>,
    __args_5: *mut tuple_5,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    __try_key_extraction_impl_piecewise_construct_t_ptr___hash_value_type___hash_node_ptr___hash_iterator_pair_2::<T, U>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_ptr_tuple_2<T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
        allocator<pair<*mut T, U>>,
        tuple<*const *mut T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosureTuple_2<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
        allocator<pair<*mut T, U>>,
        tuple<*const *mut T>,
        tuple_5,
        __hash_table<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const *mut T>,
    __args_5: *mut tuple_5,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
    >: rt::Destroy,
    allocator_traits<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>: memory::Construct_2<
            allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>,
            pair<*mut T, U>,
            piecewise_construct_t,
            tuple<*const *mut T>,
            tuple_5,
            *const piecewise_construct_t,
            tuple<*const *mut T>,
            tuple_5,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_ptr___hash_value_type___hash_node_ptr___hash_iterator_pair_3::<T, U>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_instruction_operand<T: Copy>(
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<InstructionOperand, *mut Assessment>,
        MapValueCompareAssessment,
        ZoneAllocatorInstructionOperandPairAssessment,
        pair<InstructionOperand, *mut T>,
        TreeAssessment,
    >,
    __without_key: TreeEmplaceUniqueClosure_2<
        __value_type<InstructionOperand, *mut Assessment>,
        MapValueCompareAssessment,
        ZoneAllocatorInstructionOperandPairAssessment,
        pair<InstructionOperand, *mut T>,
        TreeAssessment,
    >,
    __args: *mut pair<InstructionOperand, *mut T>,
) -> pair<TreeIteratorAssessment, bool> {
    __try_key_extraction_impl_with_key_instruction_operand::<T>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_ref<_KeyT: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        _KeyT,
        hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        *mut _KeyT,
        __hash_table<_KeyT, hash<_KeyT>, equal_to<_KeyT>>,
    >,
    __without_key: HashTableEmplaceUniqueClosure_2<
        _KeyT,
        hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        *mut _KeyT,
        __hash_table<_KeyT, hash<_KeyT>, equal_to<_KeyT>>,
    >,
    __args: *mut _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__hash_node<_KeyT, _KeyT>, __hash_node_destructor<allocator<__hash_node<_KeyT, _KeyT>>>>: rt::Destroy,
    _KeyT: HashValue + signature::Eq,
{
    __try_key_extraction_impl_with_key_hash_node_ptr___hash_iterator_pair::<_KeyT>(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    TryKeyExtraction<T, less<T>, U, V, W, X, Y, T, TreeInsertRangeUniqueClosure_2<T, less<T>, U, V, W, X>>
    for TreeInsertRangeUniqueClosure<T, less<T>, U, V, W, X>
where
    PriorityTag1: TryKeyExtractionImpl_4<
            T,
            less<T>,
            U,
            V,
            W,
            X,
            Y,
            T,
            Self,
            TreeInsertRangeUniqueClosure_2<T, less<T>, U, V, W, X>,
        >,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: TreeInsertRangeUniqueClosure_2<T, less<T>, U, V, W, X>,
        __args: Y,
    ) {
        __try_key_extraction_insert_range_unique_closure::<T, less<T>, U, V, W, X, Y, T>(
            __with_key,
            __without_key,
            __args,
        )
    }
}

#[cfg(feature = "torque_base")]
impl
    TryKeyExtraction<
        *const types::Type,
        TypeLess,
        allocator<*const types::Type>,
        *const *const types::Type,
        TreeTypeLess,
        __tree_node<*const types::Type, *const types::Type>,
        *const *const types::Type,
        *const types::Type,
        TreeInsertRangeUniqueClosureType_2,
    > for TreeInsertRangeUniqueClosureType
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: TreeInsertRangeUniqueClosureType_2,
        __args: *const *const types::Type,
    ) {
        __try_key_extraction_insert_range_unique_closure::<
            *const types::Type,
            TypeLess,
            allocator<*const types::Type>,
            *const *const types::Type,
            TreeTypeLess,
            __tree_node<*const types::Type, *const types::Type>,
            *const *const types::Type,
            *const types::Type,
        >(__with_key, __without_key, __args)
    }
}

#[cfg(feature = "unittests")]
impl
    TryKeyExtraction<
        basic_string<i8>,
        LengthThenLex,
        allocator<basic_string<i8>>,
        TreeConstIteratorStringBasicString,
        TreeI8CharTraitsLengthThenLex,
        TreeNodeI8CharTraitsString,
        *const basic_string<i8>,
        basic_string<i8>,
        TreeInsertRangeUniqueClosureStringTreeConstIterator_2,
    > for TreeInsertRangeUniqueClosureStringTreeConstIterator
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: TreeInsertRangeUniqueClosureStringTreeConstIterator_2,
        __args: *const basic_string<i8>,
    ) {
        __try_key_extraction_insert_range_unique_closure::<
            basic_string<i8>,
            LengthThenLex,
            allocator<basic_string<i8>>,
            TreeConstIteratorStringBasicString,
            TreeI8CharTraitsLengthThenLex,
            TreeNodeI8CharTraitsString,
            *const basic_string<i8>,
            basic_string<i8>,
        >(__with_key, __without_key, __args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    TryKeyExtraction<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, V>,
        W,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
        X,
        __tree_node<__value_type<T, U>, pair<T, U>>,
        *mut pair<T, U>,
        T,
        TreeInsertRangeUniqueClosure_2<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, V>,
            W,
            __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            X,
            __tree_node<__value_type<T, U>, pair<T, U>>,
        >,
    >
    for TreeInsertRangeUniqueClosure<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, V>,
        W,
        __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
        X,
        __tree_node<__value_type<T, U>, pair<T, U>>,
    >
where
    Self: Call_4<T, U>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: TreeInsertRangeUniqueClosure_2<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, V>,
            W,
            __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            X,
            __tree_node<__value_type<T, U>, pair<T, U>>,
        >,
        __args: *mut pair<T, U>,
    ) {
        __try_key_extraction_insert_range_unique_closure::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, V>,
            W,
            __map_iterator<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>>,
            X,
            __tree_node<__value_type<T, U>, pair<T, U>>,
            *mut pair<T, U>,
            T,
        >(__with_key, __without_key, __args)
    }
}

#[cfg(feature = "unittests")]
impl
    TryKeyExtraction<
        AddressRegion,
        StartAddressLess,
        allocator<AddressRegion>,
        *const AddressRegion,
        TreeStartAddressLess,
        __tree_node<AddressRegion, AddressRegion>,
        *const AddressRegion,
        AddressRegion,
        TreeInsertRangeUniqueClosureAddressRegion_2,
    > for TreeInsertRangeUniqueClosureAddressRegion
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: TreeInsertRangeUniqueClosureAddressRegion_2,
        __args: *const AddressRegion,
    ) {
        __try_key_extraction_insert_range_unique_closure::<
            AddressRegion,
            StartAddressLess,
            allocator<AddressRegion>,
            *const AddressRegion,
            TreeStartAddressLess,
            __tree_node<AddressRegion, AddressRegion>,
            *const AddressRegion,
            AddressRegion,
        >(__with_key, __without_key, __args)
    }
}

#[cfg(feature = "unittests")]
impl
    TryKeyExtraction<
        PositionTableEntry,
        PositionTableEntryComparer,
        allocator<PositionTableEntry>,
        __wrap_iter<*const PositionTableEntry>,
        TreePositionTableEntryComparer,
        __tree_node<PositionTableEntry, PositionTableEntry>,
        *const PositionTableEntry,
        PositionTableEntry,
        TreeInsertRangeUniqueClosurePositionTableEntry_2,
    > for TreeInsertRangeUniqueClosurePositionTableEntry
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: TreeInsertRangeUniqueClosurePositionTableEntry_2,
        __args: *const PositionTableEntry,
    ) {
        __try_key_extraction_insert_range_unique_closure::<
            PositionTableEntry,
            PositionTableEntryComparer,
            allocator<PositionTableEntry>,
            __wrap_iter<*const PositionTableEntry>,
            TreePositionTableEntryComparer,
            __tree_node<PositionTableEntry, PositionTableEntry>,
            *const PositionTableEntry,
            PositionTableEntry,
        >(__with_key, __without_key, __args)
    }
}

#[cfg(feature = "v8")]
impl
    TryKeyExtraction<
        InstructionOperand,
        OperandAsKeyLess,
        ZoneAllocator<InstructionOperand>,
        TreeConstIteratorInstructionOperand,
        TreeOperandAsKeyLess,
        __tree_node<InstructionOperand, InstructionOperand>,
        *const InstructionOperand,
        InstructionOperand,
        TreeInsertRangeUniqueClosureInstructionOperandTreeConstIterator_2,
    > for TreeInsertRangeUniqueClosureInstructionOperandTreeConstIterator
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: TreeInsertRangeUniqueClosureInstructionOperandTreeConstIterator_2,
        __args: *const InstructionOperand,
    ) {
        __try_key_extraction_insert_range_unique_closure::<
            InstructionOperand,
            OperandAsKeyLess,
            ZoneAllocator<InstructionOperand>,
            TreeConstIteratorInstructionOperand,
            TreeOperandAsKeyLess,
            __tree_node<InstructionOperand, InstructionOperand>,
            *const InstructionOperand,
            InstructionOperand,
        >(__with_key, __without_key, __args)
    }
}

impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    TryKeyExtraction<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        V,
        W,
        X,
        Y,
        *const pair<_KeyT, T>,
        _KeyT,
        TreeInsertRangeUniqueClosure_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
            V,
            W,
            X,
            Y,
        >,
    >
    for TreeInsertRangeUniqueClosure<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, V, W, X, Y>
where
    Self: Call_3<_KeyT, T>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: TreeInsertRangeUniqueClosure_2<
            __value_type<_KeyT, T>,
            __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
            V,
            W,
            X,
            Y,
        >,
        __args: *const pair<_KeyT, T>,
    ) {
        __try_key_extraction_insert_range_unique_closure_pair::<_KeyT, T, U, V, W, X, Y>(
            __with_key,
            __without_key,
            __args,
        )
    }
}

#[inline]
pub unsafe fn __libcpp_unreachable() -> ! { rt::unreachable() }
